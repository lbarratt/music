# Others · Upper voices and eighths

Luke chose **6 Send + B Both** for the stabbing groove. Continue with [core chord velocities](others-velocity.md) for the E4 comparison in attacks 2 and 9.

[Comparison player](../../local/archie/poly/stabs/index.html) · [MIDI and WAV pack](../../local/archie/poly/stabs/Upper%20voices.zip) · [First draft](others-poly.md)

Luke heard missing upper notes in Detail, especially in 3 and 10. He heard G4 moving to A4 with a tail under F4, and suggested attack 14 might have the correct lengths if effects account for the overlap. Use Live octave labels. A4 here is MIDI 81, 880 Hz. All edits are hypotheses from the supplied Others audio. Preserve the old Detail files and parked Short Set.

## Listening order

Keep Pulse selected. R switches between the reference and the current audition. Use [ and ] to jump to attacks 3 and 10, / for 14 and F for the full phrase. The MIDI downloads contain the selected notes and any retriggers. The player uses a common brighter, detuned test tone for all MIDI choices and matches whole-phrase RMS to −20 dBFS. Only Others plays the stem.

- **2 Steps** keeps every MIDI event in Detail attack 14. G4, A4 and F4 each last 490 ticks there, about 176 ms. Try the same spacing on measured eighths two to four in attacks 3, 5, 7, 10, 12 and 14. Attacks 2 and 9 also get upper voices where the peaks recur.
- **3 Tied** changes only A4 length in those six attacks, extending it through F4. **4 Echo**, **5 Room** and **6 Send** all use Steps MIDI. Echo adds one 172.4 ms A4 repeat at half amplitude. Room adds a short diffuse A4 tail. Send changes the tap level to −2, −1.5 and −5 dB for attacks 3, 5 and 7, repeating the settings at 10, 12 and 14.
- **1 Detail** recaps the first MIDI. **7 Pair** starts G4 one eighth earlier than Steps and gives A4 two eighths in 3 and 10. **8 Overlap** (Repeat.mid) lets G4 persist longer in 3, with A4 extending through F4. **9 Later** delays the upper strikes relative to Pair. The original 3 has only one explicit A4 and 10 has none. Near 2.10 s the 880 Hz band swells again. The measured high-frequency rises in 3 and 10 are within about 5 ms of the existing subdivisions. Moving the entire chord seems unwarranted.

## Evidence and limits

Across 36 internal eighth boundaries, compare 10–40 ms after each boundary with the preceding 20 ms. The 3–8.5 kHz band rose on all 36, median +5.62 dB. Even across seven boundaries with unchanged Detail keys the median rise was +5.87 dB, versus +0.20 dB at 500–1,200 Hz. This supports a periodic brightness change. It cannot identify the modulation source or distinguish retriggered synth envelopes from a global processor.

Pulse uses the median first-pass level curve per band, relative to each eighth's own mean in dB. It applies the same five shapes to test-tone partials in every sounding eighth. Held uses no shape. Hits splits all sustained notes at internal boundaries. Both combines them. For unchanged Detail pitches, the second pass median 3–8.5 kHz rise was 6.04 dB in Others, 1.23 in Held, 6.00 in Pulse, 1.99 in Hits and 6.87 in Both. These numbers depend on the audition instrument. The 8.5–16 kHz rise for Pulse still overshoots the reference by 1.63 dB.

From the third to fourth eighth, stereo energy within 18 Hz of 880 Hz fell by 2.0, 1.6 and 5.0 dB in 3, 5 and 7, then 0.9, 1.3 and 5.9 dB in 10, 12 and 14. At 14 the 440 Hz band rose by 2.3 dB. Shorter notes with a varying return are worth comparing. Send approximated the 880 Hz change better than a fixed tap on these three second-pass events, but a lower A's harmonics, unison beating or changed velocity could also explain the decay. A4 as a separate voice and delay automation remain unconfirmed.

The ignored [local scripts](../../local/archie/poly/stabs/) run from the repository root with NumPy and SciPy and the parent poly folder on PYTHONPATH. Run measure.py, prepare.py, overlap.py, render.py, tails.py, compare.py, package.py and check_pack.py in order. Use fresh output paths to change estimates. The Rust [retrigger command](../commands.md#editable-midi) splits at cuts.json. The 36 cuts preserve the existing off-grid timing. Original and retriggered clips match by active pitch and velocity throughout. Steps has 120 notes, Steps-Hits has 247. No Live placement in this pass.
