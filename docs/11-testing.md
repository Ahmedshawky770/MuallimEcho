# 11 — Testing

Two layers: **Rust unit/integration tests** (`#[cfg(test)]`) colocated with the
modules, and **frontend tests** with [vitest](https://vitest.dev) +
[Testing Library](https://testing-library.com) (jsdom).

```bash
# Rust
cd src-tauri
LIBRARY_PATH=/tmp/kilo/lib cargo test   # LIBRARY_PATH only needed on this host (ALSA)

# Frontend (pure logic + DOM component tests)
npm test
```

## Rust inventory (20 tests, verified)

### `timeline.rs` — 5 tests (the timing math)

| Test | Verifies |
|------|----------|
| `silence_default` | `silence(2.0) = 0.5·2 + 2 = 3.0` |
| `repeat_equals_ayah_by_default` | default settings make repeat == listen (`silence(d)=d`) |
| `percent_mode_floor` | percent mode with floor: `d=2→3`, `d=10→13` (multiplier 1.0) |
| `multiplier` | `multiplier=1.5`: `silence(2.0)=5.0` |
| `sequence` | `ayah_sequence` normalizes reversed ranges |

### `analyzer.rs` — 4 tests

| Test | Verifies |
|------|----------|
| `detect_trim_synthetic` | synthetic 0.5-amplitude burst → start ≤ 20, end ≥ 80, total = 100 |
| `cache_roundtrip` | `TrimCache` save→load preserves entries |
| `resolve_trim_override_wins` | manual override is returned before any audio analysis |
| `waveform_missing_file_is_flat` | `waveform()` returns a flat, correctly-sized vector for a missing file |

### `backup.rs` — 2 tests

| Test | Verifies |
|------|----------|
| `export_then_import_roundtrips` | a library exports to `.zip` and restores into a fresh dir (audio + registry + settings) |
| `import_rejects_wrong_schema` | a manifest with an unknown `schema` is rejected |

### `library.rs` — 3 tests

| Test | Verifies |
|------|----------|
| `parse_import_names` | `SSSSSAAAA.mp3` / `NNN.mp3` name parsing |
| `parse_timing_formats` | `ayahs` / `segments` / top-level array shapes |
| `audio_path_scopes_by_reciter` | builtin vs imported audio path scoping |

### `downloader.rs` — 2 tests

| Test | Verifies |
|------|----------|
| `url_pattern` | `url(2,255)=.../002255.mp3`, `url(1,1)=.../001001.mp3` |
| `audio_path_format` | `audio_path(1,1)` ends with `001/001.mp3` |

### `storage.rs` — 2 tests

| Test | Verifies |
|------|----------|
| `settings_roundtrip` | `Settings` save→load equality (temp dir) |
| `load_json_corrupt_is_backed_up` | corrupt JSON yields defaults **and** a `.corrupt` backup |

## Frontend inventory (vitest, 44 tests)

| File | Verifies |
|------|----------|
| `format.test.ts` | `clamp`, `parseNumberDraft` (empty/invalid → fallback), `formatBytes` |
| `i18n.test.ts` | ar/en key parity, translation lookup, no empty strings |
| `lib/quran.test.ts` | `norm`, `surahMatches`, `stripBasmala`, `mmss` |
| `NumberField.test.tsx` | renders value, commits on blur, clamps to max, empty → no commit |
| `components/NowBar.test.tsx` | phase label, current ayah, `MM:SS` clock, preparing counter, waveform + ayah markers |
| `components/TabBar.test.tsx` | active tab class, `onChange` payload |
| `components/Button.test.tsx` | rate-limit, cooldown, pending state, disabled |
| `components/Waveform.test.tsx` | bar count, played portion, empty input |
| `components/ConfirmDialog.test.tsx` | title/message, confirm/cancel, Escape |
| `components/ShortcutsDialog.test.tsx` | lists shortcuts, closes |
| `hooks/useKeyboardShortcuts.test.tsx` | Space/arrows/`?` mapping, ignores typing, disabled |
| `e2e/app.e2e.test.tsx` | **headless app E2E** — real `<App/>` + mocked IPC: boot, shortcuts, confirm dialog, mushaf, backup |

Component tests run under **jsdom** (`vitest.config.ts`) with
`@testing-library/react` + `@testing-library/jest-dom`. The headless app E2E
(`src/e2e/app.e2e.test.tsx`) needs no display/SDK and runs in the same suite.

## Coverage map

```mermaid
flowchart LR
    T[Modules] --> P[player.rs<br/>no unit tests]
    T --> C[commands.rs<br/>no unit tests]
    T --> TL[timeline.rs<br/>5 tests ✅]
    T --> A[analyzer.rs<br/>3 tests ✅]
    T --> D[downloader.rs<br/>2 tests ✅]
    T --> L[library.rs<br/>3 tests ✅]
    T --> S[storage.rs<br/>2 tests ✅]
    T --> Q[quran_data.rs<br/>no unit tests]
    T --> ST[state.rs<br/>no unit tests]
    T --> FE[Frontend<br/>logic + components ✅]
```

## What is *not* tested

- `player.rs` (audio thread / `CycleSource`) — requires a real audio device.
- `commands.rs` — thin wrappers over tested logic; covered end-to-end by the
  headless app E2E (`src/e2e/app.e2e.test.tsx`) and the native `tauri-driver` suite.
- `quran_data.rs` — data loading (validated indirectly at runtime).
- Native full-stack E2E (`npm run e2e`) — needs a built binary + display; the
  headless app E2E covers the same wiring without them.

The **timing math**, the **trim/calibration + data-safety** paths, and the
**pure text helpers + presentational components** — the most
correctness-sensitive parts — are the most thoroughly tested.