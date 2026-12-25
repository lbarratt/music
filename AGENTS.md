# Music production experiments

The goal is to shorten the path from a reference WAV to an editable Ableton Live Set. Measure the producer's time spent listening, correcting and setting up tools. Keep enough detail to repeat a useful result in a later session.

## Documentation index

- [docs/memories/release-sweep.md](docs/memories/release-sweep.md) records the first automated Operator search, audition files and eighth-note brightness measurements. Read before tuning release or testing filter modulation and ducking.
- [docs/memories/patch-comparison.md](docs/memories/patch-comparison.md) explains the offline timbre metrics, the Sine and Saw 3 measurements, and their limits. Read before judging a patch or choosing a target for optimisation.
- [docs/memories/operator.md](docs/memories/operator.md) covers the reversible waveform experiment, safety checks and results. Read it before editing Operator through the SDK.
- [docs/operator-parameters.md](docs/operator-parameters.md) lists all 195 parameters observed on the capture instrument. Use it to look up names, ranges, values and choices before querying the current device.
- [docs/memories/unattended-capture.md](docs/memories/unattended-capture.md) covers the Max device and Rust CLI for recording Operator, comparing against a native bounce and restoring the transport. Read before running a capture or rebuilding the device.
- [docs/memories/live-beta.md](docs/memories/live-beta.md) covers the working Rust and TypeScript integration. Read before building the addon, starting Live, or running any SDK commands.
- [docs/memories/audio-capture.md](docs/memories/audio-capture.md) explains the Operator bounce, Rust CLI renders and alignment checks. Read before capturing a new patch or comparing it with the reference.
- [docs/memories/archie.md](docs/memories/archie.md) is the starting point when resuming Archie. It records project paths, the saved Set, timing measurements and remaining work.
- [docs/memories/bass-review.md](docs/memories/bass-review.md) records the first transcription, placement instructions and disputed notes. Read it before comparing MIDI or changing the bass line.
- [docs/memories/tooling.md](docs/memories/tooling.md) records design preferences, local plug-in findings and proposed integration tests. Read it before building tools or changing the studio setup.
- [README.md](README.md) gives a short introduction for new readers.
- [docs/first-experiment.md](docs/first-experiment.md) describes the workstation, the existing workflow and how to test MIDI cleanup on a short passage. Read it before requesting project files or comparing transcriptions.
- [docs/live-integration.md](docs/live-integration.md) compares Live APIs, audio capture and plug-in control. Read it before installing a bridge, designing tooling or changing a Set.

Use `docs/memories/` as the primary project memory across sessions. Record decisions, problems, observations, unresolved questions and useful next steps there. Distinguish measured results from proposals and listening judgments. Keep this index current when adding or moving Markdown files. Give each entry a relative link and explain when to read it.

## Working conventions

- Separate multiline expressions and statements with blank lines. Also leave a blank line between single-line statements unless they form a close logical group.
- Always leave a blank line before a control-flow keyword such as `return`, `throw`, `break` or `continue` when another statement precedes it in the same block.
- Write reusable Rust library crates with thin CLI or optional desktop front ends. Use Bazel 9.4.0 with `rules_rs` as the primary Rust ruleset. Add other Bazel modules as needed.
- Use `clap` for CLI parsing, generated help and typed subcommands.
- Keep source audio, Live Sets, sample libraries and generated renders outside Git by default. Use local files the user has provided or authorized for the experiment.
- Preserve original clips and settings. Test edits in a copy and keep an audible baseline for comparison.
- For transcription, preserve the raw result, provide an editable candidate and document disputed decisions. Keep local media and generated MIDI under the ignored `local/` directory when working in the repo.
