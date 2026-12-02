# 03 — Timeline & Timing (`timeline.rs`)

`timeline.rs` is **pure** — no I/O, no audio — which makes the timing math fully
unit-testable. It converts per-ayah speech durations + user settings into a flat
list of `Cycle`s that the player executes.

## Types

```rust
pub struct Settings {
    pub extra_seconds: f64,          // default 2.0
    pub extra_mode_percent: bool,    // default false
    pub extra_percent: f64,          // default 0.3
    pub extra_min_floor: f64,        // default 1.0
    pub repeat_ayah: u32,            // default 1
    pub silent_gap_multiplier: f64,  // default 0.5
    pub play_basmala: bool,          // default true
}

pub struct AyahDuration { surah: u16, ayah: u16, d_seconds: f64 }
pub struct Cycle { surah, ayah, listen_duration: f64, silence_duration: f64, repeat_index: u32 }
```

## The formulas (exact)

**Silence gap** for an ayah of speech duration `D`:

```
extra   = extra_mode_percent ? max(D * extra_percent, extra_min_floor)
                             : extra_seconds
silence = silent_gap_multiplier * D + extra
```

**Cycle duration** (one listen + one gap):

```
cycle = listen_duration + silence_duration = D + silence
```

**Total scheduled time** = Σ cycle durations over all cycles.

> ⚠️ **Correctness note.** The project README says *"Total per cycle = 2D +
> EXTRA"*. That is only true when `silent_gap_multiplier == 1.0`. With the
> **actual default of `0.5`**, the real default is:
>
> `cycle = D + (0.5·D + extra) = 1.5·D + extra`
>
> This documentation follows the code.

## `build_cycles`

```mermaid
flowchart TD
    A[build_cycles durations, settings] --> B["repeat = max(repeat_ayah,1)"]
    B --> C{"for each AyahDuration"}
    C --> D{"for r in 0..repeat"}
    D --> E["push Cycle{ listen=D, silence=silence_duration(D), repeat_index=r }"]
    E --> D
    D --> C
    C --> F([Vec<Cycle>])
```

So `repeat_ayah = N` produces **N cycles per ayah**, each with the same durations
but an incrementing `repeat_index` (0-based).

## Worked examples (from the unit tests)

Using defaults (`multiplier=0.5`, `extra=2.0`):

| D (s) | silence = 0.5·D + 2 | cycle = D + silence |
|-------|--------------------|---------------------|
| 2.0 | 3.0 | 5.0 |
| 2.5 | 3.25 | 5.75 |
| 4.0 | 4.0 | 8.0 |

Percent mode (`extra_mode_percent=true`, `percent=0.3`, `floor=1.0`,
`multiplier=1.0`):

| D | extra = max(0.3·D, 1.0) | silence = 1.0·D + extra |
|---|-------------------------|--------------------------|
| 2 | 1.0 (0.6 floored) | 3.0 |
| 10 | 3.0 | 13.0 |

Ten 2.5 s ayahs at defaults → `10 × 5.75 = 57.5 s`.

## `ayah_sequence`

```rust
pub fn ayah_sequence(surah, from, to) -> Vec<(u16,u16)>
```

Returns the inclusive range, **normalized** so order doesn't matter:
`ayah_sequence(2,5,3)` and `ayah_sequence(2,3,5)` both yield `[(2,3),(2,4),(2,5)]`.

## Where the plan is consumed

`commands::play_range` builds `durations` (from analyzer output) and `settings`,
then calls `build_cycles`. The resulting `Vec<Cycle>` plus the parallel
`audio_paths` slice are shipped to the player inside `Cmd::PlayPlan`. The player
never recomputes timing — it just plays what the plan says.

## Design rationale

- **Pure core** → deterministic, testable, no hidden clock.
- **Single multiplier + extra** → two knobs cover "proportional" and "fixed"
  gap styles, with a floor so short ayahs still get a usable pause.
- **Timing from samples** → the silence is literally `Zero` samples appended to
  the audio queue, so the *device clock* governs both; no timer drift.