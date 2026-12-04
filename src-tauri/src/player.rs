use rodio::Source;
use rodio::source::Zero;
use serde::Serialize;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// One fully-prepared ayah ready to be appended to the audio queue.
///
/// Preparation (download + trim resolution) happens in an async task; the player
/// thread only ever sees these cheap descriptors and opens the file lazily right
/// before playback.
#[derive(Debug, Clone)]
pub struct PreparedAyah {
    pub surah: u16,
    pub ayah: u16,
    pub path: PathBuf,
    pub speech_start_ms: u64,
    pub speech_dur_ms: u64,
    pub listen_ms: u64,
    pub silence_ms: u64,
    /// Identifies the play session this ayah belongs to, so a stale preparation
    /// task from a previous play cannot leak items into a newer one.
    pub generation: u64,
}

static GENERATION: AtomicU64 = AtomicU64::new(1);

/// `true` while a preparation task is still fetching ayahs. The wall-clock
/// guard must not fire while this is set, otherwise a slow network (downloads
/// still in flight) would cut the surah short after 120 s.
pub static PREP_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Monotonic id for a play session.
pub fn next_generation() -> u64 {
    GENERATION.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone)]
pub struct PlayerHandle {
    tx: Sender<EngineMsg>,
}

/// Single ordered channel: commands and prepared ayahs share one FIFO so a
/// `PlaySequence` is always processed before the `Prepared` items it triggers,
/// regardless of which async task produced them.
#[derive(Debug)]
pub enum EngineMsg {
    Cmd(Cmd),
    Prepared(PreparedAyah),
}

#[derive(Debug, Clone, Serialize)]
pub struct AyahEvent {
    pub surah: u16,
    pub ayah: u16,
    pub phase: String, // "listen" | "repeat"
    pub listen_ms: u64,
    pub silence_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SilenceEvent {
    pub surah: u16,
    pub ayah: u16,
    pub remaining_ms: u64,
}

#[derive(Debug, Clone)]
pub enum Cmd {
    /// Start a new sequence. The actual audio descriptors arrive asynchronously
    /// as `EngineMsg::Prepared` carrying the same `generation`.
    PlaySequence {
        range_repeat: u32, // 0 = infinite
        volume: f32,
        generation: u64,
    },
    /// Emitted by the preparation task once every ayah of its generation has
    /// been sent.
    PrepDone { generation: u64 },
    Pause,
    Resume,
    /// Change the output volume live, without restarting the sequence.
    SetVolume(f32),
    Stop,
    Shutdown,
}

pub fn spawn_player(app: AppHandle) -> PlayerHandle {
    let (tx, rx) = channel::<EngineMsg>();
    let handle = PlayerHandle { tx };
    thread::spawn(move || {
        audio_loop(app, rx);
    });
    handle
}

impl PlayerHandle {
    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(EngineMsg::Cmd(cmd));
    }

    /// Cloneable sender used by the async preparation task to stream ayahs.
    pub fn sender(&self) -> Sender<EngineMsg> {
        self.tx.clone()
    }
}

fn audio_loop(app: AppHandle, rx: Receiver<EngineMsg>) {
    use rodio::stream::DeviceSinkBuilder;
    let sink = match DeviceSinkBuilder::open_default_sink() {
        Ok(s) => s,
        Err(e) => {
            let _ = app.emit("player_error", format!("no audio device: {e}"));
            // Drain so the prep task's sends don't block, but never play.
            while rx.recv().is_ok() {}
            return;
        }
    };
    let player = rodio::Player::connect_new(sink.mixer());
    let stopped = Arc::new(AtomicBool::new(false));

    // Playback state machine.
    let mut passes: Option<u32> = None;
    let mut pass_count = 0u32;
    let mut prepared: Vec<PreparedAyah> = Vec::new();
    let mut next_append = 0usize;
    let mut all_prepared = false;
    let mut playing = false;
    let mut was_empty = true;
    let mut last_change = Instant::now();
    let mut current_gen = 0u64;
    // Tracks how long the queue has been continuously empty, so a transient
    // `empty()` flicker between sources cannot be mistaken for end-of-pass.
    let mut empty_since: Option<Instant> = None;

    loop {
        let msg = match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(m) => m,
            Err(RecvTimeoutError::Timeout) => {
                // fall through to post-processing (completion / guard)
                run_post(&player, &app, &stopped, &mut playing, &mut pass_count, passes,
                    &prepared, &mut next_append, all_prepared, &mut was_empty, &mut last_change,
                    &mut empty_since);
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        };

        match msg {
            EngineMsg::Cmd(cmd) => match cmd {
                Cmd::PlaySequence {
                    range_repeat,
                    volume,
                    generation,
                } => {
                    stopped.store(false, Ordering::SeqCst);
                    player.set_volume(volume);
                    player.stop();
                    player.play();
                    passes = if range_repeat == 0 {
                        None
                    } else {
                        Some(range_repeat)
                    };
                    pass_count = 0;
                    prepared.clear();
                    next_append = 0;
                    all_prepared = false;
                    playing = true;
                    current_gen = generation;
                    was_empty = player.empty();
                    last_change = Instant::now();
                    empty_since = None;
                }
                Cmd::PrepDone { generation } => {
                    if playing && generation == current_gen {
                        all_prepared = true;
                        last_change = Instant::now();
                    }
                }
                Cmd::Pause => player.pause(),
                Cmd::Resume => player.play(),
                Cmd::SetVolume(v) => player.set_volume(v),
                Cmd::Stop => {
                    stopped.store(true, Ordering::SeqCst);
                    player.stop();
                    playing = false;
                    prepared.clear();
                    next_append = 0;
                    empty_since = None;
                }
                Cmd::Shutdown => {
                    stopped.store(true, Ordering::SeqCst);
                    player.stop();
                    break;
                }
            },
            EngineMsg::Prepared(pa) => {
                if pa.generation == current_gen {
                    prepared.push(pa);
                    if playing {
                        while next_append < prepared.len() {
                            append_prepared(&player, &app, &prepared[next_append]);
                            next_append += 1;
                        }
                        last_change = Instant::now();
                    }
                }
            }
        }

        run_post(&player, &app, &stopped, &mut playing, &mut pass_count, passes,
            &prepared, &mut next_append, all_prepared, &mut was_empty, &mut last_change,
            &mut empty_since);
    }
}

/// Append every prepared ayah that is not yet queued, in order.
#[allow(clippy::too_many_arguments)]
fn run_post(
    player: &rodio::Player,
    app: &AppHandle,
    stopped: &Arc<AtomicBool>,
    playing: &mut bool,
    pass_count: &mut u32,
    passes: Option<u32>,
    prepared: &[PreparedAyah],
    next_append: &mut usize,
    all_prepared: bool,
    was_empty: &mut bool,
    last_change: &mut Instant,
    empty_since: &mut Option<Instant>,
) {
    if !*playing {
        return;
    }

    // Keep the queue topped up in case prepared items arrived while not playing.
    if *next_append < prepared.len() {
        while *next_append < prepared.len() {
            append_prepared(player, app, &prepared[*next_append]);
            *next_append += 1;
        }
        *last_change = Instant::now();
    }

    let empty = player.empty();
    if empty != *was_empty {
        *was_empty = empty;
        *last_change = Instant::now();
    }

    // Nothing could be prepared (e.g. all downloads failed): finish instead of
    // spinning forever.
    if all_prepared && prepared.is_empty() {
        *playing = false;
        let _ = app.emit("playback_finished", ());
        return;
    }

    if all_prepared && *next_append == prepared.len() && empty {
        // Require the queue to stay empty for a short window before counting a
        // pass, so a momentary `empty()` between two sources is not a false pass.
        let now = Instant::now();
        match *empty_since {
            Some(since) if now.duration_since(since) >= Duration::from_millis(150) => {
                *empty_since = None;
                *pass_count += 1;
                *last_change = now;
                if let Some(n) = passes
                    && *pass_count >= n
                {
                    *playing = false;
                    let _ = app.emit("playback_finished", ());
                    return;
                }
                // Start the next pass: everything is already prepared, so this is fast.
                *next_append = 0;
                while *next_append < prepared.len() {
                    append_prepared(player, app, &prepared[*next_append]);
                    *next_append += 1;
                }
                player.play();
                return;
            }
            Some(_) => { /* still within the stability window; wait */ }
            None => *empty_since = Some(now),
        }
    } else {
        *empty_since = None;
    }

    // Wall-clock guard: only force-finish when the queue is empty and nothing
    // has changed for a long time. A non-empty queue means a source is actively
    // playing, so a long ayah or a long silence gap must never be cut short
    // here (that was the previous bug: any single source > 120 s was aborted).
    // An empty, unchanged queue for 120 s means preparation stalled (e.g. the
    // first download never arrived) — finish instead of spinning forever.
    if empty && !PREP_ACTIVE.load(Ordering::SeqCst) && last_change.elapsed() > Duration::from_secs(120) {
        stopped.store(true, Ordering::SeqCst);
        player.stop();
        *playing = false;
        let _ = app.emit("playback_finished", ());
    }
}

/// Open and append a single prepared ayah. The file is opened lazily here (not
/// during preparation) so playback can start before later ayahs are ready.
fn append_prepared(player: &rodio::Player, app: &AppHandle, pa: &PreparedAyah) {
    let file = match File::open(&pa.path) {
        Ok(f) => f,
        Err(e) => {
            log::warn!("cannot open {}: {e}", pa.path.display());
            return;
        }
    };
    let decoder = match rodio::decoder::Decoder::new(BufReader::new(file)) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("cannot decode {}: {e}", pa.path.display());
            return;
        }
    };
    let trimmed = decoder
        .skip_duration(Duration::from_millis(pa.speech_start_ms))
        .take_duration(Duration::from_millis(pa.speech_dur_ms.max(1)));
    let channels = trimmed.channels();
    let sample_rate = trimmed.sample_rate();
    let silent = Zero::new(channels, sample_rate).take_duration(Duration::from_millis(pa.silence_ms));
    let cycle_src = CycleSource {
        audio: Some(trimmed),
        silent: Some(silent),
        silence_started: false,
        started: false,
        app: app.clone(),
        surah: pa.surah,
        ayah: pa.ayah,
        listen_ms: pa.listen_ms,
        silence_ms: pa.silence_ms,
        channels,
        sample_rate,
    };
    player.append(cycle_src);
}

struct CycleSource<S> {
    audio: Option<S>,
    silent: Option<rodio::source::TakeDuration<Zero>>,
    silence_started: bool,
    started: bool,
    app: AppHandle,
    surah: u16,
    ayah: u16,
    listen_ms: u64,
    silence_ms: u64,
    channels: rodio::ChannelCount,
    sample_rate: rodio::SampleRate,
}

impl<S> Iterator for CycleSource<S>
where
    S: Source<Item = rodio::Sample> + Send,
{
    type Item = rodio::Sample;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.started {
            self.started = true;
            let _ = self.app.emit(
                "ayah_start",
                crate::player::AyahEvent {
                    surah: self.surah,
                    ayah: self.ayah,
                    phase: "listen".into(),
                    listen_ms: self.listen_ms,
                    silence_ms: self.silence_ms,
                },
            );
        }
        if let Some(audio) = &mut self.audio {
            if let Some(s) = audio.next() {
                return Some(s);
            }
            self.audio = None;
            if !self.silence_started {
                self.silence_started = true;
                let _ = self.app.emit(
                    "silence_start",
                    crate::player::SilenceEvent {
                        surah: self.surah,
                        ayah: self.ayah,
                        remaining_ms: self.silence_ms,
                    },
                );
            }
        }
        if let Some(silent) = &mut self.silent {
            return silent.next();
        }
        None
    }
}

impl<S> Source for CycleSource<S>
where
    S: Source<Item = rodio::Sample> + Send,
{
    fn current_span_len(&self) -> Option<usize> {
        if let Some(audio) = &self.audio {
            audio.current_span_len()
        } else if let Some(silent) = &self.silent {
            silent.current_span_len()
        } else {
            Some(0)
        }
    }

    fn channels(&self) -> rodio::ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> rodio::SampleRate {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        let a = self.audio.as_ref().and_then(|s| s.total_duration());
        let b = self.silent.as_ref().and_then(|s| s.total_duration());
        match (a, b) {
            (Some(x), Some(y)) => Some(x + y),
            (Some(x), None) => Some(x),
            (None, Some(y)) => Some(y),
            _ => None,
        }
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        // Seek only within the spoken part; the trailing silence is not seekable.
        if let Some(audio) = &mut self.audio {
            let within = audio
                .total_duration()
                .map(|d| pos <= d)
                .unwrap_or(pos.is_zero());
            if within {
                return audio.try_seek(pos);
            }
        }
        Err(rodio::source::SeekError::NotSupported {
            underlying_source: std::any::type_name::<Self>(),
        })
    }
}