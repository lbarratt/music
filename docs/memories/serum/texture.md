# Width and FM on Forward 0

[Blind comparison](../../../local/archie/light18/texture/index.html) · [Serum presets and MIDI](../../../local/archie/light18/texture/Presets.zip) · [Sweep data](../../../local/archie/light18/texture/metrics.csv) · [Listening data proposal](../listening.md)

Luke preferred [Forward 0](forward.md) to all three [C♯1 edits](c-sharp.md). Keep its tuning, 4.1 ms amp attack, sub, B and the 19 velocity-edited Pulse notes fixed. No changes to Live. The blind comparisons gave no clear reason to replace Forward 0.

## Listening results

Luke described the differences as difficult to hear even after breaks and repeated switches to the stem. The three exports each start at set 1 with a distinct sequence. Each contains all six pairs once, with the same manifest, no recorded labelled access and selections of R and both takes on every trial. Preserve export identity when combining them. They are repeated judgments from one listener.

| Question | Pair | [First](../../../local/archie/light18/texture/votes/01.json) | [Second](../../../local/archie/light18/texture/votes/02.json) | [Third](../../../local/archie/light18/texture/votes/03.json) |
| --- | --- | --- | --- | --- |
| Width | Forward 0 vs Width | Forward 0 | Width | Forward 0 |
| Width | FM vs Both | Tie | FM | Tie |
| Attack | Forward 0 vs FM | Tie | Forward 0 | FM |
| Attack | Width vs Both | Tie | Tie | Both |
| Overall | Forward 0 vs Both | Tie | Tie | Tie |
| Overall | Width vs FM | FM | Width | Width |

Eight ties, six first-position choices and four second-position choices. The overall Forward 0 vs Both tie held on the first pass with focus toggled, the first pass and G0 at full bandwidth, and the second pass with focus on. No pair produced the same decisive winner three times. The few trials and changing listening conditions cannot isolate order, loop or fatigue effects. Do not infer that the two sounds are indistinguishable. The question was similarity to the stem.

The five embedded stereo PCM24 files matched the source hashes and expected gain-adjusted audio to within rounding. Each measured −17.715 dBFS RMS. In 600 Hz–2 kHz the four synth takes were 2.11, 2.02, 2.03 and 1.97 dB below the reference in labelled order. Sum stereo spectral power from 113 complete non-overlapping 100 ms Hann windows, then compare in dB. The unrounded spread was 0.147 dB. This is an average over the phrase and cannot isolate the strike or rule out separation bleed.

Keep the votes for evaluating which comparisons are informative. For a future attack test try one clearly stronger example alongside the baseline and check whether the difference is audible before asking which is closer. Keep short excerpts and monitoring mode fixed within repeats.

## The four takes

1. Forward 0 is unchanged.
2. Width gives WarmDull on A three voices at 0.01 detune and 90 blend with fixed phase. B retains its existing unison.
3. FM uses Serum's FM (C) on A. C is a sine from Analog/Basic Shapes frame 1, one octave up with fixed phase and no audible output of its own. Env 2 drives A Warp by 16% via matrix slot 21. Attack is 2 ms, decay 125 ms, sustain zero and release 12 ms. The carrier is still WarmDull. This tests the character of the attack without replacing the oscillator.
4. Both applies these exact changes together.

[Local state preparation](../../../local/archie/light18/texture/prepare.py) starts with forward/zero/patch.vstpreset. Render each input using the [Rust VST3 workflow](../../performances.md) with performances/light18.json and an explicit preset override. The 18 unison and 20 envelope FM variants use names starting with w and m respectively, plus mixed for Both. Other directories are controls and routing probes. The 1:1 FM sweep changed the body too much at stronger settings. The chosen 2:1 variant improved two attack bands with less carryover. The two metrics below were used for selection, so these are descriptive results.

| Take | Side/mid 105–170 Hz | First 60 ms error 170–400 Hz | First 60 ms error 400–1,000 Hz | Raw mono RMS vs Forward |
| --- | ---: | ---: | ---: | ---: |
| Stem | −22.24 dB | — | — | — |
| Forward 0 | −72.75 dB | 5.73 dB | 5.11 dB | 0 dB |
| Width | −22.32 dB | 6.02 dB | 4.96 dB | −0.09 dB |
| FM | −72.65 dB | 3.66 dB | 4.17 dB | −0.03 dB |
| Both | −22.26 dB | 3.90 dB | 4.23 dB | −0.12 dB |

[Measurements](../../../local/archie/light18/texture/measure.py) pool side and mid power over the phrase in 120 ms Hann windows every 30 ms. Attack errors are mean absolute stereo band level differences after full-phrase stereo RMS matching. Use a 60 ms Hann window from each of the 15 onsets following a rest of at least 100 ms, including the first note. The 105–170 Hz attack error actually worsens from 1.87 dB to 2.74 dB on Both. On C♯1 alone Both is still narrower at about −34 dB compared with the stem's −25 dB. Width in the stem may include other instruments. Neither comparison identifies the original synth.

## Verification and listening

The mode probe read FM (C). A zero-depth control nulled to below −150 dBFS RMS against Forward 0. Changing Env 2 decay from 40 to 180 ms only affected source 3 among the tested source IDs 1–3. Use source 3. All 48 test snapshots, including probes, recalled with zero sample error. [Native export checks](../../../local/archie/light18/texture/verify.py) confirmed the expected settings and unchanged B, sub and amp attack within floating-point rounding. Only baseline Forward 0 has been loaded through Serum's native file dialog.

The [player](../../../local/archie/light18/texture/index.html) embeds stereo PCM24 matched to the full stem's RMS. Space starts playback. R, 1 and 2 switch between the stem and both anonymous takes. F monitors 105–1,000 Hz with 6 dB gain. Return to full bandwidth for overall decisions. Labelled mode uses R and 1–4 in the order above. Save votes before reloading. The player stores no permanent votes and sends nothing. [Local checks](../../../local/archie/light18/texture/check.mjs) exercise playback logic with a mock audio context, randomized rounds, ties, controls and JSON export.
