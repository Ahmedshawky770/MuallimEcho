# 08 — Frontend (`src/`)

The frontend is a **single React page** composed of small, focused components.
`App.tsx` is a thin orchestrator: it owns state, wires IPC, and renders the
active screen. There is no router and no state library — just React hooks.

## Files

| File | Role |
|------|------|
| `main.tsx` | Mounts `<App/>` in `StrictMode` |
| `App.tsx` | State + IPC wiring + screen switch (thin, ~430 lines) |
| `types.ts` | Shared DTO/state types (Surah, Settings, Timing, …) |
| `lib/quran.ts` | Pure helpers: `norm`, `surahMatches`, `stripBasmala`, `mmss` |
| `hooks/usePlaybackEvents.ts` | Event subscriptions + elapsed ticker |
| `components/` | Presentational tree (see below) |
| `App.css` | RTL-first styling, `@font-face`, light/dark tokens |
| `index.css` | Global reset / design tokens |
| `i18n.ts` | Arabic/English string table + `t(lang,key)` |
| `NumberField.tsx` | Numeric input that commits on blur / Enter |

## Component tree

```mermaid
flowchart TB
    App --> Header["header: title (t)"]
    App --> Err["error banner (if error)"]
    App --> Content["main.content"]
    Content --> Mushaf["MushafView (mushaf tab)"]
    Content --> Home["HomeView (home tab)"]
    Home --> Controls["ControlsPanel"]
    Home --> Settings["SettingsPanel"]
    Home --> Library["LibraryPanel"]
    Home --> Data["DataPanel (download + storage)"]
    Home --> Bookmarks["BookmarksPanel"]
    Home --> About["about section"]
    App --> NowBar["NowBar (phase + timeline)"]
    App --> NowText["nowtext (Uthmani ayah)"]
    App --> TabBar["TabBar (bottom nav)"]
    App -.timingCalib.-> TimingCal["TimingCalibration screen"]
    App -.calib.-> TrimCal["TrimCalibration screen"]
```

## State ownership

`App` owns all `useState`. The playback-related state (`phase`, `elapsed`,
`totalMs`, `prep`, `current`, `text`) lives inside
`hooks/usePlaybackEvents.ts`, which returns it plus `markPreparing()` and
`reset()` controls. Components are pure: they receive props and emit callbacks.

## Effects (in `App`)

1. **Direction/lang** — sets `document.documentElement.lang` and `dir`
   (`rtl` for `ar`, else `ltr`).
2. **Initial load** — `get_surahs`, `get_settings`, `get_bookmarks`,
   `get_reciters`.
3. **Downloads** — `get_downloaded_surahs` when the reciter changes.
4. **Mushaf text** — `get_surah_ayahs` when the mushaf tab opens.
5. **Auto-scroll** — scrolls the active ayah into view during playback.
6. **Calibration loads** — `get_trim` / `get_timing` when a calibration screen
   is open.

## Effects (in `usePlaybackEvents`)

- **Event listeners** (registered **once**; latest `showText`/`lang`/callbacks
  read via refs so toggling them does not re-subscribe):
  - `ayah_start` → set `current`, `phase="listen"`, fetch ayah text.
  - `silence_start` → `phase="repeat"`, fetch ayah text.
  - `playback_preparing` → set `prep` counter.
  - `playback_finished` → `phase="finished"`.
  - `player_error` → `setError`.
  - `download_progress` → `setDownloadStatus`.
  - Cleanup unsubscribes all listeners (StrictMode-safe).
- **Elapsed ticker** — a 200 ms interval updates `elapsed` from the audio-clock
  start timestamp.

## Calibration screens

When `calib` / `timingCalib` is true, `App` returns a dedicated screen
component (`TrimCalibration` / `TimingCalibration`) instead of the main tree.

> Note: `calibrate_trim` writes `cache/trim_overrides.json`, which **is** read
> back by `analyzer::resolve_trim` (overrides take precedence over analysis), so
> calibration affects playback timing. See
> [12-known-gaps.md](12-known-gaps.md).

## Styling & RTL

- `App.css` uses **logical properties** (`margin-inline`, `padding-inline`,
  `border-inline`, `min-inline-size`) so the layout mirrors correctly under RTL.
- Two bundled fonts via `@font-face`:
  - **IBM Plex Sans Arabic** — UI text (`html`).
  - **Amiri** — Quranic text (`.ayah-text`, `.basmala`, `.nowtext`).
- Light/dark themes via `prefers-color-scheme` with CSS custom properties.

## Play flow (what happens on click)

```mermaid
sequenceDiagram
    participant U as User
    participant App
    participant Be as Backend
    U->>App: click Play
    App->>App: markPreparing()
    App->>Be: invoke("play_range", {req:{surah,from,to,range_repeat,volume,reciter_id}})
    Be-->>App: event ayah_start -> phase "listen", load text
    Be-->>App: event silence_start -> phase "repeat"
    Be-->>App: event playback_finished -> phase "finished"
```

The transport buttons map directly to commands:
`Pause→pause`, `Resume→resume`, `Stop→stop`. The language button toggles
`ar↔en`.