pub mod analyzer;
pub mod commands;
pub mod downloader;
pub mod error;
pub mod library;
pub mod player;
pub mod quran_data;
pub mod state;
pub mod storage;
pub mod timeline;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let _ = storage::ensure_dirs();
            let state = state::AppState::new(app.handle().clone());
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_surahs,
            commands::get_reciters,
            commands::add_reciter,
            commands::import_surahs,
            commands::delete_reciter,
            commands::get_timing,
            commands::save_timing,
            commands::import_timing,
            commands::get_downloaded_surahs,
            commands::get_ayah_text,
            commands::get_surah_ayahs,
            commands::get_settings,
            commands::set_settings,
            commands::play_range,
            commands::pause,
            commands::resume,
            commands::set_volume,
            commands::stop,
            commands::get_bookmarks,
            commands::add_bookmark,
            commands::delete_bookmarks,
            commands::delete_bookmark,
            commands::download_surah,
            commands::download_all,
            commands::delete_audio,
            commands::storage_size,
            commands::calibrate_trim,
            commands::get_trim,
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}