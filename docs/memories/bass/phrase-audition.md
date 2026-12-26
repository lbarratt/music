# Archie · Sub and filtered Saw 3

Luke found isolated subs hard to judge. This listening test puts the two [sub finalists](sub-review.md) under the same recorded [filtered Saw 3](envelope-curves.md) throughout the 19-note phrase. Luke chose B as the baseline for the [muted pluck study](muted-pluck.md). Everything runs offline. Leave Live and the MIDI unchanged.

## Audition

Open `local/archie/phrase-audition/index.html`. Space loops the entire 11.38 seconds. Compare C with B, then E with B, and check R. The gold notes mark the two original trios. The original C with pitch-dependent level trims is the baseline. The player matches whole-phrase mono RMS to the reference, with corrections of less than 0.17 dB. This is a local snapshot. The CLI generates the WAVs and JSON.

| Key | File | Content |
| --- | --- | --- |
| R | Reference.wav | Bass stem in mono |
| C | Saw.wav | Filtered Saw 3 with pitch trims |
| F | Fixed.wav | Saw body with a steady fitted sub per group |
| B | PitchGain.wav | Saw body with independently varying sub pitch and level |
| E | Five.wav | Saw body with five fixed-speed copies of the recorded sub per group |

Full-length WAVs start at 66.3.1 with 546207 frames of 48 kHz dual mono, 24-bit PCM. Combine Body.wav at unity with exactly one matching -low.wav file to reproduce each take, including C. Body retains the original attacks and tails through the fades. Avoid summing a complete mix with its own components.

## Fit decisions

- The [phrase fitter](../../../crates/timbre/src/sub/phrase.rs) applies the method in the sub study to each pitch. Only the recorded Operator sine and filtered Saw 3 contribute samples to F, B and E. The stem guides fitting and phase registration. Preserve the global eighth grid across all notes.
- Separate groups for MIDI 27, 29 and 31 before and after beat 16 by note onset. Share settings across the two passes for pitches 34 and 37. MIDI 27 settings reproduced both trios' original shapes exactly. The model topology transfers to the other pitches, with their own fitted coefficients. This is a full-phrase fit, with no held-out claims.
- A shared MIDI 31 fit put the second long note at 50.31 Hz and only matched 23% of its analytic waveform shape. Fitting the second pass separately placed note 11 around 49.06 Hz and raised the match to 62%. The note at 5.88 to 6.94 seconds and the preceding MIDI 29 pair at 4.50 to 5.74 seconds still have the weakest fits. Check slower movement there before increasing eighth-note depth everywhere.
- The old saw fundamental is removed with the same pitch-relative band used for analysis. Fade the change in and out over 30 ms inside each note. Match the new recorded sub's RMS to the removed band in the interior. This preserves the existing balance by pitch. A late section with a one-cycle overlap at the wrap reduces previous-note leakage on higher and short notes. All gaps retain C's original audio.

## Verification

The measured active envelope error against the stem was 1.062 dB for C, 0.983 for F, 0.898 for B and 0.905 for E. The longest-window spectral distance fell from 0.224 for C to 0.194–0.195 for B and E, while the shortest-window distance rose from 0.154 to 0.160–0.162. B minus E has RMS about 25.7 dB below B. The small metric differences leave the listening choice open.

Verified the layer sums within one 24-bit step, matched per-note interior sub levels within 0.0001 dB and confirmed silence on the replacement tracks in the gaps. A mock Web Audio test checked PCM against each WAV, switching levels, playback, seeking and jumps. Browser automation cannot open local file URLs. No listening or visual inspection in the browser was performed.

## Repeat

Keep the inputs from the sub study and `local/archie/envelopes-audition/C-trim.wav`. Use a fresh directory.

```sh
d=local/archie/new-phrase
bazel run -c opt //:music -- experiment sub --whole-phrase "$d"
bazel run -c opt //:music -- --json experiment timbre "$d"/{Saw,Fixed,PitchGain,Five}.wav > "$d"/metrics.json
```
