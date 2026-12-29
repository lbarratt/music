# Offline VST3 editing

Use this when a saved Live 12 Set already contains the instrument or effect. The editor reads the last saved file, works with VST3 state and creates a new file. It runs without Live, an installed plug-in or the Extensions SDK. Live still needs the plug-in and referenced assets to play the result.

## Replace one patch

After the [build](../README.md), use the example below from the repository root. It starts with the local Serum 2 Init layout and writes into the Lab project where the stem paths resolve. For other Sets, keep the output beside the source. The editor leaves all paths unchanged.

```sh
assets=local/archie/light18
source_set="$assets/Init layout.als"
patch="$assets/Archie Light +18.vstpreset"
copy="local/Archie Lab Project/Light test.als"

bazel run //:music -- set list "$source_set"
bazel run //:music -- set replace "$source_set" "$patch" "$copy" \
  --track "Archie Light +18" --plugin "Serum 2"
bazel run //:music -- set extract "$copy" "$assets/Light test.vstpreset" --index 0
cmp "$patch" "$assets/Light test.vstpreset"
```

- Use a **new** output name for every write. Both commands stage beside the output and refuse to replace existing files, including the input.
- Select by exact track and plug-in names or use the zero-based VST3 instance index from `set list`. All supplied filters must match one instance. You can omit them in a Set with only one VST3. Re-list after changing the device order.
- The saved [audition Set](memories/serum/pulse-light.md) uses the track name `Serum 2 - Light +18`. The Init layout predates that rename.
- Use a trusted `.vstpreset`. To reuse a native `.SerumPreset`, load it into an existing Serum 2 VST3 instance in a separate Set, save that Set and run `set extract`. Vendor-native preset formats and AU presets have different containers.
- Add `--json` for compact results including the device index, track, plug-in, class ID and stream sizes. Errors go to stderr with a nonzero exit.

## Replace the notes with the patch

Add `--midi` to `set replace` to put an existing notes-only format 0 MIDI performance on the same track in the new copy. Live keeps the clip name, Arrangement position, envelope data, routing and Set tempo. Timing and velocities come from the file, including rests. The command replaces all key tracks and resets the clip's note ID counter. Old note attributes such as probability, mute and release velocity do not transfer. The new notes are active, with zero release velocity.

The destination must be an unfrozen MIDI track with one Arrangement MIDI clip of the same length, zero offset, no clip loop or assigned groove, and no per-note expression or probability groups. The Arrangement loop can stay on. Check the destination's track activator, effects and automation independently. The option has no effect on other tracks. See [Ghost and Hybrid in Live](memories/others-inner.md#dry-live-set) for the verified template.

```sh
bazel run -c opt //:music -- set replace \
  local/archie/poly/hybrid-live/template.als \
  local/archie/poly/strike-mono/run/v-33_0_6_-3_29_40/patch.vstpreset \
  "local/Archie Lab Project/Hybrid repeat.als" \
  --track "Hybrid - Ghost Dry" --plugin "Serum 2" \
  --midi local/archie/poly/weight/C-Ghost_E-Ghost.mid
```

## What changes

[The VST3 crate](../crates/vst3/src/lib.rs) parses the version 1 header and chunk directory. It checks offsets, lengths, duplicates and overlaps. The component (`Comp`) and optional controller (`Cont`) remain opaque. Extraction writes a minimal state preset. Additional metadata, padding and directory order from a donor preset are discarded, so the byte comparison above applies to this particular two-stream preset.

[The Set crate](../crates/live-set/src/lib.rs) parses gzip-compressed UTF-8 XML, checking Ableton schema 5 and a Live 12 minor version. It follows the device chains in Tracks and MainTrack, including rack branches with the supported layout. It skips saved preset references. Each VST3 device and its nested preset must agree on the four UID words. Their hexadecimal concatenation must match the incoming preset class ID. A missing nonempty controller stream or missing destination for one is an error.

By default only the selected `ProcessorState` and `ControllerState` fields change. The editor reparses the modified XML, verifies the payloads and decompresses the staged file again before publication. Recompression changes the binary gzip stream. With `--midi`, the editor also replaces the note data described above. Automation, mixer settings, references and other device XML are preserved. Existing automation or frozen audio can still affect what you hear. A matching class ID cannot guarantee compatibility across plug-in versions or availability of external samples.

The reader caps uncompressed XML at 256 MiB and four million nodes. The preset parser accepts up to 1,024 directory entries. The Live layout is version-dependent. Serum 2 and FabFilter One have both been checked against actual Sets. Validate any other plug-in or schema in a disposable copy.

## Regression checks

The standard Bazel tests use synthetic data. To run the local Serum test separately, keep the Init layout and Light +18 VST3 preset in the paths above. The test writes to a temporary directory.

```sh
local/tools/bazel-9.4.0-darwin-arm64 test -c opt //:cli_test \
  --test_env=ARCHIE_TEST_LOCAL="$PWD/local" \
  --test_arg=--ignored --test_arg=serum_light_round_trip --test_output=all
```

The [offline copy](../local/Archie%20Lab%20Project/Archie%20Light%20%2B18%20-%20Offline.als) came from the Live 12.4.25b4 Init layout. Both Serum 2.1.5 streams changed. Extracting them reproduced the complete 4,650-byte Light +18 VST3 preset. An independent XML comparison matched every byte outside those fields. All 19 bass notes, original velocities, five audio clips and the loop stayed intact.

The offline host replayed the extracted patch against the approved A18 B18 take. The first pass had a maximum absolute sample difference of 0.0018316805. The warmed repeat matched all 546,207 stereo frames at 48 kHz. This check did not open the new copy or record Live playback. The [earlier audition](memories/serum/pulse-light.md) describes Live's own save cycle and the separate performance MIDI.

A subsequent [two-instrument test](memories/performance-replay.md) reopened a generated Serum copy in Live, added a muted FabFilter One with the same MIDI and replaced both One streams in a second copy. Live displayed the new waveform after reopening. The [local tests](performances.md#verify-local-fixtures) cover both devices and reject a cross-class replacement.
