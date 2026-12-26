# Project memory

## Resume Archie

Luke accepted [Serum 2 Light +18](serum/pulse-light.md) as the working bass. Use that note for the native preset, performance MIDI, stem comparison and the separate audition Set. Further tuning can wait.

- [Archie handoff](archie.md) identifies the original project, source files, sample rates and 174 BPM grid. Check it before aligning audio.
- [Bass transcription](bass-review.md) records the first 19-note clip and hearing checks. Read before revising pitch or timing.
- [Operator and bass experiments](bass/README.md) cover articulation, sub and harmonic tests. Consult these notes for comparison metrics or the Saw 3 baseline.
- [Serum experiments](serum/README.md) cover the factory sweep, layering, modulation and listening choices. Consult these notes before refining the patch.

## Work with Live

The original project, SDK lab, capture Set and Serum audition are separate. Choose the saved Set that matches the task. Check the active Set and transport before making live changes.

- [Studio tooling](tooling.md) records architectural decisions, available instruments and integration tests to consider.
- [Performance replay](performance-replay.md) records MIDI timing, VST3 and AU comparisons, two-instrument recall and the SDK mute readback issue.
- [Offline Set editing](../live-set.md) covers changing an existing VST3 instance in a copy.
- [Live Beta setup](live-beta.md) covers building the Rust addon and using the SDK in **Archie Lab**.
- [Native bounce and alignment](audio-capture.md) describes SDK audio renders and comparison against the reference stem.
- [Unattended capture](unattended-capture.md) covers the Max device, CLI and transport restoration in **Archie Capture**.
- [Reversible Operator control](operator.md) describes an SDK edit with restoration. Check the [parameter inventory](../operator-parameters.md) for observed names and ranges.

Each experiment records what was known at the time. Earlier notes may propose tests completed in the next entry. Use the [command guide](../commands.md) and CLI help for current syntax. Audio, presets, Sets and audition players linked under `local/` live on Luke’s machine outside Git.
