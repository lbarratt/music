# Hybrid and the four disputed hits

Luke chose **4 Hybrid** in [the mono comparison](others-mono.md). He heard a wider reference and a possible recurring E4 pickup to G4, A4, F4. Luke found none of the extra notes convincing, with a possible preference for A2. Keep Hybrid and the original Ghost MIDI for hands-on edits.

## Dry Live Set

[Archie Hybrid - Ghost Dry](../../local/Archie%20Lab%20Project/Archie%20Hybrid%20-%20Ghost%20Dry.als) opened in Live Beta with **track 3** selected at **66.3.1**, looping through **74.4.1** at 174 BPM. Serum 2 is enabled, both sends are off and all other source tracks are muted. Switch between tracks 3 and 9 for the dry voice and Others. The levels follow Live's mixer. The browser's RMS trims do not transfer.

The new copy uses the previously saved Short layout, before Luke's subsequent edits were saved to Short at his request. The [local template](../../local/archie/poly/hybrid-live/template.als) reuses its bass MIDI slot, renames the track and clip, clears the Swing 16ths 66 groove assignment, and sets the track activators and selection. The [Rust export](../live-set.md#replace-the-notes-with-the-patch) applies Hybrid and all 247 Ghost notes with no extra A2 or E4. The extracted VST3 preset matched byte for byte. Offline rendering of the extracted preset with Ghost reproduced the original dry WAV exactly. The Set XML matched Ghost within 0.000000001 tick. Live confirmed the track, device, clip start, sends and activators. No audio was recorded from Live.

## Listen

On the studio Mac, run `bazel build -c opt //:music` and `sh local/archie/poly/inner-check/audition/launch.sh`. Open the printed URL and select **1** for Ghost. Use the [annotated roll](../bridge.md#read-the-piano-roll) and Shift-click a purple time to hear a beat of lead-in. Use **R** for Others and **W** for the existing Room preview. The MIDI display continues to describe the selected hypothesis while listening to Others.

| Key | Change at 4.509 and 10.028 s | Change at 4.167 and 9.691 s |
|---|---|---|
| 1 Ghost | Original C4 | None |
| 2 E4 | Add E4 | None |
| 3 A2 | Add A2 | None |
| 4 A2 + E4 | Add both | None |
| 5 A2 + C3 | Add both lower voices | None |
| 6 All four | Add E4 | Add C4 and E4 |

All edits preserve the existing 247 events including C4 on the late hits. Copy the local stab duration. New velocities are E4 70, A2 65, C3 52 and C4 68. These are audition choices. [MIDI and editable JSON](../../local/archie/poly/inner-check/audition/Hybrid%20MIDI.zip) are numbered in listening order.

Start with **2 vs 3**, then **4 vs 5**. Each pair has equal voice counts. Dry output before monitor trims cancels exactly outside 4.509–4.913 s and 10.028–10.438 s (rounded). In comparisons with different numbers of events, even subsequent unrelated notes can change phase. Use **2 vs 6** at the first early hit to hear the extra stack directly. Avoid judging subtle differences later in that comparison.

## Evidence

Use [Others](../../local/archie/poly/Others-48k.wav) and check the original mix from the same offset as [the first width study](others-sound.md). The [Rust note comparison](../commands.md#compare-audio-by-note) uses a 135 ms window with 12 harmonics. Read the reference levels from take 6 so every band is present. E4 is MIDI 76, C4 is 72. The position column identifies the sixteenth containing the slightly delayed MIDI onset at 174 BPM, starting at 66.3.1.

| Time (s) | Live | Tick | C4 band dBFS | E4 band dBFS |
|---:|---|---:|---:|---:|
| 1.753 | 67.4.1 | 4880 | −34.1 | −30.0 |
| 4.167 | 69.3.1 | 11601 | −49.0 | −49.1 |
| 4.509 | 69.4.1 | 12552 | −32.7 | −29.6 |
| 7.269 | 71.4.1 | 20237 | −26.6 | −26.9 |
| 9.691 | 73.3.1 | 26981 | −45.0 | −51.6 |
| 10.028 | 73.4.1 | 27917 | −30.9 | −30.6 |

- **Earlier hits** have little evidence for a regular E4 or C4. In take 6, E4 overshoots its share of total power by 21.3 dB on both hits and C4 by 14.6 and 12.4 dB. A component around 494 Hz in the second pass is already present before 9.691 s. Leave these hits alone.
- **Later hits** have fresh energy at 523 and 659 Hz. The 659 Hz fit rises from about −75 to −30 dBFS and −74 to −31 dBFS. A simple fading tail is unlikely. The mix has the same pattern. A delayed or layered voice remains possible.
- **Why test A2?** An A2 at 220 Hz produces a third harmonic at 660 Hz. At the later hits 220, 440 and 1,100 Hz all rise together, reaching roughly −39 to −31 dBFS. The same three components are much weaker at 1.753 and 7.269 s. In contrast, the 1,977 Hz component sits near −33 and −34 dBFS at those known E4s and only −48 and −47 dBFS on the later hits. A2 and C3 already occur one eighth later in Ghost. Bringing A2 forward is plausible. The presence of a separate E4 remains uncertain. Even take 4 leaves the 659 Hz band 7.1 and 4.3 dB low relative to total window power.

For the second check jointly fit stereo sine and cosine amplitudes on a Hann-weighted 120 ms window starting 6 ms after each hit and compare with a window starting 140 ms before. Include nearby tones, especially 233 Hz beside 220. These fixed-frequency estimates and the broader Rust bands answer different questions. Neither isolates a synth voice. See [the fit](../../local/archie/poly/inner-check/estimate.py), [checks](../../local/archie/poly/inner-check/verified.txt) and [mix comparison](../../local/archie/poly/inner-check/context.txt).

## Width after the MIDI decision

Repeat the [500 Hz–6 kHz check](others-sound.md) over the first 14 attack groups. Values are medians in dB. The gap window is 47–127 ms after the MIDI ends. The attack window is 12–92 ms from its start.

| Sound | Attack side/mid | Gap side/mid | Gap stereo level relative to attack |
|---|---:|---:|---:|
| Others | −8.32 | −11.34 | −13.18 |
| Original mix | −8.32 | −11.33 | −13.14 |
| Hybrid dry | −9.64 | −4.21 | −52.29 |
| Hybrid Room | −9.20 | +0.04 | −18.05 |

The dry gaps are nearly silent. Room restores tail level but spreads it much wider than Others in the gaps. Compare a stronger centred release or short filtered return alongside a quieter wide return. Revisit delay separately. These short gaps cannot identify the effect or its long decay. The Room render had a 0.00596 RMS difference on fresh recall. Keep it as a listening preview. Each dry chain matched its standalone WAV byte for byte with zero reported recall difference.

Local [study files](../../local/archie/poly/inner-check) include the original decode, variant definitions, renders, reports, `check.py`, `context.py`, `listen.py` and the launch script. Keep generated material out of Git.
