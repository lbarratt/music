# Archie · F0 fourth harmonic and oscillator tuning

Luke chose [Pulse Decay](pulse-decay.md), candidate 3. Preserve its G0 settings. He heard a possible improvement with Fine on both oscillators at −8 to −18 cents. The EQ and tuning experiments are separate. See [Light +18](pulse-light.md) for the subsequent listening decisions.

[F0 player](../../../local/archie/fourth/index.html) · [Blind tuning](../../../local/archie/fourth/blind.html) · [Pulse Fourth preset](../../../local/archie/fourth/Pulse%20Fourth.SerumPreset) · [Pack](../../../local/archie/fourth/Pulse%20Fourth.zip)

## Native Serum 2 EQ

R selects the supplied bass stem, 1 the chosen Pulse Decay, 2 Light and 3 Fourth. X selects the original mix with 10 dB monitor attenuation. F focuses 155–195 Hz. Use the F0 loops and listen to the last two pulses of the long note. Use the same velocity MIDI at 174 BPM from 66.3.1. The Live Set was untouched.

Added a bell on WarmDull’s FX Bus 1 after the existing high pass, frequency 174.614 Hz, Serum resonance control 94, resting gain 0 dB. Matrix row 20 targets EQ Gain 1 (VST3 FXEQ module 101, parameter 5). LFO 8’s main curve maps 0, .76, .91, 1 to 0, 0, .85, 1. The auxiliary Note curve selects MIDI 29. This starts the cut about 378 ms into the note. Set the amount to −14 for Fourth or −10 for Light. The amount is a matrix control value. The direct sub, Solina Viola, prior envelopes and Fine controls retain their settings.

Compared 18 renders across three depths, three resonance values and two thresholds. The later threshold preserves short notes. Resonance 94 kept the response narrow with less overshoot than 99. Pulse Fourth best approximates the mean fall in the bass stem. Light is closer to the mix’s first-to-last change. The original mix includes overlapping sources, so there is no unique target.

| First to last eighth, 174.6 Hz | First long F0 | Second long F0 |
| --- | ---: | ---: |
| Separated bass | −10.55 dB | −13.50 dB |
| Full mix | −9.83 dB | −10.79 dB |
| Pulse Decay | −5.00 dB | −4.75 dB |
| Pulse Light | −9.72 dB | −9.62 dB |
| Pulse Fourth | −11.76 dB | −11.49 dB |

Used the same 96 ms mid-channel harmonic projections at 5 ms hops as the decay study. For the two long F0s after 380 ms, Fourth reduced mean absolute H4 error against the stem from 6.92 to 4.64 dB. Against the mix it rose from 3.73 to 6.16 dB. The deepest individual troughs still disagree. Maximum absolute changes in H1, H2 and H3 were 0.007, 0.023 and 0.130 dB or less. H1–H4 on G0 and short F0 changed by under 0.005 dB. The new neutral EQ introduces tiny sample differences. Both EQ snapshots recalled sample-identically in the warmed offline host. Checked the native Serum export’s EQ and matrix against the snapshot. No test inside Live.

## Fine controls

Tested −22, −18, −15, −13, −10, −8, −4, 0, +4, +8, +13 and +18 cents on A and B together against Pulse Decay. Holding the sub fixed changes relative phase as the note plays. Negative offsets were not consistently favoured. The first long F0 had its highest 75–220 Hz spectral similarity at −18 and 600 Hz–2 kHz at −8. The second preferred +18 and +4 respectively. Over eight held notes, 0 to −8 moved mean cosine similarity from .555 to .527 below 220 Hz (75 Hz lower bound) and .468 to .476 at 600 Hz–2 kHz. At −18 these were .496 and .381. No claim about the original synth’s tuning.

For each note longer than 500 ms, trim 40 ms at both ends, Hann window the mid and compare FFT magnitudes to the stem in each band. Equal note weighting. Harmonic phase increments in tuning.csv use 170 ms differences and are sensitive to beating and nulls. They do not identify a global pitch offset. The blind player pairs 0 with −8, −13, −18, +8 and +18 in shuffled order and swaps sides randomly. It matches full-phrase stereo RMS to Pulse Decay. WAVs in the pack retain raw levels.

## Local reproduction

Use the offline Serum harness from the repo root with `PYTHONPATH=local/au-lab/py:local/archie/decay`. Scripts in `local/archie/fourth/` use the existing decay assets. Run host.py for tuning renders, grid.py then finish.py for the EQ sweep and recall, tuning.py, detail.py and compare.py for measurements. Build with build.py after exporting the native preset, then run check.mjs and check-blind.mjs in Node for simulated Web Audio tests.
