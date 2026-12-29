# Unison balance and the metallic strike

## Current baseline

For listening in context, open [Archie Short - Stems](../../../local/Archie%20Lab%20Project/Archie%20Short%20-%20Stems.als) in Live Beta. The 174 BPM loop runs from 66.3.1 to 74.4.1 (33 beats). Short covers only that phrase. The later [Ghost session](../others-inner.md#dry-live-set) saved Luke’s changes with dry track 3 active and 8 muted. To hear Short, mute 3 and enable 8. Track 8 plays the unwarped WAV with the listening player's −0.14 dB clip trim alongside Vocals, Drums and Others. Deactivate 8 and activate 7 (Bass Archie) to compare the separated bass with the same backing. Keep 2 (full mix) and 3 (dry Serum) off for that comparison.

The copy came from the saved Light +18 Stems Set. Live opened it with Short selected at the loop start. The imported WAV and the VST3 state extracted from track 3 each matched their respective source files byte for byte. All 19 Pulse note events were preserved. The unsaved Light session was saved separately as [Archie Light +18 - Before Short](../../../local/Archie%20Lab%20Project/Archie%20Light%20+18%20-%20Before%20Short.als). The earlier Stems file is unchanged.

Luke chose to drop oscillator C after the [Filter 2 listening test](alloy-source.md). Use **Short**, take 3 below. [Download the local baseline pack](../../../local/archie/light18/contrast/Short%20baseline.zip) or use [Short.wav](../../../local/archie/light18/contrast/balance/Short.wav) for exact playback at 66.3.1, 174 BPM, Warp off. Keep leading silence.

For editable work use track 3, [Forward Unison.SerumPreset](../../../local/archie/light18/contrast/Forward%20Unison.SerumPreset) or the [VST3 performance](../../../performances/forward-unison.json) with the velocity-edited Pulse MIDI. These come from before the additional oscillator. C and noise are off, the additional LFOs and modulation slots are unused, and there are no Alloy-era Filter 2 or velocity edits. The sub and A/B unison settings remain. Reapplying the original external width, Body EQ and Short decay to the archived stereo render reproduced every float sample of Short.wav. A plain synth render omits those external edits.

In the second pair of C♯1 attacks, the rest of the mix was about 21–22 dB stronger than the separated bass at 590–900 Hz over the first 60 ms. The upper layer's origin is uncertain. The 300–590 Hz excess in Short predates C. If revisiting the bass, compare Short with the full mix before optimising upper harmonics further.

## Earlier listening test

Luke prefers [Forward Unison](contrast.md#listening-results). The 38.3% side setting seemed closest with 105 Hz–2 kHz monitoring. He was less sure at full bandwidth and heard a possibly stronger sub. He suggested a third voice for the metallic pluck. Preserve these settings while comparing. No change to Live or the baseline.

[Audition](../../../local/archie/light18/contrast/balance/index.html) · [Native patches and MIDI](../../../local/archie/light18/contrast/balance/Presets.zip) · [Measurements before player trims](../../../local/archie/light18/contrast/balance/levels.csv)

## What the player tests

R plays the bass stem. Space restarts the selected loop by default. Compare at full bandwidth and use F (105 Hz–2 kHz) or H (1–2 kHz) to check details. M checks mono. All synth takes share the width player's 38.3% side gain. Each has the same phrase RMS as the narrowed version of Unison. This preserves take 1 and leaves all synth takes about 0.11 dB below the stem in total RMS.

| Key | Take | Change |
| --- | --- | --- |
| 1 | Unison | Preferred render and width |
| 2 | Body | Add 3.8 dB of low mids to 1 |
| 3 | Short | Start with 2 and shorten the existing upper harmonics at the 15 separated strikes |
| 4 | Ring | Start with 2 and add a quiet C voice, 4% level modulation |
| 5 | Ring + | Same with 6% level modulation |

[Offline processing](../../../local/archie/light18/contrast/balance/measure.py) uses zero-phase spectral masks for audition. Body adds a flat boost from 125 to 365 Hz with cosine transitions to 85 and 435 Hz. The player trims Body and derivatives by 0.14 dB. Short applies a gain curve to a 1,050–1,850 Hz band with edges tapering to 850 and 2,150 Hz. It rises to +3 dB at 9 ms, holds to 36 ms, reaches −11 dB at 105 ms, holds to 139 ms and returns to unity at 172 ms. Neither edit uses samples from the stem.

[Serum preparation](../../../local/archie/light18/contrast/balance/prepare.py) uses the Unison VST3 state. Only the strike function produces the final variants. C uses Analog/Basic Shapes frame 1 (sine), +4 octaves and +9 semitones, FM from the existing sine sub. Env 2 modulates FM by 35% with 3 ms attack and 70 ms decay. Env 3 modulates direct C level with 6 ms attack, 135 ms decay and no sustain. The earlier pitch ratio probes retained their values in state but did not move the measured peaks. Setting octave and semitones did. The final carrier is approximately 27 times note frequency, a deliberately high timbre probe. The zero-level control produced a WAV identical to Unison. All VST3 snapshots recalled with zero difference. The native saves passed field checks but have not been opened through Serum's file dialog.

The presets store the synth changes only. For the same monitoring chain, apply 38.3% side gain to the entire stereo output after Serum, then the Body EQ for takes 2–5. Short is an offline experiment. The supplied WAVs and HTML player are local. A muted Chrome test exercised all six sources, mono, filters, six loops, restart, resume and seeking.

## Measurements and interpretation

Use 240 ms Hann windows every 30 ms and pool stereo power. Before extra processing Unison relative to the stem was +0.03 dB at 25–105 Hz, −3.74 dB at 105–400 Hz and −3.72 dB at 105 Hz–2 kHz. The apparent sub excess could follow from the balance. Check Body before lowering the sub. These are band levels in the audition files, not measurements of the individual sub oscillator.

For 15 starts with at least 100 ms rest or the first note, compare 1–2 kHz stereo energy in 60 ms Hann windows starting at note-on and 100 ms later. Median within-note drops were 18.3 dB for the stem, 0.5 for Unison, 14.2 for Short, 10.2 for Ring and 17.1 for Ring +. All 15 dropped more in the stem than Unison at the MIDI offsets. With windows 10 ms later that count was 12. Upper partials may include stem separation artefacts and many late windows are quiet.

Ring + achieves a similar median drop by starting louder. At 100–160 ms both Ring variants are still about 11 dB above the stem in median paired error. Short is within 1 dB in that band at both windows. These numbers do not establish which sounds metallic. If C adds the right character but the body rings too long, compare it with a shorter existing upper layer. No listening winner recorded yet.

## Serum noise sweep

Luke suggested trying Serum's noise oscillator. [Listen to four sources at two levels](../../../local/archie/light18/contrast/noise/index.html) · [Native noise presets and MIDI](../../../local/archie/light18/contrast/noise/Presets.zip) · [Measurements](../../../local/archie/light18/contrast/noise/measurements.csv)

Use R for the stem, 1 for Body and 2 for Ring. Keys 3–6 add a single noise to Body, with no C voice. B switches between Soft and Bold on those takes. Start on Bold to identify the texture, then use Soft to hear it in balance. Check the full bandwidth, since H excludes the brightest part of Tick and Alloy.

| Key | Take | Serum factory noise | Soft / Bold level modulation |
| --- | --- | --- | --- |
| 3 | Mute | Attacks_Misc/gtr mute 2.wav | 36.8 / 69.4% |
| 4 | Tap | Attacks_Misc/TransPerc2.wav | 11.9 / 22.4% |
| 5 | Alloy | FP_Inharms/Inharmx 5.aif | 17.5 / 33.0% |
| 6 | Tick | Attacks_Misc/metal tick 2.wav | 24.4 / 45.9% |

[Prepare](../../../local/archie/light18/contrast/noise/prepare.py) 20 factory samples using a direct one-shot Noise oscillator and Env 3 at 1.5 ms attack, 105 ms decay, zero sustain and 12 ms release. [Set levels](../../../local/archie/light18/contrast/noise/levels.py) using the difference from the unchanged Unison render, after applying the same side trim and gain. Screws in Bowl had negligible output during this envelope and was dropped after the initial 12% test. Rerender the other 19 with two calibrated settings each. [Check](../../../local/archie/light18/contrast/noise/score.py) the pooled stereo RMS of the added sound over the first 60 ms of 15 separated notes. All four shortlisted sources reached about −65 and −54 dBFS respectively. These are levels of the isolated addition, not the combined audio. The four are selected for contrasting spectra, not ranked by the optimiser.

[Assemble](../../../local/archie/light18/contrast/noise/assemble.py) each take by adding the noise difference to Body, so the low-mid EQ affects only the original synth. Native presets contain the oscillator and envelope changes, using the locally installed factory samples. The player's side trim, Body boost and gain matching are external. All 58 VST3 recalls had zero sample error. Eight native exports passed noise path, modulation and envelope checks. Their native disk loads remain untested. A muted browser test checked six loops, 11 sources, level switching, mono, focus bands and transport.
