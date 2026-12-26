# Archie · Intermittent upper harmonics

Luke asked to keep A’s sub and articulation on the [WarmDull and Loquelic bases](oscillator-discovery.md) and add a second Serum 2 VST3 voice without a steady buzz. No preference between the layered takes has been recorded. The experiment used the existing clip, reference and local VST3 host offline. Live was untouched.

## Listen

Open [the local player](../../../local/archie/layer-audition/index.html). Space plays, R selects the stem, W and L select the unchanged bases. Loop Second lows (8.08–9.97 s) to hear the gaps or Muted pluck to check the transition. B solos the selected upper voice with a 12 dB monitoring boost. H switches the shared 400 Hz high cut. Full mixes are RMS matched in the player. The chart uses 45 ms windows every 5 ms and always shows the complete mix before monitoring effects.

| Key | Frozen base | B source | B filter HP / LP | Gain treatment | Upper error | Quiet excess | Late correlation |
| --- | --- | --- | --- | --- | ---: | ---: | ---: |
| 1 | WarmDull | Solina Viola 12.5% | 510 / 830 Hz | Pulse | 3.19 | 2.51 | 0.90 |
| 2 | WarmDull | Solina Viola 12.5% | 510 / 830 Hz | Accent | 5.79 | 0.80 | 0.87 |
| 3 | Loquelic | PWM LPF 50% | 420 / 1050 Hz | Pulse | 3.25 | 2.73 | 0.88 |
| 4 | Loquelic | PWM LPF 50% | 420 / 1050 Hz | Accent | 6.06 | 0.68 | 0.89 |

The [local ZIP](../../../local/archie/layer-audition/Archie%20-%20Layers.zip) includes 11 aligned WAVs, four dry VST3 presets, Listening.txt, B-gain.csv and fit.json. Place WAVs at 66.3.1, 174 BPM, Warp off. Play one mix or sum its base and its processed B stem at unity. Each sum matches within one 24-bit step. Base and reference files matched the prior WAVs byte for byte. The isolated B stems measured below −140 dBFS RMS under 250 Hz. The paired and B-only presets recall dry oscillators. The sub, filters and articulation are external. The CSV records the tempo-synced dB knots only.

## What the comparison measures

The [Rust fit](../../../crates/timbre/src/layer.rs) matches reference RMS to the base, measuring 600 Hz–2 kHz over MIDI-active 40 ms Hann windows every sixteenth of an eighth note. Levels are relative to base RMS and floored at −65 dB. Upper error is mean absolute level error in dB. Quiet excess averages only positive overshoot, including zero for undershoots, across frames where the reference band falls to −50 dB or lower. Late correlation is Pearson correlation of band levels from 5.86 s onward.

Without B the upper errors were 13.23 and 19.28 dB. A constant-gain B with the same filtering, attack and total B energy as Pulse gave quiet excess of 15.08 and 12.48 dB. Accent sacrifices some matching accuracy to deepen the dips. The late upper pulse was much clearer in the stem than the early one. Independent 45 ms measurements put late quiet levels (10th percentile while bass is active) at −57.6 dB in the reference, −58.8 and −58.6 for Pulse and −64.4 and −68.1 for Accent. The two Pulse fits are close. These are in-sample measurements. The separated stem may contain spill and the match cannot establish the original oscillator or modulation source.

## Repeat the experiment

1. Start with the [discovery outputs](oscillator-discovery.md). The local adapter `local/au-lab/layer-spectrum.py 0 1` run with python3 verifies the PCM digests of 2374 unique non-silent renders and caches 60 ms Hann spectra inside notes. Four workers used starts 0–3 and stride 4. Run `upper-rank.py` in the same script folder from the repo root using Python with NumPy and ffmpeg on PATH. It compares residual spectral shapes across both bases under 25 filters, scoring 360–2700 and 600–2700 Hz separately. These scripts and private inputs stay local.
2. Build `//:music` with Bazel in opt mode. For each base 237-0 and 112-3 run `bazel run -c opt //:music -- synth layer-bank <base.vstpreset> <fresh-output-dir> <donor.vstpreset> ...` using the base in serum-audition and donors in discovery-dry. The 12 shortlisted tables and saw control used IDs 018-0, 094-1, 125-0, 111-4, 035-5, 053-3, 010-2, 043-7, 148-1, 112-4, 028-4, 188-5 and 159-0. The [state helper](../../../crates/offline/src/patch.rs) copies the donor wavetable voice into B and enables it, then makes a separate copy with A off. Use single-voice discovery presets.
3. The local host script `python3 local/au-lab/layer-verify.py` expects the two banks in `local/archie/layer-search/<base-id>`. All 26 dry pairs verified to within 1.7e-7 peak of the sum of A and B. A fresh VST3 host rendered the two selected B-only saved states bit-identically. The VST3 processor returned the expected table data. Rendered B is independent of the chosen base.
4. Run `bazel run -c opt //:music -- experiment layers local/archie/layer-search local/archie/new-layers` to repeat the final 13 donors × 5 filters × 2 treatments × 2 bases. Input PCM files are 546207 mono little-endian f32 frames at 48 kHz. Use a fresh output directory. See [CLI](../../../crates/live/src/timbre.rs). Results in layers-fit3 were copied to layer-audition for packaging. Donors 148-1 and 028-4 won on a weighted score (80% Pulse, 20% Accent) including spectral, bright and quiet errors and late correlation. Several scores were close.
5. Only B passes through the zero-phase bandpass. A cosine ramp falls over the 4 ms before each strike and rises for 15 ms to tame overshoots found in the earlier fit. Each eighth has one gain offset and shares a 16-knot shape within its section. Split after 34 eighths. Fit by alternating weighted least squares in dB, then refine three times against the summed audio. Pulse expands below −46 dB by 0.45 dB per dB and Accent below −38 dB by 0.95. A smooth guard from 255 to 390 Hz protects the sub before and after gain modulation. Revisit the balance by adjusting the isolated stems first. Preserve both controls until Luke chooses.
