# 07 — Storage (`storage.rs`)

All persistent state lives under the OS **app-data directory**, in a
`MuallimEcho` subfolder. There is **no database** — everything is JSON files
plus the downloaded MP3 tree.

`load_json` never discards data silently: if a file is corrupt it is copied to
`<name>.corrupt` and a warning is logged before falling back to defaults.

## Path resolution

```rust
app_data_dir() = dirs::data_dir() / "MuallimEcho"
audio_dir()    = app_data_dir / "audio"
cache_dir()    = app_data_dir / "cache"
settings_path()= app_data_dir / "settings.json"
bookmarks_path()=app_data_dir / "bookmarks.json"
reciters_path()= app_data_dir / "reciters.json"
trim_cache_path()  = cache_dir / "trim_cache.json"
overrides_path()   = cache_dir / "trim_overrides.json"
```

Per-OS `dirs::data_dir()` (typical):

| OS | Base | Example |
|----|------|---------|
| Linux | `$XDG_DATA_HOME` or `~/.local/share` | `~/.local/share/MuallimEcho` |
| macOS | `~/Library/Application Support` | `~/Library/Application Support/MuallimEcho` |
| Windows | `%APPDATA%` (Roaming) | `C:\Users\<u>\AppData\Roaming\MuallimEcho` |

## On-disk layout

```mermaid
flowchart TD
    Root["MuallimEcho/"] --> Audio["audio/"]
    Root --> Cache["cache/"]
    Root --> Settings["settings.json"]
    Root --> Reciters["reciters.json"]
    Root --> Bookmarks["bookmarks.json"]
    Audio --> A1["001/001.mp3, 002.mp3 ..."]
    Audio --> A2["002/001.mp3 ..."]
    Audio --> A114["114/..."]
    Cache --> TC["trim_cache.json"]
    Cache --> OV["trim_overrides.json"]
```

## JSON schemas

**settings.json** — `timeline::Settings`
```json
{ "extra_seconds": 0.0, "extra_mode_percent": false, "extra_percent": 0.3,
  "extra_min_floor": 1.0, "silent_gap_multiplier": 1.0,
  "play_basmala": true }
```

**reciters.json** — `Vec<library::Reciter>` (user imports only; presets are static)
```json
[ { "id": "ahmad-1f2e3", "name": "أحمد", "builtin": false, "preset": false, "folder": null } ]
```

**bookmarks.json** — `Vec<storage::Bookmark>`
```json
[ { "surah": 2, "ayah": 255, "note": "..." } ]
```

**cache/trim_cache.json** — `analyzer::TrimCache`
```json
{ "entries": { "<fingerprint>": { "surah":1,"ayah":1,
  "speech_start_ms":120,"speech_end_ms":4200,"duration_ms":5000 } } }
```

## Helpers

| Function | Behavior |
|----------|----------|
| `ensure_dirs()` | creates app-data, `audio/`, `cache/` (idempotent) |
| `load_json<T: Default>(path)` | reads+parses; **falls back to `T::default()`** on any error |
| `save_json(path, v)` | writes to a unique temp file then atomically renames (crash-safe) |
| `storage_size_bytes()` | recursive size of `audio/` |
| `delete_audio()` | removes `audio/` then recreates it empty (registry pruned by the command) |

`load_json` is intentionally forgiving: a missing or corrupt file yields defaults
rather than an error, so the app always boots.

## Lifecycle

```mermaid
sequenceDiagram
    participant App
    participant Store
    App->>Store: ensure_dirs() (in setup)
    App->>Store: load_json(settings_path)
    Store-->>App: Settings (or default)
    Note over App: later mutations call save_json(...)
```