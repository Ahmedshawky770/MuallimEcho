# Muallim Echo - معلم

Quran memorization desktop app using Sheikh Mahmoud Khalil Al-Husary "Muallim" recitation with smart timing.

## Timing algorithm

For each ayah with speech duration D and settings `silent_gap_multiplier = m`
and `extra = E`:

1. Play ayah (D)
2. Silence for `m·D + E` (learner repeats)
3. Total per cycle = `D + m·D + E`

With the **default** `m = 0.5` this is `1.5·D + E`. (It equals `2D + E` only
when `m = 1.0`.) `E` is either a fixed number of seconds or a percentage of D
with a floor. Timing comes from the audio clock (one chained source per cycle
appended to a single player), so there is no drift and pause/resume stays exact.

## Build

```
npm install
npm run build
cd src-tauri
cargo build
```

Or `cargo tauri dev`.

## Data sources
- Audio: EveryAyah (Husary_Muallim_128kbps)
- Text: Tanzil Uthmani (attribution in About)
- Font: KFGQPC Uthmanic Hafs / Amiri Quran
## Structure

Full, code-accurate documentation with diagrams is in [docs/](docs/README.md):
overview, architecture, player engine, timeline math, analyzer, downloader,
commands/events, storage, frontend, i18n/fonts, build, testing, and known gaps.
