# 06 — Commands & Events (IPC contract)

This is the complete, verified contract between the React frontend and the Rust
backend. Commands are called with `@tauri-apps/api/core::invoke`; events are
received with `@tauri-apps/api/event::listen`.

## Commands (19)

All commands are registered in `lib.rs::run()` via `generate_handler!`.

### Quran data

| Command | Signature | Returns |
|---------|-----------|---------|
| `get_surahs` | `()` | `Vec<SurahDto { number, name_ar, ayah_count, revelation }>` |
| `get_ayah_text` | `(surah: u16, ayah: u16)` | `Option<String>` (Uthmani text) |

### Settings

| Command | Signature | Returns |
|---------|-----------|---------|
| `get_settings` | `()` | `Settings` |
| `set_settings` | `(settings: Settings)` | `AppResult<()>` (persists to disk) |

### Playback

| Command | Signature | Returns |
|---------|-----------|---------|
| `play_range` | `(req: PlayRangeReq)` | `AppResult<()>` |
| `pause` | `()` | `()` |
| `resume` | `()` | `()` |
| `stop` | `()` | `()` |

Transport (previous / next / restart / jump) is implemented in the frontend by
re-issuing `play_range` with an adjusted ayah range — there are no separate
backend transport commands.

`PlayRangeReq`:
```rust
struct PlayRangeReq { surah: u16, from: u16, to: u16,
                      range_repeat: Option<u32>, volume: Option<f32> }
```
`range_repeat` defaults to `1`, `volume` defaults to `1.0`.

### Progress & bookmarks

| Command | Signature | Returns |
|---------|-----------|---------|
| `get_progress` | `()` | `Progress` |
| `save_progress` | `(prog: Progress)` | `AppResult<()>` |
| `get_bookmarks` | `()` | `Vec<BookmarkDto { surah, ayah, note }>` |
| `add_bookmark` | `(surah: u16, ayah: u16, note: String)` | `AppResult<()>` |

### Downloads & storage

| Command | Signature | Returns |
|---------|-----------|---------|
| `download_surah` | `(surah: u16)` | `AppResult<()>` |
| `download_all` | `()` | `AppResult<()>` |
| `delete_audio` | `()` | `AppResult<()>` (wipes audio dir) |
| `storage_size` | `()` | `u64` (bytes used by audio dir) |

### Analysis & calibration

| Command | Signature | Returns |
|---------|-----------|---------|
| `analyze_surah` | `(surah, threshold_db?: f64, margin_ms?: u64)` | `AppResult<Vec<TrimResult>>` (force re-analysis) |
| `calibrate_trim` | `(surah, ayah, speech_start_ms: u64, speech_end_ms: u64)` | `AppResult<()>` (writes override, applied by `resolve_trim`) |
| `get_trim` | `(surah: u16, ayah: u16)` | `Option<TrimResult>` |

## Events (6)

Emitted from Rust with `AppHandle::emit`; consumed in `App.tsx`.

| Event | Payload | Meaning |
|-------|---------|---------|
| `ayah_start` | `AyahEvent { surah, ayah, phase:"listen", listen_ms, silence_ms }` | a cycle's speech begins |
| `ayah_end` | `AyahEvent { surah, ayah, phase:"repeat", listen_ms, silence_ms }` | speech ended, gap begins |
| `silence_start` | `SilenceEvent { surah, ayah, remaining_ms }` | silent (repeat) phase begins |
| `playback_finished` | `()` | entire plan finished (not stopped) |
| `player_error` | `String` | no audio device / fatal player init error |
| `download_progress` | `DownloadProgress { surah, ayah, done, total, bytes }` | one ayah processed in a download |

> The frontend subscribes to `ayah_start`, `silence_start`,
> `playback_finished`, `player_error`, and `download_progress`. `ayah_end`
> is emitted but not consumed by the UI.

## Round-trip example: pressing Play

```mermaid
sequenceDiagram
    participant UI
    participant Core as invoke
    participant Rust
    UI->>Core: invoke("play_range", { req:{surah:1,from:1,to:7,range_repeat:1,volume:1} })
    Core->>Rust: play_range(req)
    Rust-->>UI: (returns immediately)
    Note over Rust: builds plan, sends Cmd::PlayPlan to audio thread
    Rust-->>UI: emit ayah_start {1,1,"listen"}
    UI->>Core: invoke("get_ayah_text",{surah:1,ayah:1})
    Core-->>UI: "بِسْمِ ٱللَّهِ ..."
    Rust-->>UI: emit ayah_end + silence_start {1,1}
    ...
    Rust-->>UI: emit playback_finished
```