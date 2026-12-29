# Project memory

## Resume Archie

Luke parked the bass at Short. For Others, start with [Ghost and Soft top](others-weight.md) and the [live VST3 player](../bridge.md). Keep [Phrase](others-velocity.md) as the MIDI baseline. See [upper voices and eighths](others-stabs.md) for the Send 6 + Both groove and [first poly transcription](others-poly.md) for the original 33 beats. Read the [MIDI tooling notes](../commands.md#editable-midi) for export, retriggering, placement and comparison.

Luke chose **Hybrid**. Open [the dry Hybrid Set](others-inner.md#dry-live-set) for the unmodified Ghost clip and Serum 2. Read [the four disputed hits](others-inner.md) for the E4 and A2 tests, annotated player and stereo tail measurements. [Strike in mono](others-mono.md) explains the patch and its upper harmonics. [Both and the first 40 ms](others-both.md) explains the stab. [Tap, Pluck and keyboard tracking](others-keys.md) covers the custom wavetable and the lower register. [Edge and the centred attack](others-edge.md) covers the first OSC C sweep. [Twin's A and B table sweeps](others-tables.md) explain the Edge baseline. Read [the Ghost saw sweep](others-saw.md) for Core, Twin and the earlier octave layers. See [the Others patch and tail evidence](others-sound.md) for the original hypotheses and [Micro cutoff on Others](others-micro.md) for the recorded gesture, the fixed versus fitted comparison, browser shortcuts and the quiet release gaps.

Open [Archie Short - Stems](../../local/Archie%20Lab%20Project/Archie%20Short%20-%20Stems.als) for the in-context comparison. The latest save plays dry bass on track 3. Mute it before activating track 8 for Short or 7 for the original bass. See the [audition setup](serum/balance.md#current-baseline) before changing the patch.

If revisiting the bass, use [forward-unison.json](../../performances/forward-unison.json) for the editable synth and Pulse MIDI. The [Filter 2 study](serum/alloy-source.md) closes the C experiments. Keep [Forward 0](serum/forward.md) as the earlier baseline. See [learning from comparisons](listening.md) for the proposed optimiser approach. [Serum 2 Light +18](serum/pulse-light.md) documents the earlier audition Set.

- [Archie handoff](archie.md) identifies the original project, source files, sample rates and 174 BPM grid. Check it before aligning audio.
- [Bass transcription](bass-review.md) records the first 19-note clip and hearing checks. Read before revising pitch or timing.
- [Operator and bass experiments](bass/README.md) cover articulation, sub and harmonic tests. Consult these notes for comparison metrics or the Saw 3 baseline.
- [Serum experiments](serum/README.md) cover the factory sweep, layering, modulation and listening choices. Consult these notes before refining the patch.

For native plug-in playback, read [the bridge experiments](bridge.md) for recorded Micro gestures, editable lanes, offline replay, Pro-Q smoothing, the velocity-sensitive test preset and repeatability checks.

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
