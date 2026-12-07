# 06 — Commands & Events (IPC contract)

This is the complete, verified contract between the React frontend and the Rust
backend. Commands are called with `@tauri-apps/api/core::invoke`; events are
received with `@tauri-apps/api/event::listen`.

## Commands (24)

All commands are registered in `lib.rs::run()` via `generate_handler!`.

### Quran data

| Command | Signature | Returns |
|---------|-----------|---------|
| `get_surahs` | `()` | `Vec<SurahDto { number, name_ar, ayah_count, revelation }>` |
| `get_ayah_text` | `(surah: u16, ayah: u16)` | `Option<String>` (Uthmani text) |

### Library / reciters

| Command | Signature | Returns |
|---------|-----------|---------|
| `get_reciters` | `()` | `Vec<Reciter { id, name, builtin, preset, folder }>` (presets + saved imports) |
| `add_reciter` | `(name: String, folder: String)` | `AppResult<ImportResult>` (recursive import) |
| `import_surahs` | `(reciter_id: String, paths: Vec<String>)` | `AppResult<ImportResult>` |
| `delete_reciter` | `(reciter_id: String)` | `AppResult<()>` (presets/builtin are kept) |

### Timing maps (whole-surah files)

| Command | Signature | Returns |
|---------|-----------|---------|
| `get_timing` | `(reciter_id: String, surah: u16)` | `Option<Timing>` |
| `save_timing` | `(reciter_id: String, timing: Timing)` | `AppResult<()>` |
| `import_timing` | `(reciter_id: String, path: String)` | `AppResult<Timing>` (flexible JSON shapes) |
| `get_downloaded_surahs` | `(reciter_id: String)` | `Vec<u16>` (surahs ready offline) |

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

`PlayRangeReq` (fields are snake_case; Tauri does not camelCase nested fields):
```rust
struct PlayRangeReq { surah: u16, from: u16, to: u16,
                      range_repeat: Option<u32>, volume: Option<f32>,
                      reciter_id: Option<String> }
```
`range_repeat` defaults to `1`, `volume` defaults to `1.0`, `reciter_id`
defaults to the builtin reciter.

### Bookmarks

| Command | Signature | Returns |
|---------|-----------|---------|
| `get_bookmarks` | `()` | `Vec<BookmarkDto { surah, ayah, note }>` |
| `add_bookmark` | `(surah: u16, ayah: u16, note: String)` | `AppResult<()>` |

### Downloads & storage

| Command | Signature | Returns |
|---------|-----------|---------|
| `download_surah` | `(surah: u16, reciter_id?: String)` | `AppResult<()>` |
| `download_all` | `(reciter_id?: String)` | `AppResult<()>` |
| `delete_audio` | `()` | `AppResult<()>` (wipes audio dir + prunes user reciters) |
| `storage_size` | `()` | `u64` (bytes used by audio dir, computed off-thread) |

### Calibration

| Command | Signature | Returns |
|---------|-----------|---------|
| `calibrate_trim` | `(surah, ayah, speech_start_ms: u64, speech_end_ms: u64, reciter_id?: String)` | `AppResult<()>` (writes override, applied by `resolve_trim`) |
| `get_trim` | `(surah: u16, ayah: u16, reciter_id?: String)` | `Option<TrimResult>` |

### Waveform (NowBar)

| Command | Signature | Returns |
|---------|-----------|---------|
| `waveform` | `(reciter_id: String, surah: u16, ayah: u16, bars?: usize)` | `Vec<f32>` — `bars` normalized peak amplitudes (0..1) for the ayah's spoken span; a flat vector when the audio is unavailable |

### Full-library backup / restore

| Command | Signature | Returns |
|---------|-----------|---------|
| `export_library` | `(path: String)` | `AppResult<()>` — writes a `.zip` (manifest + `reciters.json` + settings/bookmarks + `audio/` tree) in the background; completion via `library_done` |
| `import_library` | `(path: String)` | `AppResult<()>` — restores a `.zip` additively (audio + reciters merged; settings/bookmarks only when absent) in the background; completion via `library_done` |

## Events

Emitted from Rust with `AppHandle::emit`; consumed in `App.tsx` / `usePlaybackEvents.ts`.

| Event | Payload | Meaning |
|-------|---------|---------|
| `ayah_start` | `AyahEvent { surah, ayah, phase:"listen", listen_ms, silence_ms }` | a cycle's speech begins |
| `silence_start` | `SilenceEvent { surah, ayah, remaining_ms }` | silent (repeat) phase begins |
| `playback_preparing` | `PreparingEvent { surah, ayah, prepared, total }` | preparation progress |
| `playback_finished` | `()` | entire plan finished (not stopped) |
| `playback_blocked` | `BlockedEvent { surah, reciter_id }` | a whole file needs timings before per-ayah playback |
| `player_error` | `String` | no audio device / fatal player / import / backup error |
| `download_progress` | `DownloadProgress { surah, ayah, done, total, bytes }` | one ayah processed in a download |
| `download_done` | `DownloadDone { surah }` | a background download finished (`surah == 0` = all) |
| `import_done` | `ImportDone { kind, reciter_id, imported, skipped }` | a background import finished |
| `library_done` | `LibraryDone { kind:"export"\|"import", reciters, surahs, with_timing, bytes }` | a full-library backup/restore finished |
| `whole_tick` | `WholeTick { ms, total_ms }` | whole-file (tap-to-mark) playback position |
| `whole_finished` | `()` | whole-file playback reached the end |

> The frontend subscribes to all of the above in `usePlaybackEvents.ts`
> (playback/download/import/library) and `TapMark.tsx` (whole-file ticks).

## Round-trip example: pressing Play

```mermaid
sequenceDiagram
    participant UI
    participant Core as invoke
    participant Rust
    UI->>Core: invoke("play_range", { req:{surah:1,from:1,to:7,range_repeat:1,volume:1,reciter_id:"husary"} })
    Core->>Rust: play_range(req)
    Rust-->>UI: (returns immediately)
    Note over Rust: sends Cmd::PlaySequence, then streams Prepared per ayah
    Rust-->>UI: emit playback_preparing {1,1,0,7}
    Rust-->>UI: emit ayah_start {1,1,"listen"}
    UI->>Core: invoke("get_ayah_text",{surah:1,ayah:1})
    Core-->>UI: "بِسْمِ ٱللَّهِ ..."
    Rust-->>UI: emit silence_start {1,1}
    ...
    Rust-->>UI: emit playback_finished