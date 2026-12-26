# Capturing Operator in Archie Lab

Luke approved the [19-note performance](bass-review.md). Keep it fixed when comparing patches. We captured Operator twice on Live 12.4.25b4 with the track muted and transport stopped. The SDK can read the bass stem directly. It needs an audio track for a render of the candidate.

## What the SDK exposes

The local SDK 1.0.0-beta.2 reference at `~/workspace/extensions-sdk-1.0.0-beta.2/api/classes/Resources.html` documents `renderPreFxAudio(AudioTrack, startTime, endTime)`. The TypeScript compiler rejects a MidiTrack with TS2345. [The type check](../../extension/test/render.types.ts) will flag a broader signature on upgrade. We found no documented post-device tap, bounce command or transport control in this release. We did not pass an invalid handle into Live.

[Bounce to New Track](https://help.ableton.com/hc/en-us/articles/22998838817820-Committing-Audio-in-Live) commits the instrument and downstream track processing. Operator was the only device on this track. If more effects are added, the bounce will include them. The SDK then reads the resulting audio before any effects on the new track. This path avoids system audio, headphone correction and the main mix.

## Repeat a capture

1. Follow the [build and session instructions](live-beta.md). Use the isolated `local/Archie Lab Project/Archie Lab.als` with playback stopped. Confirm the active Set in the window and enable Developer Mode temporarily.
2. From the repo root run `bazel run //:music -- live verify`. Check the device list and note count. Run `bazel run //:music -- --json live render bass` to capture the reference. The target is fixed at beats 262–295, **66.3.1 to 74.4.1** in 4/4 at 174 BPM.
3. In Arrangement select just the **Archie Bass Candidate** MIDI clip. Confirm the range and use **Cmd+B**. Confirm a single **Archie Bass Candidate (Bounce)** audio track appears. This step requires Live's UI. The source clip is temporarily deactivated.
4. Run `bazel run //:music -- --json live render bounce`. Check the source path for a fresh bounce. The command reads the existing clip and cannot determine if a patch changed afterwards. Without `--json` either render command prints just its output path.
5. After the command finishes, confirm Edit shows **Undo Bounce to New Track** before undoing. Stop if the last edit changed. Verify again, check the temporary track is gone and restore Developer Mode. Live may retain the original files in the lab project's `Samples/Processed/Bounce` for redo.

The extension copies the temporary result to a unique file in the SDK storage directory, `local/archie/`. File type follows Live's recording preference. Keep the emitted path. Reusing a file from a previous run can give misleadingly good comparisons. All audio stays outside Git.

## Measurements

| Local file under `local/archie/` | Frames at 48 kHz stereo | Peak | RMS |
| --- | ---: | ---: | ---: |
| `bass-1798152809590.wav` · reference via SDK | 546,207 | −7.81 dBFS | −17.71 dBFS |
| `bounce-1798152750307.wav` · Operator via SDK | 546,207 | −8.69 dBFS | −17.32 dBFS |
| `operator-224807.wav` · native Live bounce | 553,757 | −8.69 dBFS | −17.38 dBFS |

Both SDK files are 24-bit PCM and span 11.3793125 s. The native 32-bit float bounce has an additional 7,550 frames (157 ms), including release. Use a longer shared range for tail comparisons. The bounced clip reported Warp on and start marker 2. The unwarped reference reported marker 0. Both renders used the same Arrangement positions without compensating for those markers.

We decoded both channels, subtracted the SDK Operator samples from the corresponding first 546,207 native frames at zero offset and measured −149.19 dBFS RMS residual. Maximum absolute error was 5.96 × 10⁻⁸. A one-frame shift raised the residual to −61.36 dBFS. This tests capture alignment and precision.

The largest obvious sound-design difference is above the fundamental. From 0.45 to 1.25 s into each render, the strongest bins were 50 Hz for the stem and 48.75 Hz for Operator. Power at and above 100 Hz relative to total power was −9.74 dB for the stem and −102.13 dB for Operator (stereo average, Hann window, squared real FFT magnitudes). Check the full mix for separation artifacts before attributing all that upper energy to the synth.

Two independent bounces produced identical audio payloads. The two SDK candidate renders also matched each other, as did the three bass renders. Check with `ffmpeg -v error -i "$file" -c copy -f hash -` to exclude WAV metadata. Do not assume repeatability with random modulation or free-running oscillators.

## Unattended capture

Keep the offline pair as a baseline. The [Max capture device and Rust CLI](unattended-capture.md) now reproduce the native Operator bounce in the isolated capture Set. The SDK remains the control path for Arrangement operations in Archie Lab.
