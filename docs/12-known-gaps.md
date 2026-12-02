# 12 — Known Gaps & Discrepancies

Verified against the source. This file tracks what was fixed and what genuinely
remains.

## Resolved

| # | Gap | Resolution |
|---|-----|-----------|
| 1 | README timing formula wrong | README now documents `1.5·D + extra` at the default multiplier |
| 2 | Calibration overrides never read | `analyzer::resolve_trim` applies overrides first; used by `get_trim` and `play_range` |
| 3 | next/prev/restart/jump were stubs | Removed backend stubs; transport implemented in `App.tsx` by re-issuing `play_range` |
| 4 | Bookmarks had no UI | Bookmarks section added to `App.tsx` |
| 5 | Hardcoded Arabic in EN mode | All UI strings (incl. calibration, about, ayah label) moved to `i18n.ts` |
| 6 | Declared-but-unused dependencies | Removed `anyhow`, `tracing*`, `futures-util`, `bytes`, `url`, `rusqlite`, and unused plugins |
| 7 | `load_json` swallowed corruption | Corrupt file is backed up to `<name>.corrupt` and a warning is logged |
| 8 | `try_seek` errors ignored | Playback now uses `skip_duration` (always works) instead of ignoring seek failures |
| 9 | No timeouts on network / sync download | `reqwest` client has connect + request timeouts; `play_range` download is bounded by `tokio::time::timeout` |
| 10 | Disk write per keystroke / `Number('')===0` | `NumberField` keeps a local draft, commits on blur/Enter, never emits `NaN` |
| 11 | No frontend / integration tests | `vitest` unit tests (`format`, `i18n`) + Rust integration tests (`resolve_trim`, corrupt backup) |
| 12 | CI build script invalid | Workflow now runs `npm test` + `npx tauri build` |
| 13 | Version mismatch | `package.json`, `tauri.conf.json`, `Cargo.toml` all `0.1.0` |
| 14 | No version control | Repository initialized with `.gitignore` |

## Remaining (real, low-risk)

| # | Gap | Impact | Area |
|---|-----|--------|------|
| A | Streak / repeat counters never updated | `Progress.ayahs_repeated_today`, `streak_days`, `last_active_date` are written as defaults only | commands |
| B | `ayah_end` event unused by UI | Emitted but not consumed (only `silence_start` drives the repeat phase) | frontend |
| C | Re-decode MP3 on every pass | Trim results are cached, decoded samples are not; CPU/IO on high repeat counts | player |
| D | No E2E / UI-component tests | Only pure-logic unit tests; no DOM/component or end-to-end coverage | tests |

## Summary

The app is now internally consistent: the IPC surface matches the docs, the
calibration and transport features actually work, data corruption is surfaced
instead of hidden, and the build/CI/version metadata are aligned.