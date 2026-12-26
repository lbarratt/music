# Pulse 174 in Serum 2

Luke chose [WarmDull + Solina Viola, Pulse](upper-layer.md), candidate 1. Keep that render as the target. The native version is an approximation and has no listening verdict yet. No Live Set or original MIDI was changed.

## Audition and recall

Open [the player](../../../local/archie/native-audition/index.html). R is the separated stem, 1 is the previous Pulse and 2 replaces only the upper voice over the frozen WarmDull render. 3 is the full Serum instrument with a newly synthesised sub. Compare 1→2 for the upper envelope, 2→3 for the body and sub, and 1→3 for the complete translation. B solos the separate B render with a 12 dB monitoring boost. H applies the common 400 Hz high cut.

The [local pack](../../../local/archie/native-audition/Pulse%20174.zip) contains both Serum-authored presets, VST3 snapshots, MIDI and WAVs. Load Pulse 174.SerumPreset from the Serum 2 instrument, use Pulse 174.mid at 66.3.1, 174 BPM. Solina Pulse.SerumPreset is B alone for use alongside WarmDull.wav at unity. Keep the WAVs unwarped. MIDI is the same 33 beats at 960 PPQ. Only note-on velocities changed. All sound shaping in take 3 runs inside Serum. No external filter, gain automation, sample of the stem or external sidechain is required.

## Instrument design

- All six LFOs retrigger on note-on at 5.8 Hz, equivalent to eighths at 174 BPM. They run at a fixed rate. The prior fit had absolute grid phase, a change of shape at eighth 34 and 66 separate levels. The patch approximates this with note-relative cycles and one velocity per note. The previous constant velocity of 100 will give a different performance.
- B is Solina Viola at 12.5%. LFO 1 shapes softer velocities, LFO 2 the more deeply pulsed higher range. Two auxiliary velocity curves scale the oscillator volume modulation. Velocities 30–60 drive the first ten notes and 90–126 the rest. Avoid 65 for a bright note as both B curves reach zero there. A note-level decision cannot capture every change on sustained notes. Filter 2 High 24 feeds the main FX Low 24. The B-only export has A and Sub off.
- A is WarmDull at 0%. Filter 1 Low 24 tracks the key and LFO 3. The same LFO moves A level. Filter 1 goes to Bus 1 for a High 24. Set its input balance fully to Filter 1 (−100). At 0 the oscillator leaks into B’s path.
- The direct sine sub uses key-scaled pitch and level motion from LFOs 4 and 5. LFO 6 adds a bend at the softest velocities to distinguish the first low trio from the second. A key curve trims sub level. ENV 1 has 10 ms attack and 13 ms release. This is a performance mapping for this phrase, not evidence of the source producer’s method.
- Against the earlier Pulse, the upper-band envelope error measured 2.67 dB for 2 and 2.93 dB for 3. Late correlations were 0.87 and 0.84. Calculated at render levels with 40 ms Hann windows, 5 ms hops, active notes, 600–2000 Hz, −83 dBFS floor, late from 5.86 s. The lowest notes peak near 43 and 40.5 Hz on their two passes in 3. Compare 42.5 and 40.5–41 Hz in 1. The native filters have different phase and skirts, and the original and rebuilt sub do not null.

## Local reproduction

Serum 2.1.5 instrument VST3 via Pedalboard. The ignored experiment harness is `local/au-lab/native.py`. Use `refine('all',2)` or `refine('b',2)` with `native-lab/fitb0.npz` under local/archie. These return processor state and velocities. The selected local VST3 snapshots are v4-all and v4-b. Each cycle uses an inverted y axis in the state. The modulated gain from zero follows a square law. Fit note offsets and two shared curves in dB and adjust on actual renders. The VST3 host defaults did not establish a reliable 174 BPM transport, so leave beat sync disabled for this test.

Use the local Rust AppKit launcher `local/au-lab/studio.rs` with finishLaunching to expose the plug-in editor and save through Serum’s own disk icon in a separate host. The simpler host timed out on accessibility. Load the wanted state before opening the editor. With audio suspended, toggles may not persist on save. Discarded a duplicate full-state export after checking this and exported B afresh. Compared the audio module fields of both .SerumPreset files with the verified VST3 states. A fresh host’s first full render had a −89.8 dBFS RMS difference (0.001832 peak) against the saved WAV source. After warm-up two recalls matched float PCM exactly. B matched every time. The player PCM and switches were tested in a Node harness. The files have not been auditioned inside Live.

## Later test for spectral ducking

Luke suggested the muted plucks might be the dry bass, with frequency-selective ducking changing the other sections. Compare matched pitches and note ages across both passes in the mix, bass and other stems. Test whether dips follow actual drum transients better than the eighth grid or note triggers. Check whether upper-band loss has a repeatable attack and recovery after accounting for changes below 200 Hz. Look for complementary changes in the other stems and for the same pattern in the full mix before attributing it to sidechaining. Separation leakage, filter automation and an intermittent layer are still plausible.
