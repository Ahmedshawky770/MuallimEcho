use crate::error::AppError;
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgress {
    pub surah: u16,
    pub ayah: u16,
    pub done: u32,
    pub total: u32,
    pub bytes: u64,
}

/// Remote per-ayah URL for a reciter, or empty when it has no remote source.
pub fn url(reciter_id: &str, surah: u16, ayah: u16) -> String {
    let folder = crate::library::folder_for(reciter_id);
    if folder.is_empty() {
        return String::new();
    }
    format!(
        "https://everyayah.com/data/{folder}/{:03}{:03}.mp3",
        surah, ayah
    )
}

pub fn audio_path(reciter_id: &str, surah: u16, ayah: u16) -> PathBuf {
    crate::library::audio_path(reciter_id, surah, ayah)
}

pub fn is_downloaded(reciter_id: &str, surah: u16, ayah: u16) -> bool {
    crate::library::is_downloaded(reciter_id, surah, ayah)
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

pub async fn download_file(url: &str, dest: &PathBuf) -> Result<(), AppError> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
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

async fn try_download(url: &str, dest: &PathBuf) -> Result<(), AppError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .connect_timeout(std::time::Duration::from_secs(15))
        .build()?;
    let resp = client.get(url).send().await?;
    if !resp.status().is_success() {
        return Err(AppError::Other(format!("http {}", resp.status())));
    }
    let bytes = resp.bytes().await?;
    if bytes.len() < 1000 {
        return Err(AppError::Other("file too small".into()));
    }
    std::fs::write(dest, &bytes)?;
    Ok(())
}

pub async fn download_surah(
    app: AppHandle,
    reciter_id: &str,
    surah: u16,
    ayah_count: u16,
) -> Result<(), AppError> {
    if url(reciter_id, surah, 1).is_empty() {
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
        download_file(&url(reciter_id, surah, ayah), &dest).await?;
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
    if url(reciter_id, 1, 1).is_empty() {
        return Ok(());
    }
    for s in crate::quran_data::SURAHS.iter() {
        download_surah(app.clone(), reciter_id, s.number, s.ayah_count).await?;
    }
    Ok(())
}

pub fn prefetch(reciter_id: &str, surah: u16, start_ayah: u16, ayah_count: u16, count: u16) {
    if url(reciter_id, surah, 1).is_empty() {
        return;
    }
    for i in 0..count {
        let ayah = start_ayah.saturating_add(i as u16);
        if ayah == 0 || ayah > ayah_count {
            break;
        }
        if is_downloaded(reciter_id, surah, ayah) {
            continue;
        }
        let u = url(reciter_id, surah, ayah);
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
