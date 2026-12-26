# Archie project handoff

The working bass is [Short with oscillator C off](serum/balance.md#current-baseline). Use Archie Short - Stems for playback with the original stems. [Serum 2 Light +18](serum/pulse-light.md) documents the previous Set. The [project index](README.md) distinguishes the audition Set from the earlier lab and capture Sets.

## Source of truth

Luke authorized work with this local iCloud project. The working Live Set was open during the first inspection. These observations come from the saved file and WAVs. Unsaved changes in Live could differ.

- Project directory relative to the home folder: `Library/Mobile Documents/com~apple~CloudDocs/Music/Ableton/archie Project/`
- Saved Set: `archie.als`, Live Suite 12.4.17. Target tempo **174 BPM**, 4/4. Keep the original performance timing available.
- Full mix: `Samples/Archie.wav` (plural). The Set points to `../../Udio/2025 Dump/Archie.wav`. A binary comparison confirmed identical files on first inspection. No relink needed for analysis.
- Reference SHA-256: `189a98f7a49680b2346cb80155d2c54d5ac468687cc393ac25e3de290c935e5f`
- Stems: `Samples/Processed/Stems/Archie [2026-12-24 205437] (Bass).wav` and the corresponding Drums, Others and Vocals files. Treat the square brackets literally in file searches.
- The mix is stereo 16-bit PCM at 48 kHz (17,196,032 frames). Each stem is stereo 16-bit PCM at 44.1 kHz (15,798,854 frames). Both run about 358.251 s. Compare in seconds or resample before comparing sample indices.
- The saved Set contains an empty MIDI track, Source Full Track and the Source Track Stems group with four audio tracks. All five audio clips start at 1.1.1 with zero offset, Warp off and looping off. No baseline MIDI was found in the saved Set or project directory.

## Timing evidence

The drum stem supports 174 BPM closely. A first pass downmixed to mono, measured positive changes in log spectral energy across seven bands with 2,048-sample windows at 2 ms intervals, then scored eighth-note periodicity over 171–177 BPM in steps of 0.005. Approximate results follow. Bar numbers refer to the existing Live grid.

| Bars | Strongest local tempo near 174 | Most common onset offset from nearest eighth |
| --- | ---: | ---: |
| 17–32 | 174.04 BPM | +19 ms |
| 83–110 | 174.02 BPM | +19 ms |
| 165–222 | 174.04 BPM | −3 ms |

Bars 17–222 combined scored highest near 174.025 BPM. These measurements include detector bias, groove and shifts in arrangement. They establish a useful pulse but cannot settle the musical downbeat or identify a global correction. Keep 174 BPM. Check accents locally before warping, especially across breaks. For unwarped playback in the saved Set, seconds from 1.1.1 equal `((bar - 1) * 4 + (beat - 1) + (sixteenth - 1) / 4) * 60 / 174`.

## Earlier experiments

The [first patch comparison](bass/patch-comparison.md) found excess release energy in both patches. The [release sweep](bass/release-sweep.md) kept timing fixed while varying oscillator A release. See [bass experiments](bass/README.md) for the progression from Operator to layered sounds.

Luke confirmed the 19 notes and timing. Use [Archie Capture](unattended-capture.md) to record Operator from the CLI. It is a separate Set in the lab project, copied before the latest listening-session save. Its top-level tracks are deliberately muted. Keep the [native bounce and aligned reference](audio-capture.md) for regression checks.

The [Live Beta experiment](live-beta.md) placed the candidate in the isolated lab copy at 66.3.1. The original stable Set remains separate. The lab copy was taken before the last stable save. The raw MIDI remains a local file. Start with the [bass review](bass-review.md) for listening decisions. Keep 82.3.1 onward as a contrasting passage with active drums. Its signal and pitch pattern were inspected during selection, so use a fresh passage for a blind benchmark. See [tooling decisions](tooling.md) before changing the environment.
