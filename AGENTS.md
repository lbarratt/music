# Music production experiments

The goal is to shorten the path from a reference WAV to an editable Ableton Live Set. Measure the producer's time spent listening, correcting and setting up tools. Keep enough detail to repeat a useful result in a later session.

## Documentation index

- [docs/memories/live-beta.md](docs/memories/live-beta.md) covers the working Rust and TypeScript integration. Read before building the addon, starting Live, or running any SDK commands.
- [docs/memories/archie.md](docs/memories/archie.md) is the starting point when resuming Archie. It records project paths, the saved Set, timing measurements and remaining work.
- [docs/memories/bass-review.md](docs/memories/bass-review.md) records the first transcription, placement instructions and disputed notes. Read it before comparing MIDI or changing the bass line.
- [docs/memories/tooling.md](docs/memories/tooling.md) records design preferences, local plug-in findings and proposed integration tests. Read it before building tools or changing the studio setup.
- [README.md](README.md) gives a short introduction for new readers.
- [docs/first-experiment.md](docs/first-experiment.md) describes the workstation, the existing workflow and how to test MIDI cleanup on a short passage. Read it before requesting project files or comparing transcriptions.
- [docs/live-integration.md](docs/live-integration.md) compares Live APIs, audio capture and plug-in control. Read it before installing a bridge, designing tooling or changing a Set.

Use `docs/memories/` as the primary project memory across sessions. Record decisions, problems, observations, unresolved questions and useful next steps there. Distinguish measured results from proposals and listening judgments. Keep this index current when adding or moving Markdown files. Give each entry a relative link and explain when to read it.

## Working conventions

- Separate multiline expressions and statements with blank lines. Also leave a blank line between single-line statements unless they form a close logical group.
- Write reusable Rust library crates with thin CLI or optional desktop front ends. Use Bazel 9.4.0 with `rules_rs` as the primary Rust ruleset. Add other Bazel modules as needed.
- Keep source audio, Live Sets, sample libraries and generated renders outside Git by default. Use local files the user has provided or authorized for the experiment.
- Preserve original clips and settings. Test edits in a copy and keep an audible baseline for comparison.
- For transcription, preserve the raw result, provide an editable candidate and document disputed decisions. Keep local media and generated MIDI under the ignored `local/` directory when working in the repo.
