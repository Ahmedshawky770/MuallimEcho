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

## Rust inventory (17 tests, verified)

### `timeline.rs` — 5 tests (the timing math)

| Test | Verifies |
|------|----------|
| `silence_default` | `silence(2.0) = 0.5·2 + 2 = 3.0` |
| `repeat_equals_ayah_by_default` | default settings make repeat == listen (`silence(d)=d`) |
| `percent_mode_floor` | percent mode with floor: `d=2→3`, `d=10→13` (multiplier 1.0) |
| `multiplier` | `multiplier=1.5`: `silence(2.0)=5.0` |
| `sequence` | `ayah_sequence` normalizes reversed ranges |

### `analyzer.rs` — 3 tests

| Test | Verifies |
|------|----------|
| `detect_trim_synthetic` | synthetic 0.5-amplitude burst → start ≤ 20, end ≥ 80, total = 100 |
| `cache_roundtrip` | `TrimCache` save→load preserves entries |
| `resolve_trim_override_wins` | manual override is returned before any audio analysis |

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

## Frontend inventory (vitest, 23 tests)

| File | Verifies |
|------|----------|
| `format.test.ts` | `clamp`, `parseNumberDraft` (empty/invalid → fallback), `formatBytes` |
| `i18n.test.ts` | ar/en key parity, translation lookup, no empty strings |
| `lib/quran.test.ts` | `norm`, `surahMatches`, `stripBasmala`, `mmss` |
| `NumberField.test.tsx` | renders value, commits on blur, clamps to max, empty → no commit |
| `components/NowBar.test.tsx` | phase label, current ayah, `MM:SS` clock, preparing counter |
| `components/TabBar.test.tsx` | active tab class, `onChange` payload |

Component tests run under **jsdom** (`vitest.config.ts`) with
`@testing-library/react` + `@testing-library/jest-dom`.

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
- `commands.rs` — thin wrappers over tested logic; would need a Tauri harness.
- `quran_data.rs` — data loading (validated indirectly at runtime).
- End-to-end tests — component tests cover the presentational tree, but there is
  no full app E2E harness (which would need a built Tauri binary).

The **timing math**, the **trim/calibration + data-safety** paths, and the
**pure text helpers + presentational components** — the most
correctness-sensitive parts — are the most thoroughly tested.