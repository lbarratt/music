# Archie · Offline Serum 2 rendering

Luke prefers the low end of [Saw 3 in A](../bass/operator-waves.md) and heard the richer Saw 32 as buzzing. Preserve that baseline and its articulation and sub. The Serum files here are dry engineering tests. A proposed next experiment is a separate, intermittent upper layer with the original low end held fixed. Check whether the extra harmonics coincide with attacks or specific eighths before increasing their level across the phrase.

## Run

The [Rust host](../../../crates/offline/src/unit.rs) opens a separate instance of the installed Serum 2 Audio Unit in the CLI process. It needs access to the Mac Audio Unit registry. Sandboxed discovery returned no component on this machine. Live can remain closed. Use a fresh output path each time.

```sh
bazel run -c opt //:music -- synth serum local/archie/new-serum
bazel run -c opt //:music -- synth serum local/archie/new-timing --steps 100 --measure-only
bazel run -c opt //:music -- experiment timbre local/archie/new-serum/wt-*.wav
```

The [CLI sweep](../../../crates/live/src/serum.rs) uses the saved 19-note `local/archie/bass-candidate.mid`, 174 BPM, 33 beats, 546207 frames at 48 kHz with the original leading silence. Outputs are stereo float32 WAVs at the plug-in’s own levels, trimmed at clip end, plus report.json. The benchmark omits WAVs and retains the report. No audio interface, monitoring chain, transport or Live edits are involved.

## Measurements on the M4 Max

| Local folder under local/archie | Positions | Plug-in load | Total rendering | Wall time |
| --- | ---: | ---: | ---: | ---: |
| serum-nine | 9 with WAVs | 66 ms | 414 ms | 0.57 s |
| serum-offline | 16 with WAVs | 82 ms | 753 ms | 1.13 s |
| serum-benchmark | 100 in memory | 63 ms | 4591 ms | 4.75 s |

Wall time from `/usr/bin/time -p` includes startup, file output where enabled, one extra repeat check and teardown. Render totals exclude loading, file output, the last check and any timbre scoring. The 16 WAVs contained nine distinct byte sequences. A fresh process at nine equally spaced positions reproduced all nine exactly, so nine is the default. The 100-position timing measures throughput and includes duplicates. Complexity and latency may change with a different patch.

## Repeatability and scope

- Installed instrument identifiers are `aumu Xf2X XFER`. A local parameter probe found 2622 IDs. The inventory snapshot is `local/au-lab/params.txt`. The sweep sets A Rand Phase (1000042) to zero and varies A WT Pos (1000039) from 0 to 1 with readback. This selects positions within the initial table. Use [patch](serum-patches.md) for other tables and saved states.
- Use the AU offline flag and [AudioUnitRender](https://developer.apple.com/documentation/audiotoolbox/audiounitrender(_:_:_:_:_:_:)) in 512-frame blocks. Schedule note events using absolute tick positions and per-block offsets. The initial patch reported zero latency. First nonzero sample was at frame 1243 for every trial.
- Reset alone allowed a small difference on the first return from position 1 to 0. Discard 24 silent blocks (256 ms) before the clip, preserving the clip’s own silence. The final repeat of position zero matched exactly in all three runs. The command fails on a repeat mismatch or if every trial is identical.
- 174 BPM controls MIDI scheduling. The host does not yet supply transport callbacks for tempo-synced modulation. Parameter settings can persist on the instance across renders. Explicitly set every varied parameter each time. Validate new patches for latency, tails, random state and repeatability.
- The Rust host uses Serum 2 AU. See the [independent VST3 parity tests](serum-patches.md). Live parity remains untested. Keep the [Live capture path](../unattended-capture.md) for Operator and final validation. The installed [SDK audio path](../audio-capture.md) reads an already bounced audio track.
