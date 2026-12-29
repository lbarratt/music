# Native chain and browser comparison

Luke chose the official Rust Connect WebSocket path for the browser bridge. See [launch and chain configuration](../bridge.md). Keep library code independent of the bridge. The plug-in runtime also drives offline exports and the existing single-instrument renders.

## Recorded cutoff check

See [the gesture workflow](../bridge.md#record-edit-and-replay). The default Ghost chain was played through Serum 2, Micro and Pro-Q 4 with both original Soft top windows and the two follow-up windows active. This is an automation test, separate from a listening decision on the patch.

- Four live drags of Micro Frequency produced [14 points](../../local/bridge/takes/take-0001.automation.json). Initial value 0.78. First accepted frame 173,056. Browser replay compared all 546,207 stereo frames byte for byte. The [offline WAV](../../local/bridge/takes/replay-0001/chain.wav) had the same SHA-256 over its stereo float32 data as the browser capture, `5fe89f6733645621f686f9e512f8472f0979bbd34f38338d2573a9e80798cf1e`. The [recall report](../../local/bridge/takes/replay-0001/report.json) showed zero peak and RMS differences.
- Dragging just the first point to frame 102,399 and value 0.243 produced the [edited take](../../local/bridge/takes/take-0002.automation.json). Both the browser and the [offline edit](../../local/bridge/takes/replay-0002/chain.wav) first differed from the original at frame 102,400. Original points were restored in the tab.
- The separate Rust studio regression uses one off-grid point and 32 live writes. The first trial reloaded with a peak difference of 0.26949. Micro serialized the last automated value. Export now takes a separate snapshot after silent preroll, before any performance data. The same test passed with zero sample differences, including an offline replay with the downstream EQ bypassed.
- The recorder supports one pass from zero. The last value holds after a shortened pass. Keep the sample rate and exact frame coordinates on round trips. Browser input timestamps and MIDI tick rounding cannot recover when the host actually applied the change.

## Continuous controls and scheduled lanes

The current [manifest](../../performances/archie-chains.json) defaults to [Ghost and the extended Soft top](others-weight.md). It runs the velocity-sensitive Serum 2 test instrument, FabFilter Micro and Pro-Q 4. Micro's initial Frequency of 0.78 reads back as 9,024.6 Hz with Peak 0.1. Pro-Q Band 1 is a disabled high shelf at 1,400 Hz, −3 dB, Q 1 and 12 dB/oct. The host enables it for the four selected hits. The live drags use the same scheduler as the tick lanes. The [local snapshots](../../local/bridge/ghost-soft-top/) and [report](../../local/bridge/ghost-soft-top/report.json) store the fixture. The manifest contains the timed events.

**Measured on the studio Mac** with an optimized build and the supplied 33-beat performance.

- A Micro cutoff edit to 0.15 at frame 24,989 first changed the samples at 25,000. The 11-frame gap is about 0.23 ms. It measures the plug-in output in a rendered stream. Total gesture-to-ear delay includes browser and output buffers.
- The Rust test sent 32 further cutoff changes on one session. Replaying the accepted values at their absolute frames gave identical samples over all 546,207 frames. The loop test starts 37 frames before the end and checks both high stabs again after the wrap.
- In one run, pulling the full Ghost stream as fast as possible, including startup, took about 1/40 of its playback time. The live and offline streams matched sample for sample. Reloading all three stage snapshots and reapplying the lane also matched exactly. Both effects were saved as VST3 states. No vendor-specific preset parser was needed. This test does not verify Live import.
- Switching Band 1 gain from −3 dB to zero left measurable differences up to about 5,313 frames into the next chord. Automating Band 1 Enabled instead shortened this to about 960 frames. The shelf test checks equality outside the four windows plus 1,024 frames of release per hit. Keep the enabled switch for this fixture.
- Browser checks covered dragging Frequency in play, seeking the second pass, switching to the stem and back and returning to zero. No underruns appeared during the check. A cutoff move uses the next writable frame. The UI coalesces superseded drag values.

**Next useful checks** include a level-matched comparison of the live patch with the previous listening tone and confirming a FabFilter snapshot in a matching slot of a separate Live Set. A per-note A4 delay would require an isolated path.

## First prototype inputs

[Archie chains](../../performances/archie-chains.json) offers the selected [Phrase](others-velocity.md) and candidate [Light](others-weight.md) plus Pulse bass. All are 33 beats at 174 BPM, 546,207 frames at 48 kHz. The bridge uses existing local MIDI and references. No Live edits.

The first test used the Basic Shapes + 808 Harms Serum fixture. It produced identical samples for Phrase and Light. Their velocities differed but the patch ignored them. The separate [Velocity preset](../../local/archie/poly/weight/Velocity.vstpreset) starts both oscillator volumes at zero and routes velocity to A and B with amounts 57 and 25. The [local preparation script](../../local/bridge/velocity.py) derives the state from serum-vst-recall and the earlier native experiment helpers with PYTHONPATH set to local/au-lab/py. The new test renders first diverge at 1.927 seconds. Treat this as a diagnostic patch. The Send + Both test instrument, including the pulse, variable delay and local EQ, remains in the separate listening player.

## Historical checks before continuous automation

The optimized WebSocket test delivered the first poly audio packet after 42.4 ms on one run. The 95th percentile pull took 2.15 ms. A 4,096-frame packet spans 85.3 ms. These timings include host work and loopback transport, excluding the audio device and browser scheduling. That player queued about 350 ms ahead. Do not interpret throughput as round-trip playing latency.

The optimized poly and bass streams matched their offline WAVs byte for byte. The poly suffix from frame 178,965 matched the full render. The reference, changed frequency, effect bypass and velocity checks passed. Both chains restored from their two stage snapshots with zero sample error on this run. A separate debug bass bounce differed from optimized by 0.01123 peak and 0.00263 RMS. The cause is unresolved. Keep build mode fixed for null tests. The browser showed streaming for the instrument, then the reference, then the instrument, and was paused at zero.

The first player committed edits on release and reloaded the chain. The current player streams 1,024-frame packets and retains active processors through edits and loop wraps.
