# 12 — Known Gaps & Discrepancies

Verified against the source. This file tracks what was fixed and what genuinely
remains.

## Resolved (earlier passes)

| # | Gap | Resolution |
|---|-----|-----------|
| 1 | README timing formula wrong | README + docs/03 document the real defaults (`m=1.0`, `E=0` → `2D`) |
| 2 | Calibration overrides never read | `analyzer::resolve_trim` applies overrides first |
| 3 | next/prev/restart/jump were stubs | Implemented in `App.tsx` by re-issuing `play_range` |
| 4 | Bookmarks had no UI | Bookmarks section in `App.tsx` |
| 5 | Hardcoded Arabic in EN mode | All UI strings moved to `i18n.ts` |
| 6 | Declared-but-unused dependencies | Removed unused deps (`sha2`/`hex`/plugins) |
| 7 | `load_json` swallowed corruption | Corrupt file backed up to `<name>.corrupt` + warning |
| 8 | `try_seek` errors ignored | Playback uses `skip_duration` |
| 9 | No timeouts on network / sync download | Shared `reqwest` client with timeouts |
| 10 | Disk write per keystroke / `Number('')===0` | `NumberField` draft + commit on blur/Enter |
| 11 | No frontend / integration tests | `vitest` unit tests + Rust unit tests |
| 12 | CI build script invalid | Workflow runs `npm test` + `npx tauri build` |
| 13 | Version mismatch | `package.json`, `tauri.conf.json`, `Cargo.toml` all `0.1.0` |
| 14 | No version control | Repository initialized with `.gitignore` |
| 15 | Timed playback ignored `from`/`to` | `play_range` intersects the sequence with the timing map |
| 16 | `repeat_ayah` setting did nothing | Removed the dead setting + UI control |
| 17 | `make_id` collisions | Full nanos + process counter |
| 18 | Unbounded recursive import | `import_tree` capped by file count / bytes / depth |
| 19 | `reciter_id` path traversal in delete | Ids validated as a single safe path component |
| 20 | Per-ayah `reciters.json` re-parse | `folder_for` resolves presets from the static table |
| 21 | New `reqwest` client per ayah | Single shared client |
| 22 | Blocking fs/decode on async runtime | Writes + analysis run via `spawn_blocking` |
| 23 | `download_all` aborted on first error | Failed ayahs/surahs are logged and skipped |
| 24 | Non-atomic JSON writes | `save_json` writes a temp file then renames |
| 25 | `empty()` flicker false pass | Pass counted only after ≥150 ms continuous empty |
| 26 | Dead code removal | Removed unused helpers/types |
| 27 | Docs drifted from code | README + docs updated to match the source |
| 28 | CI never ran on push | Workflow triggers on `master`/`main`; Node 22 |

## Resolved (this remediation pass)

| # | Gap | Resolution |
|---|-----|-----------|
| 29 | 120 s wall-clock guard cut long ayahs/silence | Guard now fires only when the queue is **empty** (`player.rs`) |
| 30 | Whole-surah decode loaded entire file into RAM | `analyze_file` is single-pass streaming (per-window RMS only) |
| 31 | Non-atomic download could leave a playable partial file | `try_download` writes a temp file then atomically renames |
| 32 | CI Ubuntu job lacked Tauri system libraries | Workflow installs `libwebkit2gtk-4.1-dev` et al. on Linux |
| 33 | Import merged into a same-named preset | `load()` persists user reciters only; presets stay read-only |
| 34 | `buf.plane(ch).unwrap()` panic on odd audio | Planes accessed with `map(...).unwrap_or(...)` |
| 35 | Dead progress/streak feature + `analyze_surah` | Removed commands, `Progress`, and `progress.json` |
| 36 | `delete_audio` left dangling reciters | Command prunes user reciters via `library::clear_imported` |
| 37 | `storage_size` walked the tree on the main thread | Runs via `spawn_blocking` |
| 38 | Dead events `playback_prepared` / `ayah_end` | Removed emissions and docs |
| 39 | `range_repeat`/`volume` unreachable from UI | Repeat count + volume controls added |
| 40 | StrictMode double-subscribe leak (dev) | `cancelled` guard in the listener effect |
| 41 | Leftover template `index.css` (#root width, #social) | Rewritten to a minimal base |
| 42 | Duplicate `resources/fonts` (unused) | Removed; fonts served from `public/fonts` |
| 43 | `save_timing` accepted invalid data | Validated + cleaned before persisting |
| 44 | `parse_timing_json` cloned arrays / unbounded | Borrows the array, caps at 2000 rows |
| 45 | `try_seek` seeked past audio into silence | Returns `NotSupported` beyond the spoken part |
| 46 | `@tauri-apps/cli` in runtime deps | Moved to `devDependencies` |

## Remaining (real, low-risk)

| # | Gap | Impact | Area |
|---|-----|--------|------|
| A | Full-file timed playback re-decodes from start per ayah | CPU/IO on very large surahs (memory is now O(1)) | player |
| D | Two `symphonia` versions build (rodio 0.5 + direct 0.6) | Benign build bloat; not safely removable without changing rodio | deps |
| E | Full-stack E2E needs a built binary + display | Headless app E2E runs in `npm test`; native suite via `npm run e2e` (`docs/13`) | tests |

## Resolved (feature pass)

| # | Gap | Resolution |
|---|-----|-----------|
| 65 | No waveform / ayah markers in the transport bar | `analyzer::waveform` + `waveform` command; `Waveform` component and ayah-marker strip in `NowBar` |
| 66 | No keyboard shortcuts | `useKeyboardShortcuts` (Space / ← / → / `?`) + `ShortcutsDialog` hint overlay, disabled while typing or in a dialog |
| 67 | `window.confirm` used for destructive actions | Styled `ConfirmDialog` (focus, Escape, backdrop, pending) replaces all three `window.confirm` calls |
| 68 | No E2E harness; CI lacked fmt/clippy | `e2e/` (tauri-driver + WebdriverIO) + `e2e`/`android` CI jobs; `lint` job runs `cargo fmt --check` + `clippy -D warnings` |
| 69 | No Android target | `bundle.android` config, `docs/14`, and an `android` CI job that builds the APK |
| 70 | No full-library backup/restore | `backup.rs` + `export_library`/`import_library` commands (zip-slip-safe, additive restore) + DataPanel UI |
| 71 | E2E/Android unrunnable without display/SDK | Headless app E2E (`src/e2e`, runs in `npm test`) + Docker Android build (`docker/android.Dockerfile`, `scripts/android-*.sh`) + `npm run android:check` (no SDK) |

## Resolved (latest remediation pass)

| # | Gap | Resolution |
|---|-----|-----------|
| 47 | `docs/10` referenced a non-existent `npm run tauri` script | Docs now use `npx tauri build` / `cargo tauri dev` |
| 48 | `extra_mode_percent`/`extra_percent`/`extra_min_floor` unreachable from UI | Percent-mode toggle + fields added to `App.tsx` + i18n |
| 49 | Volume change mid-playback had no effect | New `set_volume` command + `Cmd::SetVolume`, applied live |
| 50 | Whole-surah trim analysis failure finished silently | `prepare_full_and_stream` now emits `player_error` |
| 51 | Dead `Deserialize` derive on `SurahInfo` (`&'static str`) | Derive removed |
| 52 | `detect_trim` used one global peak for the threshold | Local ~100 ms rolling peak per window |
| 53 | No `LICENSE` file despite MIT declaration | `LICENSE` (MIT) added at repo root |
| 54 | Unused 218 KB `logo.png` tracked in git | Removed |
| 55 | New percent-mode behavior had no test | Added `percent_mode_disabled_uses_fixed_extra` + `percent_mode_floor_dominates_small_ayah` |

## Resolved (comprehensive refactor pass)

| # | Gap | Resolution |
|---|-----|-----------|
| 56 | `App.tsx` God component (820 lines, ~30 `useState`) | Split into `types.ts`, `lib/quran.ts`, `hooks/usePlaybackEvents.ts`, and `components/` (NowBar, TabBar, MushafView, HomeView + 5 panels, Trim/TimingCalibration). `App.tsx` is now a thin orchestrator |
| 57 | Triple duplication in `commands.rs` preparation paths | New `PrepStream` (send/throttle/finish/fail) + `listen_silence_ms` shared by `prepare_timed_and_stream` / `prepare_full_and_stream` / `prepare_and_stream` |
| 58 | `run_post` had 12 positional arguments | Bundled into `PlaybackState` struct; `run_post` now takes `&mut state` |
| 59 | No DOM/component tests | Added jsdom + Testing Library; 23 frontend tests (was 7) covering helpers + components |
| 60 | Frontend logic not unit-testable (entangled in the page) | Pure helpers moved to `lib/quran.ts` with dedicated tests |
| 61 | Dev "Couldn't find callback id" warnings on reload | `download_surah` / `download_all` now spawn-and-return and report via a `download_done` event, so no IPC callback is held open across a webview reload |
| 62 | Large imports held the IPC callback open | `add_reciter` / `import_surahs` now run on a blocking thread and report via an `import_done` event |
| 63 | `oxlint` native binding crashed (SIGILL) on this CPU | Replaced with **Biome** (`biome.json`), a pure linter that runs everywhere; `npm run lint` invokes it via node |
| 64 | Getting new recitations fully offline | Added `add_reciter_archive`: import a `.zip` audio pack (e.g. the per-reciter ZIP from everyayah.com) transferred via USB/SD; extraction is zip-slip-safe (`enclosed_name`) and runs on a blocking thread |

## Summary

The app is internally consistent: the IPC surface matches the docs, calibration
and transport work, data corruption is surfaced, the build/CI/version metadata
are aligned, and the security/performance footguns found in review are closed.