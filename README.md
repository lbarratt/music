# Music production experiments

This workspace turns audio, MIDI and listening decisions into editable Ableton Live Sets. [Project memory](docs/memories/README.md) records the current Archie bass patch, earlier experiments and the reasons for each choice.

## Run the CLI

Use Bazel 9.4.0 from the repository root. `bazel run //:music` prints the command groups. Put CLI arguments after `--`. Paths on the command line resolve from the workspace root. The CLI, Cargo binary and Bazel target are all named `music`. Existing Archie files and Set names stay in place.

```sh
bazel run //:music
bazel run //:music -- synth parameters performances/light18.json --filter Fine
```

If Bazel is missing from your shell on this Mac, substitute `local/tools/bazel-9.4.0-darwin-arm64` for `bazel`. For instance, `local/tools/bazel-9.4.0-darwin-arm64 run //:music` shows the same help. The [parameter guide](docs/performances.md#inspect-and-edit-vst3-controls) covers the offline Serum 2 check and its local inputs.

| Command group | Purpose |
| --- | --- |
| [set](docs/live-set.md) | Inspect a saved Set, extract VST3 state or replace a patch in a new copy |
| [live](docs/memories/live-beta.md) | Work with clips and render tracks through the Extensions SDK |
| [max](docs/memories/unattended-capture.md) | Build the capture device, record and compare |
| [operator](docs/memories/operator.md) | Inspect parameters or run a reversible sweep |
| [synth](docs/performances.md) | Inspect and test VST3 controls, render performances and prepare Serum 2 patches |
| [experiment](docs/memories/bass/README.md) | Analyse the bass, fit envelopes and compare layers |

To rerun the current bass offline, use `bazel run //:music -- synth render performances/light18.json local/archie/new-light18`. The [performance guide](docs/performances.md) covers the local files, fresh output directories and comparisons.

Start with `bazel run //:music -- set list "path/to/song.als"` to inspect a saved Set without opening Live. Commands require a group. Use `bazel run //:music -- live --help` to list Live operations or see the [command guide](docs/commands.md) for experiment recipes.

See [fitting VST3 parameters](docs/optimisation.md) to optimise a preset against an aligned reference and verify it on reserved audio.

## Build and test

The project uses `rules_rs` on Apple Silicon. Cargo manifests and the lockfile supply Rust dependencies. For longer experiments, use `bazel run -c opt //:music -- …` to run the optimised build.

```sh
bazel build -c opt //:music //:clip_node
bazel test -c opt //...
```

Follow [Beta setup](docs/memories/live-beta.md) to rebuild the TypeScript bridge after changing the native addon. Local media, Sets, presets and render outputs stay outside Git.

[Documentation index](AGENTS.md) · [First experiment](docs/first-experiment.md) · [Library boundaries](docs/refactoring.md)
