# Muallim Echo — Documentation Index

Comprehensive, code-accurate documentation for **Muallim Echo (معلم)**, a Tauri 2
desktop application for Quran memorization using the "Muallim" recitation of
Sheikh Mahmoud Khalil Al-Husary.

> Every statement in this documentation set is derived directly from the source
> tree at the time of writing. Where the code contradicts older prose (e.g. the
> timing formula), the **code is treated as the source of truth** and the
> discrepancy is called out explicitly.

## Reading order

| # | Document | What it covers |
|---|----------|----------------|
| 00 | [Overview](00-overview.md) | Purpose, features, tech stack, data sources, repository layout |
| 01 | [Architecture](01-architecture.md) | System structure, module map, process/thread model, data-flow diagrams |
| 02 | [Player Engine](02-player-engine.md) | Audio thread, `CycleSource`, command channel, event emission |
| 03 | [Timeline & Timing](03-timeline.md) | The cycle math, settings, worked examples, drift-free design |
| 04 | [Analyzer](04-analyzer.md) | Symphonia decode, RMS trim detection, caching |
| 05 | [Downloader](05-downloader.md) | URL scheme, retries, progress events, prefetch |
| 06 | [Commands & Events](06-commands-events.md) | Full Tauri command + event reference (contract) |
| 07 | [Storage](07-storage.md) | On-disk layout, JSON schemas, paths per OS |
| 08 | [Frontend](08-frontend.md) | React UI, state, event listeners, calibration screen |
| 09 | [i18n & Fonts](09-i18n-fonts.md) | Arabic/English strings, RTL, bundled fonts |
| 10 | [Build & Environment](10-build-environment.md) | Toolchain, build commands, CI, Cargo config, CSP |
| 11 | [Testing](11-testing.md) | Unit test inventory and what each verifies |
| 12 | [Known Gaps](12-known-gaps.md) | Resolved gaps + remaining limitations |
| 13 | [End-to-End Testing](13-e2e.md) | tauri-driver + WebdriverIO harness, CI job |
| 14 | [Android Build](14-android.md) | Generating the Android project, APK/AAB, CI |

## Quick diagram

```mermaid
flowchart LR
    UI["React UI<br/>src/App.tsx"] <-->|invoke / listen| CMD["Tauri Commands<br/>commands.rs"]
    CMD --> ST["AppState<br/>state.rs"]
    CMD --> TL["Timeline<br/>timeline.rs"]
    CMD --> AN["Analyzer<br/>analyzer.rs"]
    CMD --> DL["Downloader<br/>downloader.rs"]
    CMD --> PL["Player thread<br/>player.rs"]
    ST --> SR["Quran text<br/>quran_data.rs"]
    AN --> RD["rodio / symphonia"]
    DL --> NET["everyayah.com"]
    PL --> SINK["Audio device<br/>(rodio)"]
    PL -->|emit events| UI
    CMD --> FS["App-data dir<br/>storage.rs"]
```