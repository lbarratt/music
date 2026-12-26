# Fitting the eighth-note envelopes

Luke heard most of the original groove in [candidate C](eighth-note-shaping.md). He suggested independent envelope shapes, MIDI velocity, a MIDI clip pitch envelope, and possibly layered oscillators. These experiments leave the Set, MIDI, note timing, pitch and Operator capture unchanged.

**Start with C and toggle T.** A constant gain change per MIDI pitch made the largest measurable improvement in note levels. The more flexible curves made a small improvement to the held-out motion score. Listening preference is open.

## Audition

- `local/archie/envelopes-audition/index.html` compares the full-phrase fits against the exact C from the previous audition. R selects the stem, C the previous combined fit, S the six-point curve and D the twelve-point curve. T toggles the level correction by pitch for each candidate. Space plays or pauses. The plots show the filter and gain controls over 172.4 ms.
- `local/archie/envelopes-split/index.html` uses the earlier first-half C and learns from that half alone. Bar 5 jumps to beat 16. Note 10 crosses the boundary and is excluded from both fit and validation scores.
- Listen to the higher notes at 1.42–1.94 s and the repeated low notes from 2.61 s. The player embeds the adjacent WAVs. All start at 66.3.1 and retain 546,207 stereo frames at 48 kHz. The audition files use whole-passage mono RMS matching at −17.73 dBFS and 24-bit PCM. The analysis calibrates held-out level measurements with the first half only.

## Results

| Treatment | First half loss | Held-out loss | Held-out note level MAE | With pitch trims |
| --- | ---: | ---: | ---: | ---: |
| C | 0.4287 | 0.7772 | 1.283 dB | 0.274 dB |
| Smooth | 0.4229 | 0.7775 | 1.278 dB | 0.278 dB |
| Detail | 0.4074 | 0.7726 | 1.286 dB | 0.287 dB |

The motion loss follows the [previous weighting](eighth-note-shaping.md) using four sustained notes per half. Its within-note centring makes it insensitive to a constant gain per note. The independent note level statistic covers nine complete notes per half. It averages the dB difference over 80 ms Hann RMS frames with centres from 55 ms after each onset to 45 ms before note-off, then averages absolute note errors. The repeated halves are related. The 0.6% relative improvement for Detail is weak evidence for a more complex curve.

The [Rust optimiser](../../../crates/timbre/src/curves.rs) starts with the corresponding C controls. It fits periodic Catmull–Rom splines for log cutoff and dB gain with a numerical Jacobian, damped least squares, step reduction and a penalty on second differences. Reported losses exclude this penalty. The two-pole filter and resonance stay fixed to the matching C fit. Input is dry B to avoid filtering twice. The original C is reproduced to within 0.0000002 full scale before copying its WAV into each comparison.

On the full phrase the Detail filter spans roughly 66–134 Hz and peaks 44 ms into each eighth, compared with C's 73–113 Hz and 28 ms. Detail's gain peaks around 14 ms and falls as the filter opens. Its third harmonic relative to the fundamental moves 3.18 dB at 5.8 Hz, compared with C at 3.00 dB and the reference at 3.68 dB. The full-phrase fit uses all eight sustained notes and has no test partition.

For the separate level test, average the difference in interior RMS dB by pitch across training notes. Hold each trim until the next note and transition over 8 ms. After global matching, C's full-phrase changes are approximately −1.23, −0.02, +0.23, +1.20 and +2.56 dB for MIDI 27, 29, 31, 34 and 37 respectively. The active envelope MAE over the entire phrase drops from 1.47 to 1.06 dB. This does not establish any original velocity mapping.

## Velocity, bends and layers

- The approved MIDI and both saved lab clips contain 19 notes at velocity 100. The capture inventory `local/archie/operator-1798156815082.json` has Osc-A Lev < Vel at 50, Ae R < Vel at 0 and Osc-A Lev < Key at 0. Dry B has nearly equal held levels across pitches. The moving filter attenuates high notes more. Measure the actual velocity response before translating these trims to MIDI.
- Both saved lab clips have empty Envelopes and PerNoteEventStore event lists. Only the reference recording is available for the original production. A clip bend could target individual attacks within the phrase. The WAV cannot establish where that control came from.
- Exploratory offline check on the bass stem and original full mix at 262 × 60/174 s. Estimate local frequency from phase change between Hann projections centred around each expected partial, dividing by harmonic number. On notes 6–8, the lowest component moves from approximately 48–54 Hz near 25–35 ms to 40 Hz by 75–115 ms using 64 ms windows 12 ms apart. It is weak in the attack and the partials disagree. The direction survives changing windows, but the magnitude is unreliable. The same pitches on notes 15–17 lack a comparable drop.
- As a diagnostic for a shared pitch curve, compare stem and C local frequency in cents, remove each note's mean error, and ask how well a change inferred from the fundamental predicts the simultaneous changes needed at H2 and H3. Use 96 ms windows 16 ms apart, 5 ms hops, retaining levels above −30, −38 and −42 dBFS respectively in both files. Over 30–130 ms on 14 attacks after gaps, applying that inferred change numerically to the upper traces increases mean absolute H2 error from 14 to 34 cents and H3 from 10 to 37 cents. The direction persists with 72 and 120 ms windows. This is a proxy for a common bend, not a rendered pitch test. The C filter alone produces apparent pitch motion with fixed MIDI. Avoid writing a curve directly from the lowest peak.
- Mean power near harmonics four through six is 0.98% of the total in the stem and about 0.004% in Detail. On the low repeated notes this band is especially prominent. Check a richer source spectrum or mild saturation before assuming multiple oscillators. Separation leakage and other instruments can contribute. The evidence leaves a separately moving low layer plausible.

## Repeat

Use the saved `shaping-01` and `shaping-audition` directories with their fit JSON, Reference, B and Combined WAVs. The CLI creates a fresh directory for each run. The HTML players are local snapshots.

```sh
bazel run -c opt //:music -- experiment curves local/archie/check-curve-split
bazel run -c opt //:music -- experiment curves --whole-phrase local/archie/check-curve-full
d=local/archie/check-curve-full
bazel run -c opt //:music -- --json experiment timbre "$d"/{C,C-trim,Smooth,Smooth-trim,Detail,Detail-trim}.wav > "$d"/metrics.json
```

The two independent runs produced identical WAVs. A separate numerical check on the exports reproduced the training and validation losses to within 0.00001.
