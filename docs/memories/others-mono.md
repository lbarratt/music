# Strike in mono

Luke preferred **3 Strike** in [the attack study](others-both.md). He heard the upper notes lose more body in mono than in Others. Luke chose **4 Hybrid** here. Continue with [the four disputed stabs](others-inner.md). Same 247 Ghost events, 33 beats at 174 BPM. No Live Set changes.

Run `bazel build -c opt //:music` and `sh local/archie/poly/strike-mono/audition/launch.sh` on the studio Mac. Open the printed URL. Leave Match RMS on. Press **M** and compare **1 → 4 → R** in mono. Press **M** again to check the width, especially **3 vs 4**. **W** toggles Dry and the existing Pro-R 2 Room preview.

| Key | Take | Full phrase | 1.6–3.5 kHz | 3.5–8 kHz | Mono 1.6–3.5 kHz relative to full stereo |
|---|---|---:|---:|---:|---:|
| R | Others | −0.62 | −0.61 | −0.70 | −6.82 |
| 1 | Strike | −1.01 | −1.81 | −2.16 | −10.56 |
| 2 | Focus | −0.70 | −1.15 | −1.14 | −9.94 |
| 3 | Centre | −0.88 | −0.86 | −1.55 | −7.40 |
| 4 | Hybrid | −0.60 | −0.52 | −0.81 | −6.86 |
| 5 | Blend | −0.49 | −0.71 | −0.72 | −9.37 |

The first three measurements give the change in dB from stereo RMS to (L + R) / 2 in each range. The last column includes the original spectral balance. On Strike the 1.6–3.5 kHz band already sits 2.54 dB below Others at matched stereo RMS. Folding adds 1.20 dB to that gap. Hybrid closes most of it across both passes. Room gives −0.65 dB overall and −0.58 dB at 1.6–3.5 kHz for Hybrid. In dry mono it still trails Others by about 0.64 dB at 3.5–8 kHz. Listen for a narrower attack or a changed tone on high sustained notes.

## Pitch versus frequency

Use [midi compare](../commands.md#compare-audio-by-note) with 12 harmonics and 135 ms windows. Consider the first 32 beats, velocity above 35, pitches at MIDI 65 and above. Remove shared bands. Sum linear powers across each note's remaining harmonics before calculating the fold change, then take the median. Upper fundamentals survived well in Strike (−0.29 dB vs −0.61 in Others, 118 observations). Harmonics 4–8 lost 1.86 dB vs 0.55 in Others, with just 29 usable observations. Many top notes overlap other voices, so the full-band evidence is stronger. Low notes also have upper harmonics. Their isolated renders were deliberately left unchanged.

## Serum 2 edits

The original A/B unison settings are three voices each, blends 79/68, width 100, Rand Phase 40%. All additions use a slot-local note curve, zero at MIDI 62 and below, full by 65. Level changes multiply note by velocity unless specified. Modulation amounts below are percentage points.

- **Focus** reduces A blend by 33 and adjusts A/B levels by +6/−3. No direct width edit.
- **Centre** sustains the existing centred C voice on higher keys at +29. Note × Env 4 subtracts 11.6 at the attack to avoid doubling the stab. The side signal before playback trim differs from Strike by under 0.00000006 peak.
- **Hybrid** combines those exact changes. Manual mode exposes Mod 11 for blend, 12 for A level, 14 for C level and 15 for attack compensation. B level stays at −3 relative to Strike.
- **Blend** tests a stronger change on both oscillators without extra C. Blend depths are −40/−38 and level adjustments +5/+3.

## Reproduction

See [local scripts](../../local/archie/poly/strike-mono), [measurements](../../local/archie/poly/strike-mono/audition/choices.json), [split register checks](../../local/archie/poly/strike-mono/verify.txt) and [native exports](../../local/archie/poly/strike-mono/audition/Strike%20Mono.zip). The coarse, fine, detail and matched control grids contain 179, 179, 144 and 7 settings respectively. The search uses FFT bands. The listening table uses fourth-order Butterworth band-pass filters on the full stereo phrase at 48 kHz. All dry chains match the standalone renders byte for byte. The lower-only renders null against Strike. Serum exports retained the processor fields and embedded wavetable, with manual Live loading still untested.

The Rust comparison computes mid and side spectra in two FFTs per input. Stereo power is their sum. On the original pair, direct fold readings agreed with separately rendered mono WAV measurements within 0.000004 dB across 2,964 harmonic readings per file above −90 dBFS. Regression tests cover in-phase, polarity-reversed, single-channel, gain-scaled and silent inputs.
