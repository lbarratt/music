# Four pronounced variations on Forward 0

[Listening player](../../../local/archie/light18/contrast/index.html) · [Native presets and Pulse MIDI](../../../local/archie/light18/contrast/Presets.zip) · [All renders](../../../local/archie/light18/contrast/metrics.csv)

The [earlier width and FM tests](texture.md#listening-results) yielded eight ties in 18 judgments. Luke wanted clearer contrasts before more fine-tuning. Keep [Forward 0](forward.md) as baseline. Unison was the only variation Luke chose over Forward 0 in this set. The four alternatives deliberately exaggerate one idea each. They use the same MIDI, amp attack, tuning, B and sub settings. No changes in Live.

## Listening results

[First export](../../../local/archie/light18/contrast/forward-contrast-votes.json) · [Interactive width check](../../../local/archie/light18/contrast/width/index.html) · [Unison preset](../../../local/archie/light18/contrast/Forward%20Unison.SerumPreset)

All six source hashes and playback gains matched. All four trials used the full phrase at full bandwidth with no labelled access recorded. Luke picked Unison over Forward 0, picked Forward 0 over both Pluck and FM and could not hear a difference between Asym and Forward 0. Treat Asym as an audibility observation. No direct comparisons between challengers took place. Luke specifically preferred Unison’s sense of width and found Pluck too pronounced. Keep Forward 0 for comparison, carry Unison forward for width and leave the extra pluck out for now.

| Full-band side/mid RMS | Full phrase | First pass | Second pass |
| --- | ---: | ---: | ---: |
| Stem | −23.72 dB | −26.47 dB | −22.00 dB |
| Forward 0 | −48.61 dB | −49.10 dB | −48.16 dB |
| Earlier subtle unison | −31.92 dB | −32.06 dB | −31.79 dB |
| Forward Unison | −15.37 dB | −15.44 dB | −15.30 dB |

Use 20 log10 of the RMS of L−R divided by the RMS of L+R, split at frame 281379. This aggregate is sensitive to frequency balance and to the stem separator. Pluck's 400–1,000 Hz level exceeded the stem by a median 9.4 dB over the first 60 ms of 15 separated onsets (stereo Hann-windowed power, full-phrase RMS matched). Forward 0 was 4.4 dB below. These numbers cannot identify the preferred gain or synthesis method.

The width check keeps the exact Unison oscillator movement and mid signal. It scales the side of the whole stereo render, including B. Key 3 starts at 38.3% (−8.35 dB), matching the full-phrase side/mid ratio. Key 2 plays the unmodified Unison take, 1 Forward 0 and R the stem. M monitors all takes in mono. The new control is an audition aid, separate from the preset and Serum's blend parameter. It cannot match both passes simultaneously. A muted Chrome test checked the mid/side calculation, presets, slider, mono, restart, resume and all six loops.

## Player

Luke prefers Space to pause and then restart from the beginning of the selected loop. Default to this behaviour in future players. Toggle Restart on play for resume. Seeking while paused explicitly cues the chosen position. R selects the stem. The new blind mode plays four randomized pairs, each comparing Forward 0 with one alternative. Switch via 1 and 2 at the same position. Labelled mode uses the keys below. F monitors 105 Hz–2 kHz with 6 dB gain. Check full bandwidth too.

[Player template](../../../local/archie/light18/contrast/player.html) · [Packaging](../../../local/archie/light18/contrast/generate.cjs) · [Browser checks](../../../local/archie/light18/contrast/test-player.js)

Audio is embedded stereo PCM24 at 48 kHz with a single RMS trim per file relative to the entire stem excerpt. Raw presets are untrimmed. Save votes before reloading. JSON schema 2 uses experiment forward-contrast-v1. Each trial contains a pair of manifest IDs and the outcome. A choice has the winning ID, tie has pick 0 for equally close, and indistinguishable has pick null for no audible difference. Unanswered pairs are absent. Never treat null as a loss. Context records selected sources, loops and focus mode, not listening time.

## Candidate settings

| Key | Preset | Render | Intent |
| --- | --- | --- | --- |
| 1 | Forward 0 | forward/zero | Unchanged starting point |
| 2 | Forward Unison | unison-12-70 | A has three voices, detune 0.12, blend 70, fixed phase. Listen for beating on held G0 and check mono. |
| 3 | Forward FM | warp-1-34 | WarmDull on A receives FM from C, a silent sine one octave up. Env 2 drives warp by 34% with 165 ms decay. Listen to how the body changes on the attack. |
| 4 | Forward Pluck | pluck-2-38 | A stays unchanged. Direct-routed C is a separate sine two octaves up, modulated by the existing sine sub including its pitch movement. Env 2 drives FM by 38% with 90 ms decay. Env 3 drives level by 54% with 165 ms decay. |
| 5 | Forward Asym | asym-0-35 | Serum Asym distortion after the filter on FXRack0. Drive 35, wet 35%, direct sub bypassed. Listen for persistent upper harmonics. |

The Pluck carrier uses Analog/Basic Shapes frame 1. The separate voice reuses the sub as modulator to keep everything editable in a single preset. Serum reported FM (Sub) on C. With the modulation amount for C’s level set to zero the output WAV was byte-identical to Forward 0. The control with C audible and zero FM produced a different signal. The Pluck effect concentrates on the leading edge, while Asym raises 600 Hz–2 kHz power by about 2.2 dB relative to Forward 0 over the phrase. These are probes, not estimates of the original patch.

## Reproduction

Run the [local preparation](../../../local/archie/light18/contrast/prepare.py) from the workspace root. Use each input with the [Rust render and native export workflow](../../performances.md), an explicit preset override and fresh output paths. The [measurement script](../../../local/archie/light18/contrast/metrics.py) checks all 34 VST3 runs including controls for zero sample error on recall. [Native checks](../../../local/archie/light18/contrast/verify.py) confirm the changed sound fields against each snapshot and verify the unchanged amp envelope within floating point rounding. Only the baseline has been opened via Serum's native disk loader.

A muted Chrome test exercised all six loops, restart, resume, manual cue, all four vote outcomes, repeated shuffles, JSON export and labelled switching using Web Audio. The test script runs inside a copy of the generated page. Keep it separate from the listening player.
