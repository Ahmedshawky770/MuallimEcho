use crate::error::AppResult;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub fn app_data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("MuallimEcho")
}

pub fn audio_dir() -> PathBuf {
    app_data_dir().join("audio")
}

pub fn cache_dir() -> PathBuf {
    app_data_dir().join("cache")
}

pub fn settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

pub fn progress_path() -> PathBuf {
    app_data_dir().join("progress.json")
}

pub fn bookmarks_path() -> PathBuf {
    app_data_dir().join("bookmarks.json")
}

pub fn reciters_path() -> PathBuf {
    app_data_dir().join("reciters.json")
}

pub fn trim_cache_path() -> PathBuf {
    cache_dir().join("trim_cache.json")
}

pub fn overrides_path() -> PathBuf {
    cache_dir().join("trim_overrides.json")
}

pub fn ensure_dirs() -> AppResult<()> {
    fs::create_dir_all(app_data_dir())?;
    fs::create_dir_all(audio_dir())?;
    fs::create_dir_all(cache_dir())?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Progress {
    pub last_surah: Option<u16>,
    pub last_ayah: Option<u16>,
    pub ayahs_repeated_today: u32,
    pub streak_days: u32,
    pub last_active_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Bookmark {
    pub surah: u16,
    pub ayah: u16,
    pub note: String,
}

/// Load JSON from `path`, returning `T::default()` when the file is missing.
///
/// If the file exists but cannot be read or parsed, it is preserved as
/// `<name>.corrupt` (so the user can recover it) and a warning is logged before
/// falling back to `T::default()`. This avoids silently discarding data on
/// corruption while still keeping the app usable.
pub fn load_json<T: for<'de> Deserialize<'de> + Default>(path: &PathBuf) -> T {
    let s = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                log::warn!("failed to read {}: {e}", path.display());
            }
            return T::default();
        }
    };
    match serde_json::from_str::<T>(&s) {
        Ok(v) => v,
        Err(e) => {
            let backup = path.with_extension("corrupt");
            match fs::write(&backup, &s) {
                Ok(()) => log::warn!(
                    "corrupt JSON in {} ({e}); backed up to {} and using defaults",
                    path.display(),
                    backup.display()
                ),
                Err(we) => log::warn!(
                    "corrupt JSON in {} ({e}); could not write backup: {we}; using defaults",
                    path.display()
                ),
            }
            T::default()
        }
    }
}

pub fn save_json<T: Serialize + ?Sized>(path: &PathBuf, v: &T) -> AppResult<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let s = serde_json::to_string_pretty(v)?;
    // Write to a unique temp file then atomically rename, so a crash or a
    // concurrent writer can never leave a half-written (corrupt) JSON file.
    let tmp = path.with_extension(format!(
        "tmp{:x}",
        TMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&tmp, s)?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

pub fn storage_size_bytes() -> u64 {
    dir_size(&audio_dir())
}

fn dir_size(path: &PathBuf) -> u64 {
    let mut total = 0;
    if let Ok(entries) = fs::read_dir(path) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                total += dir_size(&p);
            } else if let Ok(m) = p.metadata() {
                total += m.len();
            }
        }
    }
    total
}

pub fn delete_audio() -> AppResult<()> {
    let d = audio_dir();
    if d.exists() {
        fs::remove_dir_all(&d)?;
    }
    fs::create_dir_all(&d)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip() {
        let dir = std::env::temp_dir().join("muallim_storage_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("settings.json");
        let s = crate::timeline::Settings::default();
        save_json(&path, &s).unwrap();
        let s2: crate::timeline::Settings = load_json(&path);
        assert_eq!(s, s2);
    }

    #[test]
    fn load_json_corrupt_is_backed_up() {
        let dir = std::env::temp_dir().join("muallim_corrupt_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("settings.json");
        fs::write(&path, "{ this is not valid json").unwrap();

        let v: crate::timeline::Settings = load_json(&path);
        assert_eq!(v, crate::timeline::Settings::default());
        // The corrupt file must be preserved for recovery.
        assert!(dir.join("settings.corrupt").exists());
    }
}
