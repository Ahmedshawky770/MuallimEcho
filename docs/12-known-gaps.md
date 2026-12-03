# 12 — Known Gaps & Discrepancies

Verified against the source. This file tracks what was fixed and what genuinely
remains.

## Resolved

| # | Gap | Resolution |
|---|-----|-----------|
| 1 | README timing formula wrong | README + docs/03 now document the real defaults (`m=1.0`, `E=0` → `2D`) |
| 2 | Calibration overrides never read | `analyzer::resolve_trim` applies overrides first; used by `get_trim` and `play_range` |
| 3 | next/prev/restart/jump were stubs | Implemented in `App.tsx` by re-issuing `play_range` |
| 4 | Bookmarks had no UI | Bookmarks section in `App.tsx` |
| 5 | Hardcoded Arabic in EN mode | All UI strings moved to `i18n.ts` |
| 6 | Declared-but-unused dependencies | Removed unused deps; this pass also dropped `sha2`/`hex` |
| 7 | `load_json` swallowed corruption | Corrupt file backed up to `<name>.corrupt` + warning |
| 8 | `try_seek` errors ignored | Playback uses `skip_duration` |
| 9 | No timeouts on network / sync download | Shared `reqwest` client with timeouts; prep bounded by `tokio::time::timeout` |
| 10 | Disk write per keystroke / `Number('')===0` | `NumberField` draft + commit on blur/Enter |
| 11 | No frontend / integration tests | `vitest` unit tests + Rust unit tests |
| 12 | CI build script invalid | Workflow runs `npm test` + `npx tauri build` |
| 13 | Version mismatch | `package.json`, `tauri.conf.json`, `Cargo.toml` all `0.1.0` |
| 14 | No version control | Repository initialized with `.gitignore` |
| 15 | Timed playback ignored `from`/`to` | `play_range` intersects the sequence with the timing map |
| 16 | `repeat_ayah` setting did nothing | Removed the dead setting + UI control |
| 17 | `make_id` collisions | Full nanos + process counter |
| 18 | Unbounded recursive import | `import_tree` capped by file count / bytes / depth, skips symlinks |
| 19 | `reciter_id` path traversal in delete | Ids validated as a single safe path component |
| 20 | Per-ayah `reciters.json` re-parse | `folder_for` resolves presets from the static table |
| 21 | New `reqwest` client per ayah | Single shared client |
| 22 | Blocking fs/decode on async runtime | Writes + analysis run via `spawn_blocking` |
| 23 | `download_all` aborted on first error | Failed ayahs/surahs are logged and skipped |
| 24 | Non-atomic JSON writes | `save_json` writes to a temp file then renames |
| 25 | `empty()` flicker false pass | Pass counted only after ≥150 ms of continuous empty |
| 26 | Dead code (`file_hash`, `write_wav_mono`, `AyahTextDto`, `SetVolume`, cycle plan, `Db`) | Removed |
| 27 | Docs drifted from code | README + docs/02,03,06,08 updated to match the source |
| 28 | CI never ran on push | Workflow triggers on `master`/`main`; Node 22 |

## Remaining (real, low-risk)

| # | Gap | Impact | Area |
|---|-----|--------|------|
| A | Full-file timed playback re-decodes from start per ayah | CPU/IO on very large surahs with high ayah counts | player |
| B | `ayah_end` event unused by UI | Emitted but not consumed (only `silence_start` drives the repeat phase) | frontend |
| C | No E2E / UI-component tests | Only pure-logic unit tests | tests |
| D | `SurahInfo` derives `Deserialize` with `&'static str` | Unused derive (never deserialized) | quran_data |

## Summary

The app is internally consistent: the IPC surface matches the docs, calibration
and transport work, data corruption is surfaced, the build/CI/version metadata
are aligned, and the security/performance footguns found in review are closed.