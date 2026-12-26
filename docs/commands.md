# Music command guide

Run from the repo root after the [Bazel build](../README.md). In these examples, `music` stands for `bazel run //:music --`. Each command requires a group. Update archived scripts to use the grouped commands in this guide. Add `--json` for compact output. Commands that create runs need fresh output directories.

## Saved Sets

Use [offline Set editing](live-set.md) to inspect an existing Set, extract VST3 state and apply a preset to a new copy. These commands operate on explicit file paths. The workflows below use local Archie recordings, instruments or the SDK.

## Running Live and Max

For [Light +18](memories/performance-replay.md), open the stopped lab audition Set and follow the [Beta host setup](memories/live-beta.md). Use `music live serum-list` for the parameter inventory, `music live serum-reference` for the original bass or `music live serum-patch` for Serum. The last two change the bass track activators in the open Set. They leave the transport stopped. The current Serum template exposed only Device On.

Use `music live inspect` to check the lab, `music live place` to create the muted Operator candidate if absent, and `music live verify` to compare it to the source MIDI. Use `music live render bass` or `music live render bounce` for the two pre-FX renders.

The first [Live Beta integration](memories/live-beta.md) loads a Rust Node-API addon inside the Ableton Extensions host, places a local MIDI transcription and verifies the Arrangement against the file.

The Rust `music` CLI can inspect the lab, verify the MIDI and [render an aligned pair of audio files](memories/audio-capture.md) once Live has bounced the instrument.

For [unattended Operator capture](memories/unattended-capture.md), open the separate **Archie Capture** Set in Live Beta. From the repo root, run `music max status` and then `music max capture`. The Max device records a stereo WAV, and Rust aligns it and reports the difference from the offline bounce.

For [reversible Operator control](memories/operator.md), keep that Set open and enable Developer Mode. `music operator list` exports the current [parameter inventory](operator-parameters.md). `music operator probe` captures Sine, Saw 3 and restored Sine in one SDK session.

## Bass analysis and fits

For [offline patch comparison](memories/bass/patch-comparison.md), run `music experiment timbre` with the saved Sine, Saw 3 and bass stem WAVs available. Add `--json` for note-level measurements. No Live session is needed.

For the [Saw 3 release sweep](memories/bass/release-sweep.md), use `music operator sweep` in the muted capture Set. The offline `music experiment timbre --json` report also compares level and harmonic movement inside sustained notes.

To [fit eighth-note modulation](memories/bass/eighth-note-shaping.md) to the saved B recording, run `music experiment shape local/archie/new-fit`. Use a new output directory for each run. Add `--whole-phrase` to include both halves in the fit.

To [optimise independent filter and gain curves](memories/bass/envelope-curves.md) from the saved C settings, use `music experiment curves local/archie/new-curves`. The same `--whole-phrase` option selects the full-phrase baseline and fit.

Use `music experiment pitch` to [compare motion across the first three frequency bands](memories/bass/layer-check.md) on the six repeated MIDI 27 notes. Supply an aligned WAV to check another source.

Run `music experiment sub local/archie/new-sub` to [fit pitch movement and fixed layers](memories/bass/sub-review.md) from the recorded Operator sine and bass reference. The new directory contains the listening WAVs and per-note validation results.

Add `--whole-phrase` to [compare both sub treatments with filtered Saw 3](memories/bass/phrase-audition.md) across all 19 notes. This exports the combined bass takes and their separate layers.

Run `music experiment pluck local/archie/new-pluck` to [compare sub timing, decay and articulation](memories/bass/muted-pluck.md) in the middle of phrase B.

Add `--whole-phrase` to `music experiment pluck` to [extend A and T to all 19 notes](memories/bass/full-articulation.md), retaining the attack and release settings from notes 9–11.

Use `music operator waves` in the capture Set to [sweep Operator saws with A held fixed](memories/bass/operator-waves.md). Run `music experiment waves <report.json> local/archie/new-waves` offline to export dry, filtered and combined WAVs.

## Synth experiments

Use `music synth parameters performances/light18.json --filter "B Uni"` to read Serum directly. Use `music synth probe performances/light18.json NEW_DIR --filter Fine` to measure each matching control independently. Use `music synth render performances/light18.json NEW_DIR --set "B Uni Blend=0.5"` to keep an edited preset and WAV. See [VST3 controls](performances.md#inspect-and-edit-vst3-controls) and [Light +18 results](memories/serum/vst3-parameters.md).

See [replaying a performance](performances.md) for the full commands. Use `music synth render performances/light18.json NEW_DIR` for the current VST3 and edited MIDI, then `music experiment timbre --performance performances/light18.json NEW_DIR/patch.wav`. Use `synth batch` to render multiple presets for discovery and layer fitting. The historical AU commands below use the original velocities unless passed `--performance`.

On macOS, run `music synth serum local/archie/new-serum` to [bounce nine positions of Serum 2’s initial wavetable](memories/serum/serum-offline.md) without launching Live. Requires the installed Audio Unit and the saved MIDI. Add `--steps 100 --measure-only` to benchmark without writing WAVs.

List installed factory tables with `music synth tables`. Use `music synth patch local/archie/new-patch --table "A=Analog/Basic Shapes.wav" --position A=0.5` to [save and verify a Serum 2 patch](memories/serum/serum-patches.md). Each new directory contains a WAV, AU and VST3 presets and a report. Use `--load` with either exported preset to continue editing.

For [VST3 oscillator discovery](memories/serum/oscillator-discovery.md), `music synth bank` writes fixed-phase factory presets from an initial Serum 2 VST3 preset. After rendering through the local VST3 host, `music experiment discover` applies the frozen A settings to aligned PCM and exports measurements or selected WAVs.

For [intermittent upper harmonics](memories/serum/upper-layer.md), `music synth layer-bank` prepares paired and B-only Serum 2 presets. After VST3 rendering, `music experiment layers` fits the upper voice over WarmDull and Loquelic and exports both the mixes and isolated layers.
