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
    PrepDone {
        generation: u64,
    },
    Pause,
    Resume,
    /// Change the output volume live, without restarting the sequence.
    SetVolume(f32),
    /// Play a whole file freely (tap-to-mark mode), emitting `whole_tick` events.
    PlayWhole {
        path: PathBuf,
        generation: u64,
    },
    /// Seek within a whole-file playback (tap-to-mark rewind).
    SeekWhole {
        ms: u64,
    },
    Stop,
    Shutdown,
}

#[derive(Debug, Clone, Serialize)]
pub struct WholeTick {
    pub ms: u64,
    pub total_ms: u64,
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

/// Mutable playback state for the audio thread, bundled so the post-processing
/// step takes a single `&mut` instead of a dozen loose arguments.
struct PlaybackState {
    playing: bool,
    pass_count: u32,
    prepared: Vec<PreparedAyah>,
    next_append: usize,
    all_prepared: bool,
    was_empty: bool,
    last_change: Instant,
    /// Tracks how long the queue has been continuously empty, so a transient
    /// `empty()` flicker between sources cannot be mistaken for end-of-pass.
    empty_since: Option<Instant>,
}

impl PlaybackState {
    fn new() -> Self {
        Self {
            playing: false,
            pass_count: 0,
            prepared: Vec::new(),
            next_append: 0,
            all_prepared: false,
            was_empty: true,
            last_change: Instant::now(),
            empty_since: None,
        }
    }

    /// Begin a fresh sequence (called on `PlaySequence`).
    fn reset(&mut self, was_empty: bool) {
        self.pass_count = 0;
        self.prepared.clear();
        self.next_append = 0;
        self.all_prepared = false;
        self.playing = true;
        self.was_empty = was_empty;
        self.last_change = Instant::now();
        self.empty_since = None;
    }

    /// Stop the current sequence (called on `Stop`).
    fn stop(&mut self) {
        self.playing = false;
        self.prepared.clear();
        self.next_append = 0;
        self.empty_since = None;
    }

    /// Append every prepared ayah not yet queued, in order. Updates
    /// `last_change` only when something was actually appended, so an idle queue
    /// can still trip the wall-clock guard.
    fn drain(&mut self, player: &rodio::Player, app: &AppHandle) {
        if self.next_append >= self.prepared.len() {
            return;
        }
        while self.next_append < self.prepared.len() {
            append_prepared(player, app, &self.prepared[self.next_append]);
            self.next_append += 1;
        }
        self.last_change = Instant::now();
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

    let mut passes: Option<u32> = None;
    let mut current_gen = 0u64;
    let mut state = PlaybackState::new();
    // Whole-file (tap-to-mark) mode.
    let mut whole_mode = false;
    let mut whole_total = Duration::ZERO;
    let mut last_tick = Instant::now();

    loop {
        let msg = match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(m) => m,
            Err(RecvTimeoutError::Timeout) => {
                // fall through to post-processing (completion / guard)
                if whole_mode {
                    run_whole(
                        &player,
                        &app,
                        &stopped,
                        &mut whole_mode,
                        whole_total,
                        &mut last_tick,
                    );
                } else {
                    run_post(&player, &app, &stopped, passes, &mut state);
                }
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
                    whole_mode = false;
                    player.set_volume(volume);
                    player.stop();
                    player.play();
                    passes = if range_repeat == 0 {
                        None
                    } else {
                        Some(range_repeat)
                    };
                    current_gen = generation;
                    state.reset(player.empty());
                }
                Cmd::PrepDone { generation } => {
                    if state.playing && generation == current_gen {
                        state.all_prepared = true;
                        state.last_change = Instant::now();
                    }
                }
                Cmd::Pause => player.pause(),
                Cmd::Resume => player.play(),
                Cmd::SetVolume(v) => player.set_volume(v),
                Cmd::PlayWhole { path, generation } => {
                    stopped.store(false, Ordering::SeqCst);
                    current_gen = generation;
                    whole_mode = true;
                    state.playing = false;
                    player.stop();
                    if let Ok(file) = File::open(&path)
                        && let Ok(dec) = rodio::decoder::Decoder::new(BufReader::new(file))
                    {
                        whole_total = dec.total_duration().unwrap_or(Duration::ZERO);
                        player.append(dec);
                        player.play();
                    }
                    last_tick = Instant::now();
                    let _ = app.emit(
                        "whole_tick",
                        WholeTick {
                            ms: 0,
                            total_ms: whole_total.as_millis() as u64,
                        },
                    );
                }
                Cmd::SeekWhole { ms } => {
                    if whole_mode {
                        let _ = player.try_seek(Duration::from_millis(ms));
                    }
                }
                Cmd::Stop => {
                    stopped.store(true, Ordering::SeqCst);
                    player.stop();
                    state.stop();
                    whole_mode = false;
                }
                Cmd::Shutdown => {
                    stopped.store(true, Ordering::SeqCst);
                    player.stop();
                    break;
                }
            },
            EngineMsg::Prepared(pa) => {
                if pa.generation == current_gen {
                    state.prepared.push(pa);
                    if state.playing {
                        state.drain(&player, &app);
                    }
                }
            }
        }

        if whole_mode {
            run_whole(
                &player,
                &app,
                &stopped,
                &mut whole_mode,
                whole_total,
                &mut last_tick,
            );
        } else {
            run_post(&player, &app, &stopped, passes, &mut state);
        }
    }
}

/// Post-processing for whole-file (tap-to-mark) playback: emit time ticks and
/// detect the end.
fn run_whole(
    player: &rodio::Player,
    app: &AppHandle,
    stopped: &Arc<AtomicBool>,
    whole_mode: &mut bool,
    whole_total: Duration,
    last_tick: &mut Instant,
) {
    if stopped.load(Ordering::SeqCst) {
        return;
    }
    if last_tick.elapsed() >= Duration::from_millis(100) {
        *last_tick = Instant::now();
        let ms = player.get_pos().as_millis() as u64;
        let _ = app.emit(
            "whole_tick",
            WholeTick {
                ms,
                total_ms: whole_total.as_millis() as u64,
            },
        );
    }
    if player.empty() {
        *whole_mode = false;
        let _ = app.emit("whole_finished", ());
    }
}

/// Append every prepared ayah that is not yet queued, in order.
fn run_post(
    player: &rodio::Player,
    app: &AppHandle,
    stopped: &Arc<AtomicBool>,
    passes: Option<u32>,
    state: &mut PlaybackState,
) {
    if !state.playing {
        return;
    }

    // Keep the queue topped up in case prepared items arrived while not playing.
    state.drain(player, app);

    let empty = player.empty();
    if empty != state.was_empty {
        state.was_empty = empty;
        state.last_change = Instant::now();
    }

    // Nothing could be prepared (e.g. all downloads failed): finish instead of
    // spinning forever.
    if state.all_prepared && state.prepared.is_empty() {
        state.playing = false;
        let _ = app.emit("playback_finished", ());
        return;
    }

    if state.all_prepared && state.next_append == state.prepared.len() && empty {
        // Require the queue to stay empty for a short window before counting a
        // pass, so a momentary `empty()` between two sources is not a false pass.
        let now = Instant::now();
        match state.empty_since {
            Some(since) if now.duration_since(since) >= Duration::from_millis(150) => {
                state.empty_since = None;
                state.pass_count += 1;
                state.last_change = now;
                if let Some(n) = passes
                    && state.pass_count >= n
                {
                    state.playing = false;
                    let _ = app.emit("playback_finished", ());
                    return;
                }
                // Start the next pass: everything is already prepared, so this is fast.
                state.next_append = 0;
                state.drain(player, app);
                player.play();
                return;
            }
            Some(_) => { /* still within the stability window; wait */ }
            None => state.empty_since = Some(now),
        }
    } else {
        state.empty_since = None;
    }

    // Wall-clock guard: only force-finish when the queue is empty and nothing
    // has changed for a long time. A non-empty queue means a source is actively
    // playing, so a long ayah or a long silence gap must never be cut short
    // here (that was the previous bug: any single source > 120 s was aborted).
    // An empty, unchanged queue for 120 s means preparation stalled (e.g. the
    // first download never arrived) — finish instead of spinning forever.
    if empty
        && !PREP_ACTIVE.load(Ordering::SeqCst)
        && state.last_change.elapsed() > Duration::from_secs(120)
    {
        stopped.store(true, Ordering::SeqCst);
        player.stop();
        state.playing = false;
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
    let silent =
        Zero::new(channels, sample_rate).take_duration(Duration::from_millis(pa.silence_ms));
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
