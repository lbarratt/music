# Edge and a centred attack

Luke preferred **Edge**, previously take 4 in [the Twin table comparison](others-tables.md). He heard a better mid stab and more of the missing brightness. Keep Edge and the [Ghost MIDI](../../performances/others-ghost.json) fixed. Luke also hears more weight on the lower notes in Others. He narrowly preferred Pluck over Tap and heard useful qualities in both. See [the combined attack and keyboard tracking](others-keys.md).

## Listening

On the studio Mac run `bazel build -c opt //:music` and `sh local/archie/poly/edge-c/audition/launch.sh`. Open the printed URL. Use Space to play, **R** for Others, **M** for mono and **W** for the same Pro-R 2 Room preview as before. Press **1** for dry Edge when in the Dry bank. In Manual mode the new chains expose C depth (Mod 3 Amount, 0.5 normalized is zero), Env 2 Decay and C WT Pos. Select a numbered take to resume the original comparison.

| Key | Sound | C table / position | Phase | Depth | Env 2 attack / hold / decay in ms | Mid hit | Upper hit |
|---|---|---|---:|---:|---|---:|---:|
| R | Others | | | | | +0.89 | +1.89 |
| 1 | Edge | off | | | | +0.23 | −0.31 |
| 2 | Tap | PWM Weird 100% | 180° | 55% | 0.5 / 0 / 23 | +0.87 | +1.52 |
| 3 | Wood | WoodDonk 50% | 90° | 55% | 1 / 2 / 38 | +1.18 | +1.57 |
| 4 | Pluck | Rich Pluck 0% | 90° | 45% | 3 / 4 / 61 | +1.33 | +2.16 |
| 5 | Snap | Dist d00t 0% | 90° | 45% | 1 / 2 / 38 | +1.07 | +3.47 |

The last two columns measure the mid channel in dB, first 25 ms versus 50–95 ms at 500 Hz–6 kHz and 2–8 kHz. Use the median of the [14 stabs after gaps](others-tables.md#attack-measurements). Tap best matches the mid contrast. Pluck brings the lowest notes' upper harmonics forward most on the 65 ms check. Snap tests a more pronounced accent. The new layers trigger on every MIDI strike. Compare repeated eighths too. At 500 Hz–6 kHz their median contrast was about 0 dB in Others, +0.05 in Edge and +0.63 to +1.27 in the new versions. At 2–8 kHz all four initial attacks after rests still have more side relative to mid than Others.

## Brightness and lower notes

Across both repetitions the mean 4–8 kHz share of attack power at 250 Hz–12 kHz was about −10.6 dB in Edge, −15.0 in Twin and −9.1 in Others. See the [previous scores](../../local/archie/poly/twin-tables/audition/choices.json). These short windows include every onset and may include tails from earlier notes.

Use [midi compare](../commands.md#compare-audio-by-note) with 12 harmonics and 135 ms windows. For the 50 starts in the two repetitions, compare the lowest core fundamental against the mean of other core fundamentals in dB. Use pitches through Live E4 (MIDI 76), velocities above 35, and exclude frequencies flagged as shared with another sounding note. On 36 of the 49 comparable strikes the lowest fundamental was relatively stronger in Edge. Median excess was 1.74 dB, or 1.01 dB using 65 ms windows. A blanket low-note velocity boost seems risky.

The lowest note's second harmonic had a median 4.5 dB more relative energy in Edge at 135 ms. For its fourth through eighth harmonics, take the median of unshared bands per strike and then across strikes. Edge had 7.7 dB less relative energy (6.7 and 8.5 dB less across the two passes, 23 usable strikes per pass). The short Pluck layer reduced the deficit from 7.7 to 6.2 dB at 65 ms and barely changed the 135 ms result. This suggests checking lower-register timbre and velocity response separately. The source velocities are unknown and a separated stem can contain multiple overlapping sounds.

## Reproduce

Use the [local experiment directory](../../local/archie/poly/edge-c) from the repository root. The pilot applies a single centred, non-random C voice at the original pitch. Env 2 times MIDI velocity drives C volume through slot 3, source pair [3, 16], with zero base volume and sustain, 8 ms release and decay curve 50. With depth zero, the dry render was identical to Edge. No changes to the original patch or Live Set.

- [Pilot](../../local/archie/poly/edge-c/pilot.py) and [factory scan](../../local/archie/poly/edge-c/scan.sh) used 288 tables at five positions, 47% depth, phase 90°, 1 ms attack and 45 ms decay. Eight processes ran 1,440 full Ghost trials in 71 s.
- [Refinement](../../local/archie/poly/edge-c/refine.py) tested 16 table positions from the scan at four phases, three depths and three envelope shapes. The 576 trials took 29 s. The grid keys in [grid.json](../../local/archie/poly/edge-c/grid.json) encode table, position index, phase, depth and decay. Use the top-level phase override. The nested source table retains its pilot phase. Use fresh output directories for a new search.
- [Ranking](../../local/archie/poly/edge-c/rank.py) favoured early mono spectrum, width and attack contrast. [Detailed checks](../../local/archie/poly/edge-c/detail.py) covered 48 settings and both repetitions. The final selection prioritises distinct short attacks. [Measurements](../../local/archie/poly/edge-c/results.txt) are generated by [report.py](../../local/archie/poly/edge-c/report.py) using NumPy, SciPy and the Rust CLI.
- [Browser chains](../../local/archie/poly/edge-c/audition/chains.json) rendered the five dry WAVs byte-identically to the corresponding standalone VST3 renders. Peak side residual against Edge was below 0.00000006. Maximum difference 70–135 ms into each analysed strike was below 0.00000003. Tested the shortcuts and playback in the browser. [Four native exports](../../local/archie/poly/edge-c/audition/Edge%20Attacks.zip) are available for Serum 2. They have not been opened manually in Live.
