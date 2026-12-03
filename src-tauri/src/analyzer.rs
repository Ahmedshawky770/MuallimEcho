use crate::error::AppResult;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use symphonia::core::audio::{Audio, GenericAudioBufferRef};
use symphonia::core::codecs::{CodecParameters, audio::AudioDecoderOptions};
use symphonia::core::formats::FormatOptions;
use symphonia::core::formats::{TrackType, probe::Hint};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrimResult {
    pub surah: u16,
    pub ayah: u16,
    pub speech_start_ms: u64,
    pub speech_end_ms: u64,
    pub duration_ms: u64,
}

impl TrimResult {
    pub fn speech_duration_ms(&self) -> u64 {
        self.speech_end_ms.saturating_sub(self.speech_start_ms)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrimCache {
    // keyed by file hash
    pub entries: std::collections::HashMap<String, TrimResult>,
}

pub fn file_hash(path: &Path) -> AppResult<String> {
    let bytes = fs::read(path)?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Ok(hex::encode(h.finalize()))
}

/// Cheap cache key for an audio file.
///
/// Unlike [`file_hash`], this never reads the whole file: it hashes the path,
/// the file length and the modification time (plus a small header sample) so a
/// changed/replaced file still produces a different key. This keeps per-ayah
/// cache lookups O(1) in file size instead of O(file size).
pub fn file_fingerprint(path: &Path) -> AppResult<String> {
    use std::hash::{Hash, Hasher};

    let meta = fs::metadata(path)?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    // Sample the first 64 KiB (if present) so two files with identical
    // size+mtime but different content still get distinct keys.
    let mut sample = Vec::new();
    if let Ok(f) = fs::File::open(path) {
        use std::io::Read;
        let mut f = std::io::BufReader::new(f).take(64 * 1024);
        let _ = f.read_to_end(&mut sample);
    }

    let mut h = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut h);
    meta.len().hash(&mut h);
    mtime.hash(&mut h);
    sample.hash(&mut h);
    Ok(format!("{:016x}", h.finish()))
}

pub fn detect_trim(
    samples: &[f32],
    sample_rate: f64,
    threshold_db: f64,
    margin_ms: u64,
) -> (u64, u64, u64) {
    let total_ms = ((samples.len() as f64 / sample_rate) * 1000.0) as u64;

    let peak = samples.iter().fold(0.0f32, |a, &b| a.max(b.abs()));
    let peak = if peak <= 0.0 { 1.0 } else { peak };
    let thr_linear = peak * 10f32.powf((threshold_db as f32) / 20.0);

    let window = (sample_rate * 0.01).round() as usize;
    let window = window.max(1);
    let margin_samples = (sample_rate * (margin_ms as f64 / 1000.0)).round() as usize;

    let mut first: Option<usize> = None;
    let mut last_end: usize = 0;
    let mut i = 0;
    while i + window <= samples.len() {
        let mut sq = 0.0f64;
        for &v in &samples[i..i + window] {
            sq += (v as f64) * (v as f64);
        }
        let rms = (sq / window as f64).sqrt();
        if rms >= thr_linear as f64 {
            if first.is_none() {
                first = Some(i);
            }
            last_end = i + window;
        }
        i += window;
    }

    match first {
        Some(s) => {
            let s = s.saturating_sub(margin_samples);
            let e = (last_end + margin_samples).min(samples.len());
            (
                (s as f64 / sample_rate * 1000.0) as u64,
                (e as f64 / sample_rate * 1000.0) as u64,
                total_ms,
            )
        }
        None => (0, total_ms, total_ms),
    }
}

pub fn analyze_file(
    path: &Path,
    surah: u16,
    ayah: u16,
    threshold_db: f64,
    margin_ms: u64,
) -> AppResult<TrimResult> {
    let (samples, sample_rate) = decode_to_mono(path)?;
    let (start_ms, end_ms, total_ms) = detect_trim(&samples, sample_rate, threshold_db, margin_ms);

    Ok(TrimResult {
        surah,
        ayah,
        speech_start_ms: start_ms,
        speech_end_ms: end_ms.max(start_ms),
        duration_ms: total_ms,
    })
}

/// Decode any supported audio file to mono `f32` samples plus its sample rate.
pub fn decode_to_mono(path: &Path) -> AppResult<(Vec<f32>, f64)> {
    // Decode to mono f32 samples
    let src = fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(src), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let ext = ext.to_lowercase();
        hint.with_extension(&ext);
    }
    let probed = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| crate::error::AppError::Audio(e.to_string()))?;
    let mut format = probed;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(|| crate::error::AppError::Audio("no track".into()))?;
    let track_id = track.id;
    let audio_params = match track.codec_params.as_ref() {
        Some(CodecParameters::Audio(p)) => p,
        _ => return Err(crate::error::AppError::Audio("no audio params".into())),
    };
    let sample_rate = audio_params.sample_rate.unwrap_or(44100) as f64;
    let channels = audio_params
        .channels
        .as_ref()
        .map(|c| c.count())
        .unwrap_or(1);
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(audio_params, &AudioDecoderOptions::default())
        .map_err(|e| crate::error::AppError::Audio(e.to_string()))?;

    let mut samples: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(symphonia::core::errors::Error::IoError(e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(symphonia::core::errors::Error::ResetRequired) => {
                // reset decoder
                decoder.reset();
                continue;
            }
            Err(e) => return Err(crate::error::AppError::Audio(e.to_string())),
        };
        if packet.track_id != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(symphonia::core::errors::Error::DecodeError(_)) => continue,
            Err(e) => return Err(crate::error::AppError::Audio(e.to_string())),
        };
        // convert to f32 mono
        match decoded {
            GenericAudioBufferRef::F32(buf) => {
                let frames = buf.frames();
                for f in 0..frames {
                    let mut acc = 0.0f32;
                    for ch in 0..channels {
                        acc += buf.plane(ch).unwrap()[f];
                    }
                    samples.push(acc / channels as f32);
                }
            }
            GenericAudioBufferRef::S16(buf) => {
                let frames = buf.frames();
                for f in 0..frames {
                    let mut acc = 0.0f32;
                    for ch in 0..channels {
                        acc += buf.plane(ch).unwrap()[f] as f32 / 32768.0;
                    }
                    samples.push(acc / channels as f32);
                }
            }
            GenericAudioBufferRef::S32(buf) => {
                let frames = buf.frames();
                for f in 0..frames {
                    let mut acc = 0.0f32;
                    for ch in 0..channels {
                        acc += buf.plane(ch).unwrap()[f] as f32 / 2147483648.0;
                    }
                    samples.push(acc / channels as f32);
                }
            }
            GenericAudioBufferRef::U8(buf) => {
                let frames = buf.frames();
                for f in 0..frames {
                    let mut acc = 0.0f32;
                    for ch in 0..channels {
                        acc += (buf.plane(ch).unwrap()[f] as f32 - 128.0) / 128.0;
                    }
                    samples.push(acc / channels as f32);
                }
            }
            _ => {
                // fallback: skip
            }
        }
    }

    Ok((samples, sample_rate))
}

/// Write mono `f32` samples to a 16-bit PCM WAV file.
pub fn write_wav_mono(path: &Path, samples: &[f32], sample_rate: u32) -> AppResult<()> {
    use std::io::Write;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let channels: u16 = 1;
    let bits: u16 = 16;
    let byte_rate = sample_rate * channels as u32 * (bits as u32 / 8);
    let block_align = channels * (bits / 8);
    let data_len = (samples.len() as u32) * (bits as u32 / 8);

    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }

    let mut f = fs::File::create(path)?;
    f.write_all(&out)?;
    Ok(())
}

// cache helpers
pub fn load_cache(path: &Path) -> TrimCache {
    if let Ok(s) = fs::read_to_string(path) {
        serde_json::from_str(&s).unwrap_or_default()
    } else {
        TrimCache::default()
    }
}

pub fn save_cache(path: &Path, c: &TrimCache) -> AppResult<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p)?;
    }
    let s = serde_json::to_string_pretty(c)?;
    fs::write(path, s)?;
    Ok(())
}

pub fn get_trim(
    cache_path: &Path,
    audio_path: &Path,
    surah: u16,
    ayah: u16,
    threshold_db: f64,
    margin_ms: u64,
    force: bool,
) -> AppResult<TrimResult> {
    let hash = file_fingerprint(audio_path)?;
    let mut cache = load_cache(cache_path);
    if !force && let Some(r) = cache.entries.get(&hash) {
        return Ok(r.clone());
    }
    let r = analyze_file(audio_path, surah, ayah, threshold_db, margin_ms)?;
    cache.entries.insert(hash, r.clone());
    let _ = save_cache(cache_path, &cache);
    Ok(r)
}

/// Resolve the trim for an ayah using the full precedence chain:
/// manual override → analysis cache → fresh analysis.
///
/// Overrides are keyed by `"<reciter>:surah:ayah"` (or `"surah:ayah"` when the
/// reciter id is empty, for backward compatibility) and always win, so manual
/// calibration actually affects playback timing.
pub fn resolve_trim(
    cache_path: &Path,
    overrides_path: &Path,
    audio_path: &Path,
    reciter_id: &str,
    surah: u16,
    ayah: u16,
    threshold_db: f64,
    margin_ms: u64,
) -> AppResult<TrimResult> {
    let key = override_key(reciter_id, surah, ayah);
    let overrides: TrimCache = load_cache(overrides_path);
    if let Some(r) = overrides.entries.get(&key) {
        return Ok(r.clone());
    }
    get_trim(cache_path, audio_path, surah, ayah, threshold_db, margin_ms, false)
}

/// Build the override key for a reciter-scoped ayah.
pub fn override_key(reciter_id: &str, surah: u16, ayah: u16) -> String {
    if reciter_id.is_empty() {
        format!("{surah}:{ayah}")
    } else {
        format!("{reciter_id}:{surah}:{ayah}")
    }
}

/// Load-once resolver for a batch of ayahs (e.g. one `play_range` call).
///
/// The overrides and analysis cache are read from disk exactly once when the
/// resolver is created, reused for every ayah, and written back once via
/// [`TrimResolver::save`]. This removes the previous O(n^2) behaviour where the
/// whole JSON files were re-parsed for every single ayah.
pub struct TrimResolver {
    cache: TrimCache,
    overrides: TrimCache,
    cache_dirty: bool,
}

impl TrimResolver {
    pub fn load(cache_path: &Path, overrides_path: &Path) -> Self {
        Self {
            cache: load_cache(cache_path),
            overrides: load_cache(overrides_path),
            cache_dirty: false,
        }
    }

    /// Resolve the trim for one ayah using the precedence chain
    /// manual override -> analysis cache -> fresh analysis.
    pub fn resolve(
        &mut self,
        audio_path: &Path,
        reciter_id: &str,
        surah: u16,
        ayah: u16,
        threshold_db: f64,
        margin_ms: u64,
    ) -> AppResult<TrimResult> {
        let key = override_key(reciter_id, surah, ayah);
        if let Some(r) = self.overrides.entries.get(&key) {
            return Ok(r.clone());
        }
        let fp = file_fingerprint(audio_path)?;
        if let Some(r) = self.cache.entries.get(&fp) {
            return Ok(r.clone());
        }
        let r = analyze_file(audio_path, surah, ayah, threshold_db, margin_ms)?;
        self.cache.entries.insert(fp, r.clone());
        self.cache_dirty = true;
        Ok(r)
    }

    /// Persist the analysis cache if any new entry was added.
    pub fn save(&mut self, cache_path: &Path) -> AppResult<()> {
        if self.cache_dirty {
            save_cache(cache_path, &self.cache)?;
            self.cache_dirty = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // helper to write a wav? symphonia may not decode wav without feature. We'll test analyze logic via synthetic?
    // Instead test cache roundtrip.
    #[test]
    fn detect_trim_synthetic() {
        let sr = 1000.0;
        let mut samples = vec![0.0f32; 100];
        for v in &mut samples[20..80] {
            *v = 0.5;
        }
        let (s, e, total) = detect_trim(&samples, sr, -45.0, 10);
        assert!(s <= 20);
        assert!(e >= 80);
        assert_eq!(total, 100);
    }

    #[test]
    fn cache_roundtrip() {
        let dir = std::env::temp_dir().join("muallim_test");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("cache.json");
        let mut c = TrimCache::default();
        c.entries.insert(
            "abc".into(),
            TrimResult {
                surah: 1,
                ayah: 1,
                speech_start_ms: 100,
                speech_end_ms: 500,
                duration_ms: 1000,
            },
        );
        save_cache(&p, &c).unwrap();
        let c2 = load_cache(&p);
        assert_eq!(c2.entries.get("abc").unwrap().speech_start_ms, 100);
    }

    #[test]
    fn resolve_trim_override_wins() {
        let dir = std::env::temp_dir().join("muallim_resolve_test");
        let _ = std::fs::create_dir_all(&dir);
        let overrides = dir.join("overrides.json");
        let cache = dir.join("trim_cache.json");
        let audio = dir.join("a.mp3");
        std::fs::write(&audio, b"not really audio").unwrap();

        let mut c = TrimCache::default();
        c.entries.insert(
            "1:1".into(),
            TrimResult {
                surah: 1,
                ayah: 1,
                speech_start_ms: 10,
                speech_end_ms: 20,
                duration_ms: 30,
            },
        );
        save_cache(&overrides, &c).unwrap();

        // An override must be returned without touching the (invalid) audio file.
        let r = resolve_trim(&cache, &overrides, &audio, "", 1, 1, -45.0, 100).unwrap();
        assert_eq!(r.speech_start_ms, 10);
        assert_eq!(r.speech_end_ms, 20);
    }
}
