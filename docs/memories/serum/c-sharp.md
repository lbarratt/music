# Forward 0 on C♯1

Luke preferred unchanged Forward 0 to all three adjustments. Closer partial frequencies did not predict a closer sound here. Keep the original tuning for [Width and FM](texture.md).

Luke hears a pitch difference on C♯1 and a subtle wide, metallic sound in the reference. [Forward 0](forward.md) remains the preferred patch. The alternatives below test the pitch of WarmDull alone. No changes to Live, the sub settings, B, attack or Pulse MIDI.

[Listening test](../../../local/archie/light18/csharp/index.html) · [Native presets and Pulse MIDI](../../../local/archie/light18/csharp/Presets.zip) · [Per-note measurements](../../../local/archie/light18/csharp/comparison.csv)

The player starts on the first C♯1 pair. Use R for the separated bass and F to focus on 110–350 Hz. The two short loops match stereo RMS independently per take and loop. The longer loops match the whole phrase so you can hear changes in weight relative to adjacent notes. The native presets keep raw gain.

## Pitch evidence

Median peak frequencies in Hz over notes 3, 4, 12 and 13 of the [Pulse performance](../../../performances/light18.json), all MIDI 37. Numbering starts at 1. Each column tracks a local maximum. The peaks need not come from one oscillator.

| Key | Take | Lowest | Second | Third | Fourth |
| --- | --- | ---: | ---: | ---: | ---: |
| R | Bass stem | 69.4 | 132.9 | 198.9 | 266.1 |
| 1 | Forward 0 | 69.4 | 138.6 | 207.8 | 277.3 |
| 2 | A −36 cents | 70.0 | 135.7 | 203.5 | 271.4 |
| 3 | A −72 cents | 70.1 | 133.0 | 199.4 | 265.8 |
| 4 | A +36 cents | 69.6 | 141.4 | 212.1 | 283.0 |

The lowest peak sits close to the MIDI pitch of 69.30 Hz. Dividing the next two by 2 and 3 gives about 66.4 Hz, roughly 74 cents lower. The same low two peaks appear in the [full mix](../bass/layer-check.md) on all four hits. In the 105–170 Hz band the mid signal in Others is 21–32 dB below the mix. The third peak is less reliable in the second pass because Others is strong around 198 Hz. The fourth overlaps the poly synth near 263 Hz.

The [local check](../../../local/archie/light18/csharp/verify.py) uses mono mid, one Hann window per note and the strongest bins within 14 Hz of each multiple of 68 Hz. The 0.2 Hz interpolated grid doesn't give that much resolving power in 174–194 ms. As a cross-check, demodulate at the MIDI frequency and its multiples with 80 ms Blackman windows at 5 ms hops. Unwrap the phase increments and divide the frequency by the harmonic number. The four median second-peak estimates divided by two were 66.64, 66.02, 66.51 and 66.85 Hz. The lowest gave 69.47, 68.30, 69.46 and 69.35 Hz. Nearby G0 and A♯0 openings had less than 0.4 Hz between these two estimates over the first 194 ms.

The offset near the second peak alone could be confused with an eighth-note sideband at 5.8 Hz. The larger offsets near the third and fourth make a separate pitch for the body worth auditioning. Each clip contains about one eighth note. We cannot identify individual unison voices, a beat rate or the synth architecture from that alone.

## Listening test and checks

[Local routing experiment](../../../local/archie/light18/csharp/route.py) copies the G0 note curve into matrix slot 21 of Forward 0. Route Note to A Fine, zero at keys 36 and 38 and a full peak at 37. Render the resulting state with the Rust VST3 host and light18.json. Matrix amounts −18%, −36% and +18% give the three edits. The global Fine knobs stay at zero. Use [native export](../../performances.md#export-a-native-serum-preset) on each recalled snapshot.

A −72 cents lowers the mean absolute second and third peak errors from 5.85 and 8.60 Hz to 0.60 and 0.55 Hz. The lowest peak error rises from 0.30 to 0.90 Hz. A also contributes to the fundamental. Its interference with the sub makes the low end swell later, particularly on the first strike of each pair where the reference fades. Check both passes in context before adopting any tuning change.

All three VST3 snapshots recalled with zero sample error. Outside the four notes and 120 ms of release after each, peak differences against Forward 0 were below −119 dBFS. The decoded native presets differ from Forward 0 only in name, slot 21 and floating-point rounding in Env 1 below 1e−14. Only the baseline has been tested with Serum's native disk loader.

## Width and FM

In 105–170 Hz, the median ratio of side to mid across the four strikes was −25.4 dB in the stem, −21.5 dB in the mix and −89.3 dB in Forward 0. [B already uses unison](poly-ducking.md). Separation and other instruments could contribute to the width. Try a quiet stereo pair on the body with a single centre voice and mono sub. Check mono fold-down, low-band level through the note and the transition into A♯0.

For a separate timbre test, compare a short decaying FM amount against a plain filtered oscillator at the same pitch, width and level. A sine at f modulated by a sine at 2f produces components at |1 ± 2n| times f, all odd. It cannot by itself explain the prominent second peak. A 1:1 ratio allows even components too. Neither simple integer ratio on a single steady 69 Hz carrier accounts for the observed spacing. FM on a separately pitched layer remains possible.
