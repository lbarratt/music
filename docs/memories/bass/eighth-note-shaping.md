# Eighth-note shaping on candidate B

**Audition Filter and Combined first.** Combined follows the movement of the second and third harmonics most closely. Filter did slightly better on overall level movement in the held-out phrase. Their held-out scores are close. The producer's listening preference is still open.

Everything here processes the existing [B recording](release-sweep.md) offline. B is Saw 3 with Ae Release 0.42499998211860657. Its two channels are identical. The original MIDI, capture, transport and Live Set were untouched.

## Listen

- `local/archie/shaping-audition/index.html` uses all eight sustained notes for fitting.
- `local/archie/shaping-01/index.html` fits only the first four. Jump to bar 5 to hear the held-out half.
- R selects the stem, B the unchanged capture, S a static low-pass, V volume only, F the moving filter and C the combined treatment. Space plays or pauses. Compare S with F to hear how much comes from the sweep. F and C are separately optimised, so their cutoffs and resonance also differ.
- WAVs in both folders begin at 66.3.1 with the same leading silence, 546,207 frames at 48 kHz, stereo 24-bit PCM. Global gain matches the stem's mono RMS of −17.73 dBFS. The reference and B are byte copies. No limiter or local time alignment was used.

## Settings fitted across both halves

The control period is 172.414 ms at 174 BPM. Peak times are relative to each eighth-note boundary and repeat continuously through rests. Cutoff moves linearly in octaves, gain linearly in dB. The 12 dB/octave low-pass has a continuous 5% opening ramp and a 95% descending saw. Gain follows the filter in the combined treatment.

| Take | Cutoff high to low | Q | Cutoff peak | Gain depth | Gain peak | Gain rise |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Static | 95.63 Hz | 0.566 | — | — | — | — |
| Volume | — | — | — | 0.80 dB | 59.27 ms | 95% |
| Filter | 103.50 to 75.60 Hz | 0.781 | 25.86 ms | — | — | — |
| Combined | 112.74 to 73.10 Hz | 0.659 | 28.02 ms | 1.36 dB | 25.86 ms | 80% |

Gain rises slowly and falls quickly. The combined gain falls while the filter is relatively open, keeping the level steadier as the timbre changes. These are settings for the Rust state-variable filter. Recheck the response and phase if translating them to another device.

| Take | Level pulse dB | Second / fundamental pulse dB | Third / fundamental pulse dB | Harmonic distance | Active envelope error dB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reference | 0.84 | 2.86 | 3.68 | 0 | 0 |
| B | <0.01 | <0.01 | <0.01 | 0.165 | 1.18 |
| Static | <0.01 | <0.01 | <0.01 | 0.076 | 1.51 |
| Volume | 0.45 | 0.02 | 0.01 | 0.164 | 1.21 |
| Filter | 0.33 | 1.64 | 2.73 | 0.077 | 1.37 |
| Combined | 0.47 | 1.83 | 3.00 | 0.074 | 1.47 |

Pulse depth is the median fitted peak-to-trough variation at 5.8 Hz across sustained notes. It ignores phase. The [whole-clip metrics](patch-comparison.md) include short notes too. Static filtering accounts for much of the average tonal improvement. The combined take still underestimates the pulse depth, and all three treatments increase active envelope error relative to B.

## Test on a separate half

For the default search, fit notes 2, 5, 7 and 9. Freeze the parameters and evaluate on notes 11, 14, 16 and 18 after beat 16. The table describes that run only. The repeated halves are related musical material.

| Take | Training loss | Held-out loss | Level motion error dB | Harmonic motion error dB | Harmonic bias dB |
| --- | ---: | ---: | ---: | ---: | ---: |
| B | 1.653 | 1.916 | 0.504 | 2.092 | 6.504 |
| Static | 0.610 | 0.783 | 0.504 | 2.092 | 1.235 |
| Volume | 1.559 | 2.045 | 0.618 | 2.092 | 6.510 |
| Filter | 0.587 | 0.773 | 0.483 | 2.115 | 1.239 |
| Combined | 0.429 | 0.777 | 0.622 | 1.772 | 1.211 |

The last three columns are held-out RMS errors. Use [the same sustained-note measurements](release-sweep.md) at 10 ms hops. Subtract the reference trace from the candidate trace in dB. Measure variation around the mean error within each note for level and both harmonic ratios. Also measure the mean offsets of the two ratios. Weight each note equally and average the squared ratio errors over the two harmonics. Loss is squared level error plus squared ratio motion error divided by 9 plus squared ratio bias divided by 36. These exploratory weights give equivalent cost to 1 dB of level movement error, 3 dB of harmonic movement error or 6 dB of static harmonic bias. They have no listening calibration.

The first-half volume fit does poorly on the second half. There is no clear evidence of a single fixed broadband ducking pattern. A matched rhythmic effect cannot establish which tool or sidechain trigger was used. Before increasing complexity, listen for whether the higher notes lose level and whether the first and second phrases need different timing.

## Reproduce

The [Rust optimiser](../../../crates/timbre/src/shaping.rs) evaluates actual filtered samples. It tries coarse settings and refines the best three starts by coordinate search over five decreasing step sizes. The combined search adjusts both stages independently. This is a local search. The full-phrase refit has no validation partition.

```sh
bazel run -c opt //:music -- experiment shape local/archie/check-split
bazel run -c opt //:music -- experiment shape --whole-phrase local/archie/check-whole
d=local/archie/check-whole
bazel run -c opt //:music -- --json experiment timbre "$d"/{B,Static,Volume,Filter,Combined}.wav > "$d"/metrics.json
```

The command requires a fresh output directory, the two release-audition inputs and the approved MIDI. It produces six WAVs and `fit.json` with full precision settings and score breakdowns. The HTML pages are local snapshots. A second split run produced byte-identical WAVs. An independent NumPy calculation on the exported audio matched all training and validation losses within 0.00001.
