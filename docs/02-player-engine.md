# 02 — Player Engine (`player.rs`)

The player is the heart of Muallim Echo. It runs on a **dedicated OS thread**,
owns the audio output, and turns a stream of per-ayah descriptors into gapless
playback while emitting timing events back to the UI.

## Types

```rust
pub struct PlayerHandle { tx: Sender<EngineMsg> }   // cloneable handle

pub enum EngineMsg {
    Cmd(Cmd),
    Prepared(PreparedAyah),   // one ready ayah streamed by the prep task
}

pub enum Cmd {
    PlaySequence { range_repeat: u32 /* 0 = infinite */, volume: f32, generation: u64 },
    PrepDone { generation: u64 },
    Pause, Resume, Stop, Shutdown,
}

pub struct PreparedAyah {
    surah, ayah, path: PathBuf,
    speech_start_ms: u64, speech_dur_ms: u64,
    listen_ms: u64, silence_ms: u64,
    generation: u64,   // guards against a stale prep task leaking items
}

pub struct AyahEvent    { surah, ayah, phase: String, listen_ms, silence_ms }
pub struct SilenceEvent { surah, ayah, remaining_ms }
```

`PlayerHandle` is just a cloneable `Sender<EngineMsg>`; `send()` ignores errors
(fire-and-forget). Commands and `Prepared` items share **one FIFO channel**, so a
`PlaySequence` is always processed before the `Prepared` items it triggers.

## Thread lifecycle

```mermaid
flowchart TD
    Start([spawn_player]) --> Open{"DeviceSinkBuilder::open_default_sink()"}
    Open -->|Err| ErrEmit["emit player_error<br/>drain until channel closes"] --> End([thread exits])
    Open -->|Ok| Connect["rodio::Player::connect_new(mixer)"]
    Connect --> Recv{"rx.recv_timeout(50ms)"}
    Recv -->|PlaySequence| PS["reset state; set_volume; play()"]
    Recv -->|Prepared| PA["push if generation matches; append in order"]
    Recv -->|PrepDone| PD["mark all_prepared (same generation)"]
    Recv -->|Pause/Resume/Stop/Shutdown| C["handle"] --> Recv
    Recv -->|Timeout| Post["run_post: append, pass detection, guard"] --> Recv
    Recv -->|channel closed| End
```

The thread is created **once** (lazily by `state::get_player`) and lives for the
process lifetime; `Shutdown` (or channel close) is the only clean exit.

## Streaming & pass detection (`run_post`)

- Every loop iteration appends any not-yet-queued `Prepared` items (in order).
- A pass is counted only when the queue has been **continuously empty for ≥150 ms**
  (`empty_since`), so a transient `empty()` flicker between two sources is not a
  false end-of-pass.
- When `all_prepared` and the pass limit is reached → emit `playback_finished`.
- If nothing could be prepared (`all_prepared && prepared.is_empty()`) → finish
  instead of spinning.
- Wall-clock guard: only when the queue is **empty** and nothing has changed for
  120 s (preparation stalled / first download never arrived) → force-finish so the
  UI never hangs on "playing". A non-empty queue is actively playing, so a long
  ayah or silence gap is never cut short.

Notes:
- `range_repeat == 0` → infinite looping until `Stop`/`Shutdown` (exposed in the UI).
- Per-ayah audio is decoded each pass (no decode cache): the file is opened,
  `skip_duration(speech_start_ms)` then `take_duration(speech_dur_ms)`.
- The loop polls the command channel every ~50 ms, so Pause/Resume/Stop are
  responsive without a separate control thread.

## `CycleSource` — one ayah = audio then silence

`CycleSource<S>` implements both `Iterator<Item = Sample>` and `rodio::Source`.
It is a **state machine** over two inner sources:

```mermaid
stateDiagram-v2
    [*] --> Audio: first next() emits ayah_start(listen)
    Audio --> Audio: yield trimmed speech samples
    Audio --> Silence: audio exhausted -> emit silence_start
    Silence --> Silence: yield Zero samples (silence_duration)
    Silence --> [*]: silence exhausted -> None
```

`Source` trait plumbing:
- `channels()` / `sample_rate()` come from the decoded audio (captured at build).
- `current_span_len()` delegates to whichever inner source is active.
- `total_duration()` = audio + silence durations.
- `try_seek()` only supports seeking the audio portion.

## Events emitted (complete list)

| Event | When | Payload |
|-------|------|---------|
| `ayah_start` | cycle begins (listen phase) | `AyahEvent { phase:"listen", listen_ms, silence_ms }` |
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
> plays the descriptors it is given.