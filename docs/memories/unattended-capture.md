# Unattended Operator capture

Use **Archie Capture.als** for repeated audio measurements and [Operator parameter tests](operator.md). Use [Archie Lab.als](live-beta.md) for SDK placement edits. The two Sets share a project directory and stem files. They have separate copies of the MIDI and devices. Edits do not propagate between them.

## Run on this Mac

1. Open `local/Archie Lab Project/Archie Capture.als` in Live Beta. It already has the effect immediately after Operator. Developer Mode can stay off. Stop playback, leave all top-level tracks muted and keep solos, looping, recording and the metronome off. The pre-mixer tap still receives audio.
2. From the repo root, check `bazel run //:music -- max status`. Confirm the absolute Set path, 174 BPM and the active 262–295 beat MIDI clip. Leave the transport alone during each take. The controller temporarily moves the start marker and plays the passage in real time.
3. Run `bazel run //:music -- max capture` or `bazel run //:music -- --json max capture`. Budget about 12.5 seconds per take. Each result includes paths to the original recording and the aligned float WAV. Both are under ignored `local/capture/`. A successful command means measurement completed. Check `identical` for exact agreement.

The default reference is `local/archie/operator-224807.wav`, Live's native 32-bit float bounce including the release. For the shorter 24-bit [SDK bounce](audio-capture.md), pass `--reference local/archie/bounce-1798152750307.wav`. For offline analysis of an existing take, Live can be closed.

```sh
bazel run //:music -- max compare local/capture/1798154052071.wav
bazel run //:music -- max compare local/capture/1798154052071.wav \
  --reference local/archie/bounce-1798152750307.wav
```

## First successful repeat test

On Live 12.4.25b4 we saved and reopened the isolated copy and started three consecutive CLI takes from bar one. Both the playhead and insert marker returned to beat 0. Playback stopped. The raw lead-ins were 9,217, 11,265 and 9,217 frames. These include the recorder's preparation interval. They are not audio-interface latency measurements.

All three aligned captures matched **every sample** of the native bounce across 553,757 stereo frames at 48 kHz. The payload SHA-256 for each was `21e418d02e671d0acac25c5928cc7bf4bfda99e8c3cef5a5db57700806a6a312`, independently checked with `ffmpeg -v error -i "$file" -c copy -f hash -`. The shorter SDK reference measured −149.19 dBFS residual RMS across 546,207 frames.

The [Rust comparison](../../crates/live/src/comparison.rs) estimates the leading offset from the first sample above −80 dBFS in either channel and minimizes squared error over a ±64-frame search using every sixteenth stereo frame in the first half-second. It applies one integer trim and compares **all** samples at unity gain. The last half-second supplies a separate local lag estimate. Zero error is reported as `identical: true`, `peakError: 0` and `residualRmsDbfs: null` since JSON cannot represent minus infinity.

This check assumes the same deterministic sound and a clear onset. An evolving patch, long initial silence or randomized oscillators can make waveform alignment misleading. For future patch search, use a separate timing reference and compare envelopes and spectra.

## How it works

- The [Max patch](../../max/Archie.maxpat) passes both channels directly from `plugin~` to `plugout~` and branches to [sfrecord~](https://docs.cycling74.com/reference/sfrecord~/). Only signal processing runs on the audio thread.
- The [Rust client](../../crates/live/src/capture.rs) locks one command at a time and publishes a timestamped request by rename. The [Max controller](../../max/capture.js) polls locally every 200 ms when idle, ignores old requests and accepts only `status` or `capture`. No network listener, SDK session or system audio capture is needed.
- The controller checks the Set path, track, device count, first instrument, clip boundaries, tempo, transport and mutes. It arms the recorder, waits for the start marker to settle, rechecks the interlocks and calls [Song.start_playing](https://docs.cycling74.com/apiref/lom/song/). It stops after beat 296 to include the release. A 17-second watchdog stops stalled runs. The client gives up after 21 seconds. If a run is interrupted, check transport state and use a fresh take. A raw WAV alone does not indicate success.
- The earlier `continue_playing` approach produced a small late residual in one test series and resumed from the wrong beat on a later repeat. The watchdog stopped that run. Set and verify `start_time` before `start_playing`. Preserve both `start_time` and `current_song_time`.

## Rebuild and recovery

Build with Bazel 9.4.0 from the repo root. This Mac has `local/tools/bazel-9.4.0-darwin-arm64`. The ignored Set, WAVs and project directory are local prerequisites.

```sh
bazel build //:music
bazel test //:live_test //:clip_test
node --test extension/test/capture.test.mts
bazel run //:music -- max device
```

The device is unfrozen. It references the checkout's absolute JS path. Rebuild after moving the checkout, and reopen the capture Set after controller changes. The packager uses the installed Beta's **Max Audio Effect.amxd** template and writes `local/Archie Lab Project/Archie Capture.amxd`. If starting from a fresh copy, load it via Current Project with Operator selected, confirm it appears second, mute the top-level tracks and save only the capture copy.

The first hand-built container omitted the project search-path dictionary. Beta crashed during `MaxPlugLib project_deserialize_searchpath` while loading it. We recovered the isolated copy and replaced the generator with one that preserves Live's template metadata and checks the required dictionaries. The corrected device loaded and survived reopen. Keep the metadata regression test when updating Live.
