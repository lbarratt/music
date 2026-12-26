# Alloy and Filter 2 on C♯1

**Listening decision.** None of these variants convinced Luke. Clear with Alloy C (5 then W) was at best a subtle improvement. Luke chose to drop C and return to [Short](balance.md#current-baseline). Keep this study for diagnostics. A lower local band error did not predict a useful improvement.

Luke still heard a “squashy” metallic quality across the [independent warp envelopes](alloy-shape.md), particularly on the repeat of C♯1. Use the original [Alloy](warp-c.md) as the control. The issue could be in C's modulation or the rest of the patch.

[Player](../../../local/archie/light18/contrast/alloy-source/index.html) · [Presets and MIDI](../../../local/archie/light18/contrast/alloy-source/Presets.zip) · [Stereo mixes and separate layers](../../../local/archie/light18/contrast/alloy-source/Audio.zip) · [Choice metrics](../../../local/archie/light18/contrast/alloy-source/choices.csv)

## Route and measurements

[Alloy's controller readback](../../../local/archie/light18/contrast/alloy-source/filter.json) shows High 24 at 366 Hz, resonance 36, 100% wet, no drive and +12 dB output. There are no cutoff or resonance modulation rows on Filter 2. Oscillator B (Solina Viola) feeds it. Its output contributes to the audible bass and drives C through FM (Filter 2). Oscillator C plays Zero Feels at position 191 and goes direct. The first C♯1 pair has MIDI velocities 48 and 60. The second pair has 121 and 118. B switches between LFO 1 and LFO 2 via velocity curves. The higher velocity path also has a larger level modulation amount.

[Paired experiments](../../../local/archie/light18/contrast/alloy-source/ablation.csv) subtract the matched C-off render of each test from C-on, including tests that change the base. On the four C♯1 attacks, muting B or bypassing Filter 2 left the isolated C signal within 0.0000001 peak of C with FM off. Muting A or Sub instead left it within 0.0000002 peak of Alloy C. Reducing the high velocity B volume modulation amount from 56.78 to 41.92 while keeping its curve reduced C's 2–8 kHz band by 11.0 and 10.2 dB on the repeat. Copying the soft curve alone increased that band by 0.9 and 1.8 dB. This distinguishes the amount from the contour. It doesn't uniquely explain what Luke hears.

[Reference comparison](../../../local/archie/light18/contrast/alloy-source/comparison.csv) uses stereo power in 60 ms Hann windows at the supplied MIDI onsets. Mean channel power first, then dB. On the repeat Alloy exceeded the stem by 12.1 and 9.9 dB at 300–400 Hz, and 17.8 and 17.4 dB at 400–590 Hz. Short without C already had almost all this excess. At 590–900 Hz Alloy was 3.0 and 6.8 dB weaker. At 2–8 kHz it was 9.5 dB stronger on the first attack and 1.0 dB weaker on the next. These are separated-stem comparisons, not evidence of the source producer's settings.

## Listening test

Use R for the stem, 1 for Alloy, A to compare the last variant against Alloy, C for solo with 12 dB monitor boost and X to mute C. The player starts on the second pair at 6.87–7.565 s. Set the level slider to 0 dB for comparisons. On 4–6, B keeps the original Alloy base and substitutes the candidate C. W keeps the candidate base and substitutes Alloy C. Both switches off gives the actual candidate. The hybrids are listening tests only. Changing the real filter in Serum affects both paths.

| Key | Take | Change on loud C♯1 |
| --- | --- | --- |
| 2 | No FM | Remove FM while C continues playing |
| 3 | Trim | Subtract 10 modulation points from C Warp |
| 4 | Damped | Filter 2 cutoff +4 and resonance −35 |
| 5 | Clear | Cutoff +2.5, resonance −35, B volume −3, C Warp +12 |
| 6 | Edge | Cutoff +3.5, resonance −18, B volume −3, C Warp +12 |

Numbers are signed Serum matrix amounts. Rows 23–26 use a key curve centred on MIDI 37 and an auxiliary velocity curve rising from 65 to 95. The original LFO and volume shapes stay in place. This follows any loud C♯1 in a future performance. On Pulse it selects only the second pair. A fixed Warp offset changes the effective FM depth over the existing pulse.

[Coarse](../../../local/archie/light18/contrast/alloy-source/grid.csv) and [refined](../../../local/archie/light18/contrast/alloy-source/fine.csv) passes tested 304 and 192 settings, each paired with its own C-off state. Compare weighted absolute log band errors at the note onset and at 25, 50, 80 and 110 ms. The selection combines attack error, 0.72 times mean body error, 0.30 times mean late error and 0.35 times upper error. It focuses on this pair. There is no independent holdout. The initial mono estimate uses the previous side signal. See [measurement code](../../../local/archie/light18/contrast/alloy-source/measure.py).

## Interpretation and limits

On the two repeat attacks, weighted band error averaged 8.38 dB for Alloy, 10.73 for No FM, 9.04 for Trim, 6.95 for Damped, 6.42 for Clear and 6.65 for Edge. Compare the hybrid using 5 then W. Clear's base with Alloy's original C measured 5.86 dB, while Alloy's base with Clear's C measured 9.08 dB. The audible base appears to account for most of this improvement. Test by ear before choosing a direction. Even Clear retains about 14 dB excess in 400–590 Hz. The separated stem may also contain other sounds.

The VST3 batch renders are mono mid signals. The [audition builder](../../../local/archie/light18/contrast/alloy-source/preview_mix.py) retains Unison's existing stereo side signal and adds only the measured mid changes. It applies the same width, EQ and decay edits to each matched C-off base and then adds the measured C difference. The unmodified result matched the previous stereo Alloy within 10⁻⁷ peak. All 17 other note triggers are untouched. The final target release overlaps the next note by up to 19 ms. The independent stereo recall job timed out in automatic review twice before launch. The native exports were compared with the baseline preset fields and the intended matrix edits. Stereo playback in Serum may differ from these auditions. The external processing and hybrid switches are outside Serum. Use the Clear with Alloy C WAV or the corresponding separate layers in the audio pack. No Set edits.

The generated page passed the [Node check](../../../local/archie/light18/contrast/alloy-source/check-player.cjs) for all 13 audio headers, initial loop and routing switches. The separate muted Chrome playback test timed out in automatic review before launch. ZIP integrity and the WAV sums passed. The first pair is invariant within 3 × 10⁻⁸ peak. To reproduce after temporary files expire, pass the same fresh scratch directory as the first argument to probes.py, target.py, grid.py, refine.py, diagnostic.py and pack.py in that order. Run measure.py with the scratch path and a second argument of grid or fine for the corresponding ranking.
