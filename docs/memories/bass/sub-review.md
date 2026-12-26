# Archie · Moving pitch and fixed layers

Luke confirmed the bright band in the [layer check](layer-check.md) and requested a comparison of the two sub hypotheses first. The bright layer remains separate. See the [full phrase audition](phrase-audition.md) for the listening decision.

## Listen

Open `local/archie/sub-review/index.html`. Space starts and pauses. R returns to the reference. A through E switch in sync, S toggles between the low band and bass stem, 1 and 2 restart the two trios. The model key and scores are collapsed initially. The graph shows the analytic magnitude of the edited low band. Try switching during the long middle note in each loop. The first trio has a stronger level pulse.

The comparison uses the original mono upper bass throughout. Each candidate edits only six low notes with 30 ms raised-cosine crossfades inside their boundaries. The rest of the reference remains audible. No changes to Live, the MIDI, the bright layer or the source files. Full WAVs retain the original 66.3.1 start and run for 546207 frames. Files ending in `-low.wav` contain only the low band throughout. The local HTML snapshot embeds mono 24-bit, 2 s extracts starting at 2.49 and 8.01 s with 15 ms seam fades. The CLI regenerates the full WAVs and JSON independently of that snapshot.

## Repeat

```sh
bazel run -c opt //:music -- experiment sub local/archie/new-sub
```

Use a new output directory. [The CLI adapter](../../../crates/live/src/timbre.rs) reads `local/archie/envelopes-audition/Reference.wav`, `local/archie/operator-224807.wav` and `local/archie/bass-candidate.mid`. These are aligned to beat zero at 174 BPM. Keep these private files local. Each audio candidate uses retimed and level-adjusted copies of the corresponding note from the recorded Operator sine. The level-matched bass stem versions are dual mono at 48 kHz.

## Measured results

Equal-weight mean of omitted-note shape scores. The long middle note gets the same weight as either short note. See `fit.json` for the shape parameters and the six individual fits per model.

| Key | WAV stem | Notes 6–8 | Notes 15–17 | All six |
| --- | --- | ---: | ---: | ---: |
| R | Reference | | | |
| A | Pitch | 93.5% | 91.1% | 92.3% |
| B | PitchGain | 95.9% | 91.4% | 93.7% |
| C | Pair | 86.8% | 85.6% | 86.2% |
| D | Triple | 94.0% | 89.3% | 91.7% |
| E | Five | 97.4% | 92.4% | 94.9% |
| Control | Fixed | 61.0% | 71.4% | 66.2% |
| Control | Gain | 65.7% | 72.6% | 69.2% |
| Control | FreePair | 86.5% | 85.4% | 86.0% |

- E beat B on all six notes. Its margin averages 1.2 percentage points. Both fit nine continuous parameters per trio. E uses a carrier at 42.45 then 40.59 Hz and four more copies at ±5.8 and ±11.6 Hz. At the same five-parameter budget A and D are close. Freeing the pair's spacing locally around 5.8 Hz added little. It settled at 5.798 and 5.786 Hz.
- B fitted centres of 42.45 then 40.58 Hz. Its instantaneous frequency deviations range from −4.04 to +7.61 and −3.71 to +6.57 Hz. Its independent gain curve swings 4.96 then 1.90 dB peak to trough. The second trio needs much less gain movement. These are fitted playback rates and levels. Do not apply those values to the whole MIDI clip.
- Five regularly spaced components can also describe the sidebands of a single modulated sound. These results cannot identify the original oscillator count, MIDI automation, or modulation routing. There are only two groups of three similar notes. Choose by ear before extending either model to another passage.

## Method and scope

[The fitter](../../../crates/timbre/src/sub.rs) takes the analytic signal of the reference mono low band. Its cosine transitions run from 0.35 to 0.60 and 1.34 to 1.70 times MIDI 27's nominal 38.89 Hz. The flat passband is about 23–52 Hz. A quarter-period lag on the recorded sine supplies its quadrature. Read positions wrap by complete periods within each note's sustain from 100 ms after onset to at least 30 ms before note-off.

Search for a carrier within 8 Hz of nominal, then refine by coordinate descent. A and B fit phase in radians using cosine and sine terms at 5.8 and 11.6 Hz relative to beat zero. Differentiate and divide by 2π for frequency deviation. B adds the same basis to unity linear gain. C, D and E use constant playback rates per trio and relative phase referenced to the first note's onset. In the report the signed spacing multiplies offsets [1, −1, 2, −2] and each layer stores in-phase and quadrature coefficients. Relative amplitudes are their Euclidean lengths.

For each omitted note fit the shared settings on the other two in that trio. Score the omitted interior every 2 ms using squared complex correlation without mean subtraction, |xᴴy|² / (‖x‖² ‖y‖²). This factors out one constant level and phase per note. The score assesses waveform shape, with no claim about predicting onset phase, loudness, attacks, tails or perceived similarity. The listening files use all three notes to fit each trio. Each note is phase aligned and matched to the reference low band's real RMS over the interior, excluding 30 ms at either end.

Independent checks reproduced all omitted-note scores within 0.05 percentage points using ideal complex trajectories. Verified exact equality outside the note spans against the exported reference, interior RMS within 0.001 dB and a common upper residual within quantisation error. The player payloads were checked against the WAV samples and switching tested with a mock Web Audio context.
