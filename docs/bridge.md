# Audition a VST3 chain in the browser

Run the optimized host on the studio Mac and open the temporary loopback URL it prints.

```sh
bazel run -c opt //:music -- synth bridge performances/archie-chains.json --takes local/bridge/takes
```

Each host has one active stream. Keep its URL private and use one tab. **Shut down host** ends the process. Closing the tab leaves it running. Only load trusted local VST3 bundles, snapshots and manifests.

## Listen

The [example manifest](../performances/archie-chains.json) starts with **Others · Ghost** and **Velocity + Micro + Soft top**. Press **Space** to play or pause. Drag **Frequency** on Micro during playback. The status shows the normalized value and the absolute frame accepted by the host. Look here for any underruns. The monitoring level starts at −18 dB. It uses Web Audio and leaves system routing and Ableton untouched.

- **Attack 2**, **3**, **9** and **10** jump to 100 ms before each shelf change. If paused, press Space after jumping. **R** switches to the supplied Others stem at the current point.
- Bypass Pro-Q 4 to hear the same Ghost MIDI without the high shelf. Compare Ghost, Phrase and Light with the second chain to isolate velocity changes. The shelf lane is scoped to Ghost. Bass · Pulse pairs with Forward Unison + Micro.
- Looping keeps the instrument, effect history and current controls alive across the wrap. The reference wraps on its exact sample boundary. Space restarts at zero by default, unless you just sought. Click the piano roll to seek.
- Parameter drags update the active stream. A seek, source or chain change, effect bypass, loop-mode change or reset opens a new session. Seeking renders the prefix to restore history and can introduce a short gap. Manual edits set the next session's starting values. When reading a recorded take, a seek replays its saved points during the prefix.

See [what transferred from the poly study](memories/others-weight.md) and [measured checks](memories/bridge.md). The live test instrument differs from the earlier synthetic listening tone.

## Read the piano roll

The roll uses Live pitch names (middle C is C3) and a 4/4 ruler. The clock and pointer show bar, beat and sixteenth from the performance's zero-based Arrangement start. Seconds stay relative to the clip. The wire catalog carries `start_beat`, exposed as `startBeat` by the TypeScript client. The bridge assumes four quarter notes per bar. It has no meter map.

Hover over a note to see the chord under the pointer, the note velocity and its start in seconds. Click to seek and use the left and right arrows on the focused roll to step between distinct MIDI onsets. The readout always describes the chosen MIDI, including when monitoring the reference.

When the named MIDI versions differ at one to eight onsets, purple columns mark the affected hits across all takes. Click a **Changed hits** button to seek to the exact start or Shift-click for a beat of lead-in. Each comparison uses the pitches, velocities and end frames of notes starting together. A moved note can mark both its old and new starts. See the [Hybrid comparison](memories/others-inner.md).

## Compare named takes

Repeat `--audition "Name=path/to/automation.json"` to preload up to 18 named takes. Each take selects its own performance and chain in the manifest. Different MIDI versions must have the same Arrangement start, tempo, frame count and decoded stereo reference samples. This allows [different instrument presets](memories/others-tables.md) as well as [variations on a lane](optimisation.md#fit-a-recorded-lane). Each performance and chain pair keeps its own take menu and edits. The last take is selected on launch. Click any take or press **1–9** for the first nine in the current bank. **R** toggles the stem. Each switch replays the prefix in a fresh session, so a short preparation gap is possible. Space follows the restart setting.

Use labels such as `Room/Core`, `Room/Halo`, `Dry/Core`, `Dry/Halo` to compare the same patches with different processing. Each bank must list the same two or more names in the same order. Otherwise the player displays a single list. **W** cycles banks and keeps the current patch selected. For static takes, expand **Automation and plug-in controls** to see the editor. See the [Serum saw comparison](memories/others-saw.md) for a working example.

**M** toggles mono monitoring for both the reference and the chain. Web Audio averages the left and right channels without recalculating the stereo level match. Listen for changes in timbre or level when a unison patch folds down. This leaves the stream, recordings and offline exports untouched.

**Match RMS** attenuates each original take and the stem to the quietest stereo RMS over the whole phrase. The host renders each named take once before it prints its URL. The player applies trims only while monitoring those takes and their reference. If you edit a lane, the original trim stays fixed. Disable matching to hear the unscaled balance. Saved JSON, offline WAVs and RPC audio packets are unchanged.

## Record, edit and replay

Use **Record pass** to start the selected instrument and effects at frame zero. Drag Micro's **Frequency** control. The recorder uses the starting manual settings and temporarily ignores Loop phrase. Let the performance end or click **Finish** to keep a shorter gesture. A partial take holds its last value for the rest of the phrase. Recording creates another take and leaves earlier takes available in this tab. It does not overdub a previous lane.

1. Press **Replay** to start from zero with the captured controls. The moving sliders display the values sent to the processor. **Manual** unlocks the controls and turns off the take. Switching back to **Replay** leaves the edits intact.
2. Pause and choose a lane. Edit **Initial** to change the value before the first point or set the level for a constant lane. Drag a point to change time and value. For dense gestures use the point number, frame and normalized value fields. Click an empty part of the graph to insert a point or use **Add at cursor** after seeking in the MIDI roll. The editor constrains points between their neighbours. **Delete** removes the selected point. **Revert edits** restores the original recorded or imported points.
3. **Save take** creates a new numbered `*.automation.json` file in the directory specified by `--takes`. The browser supplies no filename or path. Without that flag the browser downloads JSON instead. Save before leaving the page. **Open JSON** imports a saved take after you select its matching performance and chain.
4. Render it offline with a new output directory. The file names the performance and chain, so omit the two numeric selectors.

```sh
bazel run -c opt //:music -- synth chain performances/archie-chains.json local/replay-example \
  --automation local/bridge/takes/take-0001.automation.json
```

The [Rust take format](../crates/bridge/src/automation.rs) records the sample rate, phrase length, stage order, bypass flags, exposed control IDs and names, initial values and exact frame/value pairs. Keep the source manifest, MIDI, patches and plug-in versions together for recall. A take references the configured assets and cannot detect a change to a patch or MIDI file of the same name and duration. The host rejects inconsistent layouts, duplicate or out-of-order frames, out-of-range values, points on bypassed devices and more than 2,048 points across a take. Multiple accepted writes to the same control on a single frame collapse to the final value.

The take stores the actual writes the processor accepted. Mouse events can be coalesced before delivery. Each value holds until the next point. Plug-ins may smooth changes. Lanes repeat on wraps, restoring the initial control value when there is no point at zero. Bypass and the monitoring level are outside gesture recording. Scheduled manifest automation continues to run alongside the take.

For phrases up to 60 seconds, the browser retains the latest recorded stereo samples in memory to check a replay from zero. It compares incoming f32le bytes before Web Audio gain, fades or resampling, and reports the number of identical frames or the first changed frame. Early stops compare only the recorded prefix. An imported file has no comparison audio. Native plug-ins that randomize their output can differ between runs even with identical parameter timing. See [the Micro checks](memories/bridge.md#recorded-cutoff-check).

## Define and render a chain

Each performance has a unique display name and a path to [performance JSON](performances.md). MIDI duration and the aligned stereo reference must agree at 48 kHz. Paths are relative to the containing file. Restart the host after edits.

A chain contains an instrument followed by zero or more stereo effects in order. Each stage selects a bundle and optionally a VST3 snapshot. Use a snapshot for bundles containing multiple audio classes. Select parameters by unambiguous title or decimal ID string. The controller supplies the valid steps for normalized values from 0 to 1.

| Stage field | Purpose |
| --- | --- |
| `controls` | Expose sliders. Omit a value to use the loaded preset value. |
| `settings` | Apply initial fixed values without exposing sliders. |
| `automation` | Schedule a parameter for a named performance. Each point has an absolute clip tick and a normalized value. An optional `cue` adds a seek button. |

For example, this stage turns on a previously configured band for one hit.

```json
{
  "bundle": "/Library/Audio/Plug-Ins/VST3/FabFilter Pro-Q 4.vst3",
  "preset": "../local/bridge/ghost-soft-top/stage-2.vstpreset",
  "automation": [
    {
      "performance": "Others · Ghost",
      "parameter": "Band 1 Enabled",
      "points": [
        { "tick": 3922, "value": 1.0, "cue": "Attack 2" },
        { "tick": 4405, "value": 0.0 }
      ]
    }
  ]
}
```

The [complete example](../performances/archie-chains.json) initializes the band with settings, so it needs no prior Pro-Q snapshot. Use one lane per parameter per performance. Put the initial value in settings if necessary. Keep scheduled parameters separate from sliders. Points must map to strictly increasing frames inside the clip. Each point sets a value until the next change. The plug-in controls interpolation or smoothing. Lanes repeat every loop and retain their last value across the wrap until another point arrives. Use a point at tick zero for an explicit reset.

For a bounce of the configured defaults, supply a new directory. Indexes start at zero.

```sh
bazel run -c opt //:music -- synth chain performances/archie-chains.json local/poly-chain --performance 0 --chain 0
```

This writes `chain.wav`, `automation.json`, `report.json` and one `stage-N.vstpreset` per active processor. The index matches the original stage even when a preceding effect is bypassed. Snapshots capture the configured state after silent preroll and before performance automation. Recall reloads fresh instances from snapshots and reapplies the same timed points. Keep the manifest and MIDI with the snapshots. A preset alone cannot encode the host timeline.

The [Set editor](live-set.md) can replace matching VST3 states in an existing Set copy. Creating the chain in Live, translating the lanes to Arrangement automation and validating FabFilter state in Live remain separate work. The current host uses one MIDI input and a serial stereo signal path with fixed latency compensation. Audio ends at the scheduled span. Parallel sends, external sidechains, editor windows and live MIDI input remain open work.

## Implementation and verification

The [native chain](../crates/vst3-host/src/chain.rs) runs on the main thread. Each stage normally processes 512 frames. The [scheduler](../crates/vst3-host/src/timeline.rs) splits the affected stage at an automation point and passes the value at offset zero, accounting for upstream latency and preroll. An edit without a frame uses the first writable sample. Explicit times are absolute 48 kHz frames from the start of the performance and keep increasing across loops. The bridge rejects late points and limits future scheduling to the next phrase length. The last edit wins for one parameter at one frame.

[The server](../crates/bridge/src/rpc.rs) uses Connect Rust's WebSocket transport on IPv4 loopback with a random path and checks Host and Origin. The [typed schema](../crates/bridge/player.proto) defines an ordered bidirectional exchange. The [TypeScript client](../packages/player-client/README.md) sends indexes and values. File paths stay on the host. Each pull returns at most 1,024 stereo frames as little-endian float32. The browser normally queues about 58–79 ms. Device buffering, browser scheduling and plug-in smoothing add delay. A frame acknowledgement describes the requested processor time. Hardware output time is a separate measurement.

```sh
bazel test -c opt //...
bazel test -c opt //:bridge_studio_test --test_env=MUSIC_ROOT="$PWD" --nocache_test_results --test_output=all
```

The second command runs the optional [Rust studio test](../crates/bridge/src/integration_tests.rs) with licensed plug-ins and the local Archie files. It launches a child host, compares stream and offline audio, checks exact seek, velocity, reference, bypass, scheduled and live edits, gesture capture, saved replay, point editing, a short automation fit, named auditions across MIDI versions and chains, level trims, loop crossings and shutdown. Temporary exports are removed on completion.
