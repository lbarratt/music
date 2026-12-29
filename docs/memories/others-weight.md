# Others · Inner voices and brightness

[Player](../../local/archie/poly/weight/index.html) · [MIDI and WAV pack](../../local/archie/poly/weight/Inner%20voices.zip) · [Light + Dip audio](../../local/archie/poly/weight/Light-Dip.wav)

Keep [Phrase](others-velocity.md) as the listening baseline. Luke heard excess brightness on the last chord of attacks 2 and 9. He questioned the last three C4 strikes in 3 and 10 and the last three E4 strikes in 10. **Light + Dip** was the initial comparison candidate. The two changes affect separate stabs.

## Current selection

Luke preferred **Ghost** for C4 and E4 and **Soft top** on the high chord. [Ghost MIDI](../../local/archie/poly/weight/C-Ghost_E-Ghost.mid) keeps the 247 strikes and timing from Phrase. The six late C4 and three late E4 velocities use the earlier Ghost mapping. Their audible attenuation depends on the receiving patch.

The [browser host](../bridge.md) now defaults to [Ghost](../../performances/others-ghost.json). The G3, B♭3, C4 and E4 chord recurs on the first stab of 3 and 10 after the last stab of 2 and 9. The user asked to extend Soft top to those next hits. The new Pro-Q 4 high shelf is −3 dB at 1,400 Hz. It follows the four MIDI windows below. Its smoothing and phase differ from the earlier FIR. The new version awaits listening feedback.

| Attack | Ticks at 960 PPQ | Onset in seconds |
| --- | --- | ---: |
| 2 | 3922–4405 | 1.409 |
| 3 | 4880–5364 | 1.753 |
| 9 | 19284–19767 | 6.927 |
| 10 | 20237–20724 | 7.269 |

**Measurement.** Comparing the live chain render with the same Ghost MIDI and Micro settings without Pro-Q, all four high stabs lost about 2.94 dB at 3–8.5 kHz and 2.77 dB at 2,550–2,705 Hz. The 100–500 Hz band changed by −0.02 dB. This uses one Hann window over each MIDI interval above and sums FFT power across both channels. The comparison isolates the shelf on this patch. It does not establish that the source used EQ.

The live chain uses the velocity-sensitive Serum test preset and Micro. It carries the eighth retriggers, Ghost velocities and the shelf. The older five-band pulse and the variable A4-only send still live in the original player. The current serial path cannot isolate a single voice for the send. Keep that player available as a listening baseline. See [the native measurements](bridge.md).

## Earlier listening test

Space starts or pauses. R switches to the supplied Others stem. F returns to the full phrase. The MIDI download follows the two voice rows. The five-band pulse, variable A4 return and brightness edits are audio only.

- Use `[` and `]` for attacks 3 and 10. Keys **1–4** select Phrase, Light, Ghost and Off for both rows. Click a row to change just one voice. Light trims C4 by about 1 dB and E4 by 4.5 dB using the audition instrument's velocity curve. Ghost trims 18 dB. Off removes those strikes. The first stab stays fixed.
- Use `,` and `.` for attacks 2 and 9. Keys **5–7** select Original, Dip and Soft on the final G3, B♭3, C4, E4 stab only. Dip trims 2,550–2,705 Hz by 6.5 dB. Soft trims above 1,400 Hz by 3 dB.
- Try **2** then **6** for the combined edit. Compare with **1** then **5**. Both [Phrase](../../performances/others-phrase.json) and [Light](../../performances/others-light.json) retain 247 strikes and all timing. The performance files use the 48 kHz reference. The player and measurements use 44.1 kHz.

## Evidence and uncertainty

The [Rust comparison](../commands.md#compare-audio-by-note) uses Phrase MIDI for every measurement. These are candidate minus reference levels around the fundamental on hits 2–4, in dB.

| Voice in Live | Attack | Phrase | Light |
| --- | ---: | --- | --- |
| C4 · MIDI 72 | 3 | +0.43, +1.01, +0.70 | −0.56, +0.04, −0.32 |
| C4 · MIDI 72 | 10 | −0.09, +1.88, +1.36 | −1.12, +0.88, +0.30 |
| E4 · MIDI 76 | 10 | +4.72, +3.65, +5.20 | +0.24, −0.83, +0.72 |

The stem retains energy near 523 Hz on all six C4 hits. The three E4 hits coincide with a lower component around 220 Hz whose third harmonic falls near 659 Hz. That overlap leaves the presence of an independent E4 uncertain. Recheck the velocity response and upper partials on the intended patch before deleting notes.

The fifth harmonic of C4 and fourth of E4 both fall near 2.63 kHz. Relative to total window power, the 2,627 ± 60 Hz band exceeded the stem by 6.50 and 6.00 dB on the final stabs of 2 and 9. Dip reduced those differences to +0.11 and −0.39 dB. This tests one cause of perceived brightness. The source patch and processing remain unknown.

## Reproduce

See the local [variants](../../local/archie/poly/weight/variants.py), [player packer](../../local/archie/poly/weight/pack.py) and [cross-check](../../local/archie/poly/weight/crosscheck.py). Run them from the repo root with the [velocity study environment](others-velocity.md) plus the weight directory on PYTHONPATH. The pack combines 16 MIDI choices with three tone settings. The Node mock in `local/archie/poly/weight/verify.cjs` checks the embedded audio against the rendered samples for all 48 combinations.

Rust and the separate Python analysis agreed within 0.001 dB on 3,705 harmonic differences across [Phrase](../../local/archie/poly/weight/Phrase.report.json), [Light](../../local/archie/poly/weight/C-Light_E-Light.report.json) and [Dip](../../local/archie/poly/weight/Dip.report.json). This checks the measurements only.
