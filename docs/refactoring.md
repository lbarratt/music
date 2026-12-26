# Library boundaries and regression checks

Use [the command guide](commands.md) for current workflows. This page records responsibilities and verification steps. Keep [Light +18](memories/serum/pulse-light.md) fixed while validating tooling changes.

## Reuse what exists

| Need | Start here | Boundary |
| --- | --- | --- |
| Fit multiple controls | [music_optimise](../crates/optimise/src/lib.rs) and [scoring](../crates/timbre/src/fit.rs) | Pure bounded search and cached audio metrics. The [workflow](../crates/live/src/optimise.rs) resolves controls, renders, validates and saves results |
| Read or replace an existing VST3 instance | [music_live_set](../crates/live-set/src/lib.rs) | Saved Live XML, scoped device selection, verified copy |
| Move state between a Set, a preset and a host | [music_vst3](../crates/vst3/src/lib.rs) | Class identity and opaque VST3 streams |
| Change Serum wavetables or oscillator routing | [music_offline](../crates/offline/src/patch.rs) | Version-specific Serum state, separate from the [AU host](../crates/offline/src/unit.rs) |
| Stage or repeat a performance | [music_performance](../crates/performance/src/lib.rs) | Config-relative paths, Arrangement range, clip-relative schedule, shared rate, block size and preroll |
| Read and write audio | [music_audio](../crates/audio/src/lib.rs) | PCM24 and float32 stereo WAV, mono conversion and little-endian raw PCM |
| Render a VST3 | [music_vst3_host](../crates/vst3-host/src/lib.rs) | macOS bundle, class selection, COM callbacks, events and snapshots. The [workflow](../crates/live/src/render.rs) owns I/O and comparison |
| Inspect and edit VST3 parameters | [Controller metadata and edits](../crates/vst3-host/src/parameters.rs) and [processor queues](../crates/vst3-host/src/queue.rs) | The host owns IDs, normalized values, validation and delivery. The [probe workflow](../crates/live/src/probe.rs) selects test points and measures state and audio recall |
| Decode MIDI or verify host timing | [music_clip](../crates/clip/src/lib.rs) and [beats](../crates/clip/src/beats.rs) | PPQ, note boundaries, velocities and readback |
| Compare sound and refine trials | [music_timbre](../crates/timbre/src/lib.rs) and [search](../crates/timbre/src/search.rs) | Audio arrays, scores, trial history and proposed parameter values |
| Compose the Archie workflow | [music_live](../crates/live/src/lib.rs) and [lab](../crates/live/src/lab.rs) | Project inputs, placement checks, shared Operator settings, capture and reports |
| Talk to Live | [Node-API](../crates/addon/src/lib.rs) and [SDK bridge](../extension/src/extension.ts) | Rust owns the decoded performance. TypeScript handles SDK objects, transactions, callbacks, readback and restoration |

Keep the Rust API usable with caller-provided inputs. Put a new knob in a reusable crate when it has a well-defined meaning outside the current experiment. Put references to selected takes, lab names and human listening choices in the workflow. A future desktop UI can call the same Rust types as the CLI.

## Regression checks by workflow

1. [Performance inputs](performances.md) feed the Serum patch editor, AU sweeps, VST3 renderer, batch jobs, scoring and pitch analysis. Recheck all 38 MIDI events when changing the clock. Pulse and Operator differ only in velocity. The historical Operator capture and fit commands retain their original inputs.
2. [Audio I/O](../crates/audio/src/lib.rs) checks channel order, sample rates, finite samples, signed PCM, exact float round trips and exclusive output creation. Alignment belongs in [comparison](../crates/live/src/comparison.rs).
3. [Experiment orchestration](../crates/live/src/timbre.rs) separates analysis, envelopes, articulation, waveforms and layers. Use [the archived cases](memories/performance-replay.md) to check WAVs and report fields. The CLI accepts grouped commands only.
4. [Rust planning](../crates/live/src/audition.rs) selects the outgoing and incoming tracks. The [SDK bridge](../extension/src/audition.mts) validates object identity, applies a single transaction and checks readback. Exercise stale tracks, duplicate names, failed writes, rollback, host acknowledgement and repeat requests in the Node suite.
5. [Two-instrument recall](memories/performance-replay.md) checks processor and controller bytes independently of audio differences. Never infer deterministic audio from a matching preset or infer a bad patch from changed state bytes alone.

Keep generated fixtures under `local/`. Run the [standard tests](../README.md), then the [optional local tests](performances.md#verify-local-fixtures) when those assets are present. See [Beta setup](memories/live-beta.md) to type-check, rebuild and test the addon and SDK bridge together.
