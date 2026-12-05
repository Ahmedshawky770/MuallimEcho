# 00 — Overview

## What it is

**Muallim Echo (معلم)** is a cross-platform desktop application for **Quran
memorization** built with **Tauri 2** (Rust backend + web frontend). It plays a
reciter's audio ayah-by-ayah and inserts a configurable silent gap after each
ayah so the learner can repeat (echo) the verse — hence "Echo".

- **Recitation source:** the "Muallim" set of Sheikh **Mahmoud Khalil Al-Husary**,
  streamed/downloaded from `everyayah.com` (`Husary_Muallim_128kbps`).
- **Text source:** Quran text in Uthmani script (Tanzil), bundled as a resource.
- **Core idea:** *timing is derived from the audio clock*, not from wall-clock
  timers, so playback never drifts and pause/resume is sample-exact.

## Feature set (as implemented)

| Capability | Status | Where |
|------------|--------|-------|
| Select a surah and ayah range, then play | ✅ | `App.tsx`, `commands::play_range` |
| Configurable silent gap (multiplier + extra) | ✅ | `timeline::silence_duration` |
| Optional Basmala before a surah | ✅ | `commands::play_range` (prepends 1:1) |
| Live ayah text display (Uthmani) | ✅ | `get_ayah_text` + `ayah_start` event |
| Arabic / English UI toggle + RTL/LTR | ✅ | `i18n.ts`, `App.tsx` |
| Auto-trim silence from audio (RMS) | ✅ | `analyzer.rs` |
| Manual trim calibration UI | ✅ overrides applied via `resolve_trim` | `calibrate_trim`, `analyzer::resolve_trim`, `App.tsx` |
| Download a surah / all surahs | ✅ | `downloader.rs`, `App.tsx` (download section) |
| Bookmarks | ✅ commands + UI | `commands::{get,add}_bookmark`, `App.tsx` |
| Storage size / delete audio | ✅ commands + UI | `storage_size`, `delete_audio`, `App.tsx` |
| Transport (prev / next / restart) | ✅ frontend re-issues `play_range` | `App.tsx` |

> ⚠️ / "gaps" are documented fully in [12-known-gaps.md](12-known-gaps.md).

## Technology stack

**Backend (Rust, `src-tauri/`)**

- **Tauri 2** — app shell, IPC, capabilities.
- **rodio 0.23** — audio output (mixer, decoder, `Source` trait).
- **symphonia 0.6** (`mp3`, `pcm`) — decoding for the trim analyzer.
- **reqwest 0.13** + **tokio 1** — async HTTP downloads.
- **serde / serde_json** — (de)serialization and JSON persistence.
- **thiserror 2** — error type.
- **dirs 6** — OS app-data directory resolution.
- Plugins: `tauri-plugin-log`, `tauri-plugin-dialog`.

**Frontend (TypeScript / React, `src/`)**

- **React 19** + **React DOM 19**.
- **@tauri-apps/api 2** — `invoke` (commands) and `listen` (events).
- **Vite 8** + `@vitejs/plugin-react` — dev server & bundler.
- **TypeScript ~7** — type checking; **Biome** — linting.

## Data sources & attribution

| Asset | Source | Notes |
|-------|--------|-------|
| Audio | `https://everyayah.com/data/Husary_Muallim_128kbps/SSSAAA.mp3` | 128 kbps MP3, per-ayah files |
| Quran text | `src-tauri/resources/quran_uthmani.json` (Tanzil Uthmani) | ~1.5 MB, 114 surahs |
| Fonts | `public/fonts/Amiri-Regular.ttf`, `IBMPlexSansArabic-Regular.ttf` | Served from `public/`, copied to `dist/` |

## Repository layout

```
MuallimEcho/
├── index.html                  # Vite entry HTML (lang=ar, dir=rtl)
├── package.json                # Frontend deps + scripts
├── vite.config.ts              # Vite config (react plugin)
├── tsconfig*.json              # TS project references (app + node)
├── biome.json                  # Biome (linter) config
├── public/                     # Static assets copied to dist (fonts, icons)
├── src/                        # Frontend
│   ├── main.tsx                # React root
│   ├── App.tsx                 # Thin orchestrator: state + IPC + screen switch
│   ├── types.ts                # Shared DTO/state types
│   ├── lib/quran.ts            # Pure text/time helpers (norm, stripBasmala, mmss)
│   ├── hooks/usePlaybackEvents.ts # Event subscriptions + elapsed ticker
│   ├── components/             # Presentational tree (MushafView, HomeView + panels, NowBar, TabBar, calibration screens)
│   ├── NumberField.tsx         # Commit-on-blur numeric input
│   ├── App.css                 # RTL-first styling + @font-face
│   ├── index.css               # Global tokens / reset
│   └── i18n.ts                 # ar/en string table + t()
├── src-tauri/                  # Backend
│   ├── Cargo.toml              # Rust crate manifest
│   ├── build.rs                # tauri_build::build()
│   ├── tauri.conf.json         # Tauri config (window, CSP, bundle, resources)
│   ├── .cargo/config.toml      # Linux linker + pkg-config path
│   ├── capabilities/default.json
│   ├── resources/
│   │   └── quran_uthmani.json  # Quran text
│   └── src/
│       ├── main.rs             # Entry -> lib::run()
│       ├── lib.rs              # App builder, plugins, invoke_handler
│       ├── state.rs            # AppState (shared, locks)
│       ├── error.rs            # AppError (thiserror) + Serialize
│       ├── storage.rs          # Paths + JSON persistence + Bookmark
│       ├── quran_data.rs       # 114 SurahInfo + Quran text loader
│       ├── timeline.rs         # Pure timing math + Settings
│       ├── player.rs           # Audio thread, CycleSource, events
│       ├── analyzer.rs         # Trim detection + cache
│       ├── downloader.rs       # HTTP download, retries, progress, prefetch
│       └── commands.rs         # All #[tauri::command] handlers
├── docs/                       # This documentation set
└── .github/workflows/build.yml # CI: build on 3 OSes
```

## License

MIT (per `Cargo.toml`). Author: Ahmed Shawky.