# Studio tooling decisions and open tests

## Agreed direction

- Rust library crates own analysis, data structures and editing decisions. Keep CLI and possible desktop adapters thin. Luke prefers GPUI and gpui-kit if a desktop UI becomes worthwhile. The native build uses Bazel 9.4.0 with `rules_rs` primary.
- Prioritize the [Live Beta SDK and napi-rs](live-beta.md) for Arrangement operations. If a task hits an SDK limitation, evaluate Producer Pal before choosing between using it directly and building a Max for Live bridge with a Rust client. See [Live integration](../live-integration.md).
- Keep three transcription outputs per run. Preserve the raw input or estimate, make an editable candidate and record disputed decisions with evidence and locations.
- XO already supports hands-on sample browsing. Luke has XO, Splice and Komplete libraries. Defer building a separate sample index until programmatic retrieval has a clear benefit. Library locations and use for batch indexing remain to be established.
- Favour Serum 2 for the first sound-matching experiment. Phase Plant is available when a more modular patch is useful. Avoid binary hooks. Keep the original production setup intact.

## What we verified locally

Serum 2 VST3 reports **2.1.5**. Under `/Library/Audio/Presets/Xfer Records/Serum 2 Presets/Presets/Factory`, all 626 factory files checked had an XferJson header, readable JSON metadata and a Zstandard frame signature eight bytes after that metadata. Their reported patch versions ranged from 2.0.11 to 2.0.15. The [community schema](https://github.com/Celian-mrc/serum-mcp/blob/main/docs/PARAMETER_SCHEMA.md) describes compressed CBOR state. We did not validate the payload or test writing or loading a preset. Treat the format as version-dependent.

Phase Plant VST3 reports **2.4.6**. Its 863 local factory presets under `/Library/Application Support/Kilohearts/presets/kphp/Factory Presets` had legacy-looking leading bytes (5 or 6 as little-endian 32-bit values). The Init Patch failed a ZIP listing. The [synthahol-phase-plant Rust library](https://github.com/softdevca/synthahol-phase-plant) describes a newer ZIP/JSON format starting at 2.2, which it does not support. Test a freshly saved user patch separately. Choose parsers by file contents.

## First plug-in test

1. In a disposable Set, host one new Serum 2 instance in Max's [vst~](https://docs.cycling74.com/reference/vst~/). Identify its device and track explicitly. Keep a second instance unchanged as a control.
2. Load a known patch through Serum's UI. Capture a Max snapshot, change one exposed parameter, restore and read the value back. Check an unexposed setting in the UI. Compare the same source MIDI before and after, accounting for oscillator randomness. Save, close and reopen the copy.
3. Test the plug-in's own preset export separately. Max snapshots, native preset files and ordinary Live-hosted instances have different interfaces. Snapshot support alone cannot guarantee direct loading of a `.SerumPreset` by path. [Producer Pal's wrapper](https://producer-pal.org/guide/plugins) documents the same native preset limitation.
4. If the round trip works, use exposed parameters for repeated adjustments and checkpoints for recall. Introduce native file editing only if an important control remains inaccessible. Preserve the original file and unknown fields.

## Beta option

Live 12.4.25b4 is installed alongside stable. The [Extensions SDK](https://ableton.github.io/extensions-sdk/) beta.2 developer workflow passed the first MIDI round trip. No Producer Pal installation or binary hooks were needed.
