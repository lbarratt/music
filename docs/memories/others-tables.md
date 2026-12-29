# Twin and the first chord hit

Luke preferred **Twin** in [the Ghost saw comparison](others-saw.md). Core sounded harsh with stronger mono. Both lacked the initial hit in Others. Lift, Silk and Halo sounded organ-like despite their good spectral scores. Prioritise the body of Twin, a clear fundamental and more energy in the centre on each new group. Keep the four new takes provisional until Luke listens.

## Audition

Build with `bazel build -c opt //:music`. From the repository root run `sh local/archie/poly/twin-tables/audition/launch.sh` and open the new local URL. **Space** plays, **R** switches to Others, **M** monitors mono and **W** changes between Dry and the same Pro-R 2 Room preview as before. Use numbers to switch presets. For manual exploration expand **Automation and plug-in controls**. Each chain exposes A WT Pos and B WT Pos. The current RMS trims refer to the original settings.

| Key | Take | Only change to Twin | Grid ID | Mid hit | Early side/mid |
|---|---|---|---|---:|---:|
| R | Others | supplied reference | | +0.89 | −9.14 |
| 1 | Core | previous single-oscillator control | | −0.50 | −7.49 |
| 2 | Twin | previous two-oscillator control | | −1.14 | −6.83 |
| 3 | Strike | A · Analog/BS2 - Subby Saw at 0% | A005-0 | +1.38 | −7.69 |
| 4 | Edge | A · S2 Tables/Analog/DM FMOD 01 at 25% | A125-2 | +0.23 | −7.12 |
| 5 | Drift | B · S2 Tables/Analog/Square Drift JX3P at 37.5% | B150-3 | +1.46 | −7.41 |
| 6 | Round | B · Analog/SawRounded at 100% | B039-8 | −0.13 | −9.17 |

[Native Serum 2 presets for 3–6](../../local/archie/poly/twin-tables/audition/Twin%20Tables.zip) · [VST3 chain manifest](../../local/archie/poly/twin-tables/audition/chains.json) · [Settings and scores](../../local/archie/poly/twin-tables/audition/choices.json). The six dry chain WAVs matched their separate VST3 renders byte for byte, including the previous Core and Twin files. Tested switching all six in the browser. Native exports have not been loaded by hand in Live. No Live edits.

## Attack measurements

The table reports medians in dB over **14 starts after rests**, excluding the phrase opening and final pickup. Compute time from the unmodified Ghost MIDI. Find distinct starts in the first 32 beats more than 250 ticks after every previous note has ended at 960 PPQ. The 14 gaps range from 159 to 172 ms. Filter the stereo signal continuously with SciPy `butter(3, [500,6000], btype="bandpass", fs=48000, output="sos")` and forward `sosfilt`. Mid and side are half the sum and difference. Mid hit is mid RMS at 0–25 ms relative to 50–95 ms. Early side/mid compares side to mid RMS at 0–25 ms. See the local [analysis](../../local/archie/poly/twin-tables/hits.py) and [report](../../local/archie/poly/twin-tables/hit-report.py).

Others had a stronger mid hit than Twin at 12 of 14 starts and a smaller early side/mid ratio at 13. The median of the paired mid-hit differences was +1.97 dB against Twin, −0.22 against Strike and −0.03 against Drift. Others varied between the two repetitions. At 2–8 kHz, all four replacements still had roughly 6 dB more side relative to mid than Others on the initial hit. Core was much closer there. The stem can include overlapping tails, separation artefacts or other parts. These measurements cannot identify which source produced the transient.

For Luke's question about softening Core, compare rows 42, 150 and 258 of the [previous grid](../../local/archie/poly/saw/coarse/grid.json). These use a Core-like saw with phase 180° instead of the selected 270°. At three, five and seven voices first-pass side/mid was −8.32, −5.88 and −4.68 dB. The 4–8 kHz to 1–2 kHz ratio was −5.70, −5.68 and −5.85 dB. Adding voices increased width without a consistent reduction in this brightness measure across the two passes. Perceived harshness needs a listening check.

## Search and recall

Use the [Rust bank and in-memory attack commands](../commands.md#compare-polyphonic-attacks). The [local launch script for the sweep](../../local/archie/poly/twin-tables/scan.sh) needs fresh A and B directories. Eight CLI processes rendered 288 tables × 9 normalized positions × 2 oscillators in 207 seconds with the full 33-beat Ghost MIDI. Each bank yielded 2,375 distinct first-pass measurement records. Position zero of Default Shapes reproduced Twin in both banks. Keep both voices at three unison voices with Rand 40, A detune 0.01, B detune 0.016 and B fine +7 cents. The original velocity response, oscillator phase, 3.4 ms attack and 53 ms release remain fixed.

The [ranking script](../../local/archie/poly/twin-tables/review.py) combines the Rust stereo and mono spectra, energy balance, width and early mid features over **all** 25 starts per repetition. The short FFT windows in the Rust screening metric differ from the continuous bandpass check above. We looked at both repetitions when choosing. They do not constitute independent validation. Compare the [32 renders](../../local/archie/poly/twin-tables/inspect-picks.py) for strong fundamentals and contrast before taking the lowest score. Several high scorers emphasised the third harmonic and weakened the fundamental. That could recreate the unwanted impression of an extra pitch.

Compare **2, 3 and 5** for the hit, **6** for a more centred alternative and **4** for upper harmonics. If the body is convincing and the strike remains wide, next isolate a brief centred upper-mid contribution while holding the sustained unison unchanged.
