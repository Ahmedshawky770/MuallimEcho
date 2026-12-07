use crate::analyzer::{TrimResolver, TrimResult, resolve_trim};
use crate::downloader;
use crate::error::AppResult;
use crate::library::{self, Reciter};
use crate::player::{Cmd, EngineMsg, PreparedAyah};
use crate::quran_data;
use crate::state::AppState;
use crate::storage;
use crate::timeline::{Settings as TlSettings, ayah_sequence, silence_duration};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use tauri::{Emitter, State};

#[derive(Serialize, Clone)]
pub struct SurahDto {
    pub number: u16,
    pub name_ar: String,
    pub ayah_count: u16,
    pub revelation: String,
}

#[tauri::command]
pub fn get_surahs() -> Vec<SurahDto> {
    quran_data::SURAHS
        .iter()
        .map(|s| SurahDto {
            number: s.number,
            name_ar: s.name_ar.to_string(),
            ayah_count: s.ayah_count,
            revelation: s.revelation.to_string(),
        })
        .collect()
}

#[tauri::command]
pub fn get_reciters() -> Vec<Reciter> {
    library::all_reciters()
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportDone {
    /// "add" (new reciter) or "import" (merge into an existing reciter).
    pub kind: String,
    pub reciter_id: String,
    pub imported: u32,
    pub skipped: u32,
}

/// Scan a folder and classify its audio files (per-ayah / whole+timing / whole
/// needs-timing / rejected) without copying anything.
#[tauri::command]
pub fn scan_import_folder(path: String) -> AppResult<library::ScanReport> {
    library::scan_import_folder(&path)
}

/// List surahs that have a whole file but no timing map (tap-to-mark candidates).
#[tauri::command]
pub fn needs_timing_surahs(reciter_id: String) -> Vec<u16> {
    quran_data::SURAHS
        .iter()
        .filter(|s| {
            library::has_full(&reciter_id, s.number) && !library::has_timing(&reciter_id, s.number)
        })
        .map(|s| s.number)
        .collect()
}

/// Start free playback of a whole-surah file (tap-to-mark mode).
#[tauri::command]
pub fn play_whole(state: State<'_, AppState>, reciter_id: String, surah: u16) -> AppResult<()> {
    let path = library::full_path(&reciter_id, surah);
    if !path.exists() {
        return Err(crate::error::AppError::NotFound(format!(
            "audio: {}",
            path.display()
        )));
    }
    let ph = crate::state::get_player(&state);
    let generation = crate::player::next_generation();
    ph.send(crate::player::Cmd::PlayWhole { path, generation });
    Ok(())
}

/// Seek within a whole-file (tap-to-mark) playback.
#[tauri::command]
pub fn seek_whole(state: State<'_, AppState>, ms: u64) -> AppResult<()> {
    let ph = crate::state::get_player(&state);
    ph.send(crate::player::Cmd::SeekWhole { ms });
    Ok(())
}

/// Snap a tap (target_ms) to the lowest-energy point within ±window_ms.
#[tauri::command]
pub fn snap_mark(
    reciter_id: String,
    surah: u16,
    target_ms: u64,
    window_ms: Option<u64>,
) -> AppResult<u64> {
    let path = library::full_path(&reciter_id, surah);
    // A panic here would cross the webkit IPC boundary and abort the app, so
    // contain it and surface a normal error instead.
    std::panic::catch_unwind(|| {
        crate::analyzer::snap_to_lowest_energy(&path, target_ms, window_ms.unwrap_or(250))
    })
    .unwrap_or_else(|_| Err(crate::error::AppError::Other("snap failed".into())))
}

/// Build, validate and save a timing map from tap-to-mark end times.
#[tauri::command]
pub fn save_tap_timing(
    reciter_id: String,
    surah: u16,
    marks_ms: Vec<u64>,
) -> AppResult<library::Timing> {
    let info = quran_data::surah_info(surah)
        .ok_or_else(|| crate::error::AppError::NotFound("surah".into()))?;
    let expected = info.ayah_count as usize;
    if marks_ms.len() != expected {
        return Err(crate::error::AppError::Invalid(format!(
            "expected {expected} marks, got {}",
            marks_ms.len()
        )));
    }
    for w in marks_ms.windows(2) {
        if w[1] <= w[0] {
            return Err(crate::error::AppError::Invalid(
                "marks not strictly ascending".into(),
            ));
        }
    }
    let mut ayahs = Vec::with_capacity(expected);
    let mut prev = 0u64;
    for (i, &end) in marks_ms.iter().enumerate() {
        let dur = end.saturating_sub(prev);
        if !(150..=120_000).contains(&dur) {
            return Err(crate::error::AppError::Invalid(format!(
                "ayah {} duration {dur}ms out of range",
                i + 1
            )));
        }
        ayahs.push(library::AyahTiming {
            ayah: (i + 1) as u16,
            start_ms: prev,
            end_ms: end,
        });
        prev = end;
    }
    let timing = library::Timing {
        surah,
        ayahs,
        method: Some("tap".into()),
    };
    library::save_timing(&reciter_id, &timing)?;
    Ok(timing)
}

/// Import a reciter and its audio in the background and return immediately.
///
/// The blocking file walk/copy runs on a blocking thread and reports the result
/// via the `import_done` event (or `player_error` on failure), so the IPC
/// callback is never held open across a webview reload.
#[tauri::command]
pub fn add_reciter(state: State<'_, AppState>, name: String, folder: String) -> AppResult<()> {
    let app = state.app_handle.clone();
    tauri::async_runtime::spawn_blocking(move || match library::import_reciter(name, &folder) {
        Ok(res) => {
            let _ = app.emit(
                "import_done",
                ImportDone {
                    kind: "add".into(),
                    reciter_id: res.reciter_id,
                    imported: res.imported,
                    skipped: res.skipped,
                },
            );
        }
        Err(e) => {
            let _ = app.emit("player_error", format!("import failed: {e}"));
        }
    });
    Ok(())
}

/// Import a reciter from a `.zip` audio pack in the background.
///
/// The pack is downloaded on a connected device (e.g. the per-reciter ZIP from
/// everyayah.com) and transferred offline; the app extracts and imports it
/// without any network access.
#[tauri::command]
pub fn add_reciter_archive(
    state: State<'_, AppState>,
    name: String,
    path: String,
) -> AppResult<()> {
    let app = state.app_handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        match library::import_reciter_archive(name, &path) {
            Ok(res) => {
                let _ = app.emit(
                    "import_done",
                    ImportDone {
                        kind: "add".into(),
                        reciter_id: res.reciter_id,
                        imported: res.imported,
                        skipped: res.skipped,
                    },
                );
            }
            Err(e) => {
                let _ = app.emit("player_error", format!("import failed: {e}"));
            }
        }
    });
    Ok(())
}

/// Import files/folders into an existing reciter in the background.
#[tauri::command]
pub fn import_surahs(
    state: State<'_, AppState>,
    reciter_id: String,
    paths: Vec<String>,
) -> AppResult<()> {
    let app = state.app_handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        match library::import_paths(&reciter_id, &paths) {
            Ok(res) => {
                let _ = app.emit(
                    "import_done",
                    ImportDone {
                        kind: "import".into(),
                        reciter_id: res.reciter_id,
                        imported: res.imported,
                        skipped: res.skipped,
                    },
                );
            }
            Err(e) => {
                let _ = app.emit("player_error", format!("import failed: {e}"));
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub fn delete_reciter(reciter_id: String) -> AppResult<()> {
    library::delete_reciter(&reciter_id)
}

#[tauri::command]
pub fn get_timing(reciter_id: String, surah: u16) -> Option<library::Timing> {
    library::load_timing(&reciter_id, surah)
}

#[tauri::command]
pub fn save_timing(reciter_id: String, mut timing: library::Timing) -> AppResult<()> {
    if timing.method.is_none() {
        timing.method = Some("manual".into());
    }
    library::save_timing(&reciter_id, &timing)
}

#[derive(Serialize)]
pub struct TimingExport {
    pub surah: u16,
    pub method: String,
    pub ayahs: Vec<library::AyahTiming>,
}

#[derive(Serialize)]
pub struct ImportReport {
    pub reciter_id: String,
    pub name: String,
    pub completed: Vec<u16>,
    pub needs_timing: Vec<u16>,
    pub missing_ayahs: Vec<(u16, Vec<u16>)>,
}

/// Export all timing maps of a reciter as JSON to `path`.
#[tauri::command]
pub fn export_timings(reciter_id: String, path: String) -> AppResult<usize> {
    let mut out: Vec<TimingExport> = Vec::new();
    for s in quran_data::SURAHS.iter() {
        if let Some(t) = library::load_timing(&reciter_id, s.number) {
            out.push(TimingExport {
                surah: s.number,
                method: t.method.unwrap_or_else(|| "imported".into()),
                ayahs: t.ayahs,
            });
        }
    }
    let json = serde_json::to_string_pretty(&out)
        .map_err(|e| crate::error::AppError::Other(e.to_string()))?;
    std::fs::write(&path, json)?;
    Ok(out.len())
}

/// Summarize a reciter's timing state: completed, needs-timing, missing ayahs.
#[tauri::command]
pub fn import_report(state: State<'_, AppState>, reciter_id: String) -> AppResult<ImportReport> {
    let _ = state;
    let name = library::all_reciters()
        .into_iter()
        .find(|r| r.id == reciter_id)
        .map(|r| r.name)
        .unwrap_or_default();
    let mut completed = Vec::new();
    let mut needs_timing = Vec::new();
    let mut missing_ayahs = Vec::new();
    for s in quran_data::SURAHS.iter() {
        let has_full = library::has_full(&reciter_id, s.number);
        let has_timing = library::has_timing(&reciter_id, s.number);
        if has_timing {
            completed.push(s.number);
        } else if has_full {
            needs_timing.push(s.number);
        }
        // Missing per-ayah files (only meaningful when no whole file/timing).
        if !has_full && !has_timing {
            let present: Vec<u16> = (1..=s.ayah_count)
                .filter(|a| library::is_downloaded(&reciter_id, s.number, *a))
                .collect();
            if !present.is_empty() && present.len() < s.ayah_count as usize {
                let missing: Vec<u16> = (1..=s.ayah_count)
                    .filter(|a| !present.contains(a))
                    .collect();
                missing_ayahs.push((s.number, missing));
            }
        }
    }
    Ok(ImportReport {
        reciter_id,
        name,
        completed,
        needs_timing,
        missing_ayahs,
    })
}

#[tauri::command]
pub fn import_timing(reciter_id: String, path: String) -> AppResult<library::Timing> {
    library::import_timing_file(&reciter_id, &path)
}

#[tauri::command]
pub fn get_downloaded_surahs(reciter_id: String) -> Vec<u16> {
    quran_data::SURAHS
        .iter()
        .filter(|s| library::surah_ready(&reciter_id, s.number))
        .map(|s| s.number)
        .collect()
}

#[tauri::command]
pub fn get_ayah_text(state: State<AppState>, surah: u16, ayah: u16) -> Option<String> {
    let qt = state.quran_text.read().unwrap_or_else(|e| e.into_inner());
    qt.as_ref()
        .and_then(|q| quran_data::ayah_text(q, surah, ayah))
}

#[derive(Serialize)]
pub struct AyahTextDto {
    pub ayah: u16,
    pub text: String,
}

#[tauri::command]
pub fn get_surah_ayahs(state: State<AppState>, surah: u16) -> Vec<AyahTextDto> {
    let qt = state.quran_text.read().unwrap_or_else(|e| e.into_inner());
    qt.as_ref()
        .and_then(|q| q.surahs.iter().find(|s| s.number == surah))
        .map(|s| {
            s.ayahs
                .iter()
                .map(|a| AyahTextDto {
                    ayah: a.ayah,
                    text: a.text.clone(),
                })
                .collect()
        })
        .unwrap_or_default()
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> TlSettings {
    *state.settings.read().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command]
pub fn set_settings(state: State<AppState>, settings: TlSettings) -> AppResult<()> {
    *state.settings.write().unwrap_or_else(|e| e.into_inner()) = settings;
    storage::save_json(&storage::settings_path(), &settings)
}

#[derive(Deserialize)]
pub struct PlayRangeReq {
    pub surah: u16,
    pub from: u16,
    pub to: u16,
    pub range_repeat: Option<u32>,
    pub volume: Option<f32>,
    pub reciter_id: Option<String>,
    /// Bypass the "needs timings" gate and play a whole file as one item.
    pub force: Option<bool>,
}

#[derive(Serialize, Clone)]
pub struct PreparingEvent {
    pub surah: u16,
    pub ayah: u16,
    pub prepared: u32,
    pub total: u32,
}

#[derive(Serialize, Clone)]
pub struct BlockedEvent {
    pub surah: u16,
    pub reciter_id: String,
}

#[tauri::command]
pub async fn play_range(state: State<'_, AppState>, req: PlayRangeReq) -> AppResult<()> {
    let settings = *state.settings.read().unwrap_or_else(|e| e.into_inner());
    let threshold = *state
        .trim_threshold_db
        .read()
        .unwrap_or_else(|e| e.into_inner());
    let margin = *state
        .trim_margin_ms
        .read()
        .unwrap_or_else(|e| e.into_inner());

    let mut seq = ayah_sequence(req.surah, req.from, req.to);
    if settings.play_basmala && req.surah != 1 && req.surah != 9 {
        // prepend basmala (surah 1, ayah 1) as a separate listened item
        seq.insert(0, (1, 1));
    }
    // Drop ayahs that fall outside their surah's real ayah count.
    seq.retain(|(s, a)| {
        quran_data::surah_info(*s)
            .map(|i| *a >= 1 && *a <= i.ayah_count)
            .unwrap_or(false)
    });

    let range_repeat = req.range_repeat.unwrap_or(1);
    let volume = req.volume.unwrap_or(1.0);
    let reciter_id = req
        .reciter_id
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| library::BUILTIN_ID.to_string());
    let total = seq.len() as u32;

    let ph = crate::state::get_player(&state);
    let prep_tx = ph.sender();
    let generation = crate::player::next_generation();

    // Whole-surah file with a timing map: play per ayah using the JSON timings.
    // The requested `from..to` range (and basmala) is honoured by intersecting the
    // sequence with the timing map instead of playing the whole surah blindly.
    if library::has_timing(&reciter_id, req.surah)
        && let Some(timing) = library::load_timing(&reciter_id, req.surah)
    {
        let play: Vec<(u16, u16)> = seq
            .iter()
            .cloned()
            .filter(|(s, a)| *s == timing.surah && timing.ayahs.iter().any(|t| t.ayah == *a))
            .collect();
        let total = play.len() as u32;
        let _ = state.app_handle.emit(
            "playback_preparing",
            PreparingEvent {
                surah: req.surah,
                ayah: req.from,
                prepared: 0,
                total,
            },
        );
        ph.send(Cmd::PlaySequence {
            range_repeat,
            volume,
            generation,
        });
        let app = state.app_handle.clone();
        let rid = reciter_id.clone();
        crate::player::PREP_ACTIVE.store(true, std::sync::atomic::Ordering::SeqCst);
        tauri::async_runtime::spawn(async move {
            prepare_timed_and_stream(app, prep_tx, rid, timing, play, settings, generation).await;
            crate::player::PREP_ACTIVE.store(false, std::sync::atomic::Ordering::SeqCst);
        });
        return Ok(());
    }

    // A whole-surah file (`NNN.mp3`) can only be split per ayah with a timing
    // map. If per-ayah files (`SSSAAA.mp3`) exist for the requested range, prefer
    // them (the per-ayah path below inserts the silence gap). Only fall back to
    // single-item playback when there are no per-ayah files at all — and in that
    // case tell the user how to enable ayah separation.
    let per_ayah_available =
        (req.from..=req.to).any(|a| library::is_downloaded(&reciter_id, req.surah, a));

    if library::has_full(&reciter_id, req.surah) && !per_ayah_available {
        // Gate: block playback without timings unless the user explicitly forces it.
        if !req.force.unwrap_or(false) {
            let _ = state.app_handle.emit(
                "playback_blocked",
                BlockedEvent {
                    surah: req.surah,
                    reciter_id: reciter_id.clone(),
                },
            );
            return Ok(());
        }
        // Forced: play as one item, but warn that there are no ayah gaps.
        let _ = state.app_handle.emit(
            "player_error",
            format!(
                "warning: playing reciter '{}' surah {} as one item without ayah gaps (no timings).",
                reciter_id, req.surah
            ),
        );
        let _ = state.app_handle.emit(
            "playback_preparing",
            PreparingEvent {
                surah: req.surah,
                ayah: req.from,
                prepared: 0,
                total: 1,
            },
        );
        ph.send(Cmd::PlaySequence {
            range_repeat,
            volume,
            generation,
        });
        let app = state.app_handle.clone();
        let cache_path = storage::trim_cache_path();
        let overrides_path = storage::overrides_path();
        let rid = reciter_id.clone();
        let surah = req.surah;
        crate::player::PREP_ACTIVE.store(true, std::sync::atomic::Ordering::SeqCst);
        tauri::async_runtime::spawn(async move {
            prepare_full_and_stream(
                app,
                prep_tx,
                rid,
                surah,
                settings,
                threshold,
                margin,
                cache_path,
                overrides_path,
                generation,
            )
            .await;
            crate::player::PREP_ACTIVE.store(false, std::sync::atomic::Ordering::SeqCst);
        });
        return Ok(());
    }

    // Tell the UI that preparation has started (it stays on "preparing" until
    // the first real `ayah_start` arrives from the player thread).
    let _ = state.app_handle.emit(
        "playback_preparing",
        PreparingEvent {
            surah: req.surah,
            ayah: req.from,
            prepared: 0,
            total,
        },
    );

    // Hand the sequence to the player immediately, then prepare ayahs in the
    // background so playback can begin with the first ready ayah.
    ph.send(Cmd::PlaySequence {
        range_repeat,
        volume,
        generation,
    });

    let app = state.app_handle.clone();
    let cache_path = storage::trim_cache_path();
    let overrides_path = storage::overrides_path();
    crate::player::PREP_ACTIVE.store(true, std::sync::atomic::Ordering::SeqCst);
    tauri::async_runtime::spawn(async move {
        prepare_and_stream(
            app,
            prep_tx,
            seq,
            settings,
            threshold,
            margin,
            cache_path,
            overrides_path,
            reciter_id,
            generation,
        )
        .await;
        crate::player::PREP_ACTIVE.store(false, std::sync::atomic::Ordering::SeqCst);
    });

    Ok(())
}

/// Compute `(listen_ms, silence_ms)` for an analyzed ayah, falling back to the
/// file's total duration when the detected speech span is empty.
fn listen_silence_ms(trim: &TrimResult, settings: &TlSettings) -> (u64, u64) {
    let mut d_sec = trim.speech_duration_ms() as f64 / 1000.0;
    if d_sec <= 0.0 {
        d_sec = trim.duration_ms as f64 / 1000.0;
    }
    let listen_ms = (d_sec * 1000.0) as u64;
    let silence_ms = (silence_duration(d_sec, settings) * 1000.0) as u64;
    (listen_ms, silence_ms)
}

/// Streams prepared ayahs to the player thread and emits throttled
/// `playback_preparing` progress. Shared by all three preparation paths so the
/// send/throttle/finish boilerplate lives in exactly one place.
struct PrepStream {
    app: tauri::AppHandle,
    prep_tx: Sender<EngineMsg>,
    total: u32,
    prepared: u32,
    generation: u64,
}

impl PrepStream {
    fn new(app: tauri::AppHandle, prep_tx: Sender<EngineMsg>, total: u32, generation: u64) -> Self {
        Self {
            app,
            prep_tx,
            total,
            prepared: 0,
            generation,
        }
    }

    fn prepared(&self) -> u32 {
        self.prepared
    }

    /// Send one prepared ayah. Returns `false` when the player thread is gone.
    fn push(&mut self, pa: PreparedAyah) -> bool {
        let (surah, ayah) = (pa.surah, pa.ayah);
        if self.prep_tx.send(EngineMsg::Prepared(pa)).is_err() {
            return false;
        }
        self.prepared += 1;
        // Throttle UI updates: first, last, and every 10th ayah.
        if self.prepared == 1 || self.prepared == self.total || self.prepared.is_multiple_of(10) {
            let _ = self.app.emit(
                "playback_preparing",
                PreparingEvent {
                    surah,
                    ayah,
                    prepared: self.prepared,
                    total: self.total,
                },
            );
        }
        true
    }

    /// Emit a non-fatal error (playback continues with whatever was prepared).
    fn error(&self, msg: String) {
        let _ = self.app.emit("player_error", msg);
    }

    /// Emit an error and signal that no more ayahs are coming.
    fn fail(&self, msg: String) {
        self.error(msg);
        self.finish();
    }

    /// Signal that no more ayahs are coming for this generation.
    fn finish(&self) {
        let _ = self.prep_tx.send(EngineMsg::Cmd(Cmd::PrepDone {
            generation: self.generation,
        }));
    }
}

/// Prepare and stream a whole-surah file split per ayah using a timing map.
///
/// `play` is the already-filtered `(surah, ayah)` list (respecting the requested
/// range); each entry is matched to its timing row.
async fn prepare_timed_and_stream(
    app: tauri::AppHandle,
    prep_tx: Sender<EngineMsg>,
    reciter_id: String,
    timing: library::Timing,
    play: Vec<(u16, u16)>,
    settings: TlSettings,
    generation: u64,
) {
    let path = library::full_path(&reciter_id, timing.surah);
    let total = play.len() as u32;
    let mut stream = PrepStream::new(app, prep_tx, total, generation);
    if !path.exists() {
        stream.fail(format!(
            "whole-surah audio for reciter '{}' surah {} is missing",
            reciter_id, timing.surah
        ));
        return;
    }
    let mut missing: Vec<u16> = Vec::new();
    for (s, a) in play {
        let Some(t) = timing.ayahs.iter().find(|t| t.ayah == a) else {
            missing.push(a);
            continue;
        };
        let dur = t.end_ms.saturating_sub(t.start_ms).max(1);
        let d_sec = dur as f64 / 1000.0;
        let silence_ms = (silence_duration(d_sec, &settings) * 1000.0) as u64;
        let pa = PreparedAyah {
            surah: s,
            ayah: a,
            path: path.clone(),
            speech_start_ms: t.start_ms,
            speech_dur_ms: dur,
            listen_ms: dur,
            silence_ms,
            generation,
        };
        if !stream.push(pa) {
            return;
        }
    }
    if !missing.is_empty() {
        let list: Vec<String> = missing.iter().map(|a| a.to_string()).collect();
        stream.fail(format!(
            "reciter '{}' surah {} has no timing for ayah(s) [{}]",
            reciter_id,
            timing.surah,
            list.join(", ")
        ));
        return;
    }
    stream.finish();
}

/// Prepare and stream a single whole-surah audio file (`NNN.mp3`).
#[allow(clippy::too_many_arguments)]
async fn prepare_full_and_stream(
    app: tauri::AppHandle,
    prep_tx: Sender<EngineMsg>,
    reciter_id: String,
    surah: u16,
    settings: TlSettings,
    threshold: f64,
    margin: u64,
    cache_path: PathBuf,
    overrides_path: PathBuf,
    generation: u64,
) {
    let path = library::full_path(&reciter_id, surah);
    let mut resolver = TrimResolver::load(&cache_path, &overrides_path);
    let mut stream = PrepStream::new(app, prep_tx, 1, generation);
    let trim = match resolver.resolve(&path, &reciter_id, surah, 0, threshold, margin) {
        Ok(t) => t,
        Err(e) => {
            // Surface the failure instead of silently finishing: the user needs to
            // know why a whole-surah file produced no playback.
            stream.fail(format!(
                "could not analyze whole-surah file for reciter '{reciter_id}' surah {surah}: {e}"
            ));
            return;
        }
    };
    let (listen_ms, silence_ms) = listen_silence_ms(&trim, &settings);
    let pa = PreparedAyah {
        surah,
        ayah: 1,
        path,
        speech_start_ms: trim.speech_start_ms,
        speech_dur_ms: trim.speech_duration_ms().max(1),
        listen_ms,
        silence_ms,
        generation,
    };
    let _ = resolver.save(&cache_path);
    let _ = stream.push(pa);
    stream.finish();
}

/// Download (with bounded concurrency) and trim-resolve every ayah in `seq`,
/// streaming each ready descriptor to the player in order.
#[allow(clippy::too_many_arguments)]
async fn prepare_and_stream(
    app: tauri::AppHandle,
    prep_tx: Sender<EngineMsg>,
    seq: Vec<(u16, u16)>,
    settings: TlSettings,
    threshold: f64,
    margin: u64,
    cache_path: PathBuf,
    overrides_path: PathBuf,
    reciter_id: String,
    generation: u64,
) {
    let mut resolver = TrimResolver::load(&cache_path, &overrides_path);
    let total = seq.len() as u32;
    let mut stream = PrepStream::new(app, prep_tx, total, generation);

    // Phase 1: fetch the first HEAD_COUNT ayahs (within the from..to range)
    // first so even a 200-ayah surah starts playing quickly. Phase 2 (the
    // remainder) is fetched while phase 1 is still playing, so a large surah
    // never blocks playback on its full download.
    let head: Vec<(u16, u16)> = seq.iter().take(HEAD_COUNT).cloned().collect();
    let tail: Vec<(u16, u16)> = seq.iter().skip(HEAD_COUNT).cloned().collect();

    let mut missing: Vec<(u16, u16)> = Vec::new();
    if !prepare_group(
        &mut stream,
        &head,
        &mut resolver,
        &settings,
        threshold,
        margin,
        &reciter_id,
        &mut missing,
    )
    .await
    {
        return; // player thread is gone
    }
    if !tail.is_empty()
        && !prepare_group(
            &mut stream,
            &tail,
            &mut resolver,
            &settings,
            threshold,
            margin,
            &reciter_id,
            &mut missing,
        )
        .await
    {
        return;
    }

    let _ = resolver.save(&cache_path);

    if stream.prepared() == 0 {
        let surah = seq.first().map(|&(s, _)| s).unwrap_or(0);
        stream.error(format!(
            "no playable audio for reciter '{reciter_id}' surah {surah} (import per-ayah files named SSSAAA.mp3, or a whole file NNN.mp3 with timings)"
        ));
    } else if !missing.is_empty() {
        // Group missing ayahs by surah for a concise, actionable alert.
        let mut by_surah: std::collections::BTreeMap<u16, Vec<u16>> =
            std::collections::BTreeMap::new();
        for (s, a) in &missing {
            by_surah.entry(*s).or_default().push(*a);
        }
        let parts: Vec<String> = by_surah
            .iter()
            .map(|(s, ayahs)| {
                let list: Vec<String> = ayahs.iter().map(|a| a.to_string()).collect();
                format!("surah {s}: [{}]", list.join(", "))
            })
            .collect();
        stream.error(format!(
            "reciter '{}' is missing {} ayah(s) -> {}",
            reciter_id,
            missing.len(),
            parts.join("; ")
        ));
    }

    // Best-effort prefetch of the next few ayahs for the following play.
    if let Some(&(first, _)) = seq.first()
        && let Some(info) = quran_data::surah_info(first)
    {
        let start = seq.last().map(|&(_, a)| a).unwrap_or(0).saturating_add(1);
        downloader::prefetch(&reciter_id, first, start, info.ayah_count, 3);
    }

    // Signal that no more ayahs are coming.
    stream.finish();
}

/// Number of leading ayahs fetched in phase 1 before the rest stream in.
const HEAD_COUNT: usize = 20;

/// Download (bounded concurrency) and trim-resolve one group of ayahs, streaming
/// each ready descriptor to the player in order. Returns `false` if the player
/// thread has gone away.
#[allow(clippy::too_many_arguments)]
async fn prepare_group(
    stream: &mut PrepStream,
    group: &[(u16, u16)],
    resolver: &mut TrimResolver,
    settings: &TlSettings,
    threshold: f64,
    margin: u64,
    reciter_id: &str,
    missing: &mut Vec<(u16, u16)>,
) -> bool {
    // Start downloads for the group's missing ayahs with bounded concurrency;
    // each task is awaited in order below, preserving playback order.
    let sem = Arc::new(tokio::sync::Semaphore::new(4));
    let mut handles: HashMap<(u16, u16), tokio::task::JoinHandle<bool>> = HashMap::new();
    for &(s, a) in group {
        if downloader::is_downloaded(reciter_id, s, a) {
            continue;
        }
        let sem = sem.clone();
        let rid = reciter_id.to_string();
        let handle = tokio::spawn(async move {
            let _permit = sem.acquire().await;
            downloader::ensure_downloaded(&rid, s, a, std::time::Duration::from_secs(90)).await
        });
        handles.insert((s, a), handle);
    }

    for &(s, a) in group {
        if let Some(h) = handles.remove(&(s, a)) {
            let _ = h.await;
        }
        let path = downloader::audio_path(reciter_id, s, a);
        if !path.exists() {
            missing.push((s, a));
            continue;
        }
        let trim = match resolver.resolve(&path, reciter_id, s, a, threshold, margin) {
            Ok(t) => t,
            Err(_) => {
                missing.push((s, a));
                continue;
            }
        };
        let (listen_ms, silence_ms) = listen_silence_ms(&trim, settings);
        let pa = PreparedAyah {
            surah: s,
            ayah: a,
            path,
            speech_start_ms: trim.speech_start_ms,
            speech_dur_ms: trim.speech_duration_ms().max(1),
            listen_ms,
            silence_ms,
            generation: stream.generation,
        };
        if !stream.push(pa) {
            return false; // player thread is gone
        }
    }
    true
}

#[tauri::command]
pub fn pause(state: State<AppState>) {
    crate::state::get_player(&state).send(crate::player::Cmd::Pause);
}

#[tauri::command]
pub fn resume(state: State<AppState>) {
    crate::state::get_player(&state).send(crate::player::Cmd::Resume);
}

/// Apply a new output volume immediately, even mid-playback.
#[tauri::command]
pub fn set_volume(state: State<AppState>, volume: f32) {
    crate::state::get_player(&state).send(crate::player::Cmd::SetVolume(volume));
}

#[tauri::command]
pub fn stop(state: State<AppState>) {
    crate::state::get_player(&state).send(crate::player::Cmd::Stop);
}

#[derive(Serialize, Clone)]
pub struct BookmarkDto {
    pub surah: u16,
    pub ayah: u16,
    pub note: String,
}

#[tauri::command]
pub fn get_bookmarks() -> Vec<BookmarkDto> {
    let bms: Vec<storage::Bookmark> = storage::load_json(&storage::bookmarks_path());
    bms.into_iter()
        .map(|b| BookmarkDto {
            surah: b.surah,
            ayah: b.ayah,
            note: b.note,
        })
        .collect()
}

#[tauri::command]
pub fn add_bookmark(surah: u16, ayah: u16, note: String) -> AppResult<()> {
    let mut bms: Vec<storage::Bookmark> = storage::load_json(&storage::bookmarks_path());
    bms.push(storage::Bookmark { surah, ayah, note });
    storage::save_json(&storage::bookmarks_path(), &bms)
}

#[tauri::command]
pub fn delete_bookmarks() -> AppResult<()> {
    storage::save_json(&storage::bookmarks_path(), &Vec::<storage::Bookmark>::new())
}

#[tauri::command]
pub fn delete_bookmark(index: usize) -> AppResult<()> {
    let mut bms: Vec<storage::Bookmark> = storage::load_json(&storage::bookmarks_path());
    if index < bms.len() {
        bms.remove(index);
    }
    storage::save_json(&storage::bookmarks_path(), &bms)
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadDone {
    /// `0` means "all surahs".
    pub surah: u16,
}

/// Download a surah in the background and return immediately.
///
/// The long work runs detached and reports completion via the `download_done`
/// event, so the IPC callback is never held open across a webview reload
/// (which otherwise logs "Couldn't find callback id" in dev).
#[tauri::command]
pub fn download_surah(
    state: State<'_, AppState>,
    surah: u16,
    reciter_id: Option<String>,
) -> AppResult<()> {
    let info = quran_data::surah_info(surah)
        .ok_or_else(|| crate::error::AppError::NotFound("surah".into()))?;
    let rid = reciter_id
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| library::BUILTIN_ID.to_string());
    let app = state.app_handle.clone();
    tauri::async_runtime::spawn(async move {
        let _ = downloader::download_surah(app.clone(), &rid, surah, info.ayah_count).await;
        let _ = app.emit("download_done", DownloadDone { surah });
    });
    Ok(())
}

/// Download every surah in the background and return immediately.
#[tauri::command]
pub fn download_all(state: State<'_, AppState>, reciter_id: Option<String>) -> AppResult<()> {
    let rid = reciter_id
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| library::BUILTIN_ID.to_string());
    let app = state.app_handle.clone();
    tauri::async_runtime::spawn(async move {
        let _ = downloader::download_all(app.clone(), &rid).await;
        let _ = app.emit("download_done", DownloadDone { surah: 0 });
    });
    Ok(())
}

#[tauri::command]
pub fn delete_audio() -> AppResult<()> {
    storage::delete_audio()?;
    // Keep the registry consistent: drop user reciters whose audio was removed.
    library::clear_imported()
}

#[tauri::command]
pub async fn storage_size() -> u64 {
    // Walk the audio tree off the main thread so a large library cannot block
    // the UI thread.
    tokio::task::spawn_blocking(storage::storage_size_bytes)
        .await
        .unwrap_or(0)
}

#[tauri::command]
pub fn calibrate_trim(
    _state: State<AppState>,
    surah: u16,
    ayah: u16,
    speech_start_ms: u64,
    speech_end_ms: u64,
    reciter_id: Option<String>,
) -> AppResult<()> {
    let rid = reciter_id.unwrap_or_default();
    let path = storage::overrides_path();
    let mut map: std::collections::HashMap<String, TrimResult> = storage::load_json(&path);
    map.insert(
        crate::analyzer::override_key(&rid, surah, ayah),
        TrimResult {
            surah,
            ayah,
            speech_start_ms,
            speech_end_ms,
            duration_ms: speech_end_ms.saturating_sub(speech_start_ms),
        },
    );
    storage::save_json(&path, &map)
}

#[tauri::command]
pub fn get_trim(
    state: State<AppState>,
    surah: u16,
    ayah: u16,
    reciter_id: Option<String>,
) -> Option<TrimResult> {
    let rid = reciter_id.unwrap_or_default();
    let path = downloader::audio_path(&rid, surah, ayah);
    if !path.exists() {
        return None;
    }
    let threshold = *state
        .trim_threshold_db
        .read()
        .unwrap_or_else(|e| e.into_inner());
    let margin = *state
        .trim_margin_ms
        .read()
        .unwrap_or_else(|e| e.into_inner());
    resolve_trim(
        &storage::trim_cache_path(),
        &storage::overrides_path(),
        &path,
        &rid,
        surah,
        ayah,
        threshold,
        margin,
    )
    .ok()
}

/// Resolve the audio file and spoken span `[start, end)` for an ayah, used by the
/// waveform renderer. Prefers a per-ayah file, then a whole file with a timing map,
/// then a whole file without timings (full span). `end == u64::MAX` means "to the
/// end of the file".
fn resolve_audio_span(
    state: &AppState,
    reciter_id: &str,
    surah: u16,
    ayah: u16,
) -> Option<(PathBuf, u64, u64)> {
    // Whole-surah file with a timing map: exact per-ayah span.
    if library::has_timing(reciter_id, surah)
        && let Some(t) = library::load_timing(reciter_id, surah)
        && let Some(row) = t.ayahs.iter().find(|r| r.ayah == ayah)
    {
        return Some((
            library::full_path(reciter_id, surah),
            row.start_ms,
            row.end_ms,
        ));
    }

    // Per-ayah file: use the resolved trim (override → cache → analysis).
    let per = library::audio_path(reciter_id, surah, ayah);
    if per.exists() {
        let threshold = *state
            .trim_threshold_db
            .read()
            .unwrap_or_else(|e| e.into_inner());
        let margin = *state
            .trim_margin_ms
            .read()
            .unwrap_or_else(|e| e.into_inner());
        if let Ok(t) = resolve_trim(
            &storage::trim_cache_path(),
            &storage::overrides_path(),
            &per,
            reciter_id,
            surah,
            ayah,
            threshold,
            margin,
        ) {
            return Some((
                per,
                t.speech_start_ms,
                t.speech_end_ms.max(t.speech_start_ms),
            ));
        }
        return Some((per, 0, u64::MAX));
    }

    // Whole file without timings: the whole span.
    let full = library::full_path(reciter_id, surah);
    if full.exists() {
        return Some((full, 0, u64::MAX));
    }
    None
}

/// Downsample the current ayah's audio into `bars` normalized peak amplitudes for
/// the NowBar waveform. Returns a flat vector when the audio is unavailable.
#[tauri::command]
pub fn waveform(
    state: State<'_, AppState>,
    reciter_id: String,
    surah: u16,
    ayah: u16,
    bars: Option<usize>,
) -> AppResult<Vec<f32>> {
    let bars = bars.unwrap_or(64).clamp(8, 512);
    let Some((path, start, end)) = resolve_audio_span(&state, &reciter_id, surah, ayah) else {
        return Ok(vec![0.0; bars]);
    };
    Ok(crate::analyzer::waveform(&path, start, end, bars))
}

#[derive(Serialize, Clone)]
pub struct LibraryDone {
    /// "export" or "import".
    pub kind: String,
    pub reciters: u32,
    pub surahs: u32,
    pub with_timing: u32,
    pub bytes: u64,
}

/// Export the whole library to a `.zip` in the background and return immediately.
/// Completion (or failure) is reported via `library_done` / `player_error`, so the
/// IPC callback is never held open across a webview reload.
#[tauri::command]
pub fn export_library(state: State<'_, AppState>, path: String) -> AppResult<()> {
    let app = state.app_handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        match crate::backup::export_library(std::path::Path::new(&path)) {
            Ok(r) => {
                let _ = app.emit(
                    "library_done",
                    LibraryDone {
                        kind: "export".into(),
                        reciters: r.reciters,
                        surahs: r.surahs,
                        with_timing: r.with_timing,
                        bytes: r.bytes,
                    },
                );
            }
            Err(e) => {
                let _ = app.emit("player_error", format!("backup failed: {e}"));
            }
        }
    });
    Ok(())
}

/// Restore the library from a `.zip` in the background and return immediately.
/// Completion (or failure) is reported via `library_done` / `player_error`.
#[tauri::command]
pub fn import_library(state: State<'_, AppState>, path: String) -> AppResult<()> {
    let app = state.app_handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        match crate::backup::import_library(std::path::Path::new(&path)) {
            Ok(r) => {
                let _ = app.emit(
                    "library_done",
                    LibraryDone {
                        kind: "import".into(),
                        reciters: r.reciters,
                        surahs: r.surahs,
                        with_timing: r.with_timing,
                        bytes: r.bytes,
                    },
                );
            }
            Err(e) => {
                let _ = app.emit("player_error", format!("restore failed: {e}"));
            }
        }
    });
    Ok(())
}
