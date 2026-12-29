# Tap, Pluck and keyboard tracking

Luke narrowly preferred **Pluck** over **Tap** in [the first OSC C comparison](others-edge.md). He wanted Tap's initial hit with Pluck's lower-note definition. He chose **6 Both** here. See [the next attack comparison](others-both.md) for the listening result and A2 caveat. All takes use the same 247 Ghost notes and velocities, 33 beats at 174 BPM. The Live Set is unchanged.

## Audition

On the studio Mac run `bazel build -c opt //:music` and `sh local/archie/poly/keys/audition/launch.sh` from the repository root. Open the printed URL. **Space** plays from the start, **R** switches to Others, **M** checks mono and **W** switches between Dry and the same Pro-R 2 Room preview. Use Match RMS. Start with **1 → 3 → 6**. Use **4** and **5** to separate the two tracking changes.

| Key | Take | Change | Mid hit | 2–8 kHz hit | H4–8 at 65 ms | H4–8 at 135 ms |
|---|---|---|---:|---:|---:|---:|
| R | Others | Reference | +0.89 | +1.89 | 0 | 0 |
| 1 | Pluck | Previous take 4 | +1.33 | +2.16 | −6.24 | −7.37 |
| 2 | Tap | Previous take 2 | +0.87 | +1.52 | −7.68 | −7.70 |
| 3 | Morph | Tap into Pluck on C | +0.88 | +1.84 | −5.63 | −7.11 |
| 4 | Balance | Morph + lower A/B rebalance | +0.85 | +1.66 | −4.43 | −5.84 |
| 5 | Filter | Morph + tracked band-pass on A | +0.87 | +2.36 | −3.52 | −4.47 |
| 6 | Both | Morph + both changes | +0.89 | +2.22 | −2.12 | −2.87 |

All numbers are dB from dry renders. Hit contrast is the median mid-channel level at 0–25 ms relative to 50–95 ms over 14 starts after gaps. The first band is 500 Hz–6 kHz. H4–8 is the lowest core note's share of window power in those harmonics relative to Others. Use [the same exclusions](others-edge.md#brightness-and-lower-notes) and take the median of unshared harmonics per strike, then the median across 46 usable strikes. These are blended chords in a separated stem. A matching median does not establish a match on every note.

**Listen for the trade-off.** Both reduces the 135 ms deficit on each pass, from Pluck's 6.74 and 8.12 dB to 2.57 and 3.72 dB. Where the lowest core note is Live D3 the deficit falls from 11.54 to 3.40 dB. Compare 0.37–0.89 s and 5.89–6.41 s. On A2 the same measure overshoots by 2.62 dB. Check 4.68–5.52 s and 10.20–11.03 s. Repeated stabs still have +0.61 dB mid contrast on Both versus about 0 dB in Others. The first hits have more side relative to mid than Others (−7.75 vs −9.14 dB).

## Native settings

- **Morph** embeds two 2,048-sample cycles in Serum 2.1.5 OSC C. Use the first cycle of Rich Pluck and the last of PWM Weird shifted left 512 samples to compensate for the phase difference. Set initial phase 90°, random phase zero, WT position 1 and `interpolateAfterLoad = 1`. Without interpolation the halfway position still played the first cycle. Env 3 moves WT position by 85% at the start and decays to zero over 33 ms. Env 2 × velocity controls C volume at 47% depth, 1 ms attack, 5 ms hold, 68 ms decay, curve 44, zero sustain and 8 ms release. Browser Manual mode exposes Mod 3 depth, Mod 4 depth and Env 3 decay.
- **Balance** adds Note × Velocity modulation to A and B level (Mod 5 +6, Mod 6 −8). Depths go from 57/48 to 63/40 at MIDI 62 and below, tapering to the original depths at 65 and above. Use source pair [17, 16] with a slot-local main curve. Its stored x coordinates are [0, 62/127, 65/127, 1], y coordinates [0, 0, 1, 1], curve values 0.5. The stored y axis runs downwards.
- **Filter** routes A alone to Filter 1. Use BP 12, frequency 0.43 normalized (990 Hz on the knob), key tracking on, resonance 58%, base wet zero and Note → Wet at 55% with the same curve (Mod 7). The knob reads the base frequency. Cutoff follows the key. **Both** uses exactly the same Balance and Filter settings.

## Checks and files

The [local study](../../local/archie/poly/keys) uses the Rust VST3 renderer, MIDI comparison, native exporter and chain player. See [morph.py](../../local/archie/poly/keys/morph.py), [score.py](../../local/archie/poly/keys/score.py), [track.py](../../local/archie/poly/keys/track.py), [scan.py](../../local/archie/poly/keys/scan.py), [combine.py](../../local/archie/poly/keys/combine.py) and [finish.py](../../local/archie/poly/keys/finish.py) for 144 morph trials, 35 balance and 168 filter trials, 240 combinations and 30 refinements. Use fresh output paths for new grids. The 24 ms morph settings showed a small first-render versus recall discrepancy. All selected takes recalled exactly. The selection favours both passes and a common set of controls for 3–6.

With [split MIDI checks](../../local/archie/poly/keys/checks.txt), upper-only Balance nulled against Morph. The Filter and Both residual was 64.94 dB below upper-only Morph. Disabling cutoff tracking alone changed the low render and left the high render identical. Lower-only Both measured −32.53 dBFS RMS versus −32.28 for Morph. The change is mainly spectral. Earlier low notes can still ring into high chords in the complete performance.

[Settings and scores](../../local/archie/poly/keys/audition/choices.json) · [Browser chains](../../local/archie/poly/keys/audition/chains.json) · [Four native presets](../../local/archie/poly/keys/audition/Tap%20and%20Pluck.zip). All six dry chain WAVs matched the individual renders byte for byte. Tested playback, switching, reference, mono and Room in the browser. The native files retained the processor audio fields and embedded table. They have not been opened manually in Live.
