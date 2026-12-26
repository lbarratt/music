# Warp on Round

Luke preferred [Round](pulse-c.md). Keep Zero Feels at 191/256, the existing note-relative eighth-note level pulse, edited Pulse MIDI and Short processing. This comparison changes only C's first warp stage and, for three takes, the modulation applied to it. Luke liked the direction of Alloy but described a “squashy” metallic sound. [Independent warp envelopes](alloy-shape.md) test that observation.

[Player](../../../local/archie/light18/contrast/warp-c/index.html) · [Native presets and MIDI](../../../local/archie/light18/contrast/warp-c/Presets.zip) · [Audio and C layers](../../../local/archie/light18/contrast/warp-c/Audio.zip) · [Measurements](../../../local/archie/light18/contrast/warp-c/choices.csv)

Use R for the separated bass, 1 for Short and 2 for Round. Compare 3–6 with 2, especially on the second pass. C solos the added oscillator with 12 dB monitor gain. Check the blend at 0 dB slider gain. The native patches contain the full synth. The exact Short width, EQ and decay processing is external. To reconstruct a player mix from the WAVs, sum Short and one C-only file at unity and trim by 0.14 dB.

| Key | Take | C Warp | First / repeat error | 600 Hz–2 kHz error |
| --- | --- | --- | --- | --- |
| 2 | Round | Off | 3.42 / 4.38 | 2.74 / 4.06 |
| 3 | Hollow | FM (B) at 58/255 fixed | 3.09 / 4.37 | 2.72 / 3.99 |
| 4 | Strike | LFO 9 to FM (A), 29% | 3.37 / 4.37 | 2.63 / 3.89 |
| 5 | Rebound | LFO 9 to PD (Filter 1), 73% | 3.25 / 4.30 | 2.63 / 3.87 |
| 6 | Alloy | LFO 9 to FM (Filter 2), 100% | 3.40 / 3.61 | 2.72 / 2.76 |

Lower is closer for these particular attack measurements. Use the [previous score](pulse-c.md#scan-and-validation) on the stereo mixes. The final column averages absolute errors over the three upper bands. Both passes informed refinement, so neither is an independent test. These measurements do not identify the original synth or establish perceived metallic character. Hollow improved the first pass most. Rebound improved both passes. Alloy was the strongest on repeat, though its fine spectral shape error was worse than Round. On the 25 paired attacks, the reference gained 6.1 dB in 600 Hz–2 kHz on repeat. Alloy increased isolated C energy at 900 Hz–2 kHz by 3.5 dB on repeat while Round changed by only 0.2 dB.

## Method and checks

1. [Enumerate modes](../../../local/archie/light18/contrast/warp-c/modes.csv) by setting VST3 ID 1002035 to i/69 with C Warp (1002033) at 0.375. Serum 2 recalled all 70 modes including Off. These include FM, FME and FML from six sources each.
2. [Scan](../../../local/archie/light18/contrast/warp-c/scan.csv) 256 equally spaced normalized amounts per mode with [synth batch](../../performances.md#scan-one-control). Test four note indices 0, 2, 5, 8 at their supplied velocities. Keep potential modulators active and subtract the matched C-off render to isolate C. The 17,664 non-Off settings produced 70,656 note probes. Remap 1 and the five noise-source modes FM, FME, FML, PD and AM stayed below 0.001 relative magnitude-spectrum change. Noise remained disabled. The scan measures the active configuration, not every possible routing or warp variation.
3. [Verify full phrases](../../../local/archie/light18/contrast/warp-c/full.csv) in fresh instances. There were 570 fixed settings, 598 with LFO 9 controlling C Warp from zero, then 141 local refinements. IDs starting with w encode a fixed amount divided by 255. IDs starting with e encode a matrix percentage in slot 22. The shortlist includes varied brightness and upper band balances. [Local scripts and preset inputs](../../../local/archie/light18/contrast/warp-c/) remain outside Git.
4. First-pass isolated C attack RMS stayed within 0.04 dB of Round. The six full long G0 pulses still closed between attacks. All four new VST3 snapshots replayed with zero sample difference. Checked the exported native fields against Round, allowing tiny Env 1 rounding. The native files have not been loaded through Serum's editor. The mixes summed from Short and C within float rounding. The player passed a muted Chrome test and both ZIPs passed CRC checks. No Live Set changes.

## Parallelism

[Benchmark](../../../local/archie/light18/contrast/warp-c/benchmark.txt) · [Local runner](../../../local/archie/light18/contrast/warp-c/run.py) · [Rust main-thread check](../../../crates/vst3-host/src/module.rs)

One worker is an independent CLI process. Its main thread hosts the instrument. The local launcher uses a Python thread pool to wait for child processes. Tokio is not involved. The plug-in may use other threads internally. Split presets into disjoint output directories and run the already built optimized binary.

Four matched batches of 72 presets each (70 modes, C off, Round) took 49.060 seconds total at six workers and 38.114 seconds at eight. Alternated which worker count ran first. All 288 paired mono PCM files were byte-identical. Eight workers reduced elapsed time by about 22% here. These are render times including process startup and PCM writes, excluding scoring. Eight is a good starting point on this machine for similar sweeps. Other plug-ins or active Live playback could change the tradeoff.
