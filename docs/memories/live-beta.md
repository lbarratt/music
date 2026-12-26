# Live Beta integration

## Light +18 audition

For a stopped Light +18 lab copy, use the same SDK host setup below. `music live serum-list` checks the Pulse notes and inventories the Serum device. `music live serum-reference` and `music live serum-patch` select one bass via the track activators. The [verified runtime results](performance-replay.md) explain why an asynchronous readback matters before shutdown.

## First successful run

Live 12.4.25b4 on Apple Silicon loaded the Bazel-built napi-rs addon from a TypeScript extension through the official Extensions SDK 1.0.0-beta.2 developer CLI. The addon also ran under plain Node 24.14.1. Beta's own executable reported Node 24.22.1 and Node-API 10. The addon targets Node-API 8.

The experiment used `local/Archie Lab Project/Archie Lab.als`, a copy of the [Archie project](archie.md) with its own stem files. The full mix still references the same external WAV as the original. The original Set was saved in stable Live at Luke's request, separately from this test. The lab copy predates that save.

- The extension decoded `local/archie/bass-candidate.mid`, created **Archie Bass Candidate**, muted and disarmed it, and inserted the clip at **66.3.1** through **74.4.1**. The SDK uses zero-based beats 262–295. The test added the default Operator instrument for auditioning.
- Live returned 19 notes, with first onset at 0.075 beats (72 ticks). Pitches and velocities matched the MIDI. Maximum measured start or duration error was zero ticks at 960 PPQ. The extra beat at the end preserves the tail.
- Saved and reopened the copy through the UI. A fresh SDK connection verified the same result. A second placement request detected the existing track and verified it without duplicating it. Luke [confirmed the pitches and timing](bass-review.md).
- Developer Mode was originally off. It was enabled for testing, then restored to off. The developer CLI was stopped. No extension was installed permanently.

## Rebuild on this Mac

The native targets use Bazel 9.4.0, rules_rs 0.2.7 and LLVM 0.8.25. Cargo manifests and Cargo.lock supply the dependency graph. The explicit LLVM toolchain resolved a futures_macro loading failure with the initial Apple toolchain. The current target is macOS arm64.

Run from the repo root with Bazel 9.4.0 and Node 24.14.1 or later. On this Mac an ignored copy of Bazel is at `local/tools/bazel-9.4.0-darwin-arm64`, and Node is at `local/tools/node-v24.14.1-darwin-arm64/bin/node`. The default mise npm wrapper may reselect Node 22. Use the Node 24 executable with npm-cli.js directly if needed. Keep the SDK archives, MIDI, samples and builds out of Git.

```sh
bazel build //:clip_node //:music
bazel test //:clip_test //:live_test //:timbre_test

sdk="$HOME/workspace/extensions-sdk-1.0.0-beta.2"
mkdir -p extension/vendor
cp "$sdk"/ableton-extensions-{cli,sdk}-1.0.0-beta.2.tgz extension/vendor/

cd extension
npm ci --ignore-scripts
npm run build
npm test
```

Node 24.14.1 runs the TypeScript `.test.mts` files directly with its built-in test runner. The build also type-checks them. Only the native addon requires `createRequire` for loading the `.node` binary. MIDI-specific tests skip when the ignored local files are absent. The official CLI also successfully packaged the compiled extension and adjacent clip.node with `npm run package`. The resulting archive is a packaging check. The experiment uses developer environment variables and has no standalone installed UI.

## Live session

The steps below describe SDK placement in Archie Lab. For the [Operator experiment](operator.md), use Archie Capture with the same SDK setup. Standalone Max capture needs no Developer Mode.

1. Start Beta first. When stable was already running, the external host timed out repeatedly even with Developer Mode enabled. Restarting Beta as the first Live instance fixed this. Check the startup line in `~/Library/Preferences/Ableton/Live 12.4.25b4/Log.txt` if needed.
2. Open the lab copy. Verify its full window path, stopped transport and 4/4 meter. In Settings → Extensions, enable Developer Mode for this test. This replaces Live's managed host temporarily.
3. From the repository root, run one command at a time. The Rust CLI uses Beta's bundled Node to run the SDK developer CLI. It checks the extension's response and stops that host automatically. Use `--json` before the command for scripts. See [audio capture](audio-capture.md) for the render commands.

```sh
bazel run //:music -- live inspect
bazel run //:music -- --json live verify
bazel run //:music -- live place
```

`music live inspect` reports the tempo and tracks. `music live verify` checks the existing candidate. `music live place` creates a new track only when the named destination is absent. Each action checks the tempo, named unwarped stems and exact local paths. These checks do not distinguish different Sets referencing the same lab files. Check the window path first. The extension does not save or start playback. Restore Developer Mode after testing.

For raw host diagnostics, use `npm run host` from `extension/` and stop it with Ctrl-C. The Rust library matches the manifest name and action in verbose SDK logs. Update the parser and its tests if the host log format changes. On a timeout, inspect the Set before retrying an edit.

## Boundaries

- The Rust reader accepts format 0, one channel and metrical timing. It uses the host tempo, retains leading and trailing silence, and rejects overlapping instances of the same pitch, expression, controllers and incomplete notes.
- The [Rust clip library](../../crates/clip/src/beats.rs) maps ticks to beats and verifies the notes reported by Live. Start and duration errors must each be less than half a tick at the source PPQ. Pitch, velocity and mute state must match. Keep the [TypeScript addon types](../../extension/src/addon.mts) aligned with the [Rust adapter](../../crates/addon/src/lib.rs). Rebuild the addon and extension together.
- The host supports setTimeout. The global setImmediate was unavailable. The dev command runs once after activation. No persistent service or external port is needed.
- The SDK groups synchronous edits with withinTransaction. Awaited steps span multiple undo entries. A failed placement can leave a partial new track. Inspect it before retrying. The extension never clears an existing track.
- The current SDK supports native device insertion and pre-FX rendering on audio tracks. [Operator capture](audio-capture.md) uses a temporary bounce in the Live UI. Direct Serum insertion and continuous control remain separate questions. See [integration alternatives](../live-integration.md).
