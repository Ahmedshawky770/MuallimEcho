use crate::error::AppError;
use crate::storage;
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

pub fn url(surah: u16, ayah: u16) -> String {
    format!(
        "https://everyayah.com/data/Husary_Muallim_128kbps/{:03}{:03}.mp3",
        surah, ayah
    )
}

pub fn audio_path(surah: u16, ayah: u16) -> PathBuf {
    storage::audio_dir()
        .join(format!("{:03}", surah))
        .join(format!("{:03}.mp3", ayah))
}

pub fn is_downloaded(surah: u16, ayah: u16) -> bool {
    let p = audio_path(surah, ayah);
    p.exists() && p.metadata().map(|m| m.len() > 1000).unwrap_or(false)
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

pub async fn download_surah(app: AppHandle, surah: u16, ayah_count: u16) -> Result<(), AppError> {
    let total = ayah_count as u32;
    let mut done = 0u32;
    for ayah in 1..=ayah_count {
        if is_downloaded(surah, ayah) {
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
        let dest = audio_path(surah, ayah);
        download_file(&url(surah, ayah), &dest).await?;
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

pub async fn download_all(app: AppHandle) -> Result<(), AppError> {
    for s in crate::quran_data::SURAHS.iter() {
        download_surah(app.clone(), s.number, s.ayah_count).await?;
    }
    Ok(())
}

pub fn prefetch(surah: u16, start_ayah: u16, ayah_count: u16, count: u16) {
    for i in 0..count {
        let ayah = start_ayah.saturating_add(i as u16);
        if ayah == 0 || ayah > ayah_count {
            break;
        }
        if is_downloaded(surah, ayah) {
            continue;
        }
        let u = url(surah, ayah);
        let dest = audio_path(surah, ayah);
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
            url(2, 255),
            "https://everyayah.com/data/Husary_Muallim_128kbps/002255.mp3"
        );
        assert_eq!(
            url(1, 1),
            "https://everyayah.com/data/Husary_Muallim_128kbps/001001.mp3"
        );
    }

    #[test]
    fn audio_path_format() {
        let p = audio_path(1, 1);
        assert!(p.to_string_lossy().ends_with("001/001.mp3"));
    }
}
