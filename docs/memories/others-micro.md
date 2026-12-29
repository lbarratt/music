# Micro cutoff on Others

## Reopen the comparison

Use the [named audition command](../optimisation.md#fit-a-recorded-lane) with `out=local/bridge/micro-fit` to reopen the existing renders. Press Space, switch with 1–4 and use R for the reference. Listen around 3.6–3.95 s, then check the second dip near 7.2 s. The monitoring trims use whole-phrase stereo RMS. The reference trim for this group is about −4.36 dB.

The [original recording](../../local/bridge/takes/take-0001.automation.json) was a [recorder test](bridge.md#recorded-cutoff-check). Its dips are arbitrary. Keep take 0002 as a separate point-edit test. This comparison holds the [Ghost MIDI and Soft top](others-weight.md), Serum Velocity preset, Micro Peak at 0.1 and Pro-Q 4 schedule fixed. The reference is the supplied 33-beat Others stem, 546,207 frames at 48 kHz.

## Measurements

The [search](../../searches/others-micro.json) weights six bands from 250 Hz to 12 kHz alongside spectrum and envelope. The [report](../../local/bridge/micro-fit/report.json) covers 551 active windows. Lower is better for this objective. The full phrase was used for selection. No producer preference or validation result is implied.

| Key | Take | Change | Loss | 4–8 kHz mean absolute error |
| --- | --- | --- | ---: | ---: |
| 1 | Recorded | Original 14 events and initial 0.78 | 15.4386 | 16.13 dB |
| 2 | Lifted | Add 0.14027 to all 15 values | 12.3866 | 10.16 dB |
| 3 | Fixed | Normalized 0.98 with no events | 11.6361 | 8.92 dB |
| 4 | Fitted | Refit all 15 values at the original frames | 11.6218 | 8.90 dB |

The 13 shift, 11 constant and 161 independent evaluations plus export checks took 46.7 s on the studio Mac in an optimized build. A second run produced byte-identical trial logs and reports. Recorded matched the [previous browser replay](../../local/bridge/takes/replay-0001/chain.wav) exactly. Each candidate matched its scored samples after fresh rendering and after snapshot recall. The browser streamed each named take and Others. The studio regression separately compares four streamed takes with offline WAVs using its own 33-event recording.

## Interpretation and next listening test

The unautomated starting value 0.78 already scored 11.6452. The fitted lane reduced loss by 24.7% relative to the recording and just 0.12% relative to Fixed. The fixed setting is not unique. Static 0.91, 0.96, 0.98 and 1.0 rendered identical WAVs here. About 97.4% of the raw squared stereo sample difference between Fitted and Fixed falls in 3.605–3.950 s. The largest sample difference occurs at 3.803 s, before the lowest values of the curve.

The original stem retains approximately −24.4 dBFS stereo RMS at 3.87–3.95 s and −27.6 dBFS at 7.15–7.23 s. Both Fixed and Fitted are below −260 dBFS in these gaps. A corresponding gap 16 beats after the first has a similar discrepancy. Cutoff movement has little signal to shape there. Compare a slightly longer release with a short effects return before investing in more cutoff points. Other instruments or separation residue could contribute. Keep this as a hypothesis pending listening.
