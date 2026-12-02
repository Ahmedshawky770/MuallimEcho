# 01 — Architecture

## High-level structure

Muallim Echo is a **two-tier Tauri application**:

1. **Web frontend** (WebView) — React UI. It never touches audio or the file
   system directly; it only calls backend **commands** and listens to backend
   **events**.
2. **Rust backend** — owns audio playback, file downloads, Quran text, trim
   analysis, and JSON persistence. Runs inside the Tauri process.

```mermaid
flowchart TB
    subgraph Process["Tauri process (single OS process)"]
        subgraph Webview["WebView thread(s)"]
            UI["App.tsx<br/>React 19"]
        end
        subgraph MainThread["Tauri main thread"]
            Builder["lib.rs::run()<br/>Builder + invoke_handler"]
            State["AppState<br/>(managed)"]
        end
        subgraph AudioThread["Dedicated audio thread"]
            Loop["player.rs::audio_loop"]
            Sink["rodio Player + DeviceSink"]
        end
        subgraph AsyncRuntime["Tokio tasks (async commands)"]
            Dl["downloader.rs"]
            An["analyzer.rs (sync, inline)"]
        end
    end
    FS[("App-data dir<br/>settings/progress/audio/cache")]
    NET["everyayah.com"]
    DEV[["Audio device"]]

    UI -->|"invoke(cmd,args)"| Builder
    Builder --> State
    Builder --> Loop
    State --> Loop
    Loop --> Sink --> DEV
    Loop -->|"emit(event,payload)"| UI
    Builder --> Dl
    Builder --> An
    Dl --> NET
    Dl --> FS
    An --> FS
    State --> FS
```

## Module map (`src-tauri/src`)

| Module | Responsibility | Depends on |
|--------|----------------|-----------|
| `main.rs` | Platform entry; calls `muallim_echo_lib::run()` | `lib` |
| `lib.rs` | Registers plugins, builds `AppState`, wires 23 commands | all modules |
| `state.rs` | `AppState` (locks) + lazy player spawn + Quran text load | player, quran_data, storage, timeline |
| `error.rs` | `AppError` enum, `Serialize` to string, `AppResult<T>` | serde, thiserror |
| `storage.rs` | Path helpers, `load_json`/`save_json`, `Progress`, `Bookmark` | serde, dirs |
| `quran_data.rs` | `SURAHS[114]`, `QuranText` loader, `ayah_text`, `surah_info` | serde |
| `timeline.rs` | **Pure** `Settings`, `Cycle`, `build_cycles`, `silence_duration` | serde |
| `player.rs` | Audio thread, `Cmd` channel, `CycleSource`, event emission | rodio, timeline |
| `analyzer.rs` | Decode + RMS trim detection + hash cache | symphonia, sha2 |
| `downloader.rs` | URL/path scheme, retries, progress, prefetch | reqwest, tokio |
| `commands.rs` | All `#[tauri::command]` endpoints (the IPC contract) | everything |

## Thread & concurrency model

```mermaid
flowchart LR
    subgraph Threads
        M["Main / Tauri thread<br/>runs commands"]
        A["Audio thread<br/>audio_loop (one, persistent)"]
        T["Tokio worker(s)<br/>spawned download tasks"]
    end
    M -->|"mpsc::Sender<Cmd>"| A
    A -->|"AppHandle::emit"| M
    M -->|"tokio::spawn (prefetch)"| T
    M -.->|"await download_file"| T
```

Key design points (all verified in source):

- **One persistent audio thread.** `state::get_player` lazily spawns it once
  (`player::spawn_player`) and caches the `PlayerHandle` (an `mpsc::Sender`).
- **Commands are non-blocking.** Frontend `invoke` returns quickly; the heavy
  work (decode/analyze/download) happens off the UI path.
- **Shared state via locks.** `AppState` holds `RwLock` for settings / Quran text
  / trim params and a `Mutex<Option<PlayerHandle>>` for the player.
- **Events flow back** through `AppHandle::emit`, delivered to the WebView via
  `@tauri-apps/api/event::listen`.

## The IPC contract at a glance

19 commands are registered in `lib.rs`:

```
get_surahs, get_ayah_text, get_settings, set_settings,
play_range, pause, resume, stop,
get_progress, save_progress, get_bookmarks, add_bookmark,
download_surah, download_all, delete_audio, storage_size,
analyze_surah, calibrate_trim, get_trim
```

6 event names are emitted by the backend:

```
ayah_start, ayah_end, silence_start, playback_finished, player_error, download_progress
```

Full signatures and payloads: [06-commands-events.md](06-commands-events.md).

## End-to-end playback data flow

```mermaid
sequenceDiagram
    participant U as React UI
    participant C as commands.rs
    participant S as AppState
    participant A as Analyzer
    participant D as Downloader
    participant P as Player thread
    participant O as Audio device

    U->>C: invoke("play_range", {surah,from,to,...})
    C->>S: read settings + trim params
    C->>C: ayah_sequence() (+ prepend Basmala 1:1)
    loop each ayah
        C->>D: is_downloaded? else download_file()
        C->>A: get_trim() (cached by file hash)
        A-->>C: TrimResult(start,end,dur)
    end
    C->>C: timeline::build_cycles(durations, settings)
    C->>D: prefetch(next 3 ayahs)
    C->>P: send Cmd::PlayPlan{cycles, audio_paths, range_repeat, volume}
    P->>O: append CycleSource per cycle, play
    P-->>U: emit ayah_start (listen)
    P-->>U: emit ayah_end + silence_start (repeat)
    P-->>U: emit playback_finished (end)
```

## Why "no drift"

All cycles for a pass are **appended to the same `rodio::Player`**, and each
cycle is a single `CycleSource` that internally chains *trimmed audio → silence*.
Because the audio device pulls samples continuously from that one queue:

- there is **no `sleep`/`setTimeout` chain** to accumulate error;
- **pause/resume** freezes the whole queue (including the silent phase);
- the **mixer clock is the only clock**, so audio and silence stay in lock-step.

See [02-player-engine.md](02-player-engine.md) for the exact mechanics.