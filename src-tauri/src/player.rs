use crate::timeline::Cycle;
use rodio::Source;
use rodio::source::Zero;
use serde::Serialize;
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Clone)]
pub struct PlayerHandle {
    tx: Sender<Cmd>,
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
    PlayPlan {
        cycles: Vec<Cycle>,
        audio_paths: Vec<(u16, u16, std::path::PathBuf, u64, u64)>, // surah, ayah, path, speech_start_ms, speech_dur_ms
        range_repeat: u32,                                          // 0 = infinite
        volume: f32,
    },
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
    Shutdown,
}

pub fn spawn_player(app: AppHandle) -> PlayerHandle {
    let (tx, rx) = channel::<Cmd>();
    let handle = PlayerHandle { tx: tx.clone() };
    thread::spawn(move || {
        audio_loop(app, rx);
    });
    handle
}

impl PlayerHandle {
    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }
}

fn audio_loop(app: AppHandle, rx: Receiver<Cmd>) {
    use rodio::stream::DeviceSinkBuilder;
    let sink = match DeviceSinkBuilder::open_default_sink() {
        Ok(s) => s,
        Err(e) => {
            let _ = app.emit("player_error", format!("no audio device: {e}"));
            // still process commands but can't play
            while let Ok(cmd) = rx.recv() {
                if let Cmd::Shutdown = cmd {
                    break;
                }
            }
            return;
        }
    };
    let player = rodio::Player::connect_new(sink.mixer());
    let stopped = Arc::new(AtomicBool::new(false));

    while let Ok(cmd) = rx.recv() {
        match cmd {
            Cmd::PlayPlan {
                cycles,
                audio_paths,
                range_repeat,
                volume,
            } => {
                stopped.store(false, Ordering::SeqCst);
                player.set_volume(volume);
                player.play();

                let passes = if range_repeat == 0 {
                    None
                } else {
                    Some(range_repeat)
                };
                let mut pass_count = 0u32;
                'outer: loop {
                    if stopped.load(Ordering::SeqCst) {
                        break 'outer;
                    }
                    if let Some(n) = passes
                        && pass_count >= n
                    {
                        break 'outer;
                    }

                    // append one pass
                    for cycle in &cycles {
                        if stopped.load(Ordering::SeqCst) {
                            break 'outer;
                        }
                        let info = audio_paths
                            .iter()
                            .find(|(s, a, _, _, _)| *s == cycle.surah && *a == cycle.ayah);
                        let (path, ss, sd) = match info {
                            Some((_, _, p, ss, sd)) => (p.clone(), *ss, *sd),
                            None => continue,
                        };
                        let listen_ms = (cycle.listen_duration * 1000.0) as u64;
                        let silence_ms = (cycle.silence_duration * 1000.0) as u64;
                        if let Ok(file) = File::open(&path) {
                            let decoder = rodio::decoder::Decoder::new(BufReader::new(file));
                            if let Ok(dec) = decoder {
                                let trimmed = dec
                                    .skip_duration(Duration::from_millis(ss))
                                    .take_duration(Duration::from_millis(sd.max(1)));
                                let channels = trimmed.channels();
                                let sample_rate = trimmed.sample_rate();
                                let silent = Zero::new(channels, sample_rate)
                                    .take_duration(Duration::from_secs_f64(cycle.silence_duration));
                                let cycle_src = CycleSource {
                                    audio: Some(trimmed),
                                    silent: Some(silent),
                                    silence_started: false,
                                    started: false,
                                    app: app.clone(),
                                    surah: cycle.surah,
                                    ayah: cycle.ayah,
                                    listen_ms,
                                    silence_ms,
                                    channels,
                                    sample_rate,
                                };
                                player.append(cycle_src);
                            }
                        }
                    }

                    pass_count += 1;

                    // wait for this pass to finish, handling commands
                    while !player.empty() && !stopped.load(Ordering::SeqCst) {
                        while let Ok(c) = rx.try_recv() {
                            match c {
                                Cmd::Pause => player.pause(),
                                Cmd::Resume => player.play(),
                                Cmd::Stop => {
                                    stopped.store(true, Ordering::SeqCst);
                                    player.stop();
                                }
                                Cmd::SetVolume(v) => player.set_volume(v),
                                Cmd::Shutdown => {
                                    stopped.store(true, Ordering::SeqCst);
                                    player.stop();
                                }
                                _ => {}
                            }
                        }
                        thread::sleep(Duration::from_millis(50));
                    }
                }

                if !stopped.load(Ordering::SeqCst) {
                    let _ = app.emit("playback_finished", ());
                }
            }
            Cmd::Pause => player.pause(),
            Cmd::Resume => player.play(),
            Cmd::Stop => {
                stopped.store(true, Ordering::SeqCst);
                player.stop();
            }
            Cmd::SetVolume(v) => player.set_volume(v),
            Cmd::Shutdown => break,
        }
    }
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
                    "ayah_end",
                    crate::player::AyahEvent {
                        surah: self.surah,
                        ayah: self.ayah,
                        phase: "repeat".into(),
                        listen_ms: self.listen_ms,
                        silence_ms: self.silence_ms,
                    },
                );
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
        // delegate to audio if pos within audio duration
        if let Some(audio) = &mut self.audio {
            return audio.try_seek(pos);
        }
        Err(rodio::source::SeekError::NotSupported {
            underlying_source: std::any::type_name::<Self>(),
        })
    }
}
