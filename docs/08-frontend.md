# 08 — Frontend (`src/`)

The frontend is a **single React page** (`App.tsx`) that drives the backend
through Tauri commands and renders state received via events. There is no router
and no state library — just React hooks.

## Files

| File | Role |
|------|------|
| `main.tsx` | Mounts `<App/>` in `StrictMode` |
| `App.tsx` | All UI + state + IPC wiring (~640 lines) |
| `App.css` | RTL-first styling, `@font-face`, light/dark tokens |
| `index.css` | Global reset / design tokens (from the Vite template) |
| `i18n.ts` | Arabic/English string table + `t(lang,key)` |

## Component state

```mermaid
flowchart LR
    subgraph State["useState"]
        Surahs["surahs: Surah[]"]
        Sel["surah, from, to"]
        Settings["settings: Settings|null"]
        Phase["phase: idle|preparing|listen|repeat|finished"]
        Current["current: {surah,ayah}|null"]
        Text["text, showText"]
        Lang["lang: ar|en"]
        Calib["calib + calibSurah/Ayah + trim + startMs/endMs"]
        Err["error"]
    end
```

## Effects

1. **Direction/lang** — sets `document.documentElement.lang` and `dir`
   (`rtl` for `ar`, else `ltr`).
2. **Initial load** — `invoke("get_surahs")` and `invoke("get_settings")`.
3. **Event listeners** (registered **once**; latest `showText`/`lang` read via
   refs so toggling them does not re-subscribe):
   - `ayah_start` → set `current`, `phase="listen"`, fetch ayah text.
   - `silence_start` → `phase="repeat"`, fetch ayah text.
   - `playback_finished` → `phase="finished"`.
   - `player_error` → set `error`.
   - Cleanup unsubscribes all listeners.
4. **Calibration load** — when `calib` is on, `invoke("get_trim", ...)` fills the
   start/end fields.

## UI structure

```mermaid
flowchart TB
    App --> Header["header: title (t)"]
    App --> Err["error banner (if error)"]
    App --> Controls["controls: surah select, from, to, Play/Pause/Resume/Stop, Calibrate, Lang"]
    App --> PhaseBox["phase: big label + current surah/ayah"]
    App --> Text["text: Uthmani ayah (Amiri)"]
    App --> SettingsBox["settings: extra, repeat, gap multiplier, basmala, showText"]
    App --> About["about: data-source note"]
    App -.calib.-> CalibScreen["calibration screen (separate return branch)"]
```

### Calibration screen

When `calib === true`, `App` returns an **entirely different** JSX tree: surah/
ayah inputs, `speech_start_ms` / `speech_end_ms` fields, the measured
`duration_ms`, and a **Save** button that calls `calibrate_trim`.

> Note: `calibrate_trim` writes `cache/trim_overrides.json`, which **is** read
> back by `analyzer::resolve_trim` (overrides take precedence over analysis), so
> calibration affects playback timing. See
> [12-known-gaps.md](12-known-gaps.md).

## Styling & RTL

- `App.css` uses **logical properties** (`margin-inline`, `padding-inline`,
  `border-inline`, `min-inline-size`) so the layout mirrors correctly under RTL.
- Two bundled fonts via `@font-face`:
  - **IBM Plex Sans Arabic** — UI text (`html`).
  - **Amiri** — Quranic text (`.text p`).
- Light/dark themes via `prefers-color-scheme` with CSS custom properties.
- `.dir-ltr` / `.tabular` utility classes are defined for isolated LTR runs and
  tabular numerals.

## Play flow (what happens on click)

```mermaid
sequenceDiagram
    participant U as User
    participant App
    participant Be as Backend
    U->>App: click Play
    App->>Be: invoke("play_range", {req:{surah,from,to,range_repeat:1,volume:1}})
    App->>App: setPhase("playing")
    Be-->>App: event ayah_start -> phase "listen", load text
    Be-->>App: event silence_start -> phase "repeat"
    Be-->>App: event playback_finished -> phase "finished"
```

The transport buttons map directly to commands:
`Pause→pause`, `Resume→resume`, `Stop→stop`. The language button toggles
`ar↔en`.