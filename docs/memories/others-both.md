# Both and the first 40 ms

Luke chose **6 Both** in the [keyboard tracking study](others-keys.md) and heard a little more stab in 4 Balance and 5 Filter. He heard no issue with A2. The earlier 2.62 dB overshoot concerned the share of energy in selected harmonics of an overlapping chord. It says little about how prominent A2 should sound. Leave the MIDI velocities alone and avoid tuning specifically for that reading.

## Listening

Luke preferred **3 Strike** and heard the upper notes lose body in mono. See [Strike in mono](others-mono.md) for the next comparison.

Run `bazel build -c opt //:music` and `sh local/archie/poly/both-attack/audition/launch.sh` on the studio Mac. Open the printed URL. **6** is the unchanged baseline. Start with **6 → 2 → 6 → 1**. **3** tests a stronger centred accent. **R** switches to Others, **W** toggles Dry and Room, **M** checks mono and **Space** restarts the phrase when paused. The 247 Ghost notes and the existing Pro-R 2 preview are unchanged.

| Key | Take | Change to Both | 200–550 Hz | 2.5–8 kHz |
|---|---|---|---:|---:|
| 1 | Open | Briefly remove the filter mix on A | +0.87 | +0.39 |
| 2 | Punch | Lift B while retaining the filter | +0.96 | 0.00 |
| 3 | Strike | Reduce filter mix and lift B and C | +0.79 | +0.41 |
| 4 | Balance | Previous control without the tracked filter | +0.75 | +0.29 |
| 5 | Filter | Previous control without the A/B rebalance | +0.65 | −0.05 |
| 6 | Both | Full keyboard tracking | 0 | 0 |

The last two columns are paired median differences in dB against Both for the first 25 ms of 50 strikes. Measure the mid channel after matching stereo RMS over the phrase. The common low-mid difference between Balance and Filter versus Both is a hypothesis for the perceived loss of attack. Neither control was consistently louder across the whole spectrum. The previous attack metric used only the 14 starts after gaps at 500 Hz–6 kHz, relative to 50–95 ms.

## Native modulation and checks

Keep the OSC C morph, velocity routing, A/B balance and Filter 1 settings of Both. Use Env 4 with zero attack, 22 ms hold, 18 ms decay, curve 50, zero sustain and 6 ms release. Apply Note × Env 4 [17, 5] through the same slot-local note curve as Both. Full depth through MIDI 62 fades to zero at MIDI 65. In Manual mode Mod 8 is −55 on Filter 1 wet for Open, +6 on B level for Punch. Strike has Mod 8 wet −30, Mod 9 B +5 and Mod 10 C +8. These extra amounts are independent of velocity. The lowest velocity for affected notes here is 65. Check quieter MIDI before reusing the accents elsewhere.

The [search](../../local/archie/poly/both-attack/search.py) covered 144 variations and [refinement](../../local/archie/poly/both-attack/refine.py) covered 75 more. The 48 initial trials using 24 ms decay showed small recall differences and were excluded. The three selected presets reproduced exactly on recall and in a fresh process. Upper-only renders from MIDI 65 up nulled against Both. After 50 ms the maximum absolute difference against Both in the dry phrase was below 0.00000008. The previous 135 ms H4–8 deficits measured 2.84, 2.89 and 2.77 dB for 1–3 versus 2.87 for Both. Room tails can carry attack differences forward.

[Settings](../../local/archie/poly/both-attack/audition/choices.json) · [Render checks](../../local/archie/poly/both-attack/verified.txt) · [Native presets](../../local/archie/poly/both-attack/audition/Both%20Attacks.zip). The local scripts use the Rust VST3 renderer, MIDI comparison, chain player and Serum exporter. The dry chains matched the six standalone renders byte for byte. The native exports retained the audio fields and embedded wavetable. They have not been opened manually in Live. No Live edits.
