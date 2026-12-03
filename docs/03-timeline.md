# 03 — Timeline & Timing (`timeline.rs`)

`timeline.rs` is **pure** — no I/O, no audio — which makes the timing math fully
unit-testable. It exposes the settings type, the silence-gap formula, and the
inclusive ayah-range helper. The player does **not** build a separate plan: it
receives one `PreparedAyah` descriptor per ayah (speech start/duration + silence)
and chains them, so the device clock governs both speech and gap (no drift).

## Types

```rust
pub struct Settings {
    pub extra_seconds: f64,          // default 0.0
    pub extra_mode_percent: bool,    // default false
    pub extra_percent: f64,          // default 0.3
    pub extra_min_floor: f64,        // default 1.0
    pub silent_gap_multiplier: f64,  // default 1.0
    pub play_basmala: bool,          // default true
}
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

> **Defaults.** With the actual defaults (`multiplier = 1.0`, `extra = 0`) the
> cycle is `D + 1.0·D + 0 = 2·D`. The README and this document follow the code.

## Worked examples (from the unit tests)

Using `multiplier=0.5`, `extra=2.0`:

| D (s) | silence = 0.5·D + 2 | cycle = D + silence |
|-------|--------------------|---------------------|
| 2.0 | 3.0 | 5.0 |

Percent mode (`extra_mode_percent=true`, `percent=0.3`, `floor=1.0`,
`multiplier=1.0`):

| D | extra = max(0.3·D, 1.0) | silence = 1.0·D + extra |
|---|-------------------------|--------------------------|
| 2 | 1.0 (0.6 floored) | 3.0 |
| 10 | 3.0 | 13.0 |

## `ayah_sequence`

```rust
pub fn ayah_sequence(surah, from, to) -> Vec<(u16,u16)>
```

Returns the inclusive range, **normalized** so order doesn't matter:
`ayah_sequence(2,5,3)` and `ayah_sequence(2,3,5)` both yield `[(2,3),(2,4),(2,5)]`.

## Where the plan is consumed

`commands::play_range` builds the ayah sequence (plus optional basmala), resolves
a trim per ayah (download + analysis), and streams a `PreparedAyah` per ayah to
the player over the engine channel. The player never recomputes timing — it just
plays each descriptor (trimmed speech + `Zero` silence).

## Design rationale

- **Pure core** → deterministic, testable, no hidden clock.
- **Single multiplier + extra** → two knobs cover "proportional" and "fixed"
  gap styles, with a floor so short ayahs still get a usable pause.
- **Timing from samples** → the silence is literally `Zero` samples appended to
  the audio queue, so the *device clock* governs both; no timer drift.