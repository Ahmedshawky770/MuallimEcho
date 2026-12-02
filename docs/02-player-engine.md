# 02 — Player Engine (`player.rs`)

The player is the heart of Muallim Echo. It runs on a **dedicated OS thread**,
owns the audio output, and turns a *plan* of cycles into gapless playback while
emitting timing events back to the UI.

## Types

```rust
pub struct PlayerHandle { tx: Sender<Cmd> }          // cloneable handle

pub enum Cmd {
    PlayPlan { cycles: Vec<Cycle>,
               audio_paths: Vec<(u16,u16,PathBuf,u64,u64)>, // surah,ayah,path,start_ms,dur_ms
               range_repeat: u32,   // 0 = infinite
               volume: f32 },
    Pause, Resume, Stop, SetVolume(f32), Shutdown,
}

pub struct AyahEvent    { surah, ayah, phase: String, listen_ms, silence_ms }
pub struct SilenceEvent { surah, ayah, remaining_ms }
```

`PlayerHandle` is just a `Sender<Cmd>`; `send()` ignores errors (fire-and-forget).

## Thread lifecycle

```mermaid
flowchart TD
    Start([spawn_player]) --> Open{"DeviceSinkBuilder::open_default_sink()"}
    Open -->|Err| ErrEmit["emit player_error<br/>drain until Shutdown"] --> End([thread exits])
    Open -->|Ok| Connect["rodio::Player::connect_new(mixer)"]
    Connect --> Recv{"rx.recv()"}
    Recv -->|PlayPlan| Plan["handle PlayPlan"]
    Recv -->|Pause| P["player.pause()"] --> Recv
    Recv -->|Resume| R["player.play()"] --> Recv
    Recv -->|Stop| St["stopped=true; player.stop()"] --> Recv
    Recv -->|SetVolume v| V["player.set_volume(v)"] --> Recv
    Recv -->|Shutdown| End
    Recv -->|channel closed| End
```

The thread is created **once** (lazily by `state::get_player`) and lives for the
process lifetime; `Shutdown` is the only clean exit.

## The `PlayPlan` handler

```mermaid
flowchart TD
    A[PlayPlan] --> B["stopped=false; set_volume; play()"]
    B --> C{"range_repeat==0 ?"}
    C -->|yes| D["passes=None (infinite)"]
    C -->|no| E["passes=Some(n)"]
    D --> F{"stopped? pass_count>=n?"}
    E --> F
    F -->|yes| Emit["emit playback_finished (if not stopped)"]
    F -->|no| G["for each cycle: find audio_path"]
    G --> H["open+decode file<br/>try_seek(start) take_duration(dur)"]
    H --> I["build CycleSource(audio+silence)<br/>append to player"]
    I --> J{"all cycles appended?"}
    J -->|no| G
    J -->|yes| K["pass_count++"]
    K --> L{"player.empty() && !stopped?"}
    L -->|yes| M["drain rx.try_recv():<br/>Pause/Resume/Stop/Volume/Shutdown"]
    M --> L
    L -->|no| F
```

Notes:
- `range_repeat == 0` → infinite looping until `Stop`/`Shutdown`.
- Per-cycle audio is decoded **each pass** (no decode cache); the file is opened,
  seeked to `speech_start_ms`, and truncated to `speech_dur_ms`.
- Between passes and during playback the loop polls the command channel every
  ~50 ms, so Pause/Resume/Stop are responsive without a separate control thread.

## `CycleSource` — one ayah = audio then silence

`CycleSource<S>` implements both `Iterator<Item = Sample>` and `rodio::Source`.
It is a **state machine** over two inner sources:

```mermaid
stateDiagram-v2
    [*] --> Audio: first next() emits ayah_start(listen)
    Audio --> Audio: yield trimmed speech samples
    Audio --> Silence: audio exhausted -> emit ayah_end + silence_start
    Silence --> Silence: yield Zero samples (silence_duration)
    Silence --> [*]: silence exhausted -> None
```

Emission points (verified against `next()`):

| Transition | Event(s) emitted | Payload phase |
|-----------|------------------|---------------|
| first `next()` | `ayah_start` | `"listen"` |
| audio → silence | `ayah_end` **and** `silence_start` | `"repeat"` / `remaining_ms` |
| silence exhausted | *(none)* | — |

`Source` trait plumbing:
- `channels()` / `sample_rate()` come from the decoded audio (captured at build).
- `current_span_len()` delegates to whichever inner source is active.
- `total_duration()` = audio + silence durations.
- `try_seek()` only supports seeking the audio portion.

## Events emitted (complete list)

| Event | When | Payload |
|-------|------|---------|
| `ayah_start` | cycle begins (listen phase) | `AyahEvent { phase:"listen", listen_ms, silence_ms }` |
| `ayah_end` | speech finished | `AyahEvent { phase:"repeat", ... }` |
| `silence_start` | silence begins | `SilenceEvent { remaining_ms }` |
| `playback_finished` | whole plan completed (not stopped) | `()` |
| `player_error` | no audio device at startup | `String` |

## Pause / Resume / Stop semantics

Because playback is a single queue on one `rodio::Player`:

- **Pause** → `player.pause()`: the mixer stops pulling; the silent gap freezes too.
- **Resume** → `player.play()`: continues from the exact sample.
- **Stop** → sets `stopped=true` and `player.stop()`: clears the queue; the outer
  loop then exits without emitting `playback_finished`.

> Transport (previous / next / restart ayah) is implemented in the frontend by
> re-issuing `play_range` with an adjusted ayah range; the engine itself only
> plays the plan it is given.