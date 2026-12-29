# Others · Core chord velocities

[Player](../../local/archie/poly/velocity/index.html) · [MIDI and WAV pack](../../local/archie/poly/velocity/Chord%20velocities.zip) · [Velocity changes](../../local/archie/poly/velocity/Changes.csv)

Luke chose **4 Phrase** as closest overall. Use [others-phrase.json](../../performances/others-phrase.json) for that MIDI and the aligned reference. Continue with [inner voices and brightness](others-weight.md) to check attacks 2, 3, 9 and 10.

Luke preferred [Send 6 with Both](others-stabs.md) over Pulse for the stabbing groove and heard a quieter E4 in attack 2 of Others. The [earlier performance](../../performances/others-send-both.json) points to Steps-Hits.mid and the reference. Only the audition audio includes the five-band pulse and variable A4 delay. No Live edits.

## Listening

Start at attack 2. R switches to Others and back. E loops the last two stabs and switches between 2 and 9 on subsequent presses. F restores the whole phrase. Gold notes show velocity changes. Space restarts by default.

- **1 Baseline** preserves the previous Send-Both.wav and Steps-Hits.mid byte for byte.
- **2 E4 only** changes the final E4 from 97 to 69 in attack 2 and 95 to 68 in 9.
- **3 Chord** changes only those two stabs. In G3, B♭3, C4, E4 order, attack 2 goes from 102, 86, 84, 97 to 120, 83, 65, 82. Attack 9 goes from 107, 89, 93, 95 to 126, 86, 72, 80.
- **4 Phrase** includes Chord and applies smaller corrections elsewhere. It changes 193 velocities in total. All versions retain the pickup, timing, pitches, 247 strikes and upper line from F4 upwards.

## Measurements

The target is the seventh stab at 1.409 and 6.927 seconds. Live E4 is MIDI 76. Measure mean stereo power in a 168 ms Hann window at onset, using 659 ± 16 Hz and 392 ± 12 Hz. Positive values mean the E4 band exceeds G3.

| Attack | Others | Baseline | E4 only | Chord and Phrase |
| --- | ---: | ---: | ---: | ---: |
| 2 | −1.47 dB | +3.49 dB | −1.54 dB | −1.39 dB |
| 9 | −2.65 dB | +2.46 dB | −2.47 dB | −2.49 dB |

C4 relative to G3 also exceeded the stem by 6.07 and 4.41 dB. Chord reduces those differences to −0.11 and −1.77 dB. The test tone scales amplitude as (velocity / 96)^1.7. Velocity is a convenient mix control here. Overlapping partials, unison, filter response and the separated stem can all affect these measurements. Recheck on the intended patch.

For each core note through E4, integrate power within ±2.4% of the fundamental, rounded to whole Hz with a minimum half-width of 12 Hz. Subtract the chord mean in dB to compare relative levels. Fit the first pass and transfer each offset to the matching pitch and stab in the repeat. Leave unmatched voices unchanged. Outside the target stab, use 70% of the difference limited to ±3 dB. Apply a common trim per first-pass chord to preserve estimated summed voice power before converting to MIDI velocity.

Across the second pass the mean absolute difference per core note fell from 1.77 to 1.08 dB. Phrase improved 21 of 25 stabs, with exceptions at 10.1, 12.3, 13.1 and 14.1 (attack.stab, one-based). A 135 ms window starting 10 ms later gave 1.74 vs 1.13 dB. This measures relative fundamental levels only. The repeat was inspected while diagnosing E4.

Run [study.py](../../local/archie/poly/velocity/study.py) and [pack.py](../../local/archie/poly/velocity/pack.py) from the repository root with NumPy, SciPy and the poly, stabs and velocity directories on PYTHONPATH. The study uses the existing Rust MIDI encoder and decoder in target/debug/music and checks unchanged samples outside edited notes. The pack checks embedded assets. Run node verify.cjs from the velocity folder for a mock playback and keyboard test.
