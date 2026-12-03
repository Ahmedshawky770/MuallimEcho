# 04 — Analyzer (`analyzer.rs`)

The analyzer finds where **speech actually starts and ends** inside an ayah MP3,
so the player can skip leading/trailing silence and time the gap from the true
speech duration. It uses **symphonia** to decode and a simple **RMS energy**
detector. Decoding is **single-pass and streaming**: only a small per-window RMS
array is kept, so even a full 30-minute surah is analyzed in kilobytes of memory
(no whole-file `Vec<f32>`).

## Public types

```rust
pub struct TrimResult {
    pub surah: u16, pub ayah: u16,
    pub speech_start_ms: u64, pub speech_end_ms: u64, pub duration_ms: u64,
}
impl TrimResult { fn speech_duration_ms(&self) -> u64 } // end - start (saturating)

pub struct TrimCache { entries: HashMap<String /*file hash*/, TrimResult> }
```

## Pipeline

```mermaid
flowchart TD
    A[analyze_file path,surah,ayah,thr,margin] --> B["open file, MediaSourceStream"]
    B --> C["probe format (hint from extension)"]
    C --> D["default audio track + codec params"]
    D --> E["make_audio_decoder (symphonia)"]
    E --> F{"next_packet()"}
    F -->|ResetRequired| E
    F -->|UnexpectedEof / None| G["stop"]
    F -->|other err| X[AppError::Audio]
    F -->|ok packet| H["decode -> GenericAudioBufferRef"]
    H --> I["downmix to mono f32 on the fly<br/>(F32/S16/S32/U8), fold into 10 ms RMS window"]
    I --> F
    G --> J["first/last window over threshold -> trim"]
    J --> K([TrimResult])
```

Supported input sample formats are converted to mono `f32`:
`F32`, `S16` (÷32768), `S32` (÷2147483648), `U8` ((v−128)/128).

## `detect_trim` — the RMS algorithm

```mermaid
flowchart TD
    A[detect_trim] --> B["total_ms = len/sr*1000"]
    B --> C["peak = max(|sample|)  (min 1.0)"]
    C --> D["thr_linear = peak * 10^(thr_db/20)"]
    D --> E["window = round(sr*0.01)  (~10 ms)"]
    E --> F["margin_samples = sr*margin_ms/1000"]
    F --> G["slide window, compute RMS"]
    G --> H{"rms >= thr_linear?"}
    H -->|yes| I["first = first window idx<br/>last_end = idx+window"]
    H -->|no| G
    I --> G
    G -->|end| J{"first set?"}
    J -->|no| K["(0, total_ms, total_ms)"]
    J -->|yes| L["start = first - margin<br/>end = min(last_end+margin, len)"]
    L --> M["(start_ms, end_ms, total_ms)"]
```

Key parameters:
- **Threshold** is **relative to the file's peak** (`-45 dB` default → ~0.56% of
  peak). This makes detection robust to overall loudness.
- **Window** ≈ 10 ms; RMS is computed per window.
- **Margin** (default 100 ms) is added on both sides so we don't clip onsets.

## Caching (`get_trim`)

```mermaid
flowchart TD
    A[get_trim cache_path,audio,surah,ayah,thr,margin,force] --> B["fp = file_fingerprint(path)<br/>(path + len + mtime + first 64 KiB)"]
    B --> C["load TrimCache (JSON)"]
    C --> D{"!force && cache has hash?"}
    D -->|yes| E([return cached])
    D -->|no| F["analyze_file(...)"]
    F --> G["insert hash->result; save_cache"]
    G --> H([return result])
```

- Cache key = a **fingerprint** of the file (path + length + mtime + a 64 KiB
  header sample, hashed with `DefaultHasher`), so re-downloaded or changed files
  get re-analyzed automatically without reading the whole file.
- `force=true` bypasses the cache and recomputes (used by the batch `get_trim`
  path).
- Cache file: `cache/trim_cache.json`.

## Where it's used

| Caller | `force` | Purpose |
|--------|---------|---------|
| `commands::play_range` | `false` | get (or compute) trim before building the cycle |
| `commands::get_trim` | `false` | power the calibration screen |

If analysis fails for an ayah, `play_range` skips that ayah (it is not queued)
rather than aborting the whole range.