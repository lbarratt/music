# Archie · Others poly synth

Luke parked Short. The Short Set is unchanged. Start with the [eighth-note and upper voice comparison](others-stabs.md). The material below describes the first draft.

## Listen first

[Comparison player](../../local/archie/poly/index.html) · [Core MIDI](../../local/archie/poly/Core.mid) · [Detail MIDI](../../local/archie/poly/Detail.mid) · [Raw MIDI](../../local/archie/poly/Raw.mid) · [Performance](../../performances/others-poly.json)

R plays the supplied stem. 1 and 2 play Core and Detail through the same plain tone from the decoded MIDI. All three have −20 dBFS phrase RMS. Space pauses and restarts the selected loop by default. Compare pitch changes and rests before recreating the synth.

- Attacks 3 and 10 start at 1.753 and 7.269 seconds. The first has more sustained energy around 392 Hz. The second has a stronger 349 Hz line and an intermittent component near 660 Hz. The choice of inner notes is provisional.
- Attacks 5 and 12 start at 3.128 and 8.647 seconds. Listen for independent upper movement versus a change in brightness. Detail adds or extends upper pitches where the stronger upper partials might be separate voices.
- Check MIDI 57 at the pickup and attack 8 (5.372 seconds). The longer-window peaks around 227–228 Hz sit between A and B♭. The region also has energy near 1,100 Hz. Keep the clash at the pickup under review.

## How the draft was made

Read the unwarped stereo Others WAV from the lab, 44.1 kHz, beat 262 to 295 at 174 BPM. Keep the entire 33 beats from 66.3.1 including the pickup. The playback reference has 501,828 frames. The performance reference is a 48 kHz conversion trimmed to 546,207 frames. Clip length is 31,680 ticks at 960 PPQ.

The 312-note raw estimate uses peaks from both channels in 111 ms Hann windows every 5 ms, grouped across frames. This is a local spectral estimate. No NeuralNote comparison was run. For review, 10 ms stereo RMS with a 41 ms majority window at −19 dBFS identified 15 sounding regions. Moving the threshold from −18 to −20 dBFS shifted detected starts by at most 3.3 ms. The seven paired starts differ by 0.1–7.1 ms after subtracting 16 beats. These are audible thresholds, which may lag MIDI triggers. The 24–31 ms offsets from the eighth grid are retained.

Inside each region, divide the measured span evenly into its nearest number of eighths. Estimate pitches per slice from persistent peaks and review octave conflicts and transitions. Merge held keys, infer velocity from spectral level and preserve the gaps. These assumptions cannot recover exact retriggers, velocities, separate layers or key releases. The annotated [Core](../../local/archie/poly/Core.csv) and [Detail](../../local/archie/poly/Detail.csv) tables use zero-based eighths from the clip start and one-based attack numbers.

Core has 92 notes and Detail 114. The two four-bar passes start at eighths 2 and 34. Of 25 paired sounding slices, 22 have identical pitch sets in Core and 18 in Detail. Shared thresholds and manual decisions mean this only measures consistency. With separate longer windows, 206 of 208 Core pitch observations and 236 of 238 Detail observations have a local peak within 45 cents above −36 dBFS. Both explain all 161 prominent peaks tested between 180 and 900 Hz at −26 dBFS or stronger, allowing harmonics 1–4 within 45 cents. Harmonic overlap can satisfy either check. Neither measures note accuracy against ground truth.

## Repeat and verify

The ignored [analysis folder](../../local/archie/poly/) contains the exploratory NumPy/SciPy scripts. From the root, run `review.py` with the CLI path as its argument, then `check.py`, `audio.py`, `pack.py` and `verify.py` from that folder using repo-relative paths. Keep a fresh output directory for changed estimates. The feature cache and MIDI readbacks are reused. The Rust [MIDI commands](../commands.md#editable-midi) produced all three files and round-tripped their notes and lengths. The placement tests use the native addon and SDK class fixtures. No live placement was attempted in this pass.
