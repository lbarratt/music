# Alloy warp envelopes

Luke likes the extra pluck in [Alloy](warp-c.md), but hears a “squashy” metallic character. The working hypothesis is that moving the FM index with the volume pulse makes the harmonics swell and recede too conspicuously. Listen for a steadier timbre or a brief strike followed by the original body. Luke found them close, with the quality still most pronounced on the second C♯1 pair. Continue with [Filter 2 and C♯1](alloy-source.md).

[Player](../../../local/archie/light18/contrast/alloy-shape/index.html) · [Native patches and MIDI](../../../local/archie/light18/contrast/alloy-shape/Presets.zip) · [Mixes and separate C layers](../../../local/archie/light18/contrast/alloy-shape/Audio.zip) · [Settings and scores](../../../local/archie/light18/contrast/alloy-shape/choices.csv)

R plays the stem. 1 is Short without C. Choose 3–6 and tap A to alternate with 2 without restarting. C solos the layer with a 12 dB monitor boost. The player plots normalized LFO output for one eighth. The fixed volume curve is dashed. The amber curve drives FM depth. Levels in the WAV pack exclude the player's common −0.14 dB trim.

| Key | Take | Warp shape | First / repeat error |
| --- | --- | --- | --- |
| 2 | Alloy | Original, tied to volume | 3.398 / 3.607 |
| 3 | Steady | 1 ms rise to 89%, hold 40 ms, fall 9 ms | 3.394 / 3.609 |
| 4 | Flick | 2 ms rise to 94%, hold 14 ms, fall in two stages to zero at 30 ms | 3.395 / 3.845 |
| 5 | Bloom | 22 ms rise, hold 10 ms, fast curved fall ending at 42 ms | 3.369 / 3.672 |
| 6 | Arc | 7 ms rise, 84 ms curved fall | 3.392 / 3.601 |

Arc was the closest by the combined score. Its advantage is tiny. Steady tests reduced movement at the start. Flick and Bloom deliberately trade some fit for contrast. On isolated C, Flick reduces 900–1,700 Hz power by 5.8 dB relative to Alloy across windows centred at 32 and 46 ms. Bloom reduces it by 11.6 dB across windows centred at 10 and 20 ms. Those are averages in power before conversion to dB. First-pass C attack RMS remained within 0.02 dB for all four. The score does not directly measure perceived squashing.

## What changed

Use the complete Round Alloy snapshot and the same Pulse MIDI in the Rust VST3 host. Preserve C level on LFO 9, matrix row 21, depth 20.097%. Change only the source of row 22, C Warp at 100% with FM (Filter 2), from LFO 9 to LFO 10. Both retrigger per note and cycle at 1/8, about 172.4 ms at 174 BPM. LFO 10 was unused. In saved state, its key is `LFO9` and its matrix source ID is 15. [Curve coordinates](../../../local/archie/light18/contrast/alloy-shape/chosen.json) are fractions of a cycle and normalized output. Serum stores the inverted vertical coordinate.

[Control tests](../../../local/archie/light18/contrast/alloy-shape/setup.py) copied the original shape to LFO 10. This gave a byte-identical WAV to Alloy. A flat zero curve matched Round within 5.97 × 10⁻⁸ peak difference. The native exports changed the source, curve and preset name plus Env 1 round-off below 10⁻¹². All four VST3 snapshots recalled exactly. The native files were checked structurally without opening Serum's editor. As before, the HTML and WAV mixes include the existing external Short processing. Use Short.wav plus one C-only layer at unity for the same mix. The browser test verified decoding, playback, loops, filters, mono, solo, level, graph and comparison toggle. No changes to Live.

## Search

Eight separate CLI processes rendered [752 initial shapes](../../../local/archie/light18/contrast/alloy-shape/wide.csv) in 33.6 seconds and [660 refinements](../../../local/archie/light18/contrast/alloy-shape/fine.csv) in 29.7 seconds. Each used the entire MIDI. The [first grid](../../../local/archie/light18/contrast/alloy-shape/search.py) varied rise, hold, peak, decay and curvature. The [second grid](../../../local/archie/light18/contrast/alloy-shape/refine.py) varied the knee, fall and plateau. Its power column identifies curve families 1–3. Reuse the local scripts with a fresh scratch directory as the first argument, running from the repository root.

[Scoring](../../../local/archie/light18/contrast/alloy-shape/contours.py) extends the previous 60 ms attack error in the table with a 600 Hz–2 kHz term and seven short windows per strike starting at 0, 10, 22, 36, 52, 70 and 90 ms. Skip windows extending beyond note-off. The ranking adds the two-pass means of overall, upper and 20 ms window errors with weights 1, 0.7 and 3.5. Both passes informed selection. There is no independent holdout. If the same character persists with Steady and Flick, check Filter 2's signal as the FM source before tuning the volume pulse. A constant warp setting can still sound dynamic when its modulator changes.
