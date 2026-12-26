# Reversible Operator control

The Extensions SDK 1.0.0-beta.2 exposed [195 Operator parameters](../operator-parameters.md) in Live 12.4.25b4. We read all of them, changed **Osc-A Wave** alone from Sine (0) to Saw 3 (3), captured the result and restored Sine (0). Both Sine recordings matched the offline native bounce across all 553,757 stereo frames. Writability of the other 194 parameters remains untested.

## Repeat the experiment

1. Follow the [SDK build instructions](live-beta.md). Rebuild both `//:clip_node` and `//:music` and run the extension build to copy the new addon. The addon now delegates capture to the Rust library on a Node-API worker thread.
2. Open [Archie Capture](unattended-capture.md) in Beta, with Developer Mode enabled for SDK access. Check the exact Set path in the window and with `bazel run //:music -- max status`. Leave transport stopped and the top-level tracks muted.
3. Run the following from the repo root. The list command exports full-precision JSON into `local/archie/`. The probe takes about 40 seconds and prints the measured differences and WAV paths. Leave the Set and SDK host running throughout.

```sh
bazel run //:music -- operator list
bazel run //:music -- --json operator probe
bazel run //:music -- operator list
```

4. Compare the two inventory files with `cmp`, confirm playback has stopped and restore Developer Mode. The probe never saves the Set. Live may mark the copy modified because the writes are real edits.

## Controls and recovery

The [probe](../../extension/src/operator.mts) resolves the parameter and choices by their names. The current SDK index is 25. It checks the starting waveform, verifies a matching baseline and reads back every parameter before changing anything. It checks the changed vector before and after recording. The original value is restored in a `finally` block even if recording fails. The last take checks the restored sound.

A forced host shutdown or crash can interrupt restoration. Check the waveform and inventory before saving or retrying. Never substitute `defaultValue` for the original reading. On this instance 48 current values differ from the SDK defaults. Some labels have trailing spaces. Keep the exact names in the JSON.

## Measured result

| Stage | Aligned WAV in `local/capture/` | RMS | Difference from native bounce |
| --- | --- | ---: | --- |
| Sine | `1798154858052-aligned.wav` | −17.38 dBFS | Exact |
| Saw 3 | `1798154870625-aligned.wav` | −19.94 dBFS | −22.90 dBFS RMS residual |
| Sine restored | `1798154883006-aligned.wav` | −17.38 dBFS | Exact |

The before and after JSON snapshots were byte-identical across independent host sessions (`local/archie/operator-1798154761968.json` and `operator-1798154905313.json`). FFmpeg audio payload hashes for both aligned Sine files independently matched the native bounce. The transport returned to bar one.

The comparison estimates a waveform-dependent offset. Saw 3 showed a four-frame difference between the best early and late offsets relative to Sine. A changed harmonic spectrum can shift that estimate. Do not infer clock drift from it. In the [same sustained window](audio-capture.md) from 0.45 to 1.25 seconds, power at and above 100 Hz was −102.13 dB relative to total for Sine, −10.72 dB for Saw 3 and −9.74 dB for the stem. This measures one aspect of the sound. Compare individual partials and envelopes before drawing conclusions about a patch match.
