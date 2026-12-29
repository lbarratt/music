# Music production experiments

The goal is to shorten the path from a reference WAV to an editable Ableton Live Set. Measure the producer's time spent listening, correcting and setting up tools. Keep enough detail to repeat a useful result in a later session.

## Read as needed

- [README.md](README.md) introduces the project and CLI. See [docs/commands.md](docs/commands.md) for specific experiments.
- [docs/memories/README.md](docs/memories/README.md) is the starting point for Archie, the current bass, earlier experiments and studio decisions.
- [docs/performances.md](docs/performances.md) covers reusable MIDI and reference inputs, VST3 rendering, recall and batch comparisons.
- [docs/bridge.md](docs/bridge.md) covers the browser VST3 host, live controls, automation, the TypeScript client and studio tests.
- [docs/live-set.md](docs/live-set.md) covers offline VST3 state replacement in a new Set copy.
- [docs/live-integration.md](docs/live-integration.md) compares Live interfaces. Read [the Beta setup](docs/memories/live-beta.md) before running SDK commands or building the addon.
- [docs/first-experiment.md](docs/first-experiment.md) explains the workstation and transcription benchmark.
- [docs/refactoring.md](docs/refactoring.md) maps the Rust libraries to workflows and their regression checks.

Keep project memory in `docs/memories/`. Link each new note from the relevant topic index with a brief reason to read it. Keep the root index short. Record decisions, problems, lessons and open questions. Distinguish measurements, listening judgments and proposals.

## Design

- Build composable Rust libraries for data formats, analysis, validation and editing decisions. Pass inputs explicitly. Keep track names, patch choices and experiment settings in the calling workflow.
- Keep TypeScript thin. Use it for Live SDK objects, transactions and callbacks. Expose Rust logic to Live through Node-API. Call the same libraries directly from the CLI and any future desktop app. See [tooling decisions](docs/memories/tooling.md) before extending the architecture.

## Working conventions

- Separate multiline expressions and statements with blank lines. Also leave a blank line between single-line statements unless they form a close logical group.
- Always leave a blank line before a control-flow keyword such as `return`, `throw`, `break` or `continue` when another statement precedes it in the same block.
- In TypeScript, always brace `if` and `else` blocks. Prefer early returns and `const` over mutable `let` bindings.
- Use Bazel 9.4.0 with `rules_rs` as the primary Rust ruleset. Add other Bazel modules as needed.
- Keep the CLI thin. Use `clap` for parsing, generated help and typed subcommands.
- Keep source audio, Live Sets, sample libraries and generated renders outside Git by default. Use local files the user has provided or authorized for the experiment.
- Preserve original clips and settings. Test edits in a copy and keep an audible baseline for comparison.
- For transcription, preserve the raw result, provide an editable candidate and document disputed decisions. Keep local media and generated MIDI under the ignored `local/` directory when working in the repo.
