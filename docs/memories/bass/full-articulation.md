# Archie · Full articulation and missing harmonics

Luke preferred A by a small margin over T in the [three-note test](muted-pluck.md). He hears a timbre difference even with a 400 Hz, 24 dB/octave high cut and noticed a deficit from 600 Hz to 2 kHz in SPAN. His four screenshots show a high cut on the reference Pro-Q instance and a flat curve on Articulated. Use identical monitoring on both takes for the next listening pass. Measurements below use the aligned audio. The full-phrase listening choice is pending.

## Audition

Open `local/archie/articulation-phrase/index.html`. Press Space to loop from 66.3.1, then R for the stem, B for the previous [filtered saw and moving sub](phrase-audition.md), T for pulse tone and sub timing, A for T with articulation. H toggles a common fourth-order Butterworth low-pass at 400 Hz on every take. It approximates the listening test and does not model FabFilter's exact response. The player applies one constant RMS correction per take before the filter. The plot shows pre-filter power in sliding one-sixth-octave bands. The WAVs retain their levels.

B.wav, Both.wav (T), Articulated.wav (A) and Reference.wav are 48 kHz dual mono, 24-bit PCM, 546207 frames. All candidate audio comes from B and its aligned sub. No new capture or Live edits. The CLI generates WAVs and fit.json. The HTML player and metrics.json are local snapshots.

```sh
bazel run -c opt //:music -- experiment pluck --whole-phrase local/archie/new-articulation
```

The [Rust fitter](../../../crates/timbre/src/sub/pluck.rs) reuses notes 9–11 to set the shared 18 ms onset fade and release from 28 ms before note-off to 2 ms after. It remeasures B's sub delay and the second and third harmonic gains for each eighth across all pitches, including single-eighth notes. Skip the amplitude change on both sides of a connected transition. Apply the last release if the file contains enough tail. The original three-note fit and all its WAVs reproduced byte-for-byte. Full A and T match the previously auditioned passage sample-for-sample from the start of note 9 to the end of note 11.

## Measurements

Whole-phrase mono levels from the unfiltered files. The level error uses 25 ms RMS windows every 5 ms, floored at −50 dBFS, including gaps. Band values are integrated power relative to each file's total power, using a single full-length real FFT. The 250–400 Hz interval lies within 150–400 Hz. The dry source is the release-selected Saw 3 capture at `local/archie/shaping-audition/B.wav`, distinct from the later phrase B.

| Take | Level error (dB) | 150–400 Hz (dB) | 250–400 Hz (dB) | 600–2000 Hz (dB) |
| --- | ---: | ---: | ---: | ---: |
| Reference | 0 | −18.0 | −29.3 | −39.9 |
| B | 1.85 | −26.4 | −55.0 | −80.4 |
| T | 1.82 | −24.6 | −55.1 | −80.4 |
| A | 0.81 | −24.7 | −56.3 | −80.4 |
| Dry Saw 3 | 1.98 | −17.7 | −40.0 | −51.6 |

The cleaner rests contribute strongly to A's level score. This is an in-sample comparison. The 600 Hz–2 kHz gap is about 40 dB, but even the reference has only about −40 dB relative power there. This is not a suggested EQ boost. Short transients also contribute to the full-file spectrum.

For each of the six MIDI 27 notes, trim 30 ms from each end, apply a Blackman window and compare 140–172 Hz with 25–60 Hz using 1 Hz FFT bins. Median ratios are −15.6 dB for the stem, −42.6 for A, −42.5 for B and −82.7 for dry Saw 3. This region around the fourth harmonic is already weak at the source and remains audible through the 400 Hz high cut. The measurement does not identify the original oscillator or rule out separation leakage and other layers.

## Next experiment

Hold A's articulation and the sub fixed. Compare the sustained spectrum of richer Operator waveforms, starting with Saw 8 and Saw 16, both dry and through the existing filter. Check the fourth to eighth harmonic balance below 400 Hz first, then evaluate 600 Hz–2 kHz separately. Keep the earlier 3–8 kHz observation in [Others](layer-check.md) separate. The current moving low-pass may still be too restrictive. Audition before adding a second upper layer.

Verified the embedded PCM, switching, jumps and filter toggle with a mock Web Audio context. Computed response at 400 and 800 Hz was −3.01 and −24.12 dB. No browser listening test performed.
