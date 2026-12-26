# Light +18 parameter search

**Listening update.** Luke chose Forward in all three direct comparisons. See [Forward tuning and attack](forward.md). Keep [Light +18](pulse-light.md) as the earlier baseline. The reference is Luke's separated bass stem. Every render uses the same velocity-edited [Pulse performance](../../../performances/light18.json) at 174 BPM. No change to the lab Set, source preset or MIDI.

[Level-matched player](../../../local/archie/light18/listen/index.html) · [VST3 presets and MIDI](../../../local/archie/light18/listen/Presets.zip) · [Metrics by region](../../../local/archie/light18/listen/comparison.csv) · [Independent timbre check](../../../local/archie/light18/listen/independent.json)

In labelled mode, R selects the reference, 1 Light +18, 2 Balanced, 3 Body and 4 Forward. Space toggles playback. F isolates 170–400 Hz with 6 dB of monitoring gain. Check the full bandwidth too. Use the last nine notes to hear the higher-velocity repetition. Blind mode randomises the six pairings and take order. Player audio is embedded 48 kHz stereo PCM24. Each take has a single constant gain to match the stem's full-phrase stereo RMS. The VST3 exports and raw WAVs retain their own levels.

## Method

[Search guide](../../optimisation.md) · [VST3 inventory and recall](vst3-parameters.md)

Fit beat 0 up to beat 17 relative to 66.3.1 (281,379 frames, notes 1–10). The final 16 beats (notes 11–19) were excluded from the loss. They use a different velocity range and upper-layer modulation. The entire clip plays continuously. The suffix is measured after candidate selection. This is a within-phrase check. The third search was designed after seeing both earlier comparisons. Neither this check nor a lower score proves an audible preference.

All three runs held the wave files, both Fine values at +18 cents, B unison, direct sub parameters, note-specific G0 and F0 modulation settings and MIDI fixed. Shared filtering and the global amp envelope can still change those notes. The earlier sound design decisions are documented in [native Pulse](native-pulse.md), [decay](pulse-decay.md) and [fourth harmonic](pulse-fourth.md).

- **2 Balanced** · [config](../../../searches/light18-balanced.json) · [report](../../../local/archie/light18/optimisation-balanced/report.json) · [WAV](../../../local/archie/light18/optimisation-balanced/best/patch.wav). 97 evaluations. More weight on full-spectrum shape and level movement than Forward. Filter 1 moves from 45 to 49 Hz, resonance 10 to 3. B position moves from 32 to 31. Amp attack goes from 10 to 8.9 ms. My first audition recommendation.
- **3 Body** · [config](../../../searches/light18-body.json) · [report](../../../local/archie/light18/optimisation-body/report.json) · [WAV](../../../local/archie/light18/optimisation-body/best/patch.wav). 79 evaluations. Leaves oscillator B, Filter 2 and amp attack fixed. Filter 1 moves to 51 Hz with some drive. Closest of the new takes to the old 600–2,000 Hz error.
- **4 Forward** · [config](../../../searches/light18.json) · [report](../../../local/archie/light18/optimisation/report.json) · [WAV](../../../local/archie/light18/optimisation/best/patch.wav). 100 evaluations. The original search prioritised the missing low harmonics. Filter 1 moves to 52 Hz. B position moves to 40, Filter 2 from 530 to 366 Hz and attack to 4.1 ms. Largest 250–400 Hz change. Check whether the shorter attack loses groove.

## Results

All errors below favour smaller values. Harmonic distance is the separate timbre command's mean per-note distance between five pitch-relative power bands. Spectrum is the mean 4,096-point spectral distance. The active envelope column uses the timbre command's 80 ms envelope. Frequency errors use the search scorer's 85 ms time-resolved band energies. Absolute losses cannot be compared across different weighting configurations.

| Take | Harmonic distance | Last nine notes | Spectrum | Active envelope dB | 170–250 Hz dB | 250–400 Hz dB | 600–2,000 Hz dB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Light +18 | 0.04325 | 0.04183 | 0.13433 | 1.044 | 5.43 | 15.66 | 3.13 |
| Balanced | 0.03491 | 0.03439 | 0.13288 | 1.068 | 3.92 | 11.29 | 3.29 |
| Body | 0.03544 | 0.03522 | 0.13352 | 1.070 | 3.92 | 11.09 | 3.16 |
| Forward | 0.03553 | 0.03611 | 0.13511 | 1.097 | 3.82 | 7.08 | 3.23 |

Balanced improved 15 of 19 notes, reducing mean harmonic distance by 19.3% overall and 17.8% on the reserved notes. Its full-spectrum gain was small, about 1.1%. Light +18 retained the best active envelope and upper-band scores. None of the runs optimised stereo width or attempted to copy separation residue.

All three baselines were byte-identical to the existing Light +18 WAV. Each selected VST3 preset replayed with zero sample difference in a fresh instance. A [repeat](../../../local/archie/light18/optimisation-replay/report.json) using Balanced's saved config reproduced the complete 97-row trial log and winning WAV byte for byte. The listening page was checked for PCM values, level matching, switching, loop points and voting with a mock Web Audio context. See the listening update above for the subsequent verdict.
