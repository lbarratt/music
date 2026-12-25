# Archie bass pilot

The reference and file locations are in [Archie project handoff](archie.md). This is a first pass from the existing Bass WAV. No NeuralNote export was available. The raw track is from a simple spectral estimator, so its note count cannot measure progress against Luke's workflow.

## Audition

The [Live Beta copy](live-beta.md) already contains the candidate at **66.3.1** with Operator on the muted Archie Bass Candidate track. That corresponds to 90.344828 s from the start of the unwarped reference. For an A/B with the raw file, keep the leading space and use the same instrument and gain for both. Compare with the bass stem, then with the full mix. Disable looping for this pass.

| Local artifact relative to repo root | Contents |
| --- | --- |
| `local/archie/bass-raw.mid` | 142 events from the frame-by-frame pitch estimate |
| `local/archie/bass-candidate.mid` | 19 manually reviewed pitch regions with original gaps and measured timing |

The main comparison spans eight bars to 74.3.1. A final beat allows for release through 74.4.1 (101.724138 s). Both files are format 0, 960 PPQ, 33 beats, with constant velocity 100 for a controlled comparison. No expression or pitch bends were inferred. macOS AudioToolbox parsed both, confirmed the expected event counts and found positive durations and no overlapping notes. First note onset is 26 ms after clip start.

## Listening decision

Luke listened in Live and confirmed the candidate notes and timing align with the source. Hold the 19 notes fixed for [sound matching](audio-capture.md). The following were uncertainties during transcription. Revisit them only if new listening evidence warrants it.

Times are absolute seconds in the original WAV. MIDI numbers avoid differences in octave labels.

| Time | Candidate decision | What to listen for |
| --- | --- | --- |
| 90.37 and 90.71 | Two attacks on MIDI 31 | There is a clear gap between them. Check the second attack and sustain before smoothing the 49–51 Hz movement. |
| 91.77–92.28 and 97.29–97.80 | MIDI 37 in two bursts each time | Highest priority. The strongest low component is 68–70 Hz but upper peaks around 132–133 and 199–200 Hz suggest MIDI 36. Compare both pitches and a slide into MIDI 34. |
| 92.96–94.72 and 98.47–100.24 | Three separated MIDI 27 events per phrase | The low peak moves and splits. The second repeat and energy near 78 Hz support 27. Check 28 by ear, and whether modulation explains the motion. |
| 94.85–96.09 and 100.37–101.61 | Two MIDI 29 events per phrase | Preserve the pickup across the four-bar boundary. The second note continues past the eight-bar selection. |

## Evidence and limitations

Luke suggested separation artifacts or filter automation as possible explanations for the low-frequency discrepancies. Similar peaks appeared in the original mix and the separated bass in the first inspection. Compare both with aligned windows and follow partials over time before assigning a cause.

The first eight bars have mean-square levels of approximately −17.7 dBFS for Bass and −40.5 dBFS for Drums after stereo averaging. In the corresponding eight bars at 82.3.1 (112.414 s), Bass is −18.9 dBFS and Drums is −15.1 dBFS. The contrast makes the later phrase useful for testing apparent retriggers under kicks. The two performances have differences, so avoid copying the first onto the second without checking.

The one-off analysis thresholded a 20 ms moving power average at −32 dBFS and retained regions longer than 35 ms. Fifteen sounding regions survived. A 117 ms Hann spectrum sampled roughly every 20 ms tracked the strongest low peak around 27–92 Hz with parabolic interpolation. Rounding each observation to a semitone and merging adjacent equal labels gave the raw MIDI. Comparison across repeats, harmonics and the original mix informed manual cleanup. Four regions had an internal pitch transition. Trigger boundaries there are approximate. No reusable tool or trained model was built.

To measure time saved, compare against a normal NeuralNote export and time the corrections to an agreed listening standard. Keep setup time separate and document wrong pitches, false retriggers, missed events and lost articulations.
