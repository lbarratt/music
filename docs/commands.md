# Music command guide

Run from the repo root after the [Bazel build](../README.md). In these examples, `music` stands for `bazel run //:music --`. Each command requires a group. Update archived scripts to use the grouped commands in this guide. Add `--json` for compact output. Commands that create runs need fresh output directories.

## Saved Sets

Use [offline Set editing](live-set.md) to inspect an existing Set, extract VST3 state and apply a preset to a new copy. These commands operate on explicit file paths. The workflows below use local Archie recordings, instruments or the SDK.

## Editable MIDI

Convert single-track, single-channel, notes-only MIDI to editable JSON and back. The fields `length`, `start` and `duration` are integer ticks at the file's `ppq`. Each note also has `pitch` and `velocity`. Use new output paths. The decoder skips metadata, including tempo. The encoder writes one tempo and preserves leading and trailing rests.

```sh
music midi decode local/archie/poly/Core.mid local/archie/poly/edit.json
music midi encode local/archie/poly/edit.json local/archie/poly/edit.mid --bpm 174
music midi retrigger local/archie/poly/stabs/Steps.mid local/archie/poly/stabs/cuts.json local/archie/poly/stabs/new-hits.mid --bpm 174
```

The last command splits every held key at the supplied absolute tick positions. Use a strictly increasing JSON array in the source PPQ. Existing attacks, releases, pitch, velocity and rests survive. The [poly synth comparison](memories/others-stabs.md) uses measured subdivisions within each sounding region.

The [Others test case](memories/others-poly.md) uses a [performance file](../performances/others-poly.json). For the SDK, rebuild the extension and use the [Beta host setup](memories/live-beta.md) with a stopped copy of the lab containing the four original stems.

```sh
music live clip performances/others-poly.json --track "Poly Review" --place
music live clip performances/others-poly.json --track "Poly Review"
```

The first command creates a muted, unarmed MIDI track with Operator if absent. Existing tracks only get verified. Omit `--place` for read-only verification. Mismatched clips and duplicate track names fail. The host reads the performance's MIDI and start beat, checks the span and requires the lab tempo. Instrument presets are outside this command. Inspect the Set before retrying any failed write. The SDK can leave a partially created track.

## Compare audio by note

Use `midi compare` to check a candidate render against a stem at the note positions in a MIDI clip. Both WAVs must start at clip tick zero and have the same sample rate and frame count. Each can be mono or stereo PCM16, PCM24 or float32. Keep the pickup and any leading silence. Supply the tempo explicitly.

```sh
dir=local/archie/poly/weight
music --json midi compare "$dir/Phrase.mid" "$dir/Others.wav" "$dir/Phrase.wav" \
  --bpm 174 --window-ms 168 --harmonics 5 --band 2627:60 --band 220:10
```

The JSON report groups notes with matching windows. Each Hann window starts at note-on and ends at note-off or the window limit, whichever comes first. The default limit is 168 ms, with a maximum of 1,000 ms. Analysis averages channel powers. By default it measures only the fundamental. `--harmonics` includes the fundamental in its count and skips partials that would cross Nyquist. Each half-width is 2.4% of the partial frequency, rounded to whole Hz with a 12 Hz minimum. Repeat `--band` for fixed centres and half-widths in Hz.

- `levels.delta_db` is candidate minus reference in that band. Positive means louder in the candidate.
- `levels.reference_fold_db` and `levels.candidate_fold_db` measure the change for each input when the player sums to mono at half gain. Each compares power in (L + R) / 2 with average stereo power over the same bins. Zero means the sound survives unchanged, one silent channel gives about −3.01 dB, and complete cancellation reaches the −150 dB floor. A silent input returns null for that measurement. The same fields are available on `total`. To check the actual mono level, add the fold value to the corresponding stereo dBFS figure. A smaller loss can also result from reducing the stereo level.
- `relative_db` subtracts the difference in total window level, so a uniform gain change cancels. It is null when either window is silent. Levels have a −150 dBFS floor.
- `notes` describes the supplied MIDI. Keep that clip fixed to compare an omitted voice against the same time and pitch. Each note's `shared_harmonics` lists one-based partial numbers whose analysis bands overlap a harmonic of another MIDI note sounding during any part of the window. Even with `--harmonics 1`, an upper octave's fundamental is flagged against the lower note's second harmonic. The check uses MIDI tuning and note lifetimes. Unison, pitch modulation, releases and unrelated audio may still enter unflagged bands. See [Edge's low voices](memories/others-edge.md) and the [inner voice mute comparison](memories/others-weight.md).

## Compare polyphonic attacks

Use aligned 48 kHz stereo files with the same length as the performance reference. For the [Serum saw sweep](memories/others-saw.md) run

```sh
music --json experiment attacks performances/others-ghost.json --repeat-beats 16 \
  local/archie/poly/saw/audition/Dry-*/chain.wav
```

The [Rust comparison](../crates/timbre/src/attacks.rs) counts simultaneous note starts once and measures a 4,096-frame Hann window beginning 12 ms after each start. Each of the first two repetitions must contain at least one onset and complete analysis windows. Later pickups are excluded. The report keeps `fit` and `validation` separate and leaves ranking weights to the experiment.

- `spectrum` and `mono_spectrum` are mean Hellinger distances between normalized power spectra at 250 Hz–12 kHz before and after mono fold-down.
- `band_mae_db` measures the mean absolute error in relative band energy. The edges in Hz are 250, 500, 1000, 2000, 4000, 8000 and 12000.
- `width_mae_db` measures the mean absolute error in the 500 Hz–6 kHz side/mid ratio per attack. The reported mean `side_mid_db` can match even when individual attacks differ.
- `early_mono_spectrum` and `early_width_mae_db` cover the first 25 ms at 500 Hz–6 kHz. `mid_hit_db` compares mid power in that window to the average mid power in two equal Hann windows starting 50 and 70 ms after onset. `mid_hit_mae_db` compares the resulting contrast against the reference per onset.

Use `--presets` with a performance that specifies a VST3 instrument to render and score snapshots in memory. For example, to repeat the [Twin experiment](memories/others-tables.md) on A and compare two positions

```sh
base=local/archie/poly/saw
music synth bank "$base/audition/Twin.vstpreset" local/new-bank --oscillator A --steps 9
music --json experiment attacks "$base/run.json" --repeat-beats 16 --presets \
  local/new-bank/005-0.vstpreset local/new-bank/005-1.vstpreset
```

With `--oscillator A`, `B` or `C`, `synth bank` preserves the supplied Serum 2.1.5 patch and changes the chosen file-backed table and position. Start from an enabled voice. The first number indexes `tables.json` from zero. Divide the second number by steps minus one to get normalized position. Use 2–256 steps. Omitting the oscillator keeps the original nine-position fixed-phase init A workflow.

## Native VST3 chains

Use the [browser player and offline render guide](bridge.md) to audition or export a serial chain. Run `music synth bridge performances/archie-chains.json --takes local/bridge/takes` for a session, or `music synth chain performances/archie-chains.json local/new-chain` for a WAV and stage snapshots. Append `--automation local/bridge/takes/take-0001.automation.json` to the render command to [replay a recorded take](bridge.md#record-edit-and-replay).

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

Use `music synth export-serum input.vstpreset "New patch.SerumPreset"` for [native Serum 2.1.5 export](performances.md#export-a-native-serum-preset) from a saved VST3 state.

Use `music synth optimise performances/light18.json searches/light18-balanced.json NEW_DIR` for a [bounded VST3 parameter search](optimisation.md). Use `music synth optimise-automation MANIFEST TAKE SEARCH NEW_DIR` to [fit a recorded lane and audition it against a constant control](optimisation.md#fit-a-recorded-lane).

Use `music synth parameters performances/light18.json --filter "B Uni"` to read Serum directly. Use `music synth probe performances/light18.json NEW_DIR --filter Fine` to measure each matching control independently. Use `music synth render performances/light18.json NEW_DIR --set "B Uni Blend=0.5"` to keep an edited preset and WAV. See [VST3 controls](performances.md#inspect-and-edit-vst3-controls) and [Light +18 results](memories/serum/vst3-parameters.md).

See [replaying a performance](performances.md) for the full commands. Use `music synth render performances/light18.json NEW_DIR` for the current VST3 and edited MIDI, then `music experiment timbre --performance performances/light18.json NEW_DIR/patch.wav`. Use `synth batch` to render multiple presets for discovery and layer fitting. The historical AU commands below use the original velocities unless passed `--performance`.

On macOS, run `music synth serum local/archie/new-serum` to [bounce nine positions of Serum 2’s initial wavetable](memories/serum/serum-offline.md) without launching Live. Requires the installed Audio Unit and the saved MIDI. Add `--steps 100 --measure-only` to benchmark without writing WAVs.

List installed factory tables with `music synth tables`. Use `music synth patch local/archie/new-patch --table "A=Analog/Basic Shapes.wav" --position A=0.5` to [save and verify a Serum 2 patch](memories/serum/serum-patches.md). Each new directory contains a WAV, AU and VST3 presets and a report. Use `--load` with either exported preset to continue editing.

For [VST3 oscillator discovery](memories/serum/oscillator-discovery.md), `music synth bank` writes fixed-phase factory presets from an initial Serum 2 VST3 preset. After rendering through the local VST3 host, `music experiment discover` applies the frozen A settings to aligned PCM and exports measurements or selected WAVs.

For [intermittent upper harmonics](memories/serum/upper-layer.md), `music synth layer-bank` prepares paired and B-only Serum 2 presets. After VST3 rendering, `music experiment layers` fits the upper voice over WarmDull and Loquelic and exports both the mixes and isolated layers.
