use crate::error::AppResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use symphonia::core::audio::Audio;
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

/// Cheap cache key for an audio file.
///
/// This never reads the whole file: it hashes the path, the file length and the
/// modification time (plus a small header sample) so a changed/replaced file
/// still produces a different key. This keeps per-ayah cache lookups O(1) in
/// file size instead of O(file size).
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

    let window = (sample_rate * 0.01).round() as usize;
    let window = window.max(1);
    let margin_samples = (sample_rate * (margin_ms as f64 / 1000.0)).round() as usize;

    // Compute a local peak over a ~100 ms rolling window (peak_chunks) instead of
    // a single global peak. A lone loud transient in one part of the file can no
    // longer raise the threshold for the whole file and clip quieter speech.
    let chunk_windows = (0.1f64 / 0.01).round() as usize; // 10 windows of 10 ms
    let chunk_windows = chunk_windows.max(1);
    let mut peak_chunks: Vec<f32> = Vec::new();
    let mut i = 0;
    while i + window <= samples.len() {
        let mut chunk_peak = 0.0f32;
        for &v in &samples[i..i + window] {
            chunk_peak = chunk_peak.max(v.abs());
        }
        peak_chunks.push(chunk_peak);
        i += window;
    }

    let global_peak = peak_chunks.iter().fold(0.0f32, |a, &b| a.max(b));
    let global_peak = if global_peak <= 0.0 { 1.0 } else { global_peak };

    let mut first: Option<usize> = None;
    let mut last_end: usize = 0;
    for wi in 0..peak_chunks.len() {
        // Local peak = max of this and the preceding (chunk_windows-1) windows.
        let lo = wi.saturating_sub(chunk_windows - 1);
        let local_peak = peak_chunks[lo..=wi].iter().fold(0.0f32, |a, &b| a.max(b));
        let local_peak = if local_peak <= 0.0 {
            global_peak
        } else {
            local_peak
        };
        let thr_linear = local_peak * 10f32.powf((threshold_db as f32) / 20.0);

        // Per-window RMS for this 10 ms window.
        let start = wi * window;
        let mut sq = 0.0f64;
        for &v in &samples[start..start + window] {
            sq += (v as f64) * (v as f64);
        }
        let rms = (sq / window as f64).sqrt();
        if rms >= thr_linear as f64 {
            if first.is_none() {
                first = Some(start);
            }
            last_end = start + window;
        }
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

/// Analyze an audio file's speech bounds without ever holding the whole decoded
/// signal in memory.
///
/// The file is decoded exactly once, packet by packet. Only a small per-window
/// RMS array (one `f64` per 10 ms of audio) and a running peak are kept, so a
/// full 30-minute surah costs kilobytes instead of hundreds of megabytes. This
/// replaces the previous `decode_to_mono` which materialised every sample.
pub fn analyze_file(
    path: &Path,
    surah: u16,
    ayah: u16,
    threshold_db: f64,
    margin_ms: u64,
) -> AppResult<TrimResult> {
    use symphonia::core::audio::GenericAudioBufferRef;

    let src = fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(src), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(&ext.to_lowercase());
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
        .unwrap_or(1)
        .max(1);
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(audio_params, &AudioDecoderOptions::default())
        .map_err(|e| crate::error::AppError::Audio(e.to_string()))?;

    let window = (sample_rate * 0.01).round() as usize;
    let window = window.max(1);
    let margin_samples = (sample_rate * (margin_ms as f64 / 1000.0)).round() as usize;

    let mut rms: Vec<f64> = Vec::new();
    let mut win_sq = 0.0f64;
    let mut win_count = 0usize;
    let mut peak = 0.0f32;
    let mut total_frames = 0u64;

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

        // Convert this decoded buffer to mono f32 on the fly and fold it into the
        // current 10 ms RMS window. Nothing is retained beyond the window.
        let frames = decoded.frames();
        for f in 0..frames {
            let mut acc = 0.0f32;
            for ch in 0..channels {
                let s = match &decoded {
                    GenericAudioBufferRef::F32(b) => b.plane(ch).map(|p| p[f]).unwrap_or(0.0),
                    GenericAudioBufferRef::S16(b) => {
                        b.plane(ch).map(|p| p[f]).unwrap_or(0) as f32 / 32768.0
                    }
                    GenericAudioBufferRef::S32(b) => {
                        b.plane(ch).map(|p| p[f]).unwrap_or(0) as f32 / 2147483648.0
                    }
                    GenericAudioBufferRef::U8(b) => {
                        (b.plane(ch).map(|p| p[f]).unwrap_or(128) as f32 - 128.0) / 128.0
                    }
                    _ => 0.0,
                };
                acc += s;
            }
            let m = acc / channels as f32;
            peak = peak.max(m.abs());
            win_sq += (m as f64) * (m as f64);
            win_count += 1;
            total_frames += 1;
            if win_count == window {
                rms.push((win_sq / window as f64).sqrt());
                win_sq = 0.0;
                win_count = 0;
            }
        }
    }

    let total_ms = ((total_frames as f64 / sample_rate) * 1000.0) as u64;
    let peak = if peak <= 0.0 { 1.0 } else { peak };
    let thr_linear = peak * 10f32.powf((threshold_db as f32) / 20.0);

    let mut first: Option<usize> = None;
    let mut last_end = 0usize;
    for (i, &r) in rms.iter().enumerate() {
        if r >= thr_linear as f64 {
            if first.is_none() {
                first = Some(i);
            }
            last_end = i + 1;
        }
    }

    let (start_ms, end_ms) = match first {
        Some(s) => {
            let s = (s * window).saturating_sub(margin_samples);
            let e = ((last_end * window) + margin_samples).min(total_frames as usize);
            (
                (s as f64 / sample_rate * 1000.0) as u64,
                (e as f64 / sample_rate * 1000.0) as u64,
            )
        }
        None => (0, total_ms),
    };

    Ok(TrimResult {
        surah,
        ayah,
        speech_start_ms: start_ms,
        speech_end_ms: end_ms.max(start_ms),
        duration_ms: total_ms,
    })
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
#[allow(clippy::too_many_arguments)]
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
    get_trim(
        cache_path,
        audio_path,
        surah,
        ayah,
        threshold_db,
        margin_ms,
        false,
    )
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

type RmsEntry = Arc<(Vec<f32>, u32)>;
static RMS_CACHE: OnceLock<Mutex<HashMap<PathBuf, RmsEntry>>> = OnceLock::new();

/// Build (and cache) a per-10ms RMS envelope for a whole audio file, so tap-to-mark
/// snapping does not re-decode the file on every tap.
fn rms_envelope(path: &Path) -> AppResult<RmsEntry> {
    use symphonia::core::audio::GenericAudioBufferRef;
    let cache = RMS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(v) = cache.lock().unwrap().get(path).cloned() {
        return Ok(v);
    }
    let src = fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(src), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(&ext.to_lowercase());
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
    let sample_rate = audio_params.sample_rate.unwrap_or(44100);
    let channels = audio_params
        .channels
        .as_ref()
        .map(|c| c.count())
        .unwrap_or(1)
        .max(1);
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(audio_params, &AudioDecoderOptions::default())
        .map_err(|e| crate::error::AppError::Audio(e.to_string()))?;

    let win = (sample_rate / 100).max(1) as usize; // 10 ms
    let mut rms: Vec<f32> = Vec::new();
    let mut win_sq = 0.0f64;
    let mut win_count = 0usize;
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
                decoder.reset();
                continue;
            }
            Err(_) => break,
        };
        if packet.track_id != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(_) => continue,
        };
        let frames = decoded.frames();
        for f in 0..frames {
            let mut acc = 0.0f32;
            for ch in 0..channels {
                let s = match &decoded {
                    GenericAudioBufferRef::F32(b) => b.plane(ch).map(|p| p[f]).unwrap_or(0.0),
                    GenericAudioBufferRef::S16(b) => {
                        b.plane(ch).map(|p| p[f]).unwrap_or(0) as f32 / 32768.0
                    }
                    GenericAudioBufferRef::S32(b) => {
                        b.plane(ch).map(|p| p[f]).unwrap_or(0) as f32 / 2147483648.0
                    }
                    GenericAudioBufferRef::U8(b) => {
                        (b.plane(ch).map(|p| p[f]).unwrap_or(128) as f32 - 128.0) / 128.0
                    }
                    _ => 0.0,
                };
                acc += s;
            }
            let m = acc / channels as f32;
            win_sq += (m as f64) * (m as f64);
            win_count += 1;
            if win_count == win {
                rms.push((win_sq / win as f64).sqrt() as f32);
                win_sq = 0.0;
                win_count = 0;
            }
        }
    }
    let out = Arc::new((rms, sample_rate));
    cache
        .lock()
        .unwrap()
        .insert(path.to_path_buf(), out.clone());
    Ok(out)
}

/// Downsample an ayah's spoken span into `bars` normalized peak amplitudes.
///
/// The full-file RMS envelope is decoded once and cached (see [`rms_envelope`]);
/// this slices it to `[start_ms, end_ms)` and folds each bucket to its peak, then
/// normalizes the result so the loudest bar is `1.0`. Returns a flat zero vector
/// when the span is empty or the file cannot be decoded, so the UI can always draw
/// a waveform placeholder instead of failing.
pub fn waveform(path: &Path, start_ms: u64, end_ms: u64, bars: usize) -> Vec<f32> {
    if bars == 0 {
        return Vec::new();
    }
    let (rms, sample_rate) = match rms_envelope(path) {
        Ok(e) => (e.0.clone(), e.1),
        Err(_) => return vec![0.0; bars],
    };
    if rms.is_empty() || sample_rate == 0 {
        return vec![0.0; bars];
    }
    // Each RMS slot is ~10 ms; map the requested span onto slot indices.
    let win_ms = (1000u64 / sample_rate.max(1) as u64 * 10).max(1);
    let start_idx = (start_ms / win_ms) as usize;
    let end_idx = ((end_ms / win_ms) as usize).min(rms.len());
    let slice: &[f32] = if start_idx < end_idx {
        &rms[start_idx..end_idx]
    } else {
        &rms[..]
    };
    if slice.is_empty() {
        return vec![0.0; bars];
    }
    // Peak per bucket (ceil-divide so every sample is covered).
    let per = slice.len().div_ceil(bars).max(1);
    let mut out = Vec::with_capacity(bars);
    for b in 0..bars {
        let lo = (b * per).min(slice.len());
        let hi = ((b + 1) * per).min(slice.len());
        let peak = slice[lo..hi].iter().fold(0.0f32, |a, &v| a.max(v));
        out.push(peak);
    }
    let max = out.iter().fold(0.0f32, |a, &v| a.max(v));
    if max > 0.0 {
        for v in &mut out {
            *v /= max;
        }
    }
    out
}

/// Snap a target time (ms) to the lowest-energy point within ±`window_ms`,
/// using the cached RMS envelope. Returns the snapped time in ms.
pub fn snap_to_lowest_energy(path: &Path, target_ms: u64, window_ms: u64) -> AppResult<u64> {
    let (rms, sample_rate) = {
        let e = rms_envelope(path)?;
        (e.0.clone(), e.1)
    };
    if rms.is_empty() || sample_rate == 0 {
        return Ok(target_ms);
    }
    let win_ms = (1000u64 / sample_rate.max(1) as u64 * 10).max(1); // ~10ms per slot
    let center = (target_ms / win_ms) as usize;
    let radius = ((window_ms / win_ms) as usize).max(1);
    let n = rms.len();
    // Clamp both ends into range and guarantee hi >= lo (a tap past the end of
    // the file would otherwise underflow `hi - lo`).
    let lo = center.saturating_sub(radius).min(n - 1);
    let hi = center.saturating_add(radius).min(n - 1).max(lo);
    let mut best = center.min(n - 1);
    let mut best_v = f32::MAX;
    for (i, &v) in rms.iter().enumerate().skip(lo).take(hi - lo + 1) {
        if v < best_v {
            best_v = v;
            best = i;
        }
    }
    Ok(best as u64 * win_ms)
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
    fn waveform_missing_file_is_flat() {
        // A non-existent file must yield a flat, correctly-sized vector (never panic).
        let dir = std::env::temp_dir().join("muallim_waveform_test");
        let _ = std::fs::create_dir_all(&dir);
        let audio = dir.join("missing.mp3");
        let w = waveform(&audio, 0, 5_000, 32);
        assert_eq!(w.len(), 32);
        assert!(w.iter().all(|&v| v == 0.0));
        assert!(waveform(&audio, 0, 5_000, 0).is_empty());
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
