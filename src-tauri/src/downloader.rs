use crate::error::AppError;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgress {
    pub surah: u16,
    pub ayah: u16,
    pub done: u32,
    pub total: u32,
    pub bytes: u64,
}

/// Build a per-ayah URL from an everyayah source folder (empty folder = no source).
pub fn url_for(folder: &str, surah: u16, ayah: u16) -> String {
    if folder.is_empty() {
        return String::new();
    }
    format!("https://everyayah.com/data/{folder}/{:03}{:03}.mp3", surah, ayah)
}

/// Remote per-ayah URL for a reciter, or empty when it has no remote source.
pub fn url(reciter_id: &str, surah: u16, ayah: u16) -> String {
    url_for(&crate::library::folder_for(reciter_id), surah, ayah)
}

pub fn audio_path(reciter_id: &str, surah: u16, ayah: u16) -> PathBuf {
    crate::library::audio_path(reciter_id, surah, ayah)
}

pub fn is_downloaded(reciter_id: &str, surah: u16, ayah: u16) -> bool {
    crate::library::is_downloaded(reciter_id, surah, ayah)
}

/// A single shared HTTP client. Building a `reqwest::Client` per request (the old
/// behaviour) re-creates a connection pool and TLS state for every ayah.
fn client() -> reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .connect_timeout(std::time::Duration::from_secs(15))
                .build()
                .expect("failed to build http client")
        })
        .clone()
}

/// Download one ayah if it is missing, bounded by `timeout`.
///
/// Reciters with a remote source (everyayah folder) are downloaded on demand;
/// local-only reciters just report whether the file is present. Returns `true`
/// when the file is present afterwards.
pub async fn ensure_downloaded(
    reciter_id: &str,
    surah: u16,
    ayah: u16,
    timeout: std::time::Duration,
) -> bool {
    if is_downloaded(reciter_id, surah, ayah) {
        return true;
    }
    let url = url(reciter_id, surah, ayah);
    if url.is_empty() {
        return false;
    }
    let dest = audio_path(reciter_id, surah, ayah);
    let _ = tokio::time::timeout(timeout, download_file(&url, &dest)).await;
    is_downloaded(reciter_id, surah, ayah)
}

pub async fn download_file(url: &str, dest: &Path) -> Result<(), AppError> {
    if let Some(parent) = dest.parent() {
        tokio::task::spawn_blocking({
            let parent = parent.to_path_buf();
            move || std::fs::create_dir_all(parent)
        })
        .await
        .map_err(|e| AppError::Other(e.to_string()))??;
    }
    let mut attempt = 0;
    loop {
        attempt += 1;
        let res = try_download(url, dest).await;
        match res {
            Ok(()) => return Ok(()),
            Err(e) => {
                if attempt >= 4 {
                    return Err(e);
                }
                let backoff = std::time::Duration::from_millis(500 * (1 << (attempt - 1)));
                tokio::time::sleep(backoff).await;
            }
        }
    }
}

async fn try_download(url: &str, dest: &Path) -> Result<(), AppError> {
    let resp = client().get(url).send().await?;
    if !resp.status().is_success() {
        return Err(AppError::Other(format!("http {}", resp.status())));
    }
    let bytes = resp.bytes().await?;
    if bytes.len() < 1000 {
        return Err(AppError::Other("file too small".into()));
    }
    // Write to a unique temp file then atomically rename, so an interrupted or
    // concurrent download can never leave a half-written file at `dest` that
    // `is_downloaded` would later accept and try to play.
    let dest = dest.to_path_buf();
    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);
        let parent = dest
            .parent()
            .ok_or_else(|| AppError::Other("missing parent dir".into()))?;
        std::fs::create_dir_all(parent)?;
        let tmp = parent.join(format!(
            ".{}.dl{}",
            dest.file_name()
                .and_then(|f| f.to_str())
                .unwrap_or("audio"),
            TMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&tmp, &bytes)?;
        if let Err(e) = std::fs::rename(&tmp, &dest) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e.into());
        }
        Ok(())
    })
    .await
    .map_err(|e| AppError::Other(e.to_string()))??;
    Ok(())
}

/// Download every ayah of a surah. A single failed ayah is logged and skipped so
/// one network hiccup does not abort the whole surah (or a full "download all").
pub async fn download_surah(
    app: AppHandle,
    reciter_id: &str,
    surah: u16,
    ayah_count: u16,
) -> Result<(), AppError> {
    let folder = crate::library::folder_for(reciter_id);
    if folder.is_empty() {
        return Ok(());
    }
    let total = ayah_count as u32;
    let mut done = 0u32;
    for ayah in 1..=ayah_count {
        if is_downloaded(reciter_id, surah, ayah) {
            done += 1;
            let _ = app.emit(
                "download_progress",
                DownloadProgress {
                    surah,
                    ayah,
                    done,
                    total,
                    bytes: 0,
                },
            );
            continue;
        }
        let dest = audio_path(reciter_id, surah, ayah);
        let u = url_for(&folder, surah, ayah);
        if let Err(e) = download_file(&u, &dest).await {
            log::warn!("download {surah}:{ayah} failed: {e}");
            done += 1;
            continue;
        }
        done += 1;
        let bytes = dest.metadata().map(|m| m.len()).unwrap_or(0);
        let _ = app.emit(
            "download_progress",
            DownloadProgress {
                surah,
                ayah,
                done,
                total,
                bytes,
            },
        );
    }
    Ok(())
}

pub async fn download_all(app: AppHandle, reciter_id: &str) -> Result<(), AppError> {
    for s in crate::quran_data::SURAHS.iter() {
        // Continue past a failed surah; `download_surah` already skips bad ayahs.
        let _ = download_surah(app.clone(), reciter_id, s.number, s.ayah_count).await;
    }
    Ok(())
}

pub fn prefetch(reciter_id: &str, surah: u16, start_ayah: u16, ayah_count: u16, count: u16) {
    let folder = crate::library::folder_for(reciter_id);
    if folder.is_empty() {
        return;
    }
    for i in 0..count {
        let ayah = start_ayah.saturating_add(i);
        if ayah == 0 || ayah > ayah_count {
            break;
        }
        if is_downloaded(reciter_id, surah, ayah) {
            continue;
        }
        let u = url_for(&folder, surah, ayah);
        let dest = audio_path(reciter_id, surah, ayah);
        tokio::spawn(async move {
            let _ = download_file(&u, &dest).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_pattern() {
        assert_eq!(
            url(crate::library::BUILTIN_ID, 2, 255),
            "https://everyayah.com/data/Husary_Muallim_128kbps/002255.mp3"
        );
        assert_eq!(
            url("Alafasy_128kbps", 1, 1),
            "https://everyayah.com/data/Alafasy_128kbps/001001.mp3"
        );
        // local-only reciter has no remote source
        assert_eq!(url("local-xyz", 1, 1), "");
    }

    #[test]
    fn audio_path_format() {
        let p = audio_path(crate::library::BUILTIN_ID, 1, 1);
        assert!(p.to_string_lossy().ends_with("001/001.mp3"));
    }
}