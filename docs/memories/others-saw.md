# Ghost saw comparison in Serum 2

Luke wants a close musical match to [Others](others-sound.md) before more filter fitting. The starting hypothesis is a saw with three to five voices and 0.01 detune. The [Ghost performance](../../performances/others-ghost.json) stays fixed at 247 notes, 174 BPM and 33 beats. These five candidates await listening feedback.

## Audition

On the studio Mac, run `bazel build -c opt //:music` then `sh local/archie/poly/saw/audition/launch.sh`. Open the printed URL in one tab. **Space** plays, **R** compares the aligned Others stem, **M** checks mono and **W** switches between Dry and Room at the same candidate. The [player](../bridge.md#compare-named-takes) matches whole-phrase stereo RMS including the reference. Level starts at −18 dB.

The table uses Serum display settings for OSC A. Phase is in degrees and the number after the slash is Rand Phase in percent. The last two columns are the combined loss for each repetition, lower is closer on this measure.

| Key | Take | Refine ID | Voices | Detune | Blend | Width | Phase / Rand | OSC B | First | Second |
|---|---|---|---:|---:|---:|---:|---|---|---:|---:|
| 1 | Core | 0011 | 3 | 0.01 | 40 | 100 | 270 / 100 | off | 10.02 | 10.13 |
| 2 | Twin | 0078 | 3 | 0.01 | 79 | 100 | 180 / 40 | 3 voices, +7 cents | 9.67 | 10.32 |
| 3 | Lift | 0320 | 3 | 0.08 | 79 | 100 | 0 / 100 | single, +12 semitones | 8.51 | 9.12 |
| 4 | Silk | 0476 | 5 | 0.01 | 70 | 85 | 0 / 100 | single, +24 semitones | 8.55 | 9.02 |
| 5 | Halo | 0371 | 3 | 0.08 | 79 | 100 | 270 / 100 | single, +24 semitones | 8.16 | 8.38 |

Both oscillators use the saw at position 1 in Default Shapes. The local [start state](../../local/archie/poly/saw/Start.vstpreset) uses the velocity routing from [Velocity](others-weight.md) with initialized saw tables. Set the two base levels to zero and velocity amounts to 57% for A and 0/48/51/46/46% respectively for B. B starts 90° ahead of A modulo 360°, with width and random phase zero for single voices. Twin B uses blend 68, width 100, detune 0.016 before display rounding and Rand 40. Env 1 attack is 3.4 ms and release is 53 ms throughout. Micro, Soft top and delay stayed out of this test.

Room adds the same Pro-R 2 settings to each dry patch. Normalized values are Space 0.50, Brightness 0.38, Distance 0.27 and Mix 0.17. This is a listening aid. Two Room/Halo renders differed by about 0.015 dB RMS and up to 0.036 in sample amplitude. Only Dry entered the score. [Native presets](../../local/archie/poly/saw/audition/Archie%20Others%20Saw.zip) contain only Serum. The host played VST3 state and controls. Each dry chain WAV matched its original sweep WAV sample for sample. The five native files have not been loaded manually in Live.

## Evidence

- On the second repetition Others averaged −8.57 dB side/mid. Silk was closest in mean width at −8.37 dB. Halo averaged −7.38 dB and gave the smallest six-band error at 1.61 dB, against 1.90 for Silk, 4.02 for Core and 5.32 for the earlier [Fixed](others-micro.md) chain. Halo still had about 2.3 dB extra relative power at 250–500 Hz and 2.0 dB less at 4–8 kHz. The stem includes effects and possible bleed.
- At three voices, detune 0.01, blend 40, width 100 and B off, mean first-pass side/mid over four start phases was −18.20, −13.31 and −8.40 dB for Rand 0, 40 and 100. Others averaged −8.00 dB. This demonstrates how much the stereo result can change at fixed detune. Width alone cannot identify the settings.
- With Halo's A stack held fixed and averaged over four start phases, second-pass band error was 4.41 dB with a centred same-octave B at 51%, 2.70 dB at +12 and 1.63 dB at +24 with 46% B. The upper voice can stand in for energy from a different wavetable, filtering or other layers. Its octave is a design choice. Compare Silk and Halo, then Lift if the upper layer sounds too separate.

## Repeat the measurements

The local [coarse grid](../../local/archie/poly/saw/grid.py) used one, three, five and seven voices. It sampled detune from zero to 0.08, different blend, width and phase combinations, and single or stacked layers. The [refinement](../../local/archie/poly/saw/refine.py) crossed 59 recipes with four phase starts (0°, 90°, 180°, 270°) and three Rand values (0, 40, 100). For these controls a detune target of 0.01 uses 0.10 normalized and positive width uses 0.5 + width/200. Check the VST3 display readback.

Six independent Rust CLI processes ran 520 + 708 trials, 1,208 distinct control vectors. Render and recall took about 140 seconds combined and scoring about ten more. Every snapshot replay reproduced its original dry samples exactly, even with Rand 100. Repeating the same offline initialisation does not provide independent seeds. Varying start phase gives a sensitivity check. Multi-voice interference can change magnitude spectra as well as sample phase.

Use [experiment attacks](../commands.md#compare-polyphonic-attacks) on the dry chain WAVs. Fit the first 16 beats and compare the next 16, with 25 distinct MIDI starts per repetition. Play the final pickup but omit it from scoring. These are two repetitions of one phrase. In [ranking](../../local/archie/poly/saw/rank.py) use 8 × stereo distance + 4 × mono distance + 0.7 × band error + 0.35 × width error. Review the first-pass mean plus 0.35 × sample standard deviation across four phase starts. Choose different layer families and a low-loss start for each. See the [chosen settings and metrics](../../local/archie/poly/saw/audition/picks.json).

The ignored `local/archie/poly/saw/{coarse,refine}` directories retain grids, scores, reports and VST3 snapshots. Intermediate WAVs were discarded except for the five selections. To restore one in a fresh directory, use its four-digit ID. For example

```sh
base=local/archie/poly/saw
bazel run -c opt //:music -- synth render "$base/run.json" "$base/new-halo" \
  --load "$base/refine/0371/patch.vstpreset"
```
