# 05 — Downloader (`downloader.rs`)

Downloads per-ayah MP3s from everyayah.com using `reqwest` + `tokio`, with
retries, progress events, and opportunistic prefetch.

## URL & path scheme

```rust
url(surah, ayah)        // https://everyayah.com/data/Husary_Muallim_128kbps/{SSS}{AAA}.mp3
audio_path(surah, ayah) // <app_data>/MuallimEcho/audio/{SSS}/{AAA}.mp3
```

Both numbers are zero-padded to 3 digits. Examples (from tests):

- `url(2,255)` → `.../002255.mp3`
- `url(1,1)` → `.../001001.mp3`
- `audio_path(1,1)` ends with `001/001.mp3`

## Download flow

```mermaid
flowchart TD
    A[download_file url,dest] --> B["create parent dir"]
    B --> C["attempt=0"]
    C --> D["attempt++ ; try_download()"]
    D -->|Ok| Z([Ok])
    D -->|Err| E{"attempt >= 4?"}
    E -->|yes| X([Err])
    E -->|no| F["backoff = 500ms * 2^(attempt-1)"]
    F --> G["tokio sleep"]
    G --> D
```

`try_download`:
1. `reqwest::get(url)`.
2. Non-success status → `AppError::Other("http {status}")`.
3. Read body bytes; if `< 1000` bytes → `"file too small"`.
4. Write to `dest`.

So there are up to **4 attempts** with exponential backoff (0.5 s, 1 s, 2 s).

## `is_downloaded`

A file counts as downloaded when it **exists and is > 1000 bytes** — the same
size guard used after download, which filters out truncated/empty files.

## Surah / all downloads + progress

```mermaid
sequenceDiagram
    participant C as commands
    participant D as downloader
    participant UI as Frontend
    C->>D: download_surah(app, surah, ayah_count)
    loop ayah 1..=ayah_count
        alt already downloaded
            D-->>UI: emit download_progress{done,total,bytes:0}
        else missing
            D->>D: download_file()
            D-->>UI: emit download_progress{done,total,bytes}
        end
    end
```

`download_all` iterates `quran_data::SURAHS` and calls `download_surah` for each.
`DownloadProgress { surah, ayah, done, total, bytes }` is emitted after **every**
ayah (including already-present ones, with `bytes: 0`).

## Prefetch

```rust
prefetch(surah, start_ayah, ayah_count, count)
```

Spawns up to `count` background `tokio` tasks to download the next few ayahs
(skipping ones already present). `play_range` calls it with the 3 ayahs after the
requested range, so playback is usually already local by the time it advances.

```mermaid
flowchart LR
    A[play_range] --> B["prefetch(surah, to+1, ayah_count, 3)"]
    B --> C["for i in 0..3: tokio::spawn(download_file)"]
```

## Error handling

All download errors bubble up as `AppError` (serialized to a string for the
frontend). In `play_range`, a single-ayah download failure is swallowed (`let _`)
and the ayah is skipped if the file still doesn't exist.