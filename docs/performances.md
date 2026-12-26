# Replaying a performance

For bounded searches against the reference, see [fitting VST3 parameters](optimisation.md).

Use one JSON file to select the MIDI, tempo, Arrangement range, aligned reference and optional instrument state. Pass it to the renderer and analysis commands together. Run these examples from the repository root after the [build](../README.md). Choose a fresh output directory for each render. All media, presets and Sets stay local.

## Run Light +18

```sh
run=performances/light18.json
out=local/archie/new-light18

bazel run //:music -- synth render "$run" "$out"
bazel run //:music -- experiment timbre --performance "$run" "$out/patch.wav"
bazel run //:music -- experiment pitch --performance "$run" --key 27 "$out/patch.wav"
```

The first command loads the installed VST3 on the main thread, plays the Pulse MIDI without launching Live, snapshots both state streams and checks recall in a new instance. It writes `patch.wav`, `patch.vstpreset` and `report.json`. Inspect the resolved inputs, note velocities, peak, measured latency and recall differences in the report. Rendering and scoring are independent. Pass `--json` to timbre for note-level results. Omit the pitch command's WAV to measure the reference. This particular pitch model compares two triples of notes at one bass pitch between 35 and 100 Hz. Each needs an interior eighth-note cycle and 64 ms either side. The six MIDI 27 notes satisfy those assumptions.

Use `--load path/to/other.vstpreset` to change only the state for one render. The report's `source` records the actual preset. Keep the config and the media it names to repeat a run. For a self-contained choice of patch, set `preset` to the snapshot you want to replay. Regenerating a snapshot can change internal state bytes even when the audio is identical.

| Example | What it selects |
| --- | --- |
| [forward-unison.json](../performances/forward-unison.json) | Current [Short baseline](memories/serum/balance.md#current-baseline) before external processing. Forward Unison, C off, edited Pulse velocities |
| [light18.json](../performances/light18.json) | Earlier Serum 2 patch with both Fine controls at +18 cents, edited Pulse velocities and the isolated bass reference |
| [operator.json](../performances/operator.json) | Original all-100 MIDI, tempo and reference for historical comparisons. Operator itself runs in the [Live capture Set](memories/unattended-capture.md) |
| [discovery.json](../performances/discovery.json) | Serum 2 with the original velocities and the reference used by the frozen articulation experiment |
| [fabfilter-one.json](../performances/fabfilter-one.json) | Pulse through FabFilter One, initially using its installed default. Supply a saved preset to fix this choice across machines |

## Inspect and edit VST3 controls

The offline host queries the installed VST3 after loading the configured preset. Live can stay closed. Run these commands from the repo root with new output names.

```sh
run=performances/light18.json
bazel run //:music -- synth parameters "$run" --filter "B Uni"
bazel run //:music -- synth parameters "$run" --output local/archie/controls.json
bazel run //:music -- synth probe "$run" local/archie/fine-check --filter Fine
bazel run //:music -- synth render "$run" local/archie/zero-cents \
  --set 'A Fine=0.5' --set '1001005=0.5'
bazel run //:music -- synth render "$run" local/archie/back-to-light \
  --load local/archie/zero-cents/patch.vstpreset \
  --set 'A Fine=0.59' --set 'B Fine=0.59'
```

- **Inspect** with `synth parameters`. Search titles and short titles by substring, or pass an exact decimal ID. Use `--json` for flags, step counts, units, defaults and the current base values. `--output` writes the inventory to a new JSON file. Totals cover the full inventory even when the rows are filtered.
- **Probe** with `synth probe`. Omit the filter for a complete scan. Each eligible ID gets a fresh instance and a one-step or 0.125 normalized change. The host checks the controller, the rendered stereo samples and the saved value independently. For a changed waveform it also replays the saved preset without sending the edit again. The output contains `trials.jsonl` and `report.json`. Only measurements are kept. The probe refuses a varying baseline and flags incomplete or unstable results. Test trusted native modules in a separate CLI process.
- **Edit** with repeated `--set 'TITLE=VALUE'` or `--set ID=VALUE` on `synth render`. Use the exact unique title ignoring ASCII case, or the decimal parameter ID. The enumeration index can move. Values use VST3's normalized range from 0 to 1. A stepped control snaps to its nearest step. The CLI rejects duplicate edits, non-automatable, hidden, read-only, program change and bypass controls. It sends static values at the start of preroll. Internal modulation still applies.
- **Check recall** in `report.json`. Compare `changes` against `recalled`, then check `restore_identical` and `max_abs_difference` for the fresh render. A controller can accept a value that the plug-in resets on load. See the [Light +18 measurements](memories/serum/vst3-parameters.md). To audition a saved change in Live, use the resulting `patch.vstpreset` with [set replace](live-set.md) on a new copy.

All three commands take `--load` to override the configured preset. In this Serum version, Fine uses 0.5 for zero cents and 0.59 for +18 cents. A displayed value of 0.01 on B Uni Detune maps to 0.1 normalized. Check the instrument's readback before reusing a value on a different control or version.

## Scan one control

Use `synth batch --scan ID` to screen positions quickly. Supply explicit presets that already contain the sound to probe. The example uses the local [isolated C patches](memories/serum/pulse-c.md) with the first note of Pulse.

```sh
bank=local/archie/light18/contrast/pulse-c/inputs
bazel run -c opt //:music -- synth batch performances/light18.json local/new-scan \
  --scan 1002039 --steps 256 --note-index 0 --gate-blocks 9 --rest-blocks 3 \
  "$bank/scan158.vstpreset" "$bank/scan160.vstpreset"
```

The host loads a new instrument per preset. Within a preset it sends a single processor parameter at the start of each step, waits through the rest, then repeats the indexed note at its MIDI velocity. Index zero selects the first note-on. Each step in the mono PCM above lasts 12 × 512 samples at 48 kHz, including the first three blocks of rest. Step `i` starting at zero requests `i / (steps - 1)`. Discrete controls snap to their supported steps. Different requests can give identical audio. The report includes the effective frame count, scan settings and block size. The performance JSON identifies the source clip and tempo. This probe replaces its note schedule.

Check for tails, smoothing, free-running modulation and silence. Confirm finalists with fresh instances using the original performance and saved values. The scan does not write automated values into a snapshot. For parallel work, split presets across independent CLI processes with separate new output directories. Each process hosts its own VST3 on its main thread.

## Export a native Serum preset

Use a VST3 snapshot from Serum 2.1.5 with both processor and controller state. The CLI can consume the output of `synth render`, `synth optimise` or `set extract`. Give it a new filename ending in `.SerumPreset`. Its stem becomes the preset name.

```sh
bazel run //:music -- synth export-serum \
  local/archie/light18/forward/zero/patch.vstpreset \
  "local/archie/Forward Zero.SerumPreset"
```

Open Serum 2 on a MIDI track and choose **Menu → Load Preset**. For the [Forward tests](memories/serum/forward.md), play the original velocity-edited Pulse MIDI at 174 BPM. The preset contains the patch. Keep the performance MIDI alongside it.

[The Rust exporter](../crates/offline/src/patch/native.rs) combines both XferJson streams, merges matching FX slots by index and drops session-only state. It checks the instrument class, product, version and stream roles. Unsupported layouts or conflicting fields fail. The optional hash is omitted and tags are empty. This operation needs no editor, running plug-in or Ableton session. It never overwrites an existing output. It was tested with the Light +18 family on Serum 2.1.5. Check other versions and patches with external assets separately.

To compare the decoded preset body with the native file saved by Serum on this Mac, run the optional local test.

```sh
bazel test -c opt //:offline_test --test_env=ARCHIE_TEST_LOCAL="$PWD/local" \
  --test_arg=--ignored --test_arg=matches_serum_authored_body --test_output=all
```

## Configure another clip

- Resolve paths inside the JSON relative to its directory. CLI paths, including `--load`, are relative to the workspace. Use trusted local instruments and states. The host loads native code in the CLI process.
- `midi` is a format 0, single-channel, notes-only SMF with PPQ timing. The explicit positive `bpm` sets a constant tempo. Preserve leading rests, note-offs and the end-of-track tick.
- `start_beat` and `end_beat` use zero-based quarter notes. Their difference must match the MIDI length within half a tick. Beats 262–295 mean 66.3.1 through 74.4.1 in 4/4. The offline clock starts at clip beat zero. The origin adds no padding. Trim the reference to start at that origin before analysis.
- `reference` names a stereo 48 kHz float32 or PCM24 WAV. Analysis opens it on demand. Rendering does not require the WAV to be present. The comparison model expects a monophonic line with notes at least 160 ms long. The renderer can also play chords.
- `instrument` is the path to a macOS VST3 bundle. `preset` is a version 1 VST3 preset. The host checks its class ID. Without a preset the bundle must have one unambiguous audio class. Analysis needs neither field.
- The current hosts use 48 kHz, 512-frame blocks, 256 ms of preroll and latency compensation. The VST3 host reports 4/4 and the configured tempo, processes without pacing and uses the main stereo output and first note input. It offers no plug-in UI, external audio input or time-varying host automation. A render ends at the MIDI clip boundary, including any rest you supplied for tails.
- For Serum AU editing, use `music synth patch NEW_DIR --performance performances/light18.json`. The installed Serum AU imports the configured preset unless overridden. `synth serum` and `synth tables --verify` also accept `--performance` for the notes and timing of their initial-patch experiments. All three default to [operator.json](../performances/operator.json) to preserve previous results. Plain `synth tables` only needs the library.

## Rerun an oscillator shortlist

```sh
run=performances/discovery.json
dry=local/archie/new-dry
out=local/archie/new-discovery

bazel run //:music -- synth batch "$run" "$dry" \
  local/archie/vst-nine/112-3.vstpreset local/archie/vst-nine/237-0.vstpreset
bazel run //:music -- experiment discover "$dry" "$out" 112-3 237-0 --performance "$run"
```

Batch uses the explicit preset filenames as take IDs and writes headerless mono float32 little-endian PCM, averaging L and R. It loads the bundle once and creates a fresh instance per preset. Duplicate IDs fail before rendering. Use individual stereo renders for width tests. For the [upper-layer search](memories/serum/upper-layer.md), batch the B-only states from `synth layer-bank`, then use `experiment layers DRY_DIR NEW_DIR --performance "$run"`.

The local shortlist has 13 solo B presets. This invocation keeps their `-B` filename suffix in the new report.

```sh
bazel run //:music -- synth batch performances/discovery.json local/archie/new-b \
  local/archie/layer-search/237-0/*-B.vstpreset
bazel run //:music -- experiment layers local/archie/new-b local/archie/new-layers
```

Discovery and layers default to the discovery config. They still require the archived bases and check timing and pitch against those recordings. Use the same config throughout a batch. Raw PCM carries no note or tempo metadata. The historical shape, curves, sub, pluck and waves commands intentionally replay their own saved inputs. See the [command guide](commands.md).

## Verify local fixtures

```sh
bazel test -c opt //:cli_test \
  --test_env=ARCHIE_TEST_LOCAL="$PWD/local" \
  --test_arg=--ignored --test_output=all
```

These optional tests verify Pulse against the Operator timing, Serum Init replacement and a second device in the [two-instrument Set](memories/performance-replay.md). They require the local project files. The regular Bazel suite uses synthetic inputs.
