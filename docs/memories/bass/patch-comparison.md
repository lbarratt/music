# Comparing Operator patches with the Archie bass stem

**Start with release, then adjust harmonic balance by pitch.** Both Operator patches sustain too much energy between notes. Saw 3 matches the measured distribution of harmonic power more closely on 15 of the 19 approved notes, but overemphasises the second and third harmonics. The higher notes are less decisive.

## Repeat offline

Use the [Rust library](../../../crates/timbre/src/lib.rs) through the existing CLI. The native bounce comparison (`music max compare`) still checks signal fidelity. The `music experiment timbre` command measures differences between sounds without moving their timing.

```sh
local/tools/bazel-9.4.0-darwin-arm64 build -c opt //:music //:clip_node
bazel run -c opt //:music -- experiment timbre
bazel run -c opt //:music -- experiment timbre --json > local/archie/timbre.json
bazel run -c opt //:music -- experiment timbre local/capture/1798154883006-aligned.wav
local/tools/bazel-9.4.0-darwin-arm64 test -c opt //...
```

The default reference is `local/archie/bass-1798152809590.wav`, the [unwarped stem rendered by Live](../audio-capture.md). Pass `--reference` to override it. The default [Operator captures](../operator.md) are `1798154858052-aligned.wav` and `1798154870625-aligned.wav` in `local/capture/`. Positional filenames replace those two. Use aligned audio. Raw takes include variable lead-in. The original full-length stem starts at a different point.

Inputs are 48 kHz stereo float32 or 24-bit PCM, beginning at 66.3.1. The CLI averages channels and uses the 19 notes in `local/archie/bass-candidate.mid` at 174 BPM. The common 33 beats cover 546,207 frames, including the last release beat. The additional 7,550 bounce frames are excluded. The initial interactive snapshot in `local/archie/patch-comparison.html` embeds the measured JSON. Running the CLI again updates only its own output.

## What to measure

| Measurement | Sine | Saw 3 | Interpretation |
| --- | ---: | ---: | --- |
| Mean harmonic distance | 0.255 | 0.164 | Lower is closer. Weight each note equally. |
| Spectral distance, 42.7 ms | 0.251 | 0.216 | Short-time spectral shape |
| Spectral distance, 85.3 ms | 0.299 | 0.230 | Intermediate resolution |
| Spectral distance, 170.7 ms | 0.343 | 0.291 | Finer low-frequency resolution |
| Active envelope mean absolute error | 1.26 dB | 1.26 dB | Similar dynamics during active frames |
| All-frame envelope mean absolute error | 3.94 dB | 3.97 dB | Includes quiet frames and note releases |
| Release mean absolute error | 27.87 dB | 28.10 dB | 14 gaps, each counted once |
| Median level after note-off | −13.22 dB | −13.03 dB | Stem falls to −41.33 dB relative to its own held level |
| RMS gain correction | −0.42 dB | +2.15 dB | Match the mono reference at −17.73 dBFS |
| Envelope lag estimate | +10 ms | +10 ms | One analysis hop, confounded by longer tails |

A fixed 100 Hz boundary groups different harmonics together as the pitch changes. For MIDI 27 the second harmonic sits around 78 Hz. For MIDI 37 it sits around 139 Hz. Compare corresponding regions relative to each note's fundamental.

| Band power, mean of 19 note fractions | Stem | Sine | Saw 3 |
| --- | ---: | ---: | ---: |
| Fundamental and below | 86.80% | >99.99% | 73.28% |
| Second | 9.68% | <0.01% | 18.46% |
| Third | 2.47% | <0.01% | 8.26% |
| Fourth through sixth | 0.98% | <0.01% | <0.01% |
| Higher frequencies | 0.07% | <0.01% | <0.01% |

| MIDI pitch | Notes | Stem fundamental band | Sine distance | Saw 3 distance | Saw 3 wins |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 6 | 80.2% | 0.320 | 0.134 | 6 |
| 29 | 4 | 86.2% | 0.265 | 0.146 | 4 |
| 31 | 3 | 89.4% | 0.232 | 0.166 | 3 |
| 34 | 2 | 92.2% | 0.197 | 0.199 | 1 |
| 37 | 4 | 92.6% | 0.193 | 0.210 | 1 |

Sine won notes 3, 12, 13 and 14. Repeated notes from the same phrase are correlated. The counts describe this passage only. We have no listening preference labels for the two patches yet.

## Measurement definitions

- **Harmonic balance.** Use 160 ms Hann windows spanning each note, spaced at most 20 ms apart, zero-padded to 16,384 FFT points. Sum power into bands split at 1.5, 2.5, 3.5 and 6.5 times the MIDI fundamental (A4 = 440 Hz). Normalise each note to unit total power. These are bands, so noise, pitch motion and separation residue also contribute. The current library requires monophonic notes of at least 160 ms.
- **Distance.** Compare normalised power distributions using Hellinger distance, the Euclidean distance between their square roots divided by √2. Zero means equal proportions and one means disjoint power. Silence against signal costs one. Report the average of the note distances, which differs from comparing the average spectra.
- **Spectral cross-check.** Use the same distance on FFT bins every 20 ms with Hann lengths 2048, 4096 and 8192. Average only where the reference frame has at least 1% of peak frame energy at that scale. Compare patches at each resolution separately. This borrows the multiple-resolution idea from [DDSP](https://arxiv.org/abs/2001.04643) and uses a different distance function.
- **Envelope and timing.** Divide each 80 ms Hann-weighted RMS envelope by its own passage RMS. Measure the absolute dB difference every 10 ms with a floor of −40 dB. Active frames use a reference threshold of −20 dB relative to passage RMS. Estimate lag by maximising linear-envelope correlation within ±50 ms. Leave the performances in place. The estimate alone is insufficient evidence to edit note starts.
- **Release.** For every gap of at least 100 ms before another note, compare power 40–90 ms after note-off with the final 60 ms before it. Report median levels and the mean absolute paired error. The last note is excluded because no following note defines a gap. Separation or gating could exaggerate the reference's drop. Inspect the full mix before trying to reproduce a gate.
- **Level.** Preserve RMS gain as a separate diagnostic. Mono RMS is not perceived loudness. The stem's side channel accounts for about 0.42% of stereo power here. Both Operator captures had identical channels. Revisit stereo metrics for wider sounds.

## Checks and next test

An independent NumPy sweep across 120, 140 and 160 ms windows and band boundaries shifted by −5%, 0% and +5% kept the same 15 winners. Moving the release measurement to 20–70 or 60–110 ms also preserved the direction of the mismatch. Comparing each restored or initial Sine with the native bounce gave zero error. Whole-passage waveform correlations with the stem were approximately 0.016 and 0.007 for Sine and Saw 3 respectively. Reserve sample subtraction for exact regression tests.

Next, hold Saw 3 and the approved MIDI fixed and shorten `Ae Release` in reversible trials. Check paired release error and listen for clipped note endings. Then test a gentler harmonic balance, especially at higher pitches. Keep separate metrics until listening comparisons justify weights. [Research on synthesizer-dependent similarity metrics](https://arxiv.org/abs/2506.22628) also cautions against assuming a universal ranking.
