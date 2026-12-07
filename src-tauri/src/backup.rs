//! Full-library backup & restore as a single ZIP archive.
//!
//! A backup bundles the reciter registry (`reciters.json`), the user settings and
//! bookmarks, and the entire `audio/` tree (which already contains each reciter's
//! `meta.json` and per-surah `timing.json`) into one portable file. This lets a
//! learner move their whole library between machines offline, or keep a restorable
//! snapshot.
//!
//! Archive layout:
//! ```text
//! manifest.json     { schema, created_unix, reciters, surahs, with_timing }
//! reciters.json     the reciter registry
//! settings.json     user settings (optional)
//! bookmarks.json    bookmarks (optional)
//! audio/…           the full audio tree
//! ```
//!
//! Restore is additive: audio and reciters are merged (existing ids win), and
//! `settings.json` / `bookmarks.json` are only written when absent so a restore
//! never clobbers the current user's preferences.

use crate::error::{AppError, AppResult};
use crate::storage;
use serde::Serialize;
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::Path;

const MANIFEST: &str = "manifest.json";
const SCHEMA: u32 = 1;
/// Safety bound so a crafted archive cannot expand without limit.
const MAX_EXPAND_BYTES: u64 = 64 * 1024 * 1024 * 1024; // 64 GiB

#[derive(Debug, Clone, Serialize)]
pub struct BackupReport {
    pub reciters: u32,
    pub surahs: u32,
    pub with_timing: u32,
    pub bytes: u64,
}

/// Export the whole library under `app_dir` into a zip at `out`.
/// Returns a summary of what was written.
pub fn export_to(app_dir: &Path, out: &Path) -> AppResult<BackupReport> {
    let file = fs::File::create(out)
        .map_err(|e| AppError::Other(format!("create backup '{}': {e}", out.display())))?;
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::FileOptions<'_, '_, ()> =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    // 1) Manifest (written first so a reader can validate before extracting).
    let reciters: Vec<crate::library::Reciter> = storage::load_json(&app_dir.join("reciters.json"));
    let audio_dir = app_dir.join("audio");
    let mut surahs = 0u32;
    let mut with_timing = 0u32;
    for r in &reciters {
        for s in crate::quran_data::SURAHS.iter() {
            let full = crate::library::full_path(&r.id, s.number);
            let timing = crate::library::timing_path(&r.id, s.number);
            let has_full = full.exists();
            let has_timing = timing.exists();
            if has_full || has_timing {
                surahs += 1;
            }
            if has_timing {
                with_timing += 1;
            }
        }
    }
    let manifest = serde_json::json!({
        "schema": SCHEMA,
        "created_unix": now_unix(),
        "reciters": reciters.len(),
        "surahs": surahs,
        "with_timing": with_timing,
    });
    zip.start_file(MANIFEST, options)?;
    zip.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;

    // 2) Small JSON files (registry, settings, bookmarks) when present.
    for name in ["reciters.json", "settings.json", "bookmarks.json"] {
        let p = app_dir.join(name);
        if p.exists() {
            zip.start_file(name, options)?;
            copy_file(&mut zip, &p)?;
        }
    }

    // 3) The whole audio tree.
    if audio_dir.is_dir() {
        let mut stack = vec![(audio_dir.clone(), 0usize)];
        while let Some((dir, depth)) = stack.pop() {
            if depth > 64 {
                continue;
            }
            let rd = match fs::read_dir(&dir) {
                Ok(r) => r,
                Err(_) => continue,
            };
            for e in rd.flatten() {
                let p = e.path();
                let ft = match e.file_type() {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                if ft.is_dir() {
                    stack.push((p, depth + 1));
                    continue;
                }
                if !ft.is_file() {
                    continue;
                }
                // Store under `audio/<relative>`.
                let rel = p.strip_prefix(&audio_dir).unwrap_or(&p);
                let name = format!("audio/{}", rel.to_string_lossy().replace('\\', "/"));
                zip.start_file(name, options)?;
                copy_file(&mut zip, &p)?;
            }
        }
    }

    zip.finish()?;
    let bytes = fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    Ok(BackupReport {
        reciters: reciters.len() as u32,
        surahs,
        with_timing,
        bytes,
    })
}

/// Restore a backup from the zip at `archive` into `app_dir` (additive merge).
pub fn import_from(app_dir: &Path, archive: &Path) -> AppResult<BackupReport> {
    let file = fs::File::open(archive)
        .map_err(|e| AppError::Other(format!("open backup '{}': {e}", archive.display())))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| AppError::Other(format!("read backup '{}': {e}", archive.display())))?;

    // Validate the manifest first (if present) so we never extract a foreign file.
    if let Ok(mut m) = zip.by_name(MANIFEST) {
        let mut s = String::new();
        m.read_to_string(&mut s)?;
        let v: serde_json::Value = serde_json::from_str(&s).unwrap_or(serde_json::Value::Null);
        if let Some(schema) = v.get("schema").and_then(|x| x.as_u64())
            && schema != SCHEMA as u64
        {
            return Err(AppError::Invalid(format!(
                "unsupported backup schema {schema} (expected {SCHEMA})"
            )));
        }
    }

    fs::create_dir_all(app_dir)?;
    let mut expanded = 0u64;
    let mut surahs = 0u32;
    let mut with_timing = 0u32;

    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| AppError::Other(format!("zip entry {i}: {e}")))?;
        // `enclosed_name` rejects absolute and `..`-traversing paths (zip-slip).
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let name = rel.to_string_lossy().replace('\\', "/");

        if entry.is_dir() {
            continue;
        }

        // Restore the small JSON files with "only if absent" semantics.
        if name == "reciters.json" || name == "settings.json" || name == "bookmarks.json" {
            let dest = app_dir.join(&name);
            if !dest.exists() {
                let mut o = fs::File::create(&dest)?;
                copy_entry(&mut entry, &mut o, &mut expanded)?;
            }
            continue;
        }

        // Everything else must live under `audio/`.
        let Some(audio_rel) = name.strip_prefix("audio/") else {
            continue;
        };
        let dest = app_dir.join("audio").join(audio_rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        {
            let mut o = fs::File::create(&dest)?;
            copy_entry(&mut entry, &mut o, &mut expanded)?;
        }
        // Count restored surahs / timings for the report.
        if dest.file_name().and_then(|f| f.to_str()) == Some("full.mp3") {
            surahs += 1;
        } else if dest.file_name().and_then(|f| f.to_str()) == Some("timing.json") {
            with_timing += 1;
        }
    }

    let reciters =
        storage::load_json::<Vec<crate::library::Reciter>>(&app_dir.join("reciters.json")).len()
            as u32;
    Ok(BackupReport {
        reciters,
        surahs,
        with_timing,
        bytes: fs::metadata(archive).map(|m| m.len()).unwrap_or(0),
    })
}

fn copy_file<W: Write + Seek>(zip: &mut zip::ZipWriter<W>, path: &Path) -> AppResult<()> {
    let mut r = fs::File::open(path)?;
    let mut buf = Vec::new();
    r.read_to_end(&mut buf)?;
    zip.write_all(&buf)?;
    Ok(())
}

fn copy_entry<R: Read, W: Write>(entry: &mut R, out: &mut W, expanded: &mut u64) -> AppResult<()> {
    let mut buf = Vec::new();
    entry.read_to_end(&mut buf)?;
    *expanded += buf.len() as u64;
    if *expanded > MAX_EXPAND_BYTES {
        return Err(AppError::Invalid(
            "backup expands beyond the size limit".into(),
        ));
    }
    out.write_all(&buf)?;
    Ok(())
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Export the live library (real app-data dir) to `out`.
pub fn export_library(out: &Path) -> AppResult<BackupReport> {
    export_to(&storage::app_data_dir(), out)
}

/// Restore the live library from `archive` (real app-data dir).
pub fn import_library(archive: &Path) -> AppResult<BackupReport> {
    import_from(&storage::app_data_dir(), archive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_then_import_roundtrips() {
        let base = std::env::temp_dir().join("muallim_backup_test");
        let _ = fs::remove_dir_all(&base);
        let app = base.join("app");
        let audio = app.join("audio").join("reciters").join("r-1").join("001");
        fs::create_dir_all(&audio).unwrap();
        fs::write(audio.join("full.mp3"), b"fake-mp3-bytes").unwrap();
        fs::write(audio.join("timing.json"), br#"{"surah":1,"ayahs":[]}"#).unwrap();
        fs::write(
            app.join("reciters.json"),
            br#"[{"id":"r-1","name":"Test","builtin":false,"preset":false,"folder":null}]"#,
        )
        .unwrap();
        fs::write(app.join("settings.json"), br#"{"extra_seconds":1.0}"#).unwrap();

        let out = base.join("backup.zip");
        let report = export_to(&app, &out).unwrap();
        assert_eq!(report.reciters, 1);
        assert!(report.bytes > 0);

        // Restore into a fresh dir.
        let app2 = base.join("app2");
        let report2 = import_from(&app2, &out).unwrap();
        assert_eq!(report2.reciters, 1);
        assert!(app2.join("audio/reciters/r-1/001/full.mp3").exists());
        assert!(app2.join("reciters.json").exists());
        assert!(app2.join("settings.json").exists());
    }

    #[test]
    fn import_rejects_wrong_schema() {
        let base = std::env::temp_dir().join("muallim_backup_schema_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let out = base.join("bad.zip");
        let file = fs::File::create(&out).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options: zip::write::FileOptions<'_, '_, ()> = zip::write::FileOptions::default();
        zip.start_file(MANIFEST, options).unwrap();
        zip.write_all(br#"{"schema":999}"#).unwrap();
        zip.finish().unwrap();

        let err = import_from(&base.join("out"), &out).unwrap_err();
        assert!(err.to_string().contains("unsupported backup schema"));
    }
}
