# Archie · Note-relative harmonic decay

Luke chose candidate 2 in the [width study](poly-ducking.md). Preserve Pulse Width as the control. Luke chose Pulse Decay (3) for the [fourth harmonic study](pulse-fourth.md). No changes to the Live Set, original presets, MIDI, sub or B unison.

[Audition](../../../local/archie/decay/index.html) · [Native preset](../../../local/archie/decay/Pulse%20Decay.SerumPreset) · [Pack](../../../local/archie/decay/Pulse%20Decay.zip) · [Measurements](../../../local/archie/decay/measurements.csv)

Use R for the separated bass, 1 for Pulse Width, 2 for G0 only, 3 for Pulse Decay and X for the supplied full mix. F focuses the 120–200 Hz region. The full mix plays 10 dB lower in the player. Graphs use the original levels. Load Pulse Decay in Serum 2 with the existing Pulse 174 MIDI velocities at 66.3.1 and 174 BPM. To hear G0 alone over the unchanged F0 control, bypass matrix rows 14, 15 and 16 (one-based). WAVs align unwarped.

## What changed

Serum 2.1.5 VST3. Key curves isolate MIDI 31 and 29. LFOs 7 and 8 run in envelope mode at 0.8 Hz, independent of the existing eighth pulses. The shapes return to zero between 1.20 and 1.25 s, after all current note-offs. Revisit this for longer notes. Values below are matrix amounts.

- G0 starts with Filter 1 cutoff −2.50 and resonance +30. LFO 7 adds −1.85 cutoff, −20 resonance and −11.5 to WarmDull volume. Depth reaches 0%, 24%, 84% and 100% at 280, 450, 665 and 1000 ms. The short G0 pickup also gets the initial tone change.
- F0 starts with cutoff −1.95 and WarmDull volume −2. LFO 8 adds −2.10 cutoff, reaching 0%, 85% and 100% at 275, 390 and 640 ms. This deliberately leaves a smaller reduction at 175 Hz than the separated stem exhibits.
- After probing filter and resonance response, compared 24 combinations over notes 2 and 9–10. Independently ranked G and F by mean absolute H2–H4 level errors, with weights 34/56/10 and 31/46/23 percent and equal note weights. Checked notes 11 and 18–19 afterwards. Both passes informed the initial design.

## Separation and the wash

Project the stereo mid onto DC and six nominal harmonics simultaneously with 96 ms Hann weights, every 5 ms within each note. Compare the first and last eighths by median dBFS. This statistic differs from the earlier transient study’s short windows.

| Component | Pass | Bass stem | Mix | Width | Decay |
| --- | --- | ---: | ---: | ---: | ---: |
| G0 H3 · 147 Hz | 1 | −7.24 | −8.01 | +0.25 | −7.35 |
| G0 H3 · 147 Hz | 2 | −7.29 | −8.29 | +0.33 | −7.12 |
| F0 H4 · 175 Hz | 1 | −10.55 | −9.83 | +0.42 | −5.00 |
| F0 H4 · 175 Hz | 2 | −13.50 | −10.79 | +0.59 | −4.75 |

G0 H3 mean absolute error against the stem falls from 3.61 to 0.90 dB on the first long note and 5.42 to 3.25 on the second. The broad decay appears in the mix, making a pure separation artifact unlikely. F0 H4 overlaps Others and the local phase relationship varies markedly. Separation may change the apparent depth. The second long F0 H4 error falls from 10.94 to 5.13 dB, with a small H2 regression from 1.77 to 1.80 dB.

Luke hears a subtle reversed or washy sound. The pickup makes “second G0” ambiguous. Both long G0s have their own loop. On the later one the mix has brief 147 Hz minima near 6.06, 6.23, 6.41, 6.57 and 6.76 s. The first long G0 has much shallower dips. The timing persists with 68 and 130 ms windows, but the depth varies. The new patch follows the slower fall and misses those dips. They could reflect interference or pitch motion. No evidence sufficient to identify reverse audio, convolution or delay. Leave this low priority.

## Local reproduction

Under `local/archie/decay/`, use `metrics.py`, `wash.py` and `dips.py` with the stereo arrays from the width study. Run `search.py`, then `finish.py` using the existing local VST3 harness and `PYTHONPATH=local/au-lab/py` from the repository root. Both VST3 snapshots recalled sample-identically after warm-up. Other pitches differ by at most −87 dBFS RMS measured from 50 ms after onset to note-off. Serum saved the native preset in an isolated editor. Oscillators, LFOs and matrix settings matched the VST3 export. No audition inside Live yet. Run `package.py` and Node `check.mjs` for the archive and simulated Web Audio checks.
