use crate::analyzer::{TrimResult, get_trim as analyze_get_trim, resolve_trim};
use crate::downloader;
use crate::error::AppResult;
use crate::quran_data;
use crate::state::AppState;
use crate::storage;
use crate::timeline::{AyahDuration, Settings as TlSettings, ayah_sequence};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::State;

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

#[derive(Serialize, Clone)]
pub struct AyahTextDto {
    pub surah: u16,
    pub ayah: u16,
    pub text: String,
}

#[tauri::command]
pub fn get_ayah_text(state: State<AppState>, surah: u16, ayah: u16) -> Option<String> {
    let qt = state.quran_text.read().unwrap();
    qt.as_ref()
        .and_then(|q| quran_data::ayah_text(q, surah, ayah))
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> TlSettings {
    *state.settings.read().unwrap()
}

#[tauri::command]
pub fn set_settings(state: State<AppState>, settings: TlSettings) -> AppResult<()> {
    *state.settings.write().unwrap() = settings;
    storage::save_json(&storage::settings_path(), &settings)
}

#[derive(Deserialize)]
pub struct PlayRangeReq {
    pub surah: u16,
    pub from: u16,
    pub to: u16,
    pub range_repeat: Option<u32>,
    pub volume: Option<f32>,
}

#[tauri::command]
pub async fn play_range(state: State<'_, AppState>, req: PlayRangeReq) -> AppResult<()> {
    let settings = *state.settings.read().unwrap();
    let threshold = *state.trim_threshold_db.read().unwrap();
    let margin = *state.trim_margin_ms.read().unwrap();
    let mut seq = ayah_sequence(req.surah, req.from, req.to);
    if settings.play_basmala && req.surah != 1 && req.surah != 9 {
        // prepend basmala (surah 1, ayah 1) as a separate listened item
        seq.insert(0, (1, 1));
    }
    // ensure audio + durations
    let mut durations: Vec<AyahDuration> = Vec::new();
    let mut audio_paths: Vec<(u16, u16, PathBuf, u64, u64)> = Vec::new();
    for (s, a) in &seq {
        let info = quran_data::surah_info(*s);
        let count = info.map(|i| i.ayah_count).unwrap_or(0);
        if *a > count || *a == 0 {
            continue;
        }
        // download if missing (bounded so a slow host can't hang the command)
        if !downloader::is_downloaded(*s, *a) {
            let url = downloader::url(*s, *a);
            let dest = downloader::audio_path(*s, *a);
            let _ = tokio::time::timeout(
                std::time::Duration::from_secs(40),
                downloader::download_file(&url, &dest),
            )
            .await;
        }
        let path = downloader::audio_path(*s, *a);
        if !path.exists() {
            continue;
        }
        let trim = resolve_trim(
            &storage::trim_cache_path(),
            &storage::overrides_path(),
            &path,
            *s,
            *a,
            threshold,
            margin,
        )
        .unwrap_or(crate::analyzer::TrimResult {
            surah: *s,
            ayah: *a,
            speech_start_ms: 0,
            speech_end_ms: 1000,
            duration_ms: 1000,
        });
        let d_sec = trim.speech_duration_ms() as f64 / 1000.0;
        let d_sec = if d_sec <= 0.0 {
            trim.duration_ms as f64 / 1000.0
        } else {
            d_sec
        };
        durations.push(AyahDuration {
            surah: *s,
            ayah: *a,
            d_seconds: d_sec,
        });
        audio_paths.push((
            *s,
            *a,
            path,
            trim.speech_start_ms,
            trim.speech_duration_ms(),
        ));
    }

    let cycles = crate::timeline::build_cycles(&durations, &settings);
    if let Some(info) = quran_data::surah_info(req.surah) {
        downloader::prefetch(req.surah, req.to.saturating_add(1), info.ayah_count, 3);
    }
    let volume = req.volume.unwrap_or(1.0);
    let range_repeat = req.range_repeat.unwrap_or(1);
    let ph = crate::state::get_player(&state);
    ph.send(crate::player::Cmd::PlayPlan {
        cycles,
        audio_paths,
        range_repeat,
        volume,
    });
    // save progress
    let mut prog: storage::Progress = storage::load_json(&storage::progress_path());
    prog.last_surah = Some(req.surah);
    prog.last_ayah = Some(req.from);
    let _ = storage::save_json(&storage::progress_path(), &prog);
    Ok(())
}

#[tauri::command]
pub fn pause(state: State<AppState>) {
    crate::state::get_player(&state).send(crate::player::Cmd::Pause);
}

#[tauri::command]
pub fn resume(state: State<AppState>) {
    crate::state::get_player(&state).send(crate::player::Cmd::Resume);
}

#[tauri::command]
pub fn stop(state: State<AppState>) {
    crate::state::get_player(&state).send(crate::player::Cmd::Stop);
}

#[tauri::command]
pub fn get_progress() -> storage::Progress {
    storage::load_json(&storage::progress_path())
}

#[tauri::command]
pub fn save_progress(prog: storage::Progress) -> AppResult<()> {
    storage::save_json(&storage::progress_path(), &prog)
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
pub async fn download_surah(state: State<'_, AppState>, surah: u16) -> AppResult<()> {
    let info = quran_data::surah_info(surah)
        .ok_or_else(|| crate::error::AppError::NotFound("surah".into()))?;
    downloader::download_surah(state.app_handle.clone(), surah, info.ayah_count).await
}

#[tauri::command]
pub async fn download_all(state: State<'_, AppState>) -> AppResult<()> {
    downloader::download_all(state.app_handle.clone()).await
}

#[tauri::command]
pub fn delete_audio() -> AppResult<()> {
    storage::delete_audio()
}

#[tauri::command]
pub fn storage_size() -> u64 {
    storage::storage_size_bytes()
}

#[tauri::command]
pub async fn analyze_surah(
    state: State<'_, AppState>,
    surah: u16,
    threshold_db: Option<f64>,
    margin_ms: Option<u64>,
) -> AppResult<Vec<TrimResult>> {
    let info = quran_data::surah_info(surah)
        .ok_or_else(|| crate::error::AppError::NotFound("surah".into()))?;
    let thr = threshold_db.unwrap_or(*state.trim_threshold_db.read().unwrap());
    let mar = margin_ms.unwrap_or(*state.trim_margin_ms.read().unwrap());
    let mut out = Vec::new();
    for ayah in 1..=info.ayah_count {
        let path = downloader::audio_path(surah, ayah);
        if !path.exists() {
            continue;
        }
        let tr = analyze_get_trim(
            &storage::trim_cache_path(),
            &path,
            surah,
            ayah,
            thr,
            mar,
            true,
        )?;
        out.push(tr);
    }
    Ok(out)
}

#[tauri::command]
pub fn calibrate_trim(
    _state: State<AppState>,
    surah: u16,
    ayah: u16,
    speech_start_ms: u64,
    speech_end_ms: u64,
) -> AppResult<()> {
    // store override
    let path = storage::overrides_path();
    let mut map: std::collections::HashMap<String, TrimResult> = storage::load_json(&path);
    map.insert(
        format!("{}:{}", surah, ayah),
        TrimResult {
            surah,
            ayah,
            speech_start_ms,
            speech_end_ms,
            duration_ms: 0,
        },
    );
    storage::save_json(&path, &map)
}

#[tauri::command]
pub fn get_trim(state: State<AppState>, surah: u16, ayah: u16) -> Option<TrimResult> {
    let path = downloader::audio_path(surah, ayah);
    if !path.exists() {
        return None;
    }
    let threshold = *state.trim_threshold_db.read().unwrap();
    let margin = *state.trim_margin_ms.read().unwrap();
    resolve_trim(
        &storage::trim_cache_path(),
        &storage::overrides_path(),
        &path,
        surah,
        ayah,
        threshold,
        margin,
    )
    .ok()
}
