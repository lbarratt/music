# Forward tuning and attack

Luke prefers **Forward 0**. Keep both Fine controls at zero and Env 1 attack at 4.1 ms. He finds the click acceptable here and the 6.9 ms version a little soft. Luke also kept the original tuning on [C♯1](c-sharp.md). See [Width and FM](texture.md) for the next comparison. Keep the earlier Light +18 Set intact.

In Luke's blind set [Forward](optimisation.md) won all three of its comparisons. Balanced and Body tied against each other and both beat Light +18. Luke heard a click on attack and found the +18 tuning high on Forward.

Treat these choices as preferences within this patch family. The first 10 ms treble measurement barely changed with tuning, and the softer take improved the envelope score but lost on feel. Freeze the preferred settings for subsequent tests. Keep the two alternatives as checks for future ranking changes. Collect more controlled pairs before changing global optimiser weights.

[Level-matched player](../../../local/archie/light18/forward/index.html) · [Four native presets and Pulse MIDI](../../../local/archie/light18/forward/Presets.zip) · [Onset measurements](../../../local/archie/light18/forward/comparison.csv) · [Timbre results](../../../local/archie/light18/forward/metrics.json)

## Controlled comparison

Use R for the original stem. Compare 1 to 2 for tuning, 2 to 3 for attack and 3 to 4 for tuning with a softer attack. The player starts on 2 in labelled mode and offers blind pairs. Space toggles playback. F focuses on 600 Hz–5 kHz. The VST3 renders preserve raw gain. Player PCM24 audio is stereo RMS matched to the original stem. All four use the same 19 notes, velocities and 174 BPM in [light18.json](../../../performances/light18.json).

| Key and native preset | Both Fine controls | Env 1 attack | Active envelope error | First 10 ms, 1–5 kHz vs Forward +18 |
| --- | ---: | ---: | ---: | ---: |
| [1 Forward +18](../../../local/archie/light18/forward/Forward%20%2B18.SerumPreset) | +18 cents | 4.1 ms | 1.097 dB | 0 dB |
| [2 Forward 0](../../../local/archie/light18/forward/Forward%200.SerumPreset) | 0 cents | 4.1 ms | 1.017 dB | −0.008 dB |
| [3 Forward 0 Soft](../../../local/archie/light18/forward/Forward%200%20Soft.SerumPreset) | 0 cents | 6.9 ms | 0.989 dB | −7.984 dB |
| [4 Forward +18 Soft](../../../local/archie/light18/forward/Forward%20%2B18%20Soft.SerumPreset) | +18 cents | 6.9 ms | 1.072 dB | −7.965 dB |

The [local analysis](../../../local/archie/light18/forward/measure.py) uses the first note plus each note after at least 100 ms of rest, 15 onsets in all. Take the median of per-note differences in raw 10 ms Hann-windowed stereo energy, summing 1–5 kHz bins. This measures the leading edge only. The later attack can still have high-frequency energy. MIDI and stem transients can differ in time, so this is a diagnostic for comparing the synth takes. Click audibility remains a listening judgment.

At +18 cents, 170–400 Hz power relative to the whole phrase rose from −22.67 dB on Light to −20.68 dB on Forward. Forward 0 measured −20.33 dB and the stem −20.32 dB. This band sum does not identify exact pitches or the cause of a listening preference. Zero cents improved the active envelope score but slightly increased the 4,096-point spectral distance from 0.1351 to 0.1368.

## Render and export

```sh
dir=local/archie/light18
run=performances/light18.json
bazel run -c opt //:music -- synth render "$run" "$dir/new-zero" \
  --load "$dir/optimisation/best/patch.vstpreset" \
  --set 'A Fine=0.5' --set 'B Fine=0.5'
bazel run -c opt //:music -- synth export-serum \
  "$dir/new-zero/patch.vstpreset" "$dir/new-zero/Forward 0.SerumPreset"
```

For Soft, add `--set 'Env 1 Attack=0.185'` to the render and choose new output names. To retain +18 omit the Fine edits. The native presets differ only in name, Fine and attack apart from floating-point variation up to 1.5e-14. All VST3 snapshots recalled exactly.

See [native export](../../performances.md#export-a-native-serum-preset) for the supported version and regression command. Decoding the exported Light +18 gave the same complete CBOR body as Serum's own native save. Header tags are empty and the optional hash is omitted. Passing the native file directly to VST3 setState failed even with a Serum-authored preset. Use Serum's own Menu → Load Preset for the native file. The CLI needs no editor for export.

For a separate load check, the isolated ForwardCheck host started on Init. Serum 2.1.5 loaded the generated Forward 0 file, displayed its name, WarmDull and Solina Viola, both Fine values at zero, three B voices and 4.1 ms attack. The Ableton Set was untouched.

After closing the editor, the test host captured [Serum's imported state](../../../local/archie/light18/forward/check-recall.vstpreset). Replaying it with the Rust VST3 host and Pulse MIDI produced a [WAV](../../../local/archie/light18/forward/check-audio/patch.wav) byte-identical to [Forward 0](../../../local/archie/light18/forward/zero/patch.wav) across 546,207 stereo frames. The other three native files passed structural comparison and deterministic re-export. Only Forward 0 was opened through Serum's disk loader.
