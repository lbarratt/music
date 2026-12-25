# Working with Ableton Live

**Status** The [Live Beta SDK with a Rust addon](memories/live-beta.md) passed the first MIDI placement test. Use this path first. Keep the options below for tasks outside its coverage. See the [tooling memory](memories/tooling.md) for local preset findings and proposed tests.

## What to connect

Start with WAV and MIDI files for the [cleanup experiment](first-experiment.md). A saved file gives us a repeatable input. Live's state tells us where and how the clip plays. We need both when edits, looping or warping affect the result.

| Need | First choice | Boundary |
| --- | --- | --- |
| Inspect or edit a running Set | [Extensions SDK](https://ableton.github.io/extensions-sdk/) on Beta, [Max for Live](https://www.ableton.com/en/live-manual/12/max-for-live/) on stable | The Live Object Model exposes [tracks](https://docs.cycling74.com/apiref/lom/track/) and [clips](https://docs.cycling74.com/apiref/lom/clip/). A sample path alone omits downstream processing. |
| Try an existing bridge | [Producer Pal](https://github.com/adamjmurray/producer-pal) | Its [local REST API](https://producer-pal.org/guide/rest-api) and MCP interface can operate on the same Set. Test the precision of note reads and writes before relying on them. |
| Render a passage for comparison | [Archie CLI and Live Beta](memories/audio-capture.md) | The SDK renders audio tracks before effects. Bounce a MIDI instrument to audio in Live first. |
| Capture a specific point in a device chain | [Archie Capture](memories/unattended-capture.md), a Max audio effect with a stereo pass-through and recording tap | Verified after Operator in the isolated Set. Rust compares the files outside Live's audio processing path. Reserve Loopback for monitoring. |
| Control third-party plug-ins | A saved template with important parameters exposed through [Configure](https://www.ableton.com/en/live-manual/12/using-plug-ins/) | UI-only settings still need manual or computer interaction. The documented Track.insert_device method only inserts native devices. |

Producer Pal also offers [plug-in wrappers](https://producer-pal.org/guide/plugins) with broader parameter access. They require a Remote Script and newly wrapped instances. Stereo-only outputs and no effect sidechain input are important limitations for drums and dynamics processing. Test save and reopen behavior before adopting them.

## Further bridge tests

1. Use a disposable copy of the Set. Read the tempo, track names, Arrangement clip boundaries, source paths and warp markers. Verify a known clip against Live.
2. Read an existing MIDI clip with off-grid notes, velocities and a short articulation. Copy it to an empty destination. Read back pitch, start, duration, velocity and mute state. Check for rounding and verify the source stayed unchanged. Test expression separately if present.
3. Compare aligned renders of the unchanged passage before and after the round trip. Disable random modulation for this check where possible. Verify undo and reopening the copy.

If the test passes, keep analysis and edit decisions in a Rust CLI. Add a custom MCP interface only for recurring operations that would benefit from it, such as previewing and applying a reviewed set of changes. Keep raw audio local and pass file references and compact summaries through the bridge.

## Alternatives

- [AbletonOSC](https://github.com/ideoforms/AbletonOSC) and [ableton-mcp](https://github.com/ahujasid/ableton-mcp) illustrate the [Python Remote Script](https://help.ableton.com/hc/en-us/articles/209072009-Installing-third-party-remote-scripts) route. Check required Arrangement operations individually.
- A dedicated VST3 could be useful for specialized real-time signal processing. It would still need a separate way to inspect and edit the Arrangement.
