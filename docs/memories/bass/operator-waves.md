# Archie · Operator saw comparison

Luke asked to freeze [A’s articulation and sub](full-articulation.md) for the full phrase. Only Osc-A Wave varies between candidates. Luke heard Saw 32 as added buzzing and preferred Saw 3 in the low end. Keep the Saw 3 version of A as the listening baseline for [Serum experiments](../serum/serum-offline.md).

## Audition

Open `local/archie/wave-audition/index.html` and press Space. M selects the full treatment in A, D the dry Operator capture and F the filtered saw alone. A selects Saw 3, keys 1–4 select Saw 8, 16, 32 and D. R always plays the original bass stem. H toggles the same 400 Hz fourth-order Butterworth high cut on every take. The player matches overall RMS before the listening filter. Start with A, 2, 3 and R on the first low trio, then check the muted pluck. Dry takes can be bright.

The WAVs keep a common calibration across oscillators. Place at 66.3.1 with leading silence intact, 174 BPM, 546207 frames, 48 kHz, dual mono, 24-bit. The player and metrics.json are local snapshots. The CLI regenerates the WAVs and comparison.json. Checked every embedded mono sample against the WAVs and exercised the switches, jumps, seek and high cut with a mock Web Audio context.

## Reproduce

For a new capture, use the isolated, muted Archie Capture Set with transport stopped, Loop off and Developer Mode enabled. Follow the [capture setup](../unattended-capture.md) and [Operator checks](../operator.md). Run `bazel run -c opt //:music -- operator waves` and use its saved JSON report. The report's outer labels describe the Sine guard around Saw 3. Read `changed.trials` for the five waveform takes.

For the saved run, no Live session is needed.

```sh
bazel run -c opt //:music -- experiment waves local/archie/waves-1798224285308.json local/archie/new-waves
```

The extension held Ae Release at normalised 0.425, checked 195 controls and restored the starting patch. The two Sine takes matched the offline bounce exactly. The parameter dumps before and after matched byte for byte, as did the new and earlier aligned Saw 3 recordings. Restored the transport position, Loop on and Developer Mode off. Left the Set unsaved.

The [offline renderer](../../../crates/timbre/src/sub/waves.rs) calibrates all five takes against `shaping-audition/B.wav` using a single Saw 3 gain. Sine-based alignment left offsets of 0, 1, 2, 3 and 4 samples respectively. Advance each by that amount to match the first nonzero Saw 3 sample. This requires the clean digital silence of the capture Set.

- Dry uses the calibrated capture.
- Filtered replays the existing eighth-note low-pass (about 113 to 73 Hz, Q 0.659), gain curve and C-trim pitch gains and makeup from `curves-audition/fit.json`. The Saw 3 replay must match `envelopes-audition/C-trim.wav` within 3e-7 per sample.
- Mix adds the processed difference from Saw 3 to `articulation-phrase/Articulated.wav`. The filter, fundamental crossover, second and third harmonic gains and edge fades are linear with fixed controls. This retains A’s sub, timing and articulation without refitting. Saw3-Mix matches A sample for sample.

## Results

Whole-phrase 600 Hz–2 kHz power relative to total power, in dB. The reference is −39.93 dB. H4 is the median 140–172 Hz to 25–60 Hz ratio on the six repeated low notes in Mix, using the [same windows as before](full-articulation.md). The reference is −15.57 dB. Lower harmonic distance is better.

| Wave | Dry | Filtered | Mix | H4 in Mix | Harmonic distance in Mix |
| --- | ---: | ---: | ---: | ---: | ---: |
| Saw 3 | −51.58 | −80.98 | −80.36 | −42.57 | 0.0641 |
| Saw 8 | −41.75 | −72.72 | −72.69 | −20.38 | 0.0266 |
| Saw 16 | −18.25 | −50.28 | −50.29 | −20.38 | 0.0259 |
| Saw 32 | −14.68 | −48.83 | −48.79 | −20.38 | 0.0259 |
| Saw D | −14.65 | −48.84 | −48.77 | −20.38 | 0.0259 |

All four recover most of the missing fourth harmonic. Saw 16, 32 and D also bring 250–400 Hz to −31.6 dB against −29.3 dB in the stem. Saw 32 minus Saw D in Mix has RMS 51.4 dB below Saw 32 at the exported levels. This small difference does not establish perceptual equivalence. Whole-phrase level error stays around 0.8 dB.

The improved harmonic score did not predict Luke’s preference. Check both low trios and the muted pluck separately. The measured gaps do not identify the original oscillator or justify adding sustained brightness.
