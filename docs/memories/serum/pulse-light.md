# Archie · Pulse Light and independent Fine settings

## Current choice and Live audition

Luke accepted Light with Fine at +18 cents on both WarmDull and Solina Viola as close enough to work with. Defer further tuning. Keep the sub, G0 contours, B unison and F0 bell unchanged. The earlier Pulse Light preset below stays at 0 / 0.

[Native Serum 2 preset](../../../local/archie/light18/Archie%20Light%20%2B18.SerumPreset) · [VST3 state](../../../local/archie/light18/Archie%20Light%20%2B18.vstpreset) · [Live Beta audition Set](../../../local/Archie%20Lab%20Project/Archie%20Light%20%2B18%20-%20Stems.als) · [Performance MIDI](../../../local/archie/native-audition/Pulse%20174.mid)

The audition Set is a separate copy of Archie Capture. Track 3 is the editable Serum 2 VST3. Vocals, Drums and Others play with it. The full mix and original bass are off. To compare, switch 3 off and 7 on. Main is at −4 dB for headroom. The existing eight-bar loop starts at 66.3.1 at 174 BPM. Turn looping off to hear the last beat of the 33-beat clip. All 19 note starts, ends, pitches and velocities match Pulse 174.mid at 960 PPQ. The old Operator clip used velocity 100 throughout.

Serum saved the native preset from the chosen A18 B18 snapshot. Live created the VST3 device in the copy. The two VST3 state chunks were embedded in a fresh Set, opened and saved in Beta. Extracted the saved chunks and rendered in the offline host at 48 kHz. Peak absolute difference from the raw blind take was 0.001832 on first load and zero on warmed replay. This verifies offline recall. Live’s output was not recorded.

## Offline editing and live controls

Use the audition Set as a local template for [offline Set editing](../../live-set.md). For this Live build, the VST3 `Comp` and `Cont` chunks map directly to the hex `ProcessorState` and `ControllerState` fields under `PluginDevice/PluginDesc/Vst3PluginInfo/Preset/Vst3Preset`. Validate the Set version, unique track, plug-in UID and chunk bounds, preserve unrelated data, write a new path and verify on readback. Treat the format as version-dependent.

Use the running extension for MIDI edits and switching the two bass tracks. Reuse checkLab, accept a selected MIDI file through the Rust decoder and verify notes after placement. Keep Operator checks separate. The installed SDK beta.2 supports track duplication, mix controls and clip notes. MidiTrack.insertDevice accepts built-ins only. The inspected Device and Song interfaces expose no general VST3 state setter or Set open/save operations. The [runtime check](../performance-replay.md) exposed only Device On for this instance. Use the [performance config](../../performances.md) for native VST3 recall and the SDK for switching the two bass tracks.

## Independent tuning test

Luke chose Light (2) over Fourth (3) for its groove in the [fourth-harmonic test](pulse-fourth.md). Keep Light with the lighter F0 EQ amount of −10 as the baseline. He preferred +18 cents overall in three runs of the earlier blind test, which used Pulse Decay and moved A and B together.

[Player](../../../local/archie/split/index.html) · [Pulse Light preset](../../../local/archie/split/Pulse%20Light.SerumPreset) · [Pack](../../../local/archie/split/Pulse%20Light.zip) · [Measurements](../../../local/archie/split/metrics.csv) · [By note](../../../local/archie/split/per-note.csv)

## Listening

Luke reported possible listening fatigue during the independent tests. His first set focused mostly on G0 and his second on the first pass. Reconstructed set one by subtracting the displayed second set from the two-set totals. Each take had three comparisons per set, with no ties.

| Fine A / B, cents | Mostly G0 wins | First pass wins | Total wins |
| --- | ---: | ---: | ---: |
| 0 / 0 | 0 | 1 | 1/6 |
| +18 / 0 | 1 | 2 | 3/6 |
| 0 / +18 | 2 | 1 | 3/6 |
| +18 / +18 | 3 | 2 | 5/6 |

A alone beat Light twice. Both beat A alone twice and Light twice. The other three pairings split 1–1. Holding the other oscillator fixed, raising A won 3/4 and raising B also won 3/4. The different listening windows and small sample limit attribution. The +18 / +8 take was outside the blind test.

Use Pulse Light.SerumPreset with the existing Pulse 174.mid velocities from 66.3.1 at 174 BPM. The preset keeps both Fine controls at 0. A is WarmDull, B is Solina Viola. Apply the cents in each take’s name to Fine, keeping B’s unison detune, the sub and the EQ unchanged.

The blind player tests all six pairs among Light, A +18 alone, B +18 alone and both +18. It randomises order and sides. R plays the stem, 1 and 2 switch takes, F focuses 600 Hz–2 kHz. Use the normal full-band sound to judge groove. The first four rows of the cumulative table isolate each oscillator while the other is fixed. The final two compare A against B and Light against both. Each new shuffle retains votes until reload. The labelled player adds A +18 / B +8 as take 5. Full synth takes in the player match Light’s full-phrase stereo RMS. The WAV pack keeps raw levels and includes two separate B renders with 20 dB listening gain.

## Measurements

Compared mid-channel magnitude spectra to the separated stem on the eight notes longer than 500 ms, with 40 ms trimmed at either end, Hann window, 65536-point FFT and equal note weights. Larger cosine similarity means better spectral alignment within that band. This is a diagnostic for where a change occurs. It cannot predict groove, identify the original tuning or rule out separation artifacts.

| A / B cents | 75–220 Hz | 600–2000 Hz | F0 H4 fall on each pass |
| --- | ---: | ---: | --- |
| 0 / 0 | .555 | .468 | 9.72 / 9.62 dB |
| +18 / 0 | .641 | .468 | 9.47 / 9.28 dB |
| 0 / +18 | .555 | .414 | 9.83 / 9.63 dB |
| +18 / +18 | .641 | .410 | 9.45 / 9.29 dB |
| +18 / +8 | .641 | .500 | 9.65 / 9.46 dB |

A +18 improved lower-band similarity on both long G0s. The first long F0 got worse and the second improved. B +18 reduced average upper-band similarity in both repetitions. Of the independent B offsets tested, +8 had the highest upper score. A +36 gave a higher low score than +18 but reduced the F0 fall to about 8.3 dB. Prioritise the selected groove and listening verdict. A +18 increased raw RMS by 0.22 dB. Moving Light’s 174.614 Hz bell with A +18 yielded 9.99 and 9.67 dB of fall, a small difference. Keep the bell fixed for comparisons.

## Reproduction

Run the ignored scripts in `local/archie/split/` from the repository root with `PYTHONPATH=local/au-lab/py:local/archie/decay:local/archie/fourth`. Run render.py, pair.py and measure.py. The independent probes were −18, −8, +8, +13, +18, +23, +28 and +36. The warmed offline Serum 2 VST3 host reproduced the chosen Light render exactly, and all five featured snapshots replayed sample-identically. Verified the native export’s oscillators, envelopes, matrix and EQ against Light. After exporting, run build.py and Node check.mjs. Simulated three sets of votes, source selection, loops, focus and seek. Verified the six embedded 24-bit stereo streams against the source arrays. No Live Set changes.
