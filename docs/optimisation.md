# Fitting VST3 parameters

Use a [performance](performances.md) for the instrument, preset, MIDI, tempo and aligned reference. Use a separate search file for parameters and scoring. The host runs the complete MIDI on each trial, starting from a fresh instance of the same local VST3. The CLI never opens Live.

## Run a search

```sh
run=performances/light18.json
out=local/archie/new-fit-balanced
bazel run -c opt //:music -- synth parameters "$run" --filter "Filter 1"
bazel run -c opt //:music -- synth optimise "$run" searches/light18-balanced.json "$out"
bazel run -c opt //:music -- experiment timbre --performance "$run" \
  "$out/baseline/patch.wav" "$out/best/patch.wav"
```

Start with [Balanced](../searches/light18-balanced.json). [Forward](../searches/light18.json) uses the same ranges with different weights. [Body](../searches/light18-body.json) also changes the parameter list. See [results and listening notes](memories/serum/optimisation.md). Use `--load another.vstpreset` to override the performance preset. Choose a new output directory with an existing parent.

## Define a test

- **parameters** lists the only controls the host can change, in search order. Select by exact unique title ignoring ASCII case or by decimal parameter ID as a string. The normalized `min` and `max` must include the loaded value and at least two valid settings. Stepped parameters use the plug-in's declared grid. Use [synth probe](performances.md#inspect-and-edit-vst3-controls) first to identify controls with repeatable effects.
- **locked** optionally maps other selectors to expected normalized settings. Use this to catch the wrong starting preset. Locks are verified before search and after best-preset recall within 0.000001. Every unlisted control stays at its saved setting unless the plug-in links it internally.
- **search** uses bounded coordinate descent. `initial_step` is a fraction of each axis span. For each axis try the lower and upper neighbours of the same centre, keeping the best so far. Halve the step after each sweep, with at least one increment for stepped controls. Exact repeats are skipped and equal scores favour the earlier trial. Stop after `rounds` (1–52) or `budget` evaluations including the baseline. Stability and recall checks are extra renders. This is a local search and can miss changes that only improve in combination.
- **validation_from_beat** optionally reserves a suffix starting at a clip-relative quarter-note position. Each part must contain at least 4,096 samples of usable audio. The selection score uses only samples before this boundary. Omit the field to fit the entire performance. Final reports measure each part and the full phrase separately.
- **weights** controls the loss. Use nonnegative coefficients for `spectrum`, `envelope` and an array of up to 128 frequency `bands`, each with `low_hz`, `high_hz` and `weight`. Use at least one positive weight. Bands use FFT bin centres in the half-open interval and must contain at least one bin between 0 and 24 kHz. Use an empty list for no bands.

## Score and verify

The [scorer](../crates/timbre/src/fit.rs) compares the mid signal at 48 kHz. It uses 4,096-sample Hann windows every 20 ms and keeps frames within 20 dB of the peak reference window power. A single RMS correction over the scoring region removes overall gain. The spectral term is the mean Hellinger distance between normalized power spectra. Envelope and band terms are mean absolute differences in dB for the whole window and the specified bands, with a floor around 55 dB below mean reference power. Add the weighted errors to get the loss. Lower is better. Compare losses only with identical weights and regions. The score leaves stereo width, phase and much of the quiet release tail unmeasured. Check the stereo WAVs and independent metrics.

The starting patch must repeat across instances. Both baseline and winner must replay from their VST3 snapshots with peak sample error at most 0.000001. Invalid input, silent scoring regions and failed host calls stop the run. Use deterministic presets, bounded ranges and trusted local plug-ins. The host runs native code in the CLI process.

- `config.json` saves the search settings. `trials.jsonl` records each completed point including its index, normalized values in parameter order, fit metrics, peak and whether it improved the best score.
- `report.json` records resolved performance inputs, actual source preset, class ID, parameter IDs, ranges, round winners, comparison and recall errors. Preserve the same input files and plug-in version for a replay. `--json` also emits the report to stdout.
- `baseline/` and `best/` each contain `patch.vstpreset`, unscaled stereo `patch.wav` and `metrics.json`. Trial zero can win. Use the [Set editor](live-set.md) to audition a saved patch in a new copy when desired.

## Reuse in Rust

[Search::minimise](../crates/optimise/src/lib.rs) accepts bounded axes and a callback from trial index and point to a finite loss. It has no MIDI, host or filesystem dependency. [Target::score](../crates/timbre/src/fit.rs) caches the reference for repeated evaluations. The [VST3 workflow](../crates/live/src/optimise.rs) accepts a typed Config or a file and composes the two libraries with performance loading, rendering, logging and recall. Put instrument-specific values in the search file.

## Fit a recorded lane

Start with a [saved take](bridge.md#record-edit-and-replay), its original chain manifest and a search file. For [the Others experiment](memories/others-micro.md) use the Ghost performance and the original 14-point take. Supply a fresh output path.

```sh
rack=performances/archie-chains.json
out=local/bridge/new-micro-fit
bazel run -c opt //:music -- synth optimise-automation "$rack" \
  local/bridge/takes/take-0001.automation.json searches/others-micro.json "$out"

bazel run -c opt //:music -- synth bridge "$rack" --takes local/bridge/takes \
  --audition "Recorded=$out/recorded/automation.json" \
  --audition "Lifted=$out/shift/automation.json" \
  --audition "Fixed=$out/constant/automation.json" \
  --audition "Fitted=$out/independent/automation.json"
```

The [configuration](../searches/others-micro.json) selects one active continuous control by exact stage and control names. The selection must be unique. Set normalized bounds covering both the initial value and every recorded point. Each evaluation opens a fresh rack and renders the full performance. The same mid-signal scorer and weight definitions apply. This workflow fits all frames with no held-out region.

The [envelope library](../crates/optimise/src/envelope.rs) uses the bounded search above three times. Each model has its own evaluation budget. The callback receives the model, a zero-based trial number and the absolute control values. Time coordinates stay in the caller.

1. **Shift** starts at the recorded lane. Translate the initial and subsequent values together. Stop at the first bound to preserve their offsets. If both bounds are already touched, only evaluate the seed.
2. **Constant** begins at the recorded initial setting and searches one value with all events removed from the chosen lane. Use it to check what movement contributes.
3. **Independent** starts from the best shift. Fit the initial value and then each point in time order. All frames stay fixed. A budget smaller than a full sweep may leave the final points unchanged. There is no smoothing penalty. Check brief excursions by ear.

The [workflow](../crates/live/src/automation_fit.rs) keeps all other controls, MIDI, stage states and scheduled events fixed. It writes the settings, JSONL trial log and comparison report. The recording and each model winner have separate folders containing editable automation, unscaled stereo audio and stage snapshots. Each is rendered again and recalled from snapshots. Both checks require at most 0.000001 peak sample error. Reopen any candidate with [the player](bridge.md#compare-named-takes) or pass its automation file to `synth chain --automation` with the same manifest and input files.
