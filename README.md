# Music Production Notes

This repository records experiments in rebuilding tracks from rendered audio in Ableton Live. Start with the [documentation index](AGENTS.md) or the [first experiment](docs/first-experiment.md).

The first [Live Beta integration](docs/memories/live-beta.md) loads a Rust Node-API addon inside the Ableton Extensions host, places a local MIDI transcription and verifies the Arrangement against the file.

The Rust `archie` CLI can inspect the lab, verify the MIDI and [render an aligned pair of audio files](docs/memories/audio-capture.md) once Live has bounced the instrument.

For [unattended Operator capture](docs/memories/unattended-capture.md), open the separate **Archie Capture** Set in Live Beta. From the repo root, run `./bazel-bin/archie status` and then `./bazel-bin/archie capture`. The Max device records a stereo WAV, and Rust aligns it and reports the difference from the offline bounce.

For [reversible Operator control](docs/memories/operator.md), keep that Set open and enable Developer Mode. `./bazel-bin/archie operator list` exports the current [parameter inventory](docs/operator-parameters.md). `./bazel-bin/archie operator probe` captures Sine, Saw 3 and restored Sine in one SDK session.

For [offline patch comparison](docs/memories/patch-comparison.md), run `./bazel-bin/archie timbre` with the saved Sine, Saw 3 and bass stem WAVs available. Add `--json` for note-level measurements. No Live session is needed.

For the [Saw 3 release sweep](docs/memories/release-sweep.md), use `./bazel-bin/archie operator sweep` in the muted capture Set. The offline `timbre --json` report also compares level and harmonic movement inside sustained notes.
