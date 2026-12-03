use crate::player::PlayerHandle;
use crate::quran_data::QuranText;
use crate::storage;
use crate::timeline::Settings;
use std::sync::{Mutex, RwLock};
use tauri::AppHandle;

pub struct AppState {
    pub app_handle: AppHandle,
    pub settings: RwLock<Settings>,
    pub quran_text: RwLock<Option<QuranText>>,
    pub player: Mutex<Option<PlayerHandle>>,
    pub trim_threshold_db: RwLock<f64>,
    pub trim_margin_ms: RwLock<u64>,
}

impl AppState {
    pub fn new(app_handle: AppHandle) -> Self {
        // `storage::ensure_dirs()` is called once during setup in `lib.rs`.
        let settings: Settings = storage::load_json(&storage::settings_path());
        let qt = load_quran_text(&app_handle);
        Self {
            app_handle,
            settings: RwLock::new(settings),
            quran_text: RwLock::new(qt),
            player: Mutex::new(None),
            trim_threshold_db: RwLock::new(-45.0),
            trim_margin_ms: RwLock::new(100),
        }
    }
}

fn load_quran_text(app: &AppHandle) -> Option<QuranText> {
    use tauri::Manager;
    let res = app
        .path()
        .resolve(
            "resources/quran_uthmani.json",
            tauri::path::BaseDirectory::Resource,
        )
        .ok()?;
    match crate::quran_data::load_quran_text(&res) {
        Ok(q) => Some(q),
        Err(e) => {
            log::warn!("failed to load quran text from {}: {e}", res.display());
            None
        }
    }
}

pub fn get_player(state: &AppState) -> PlayerHandle {
    let mut guard = state.player.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        let h = crate::player::spawn_player(state.app_handle.clone());
        *guard = Some(h.clone());
    }
    guard.as_ref().unwrap().clone()
}
