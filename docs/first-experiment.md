# Can we cut MIDI cleanup time?

**Status** Luke confirmed the notes and timing of the [Archie bass transcription](memories/bass-review.md) against the source. The timed NeuralNote benchmark remains open.

The current workflow starts with Live's stem separation, then NeuralNote tuning, manual MIDI cleanup, synth and Drum Rack reconstruction, and repeated mix revisions. Test one expensive step before investing in a general Live integration.

## Setup

- MacBook Pro with M4 Max, 64 GB memory and 2 TB SSD. The installed app reports Live 12 Suite 12.4.17. The NeuralNote VST3 bundle reports 1.0.0.
- Available instruments and processing include Serum 2, Phase Plant, Komplete 12 Ultimate and FabFilter. Loopback is available for routing. Realphones 2 Ultimate belongs on the listening path during comparisons.
- [NeuralNote v2](https://github.com/DamRsn/NeuralNote/releases/tag/v2.0.0) replaces Basic Pitch with MuScriptor and adds multi-instrument transcription. It drops v1's sensitivity, minimum duration and pitch bend settings. The release notes warn that v1 settings will not be restored. Preserve the working installation and its MIDI exports. An optional independent comparison could use the [underlying transcription engine](https://github.com/DamRsn/muscriptor.cpp) without replacing the VST3.

## Pilot

1. Choose 8–16 bars containing a mostly exposed repeating part, ideally bass, with one fill or variation. Use the reference mix, the corresponding stem and the rough NeuralNote MIDI if available. A local project path is enough to start inspecting the available material.
2. Record tempo, meter, downbeat, clip offset and warp state. For processed or warped material, prefer same-range [Live exports](https://www.ableton.com/en/live-manual/12/managing-files-and-sets/) with normalization off, identical sample rates and monitoring correction excluded. Keep leading silence. Check alignment at both ends.
3. Keep the raw MIDI. Match repeated phrases and flag octave jumps, very short fragments, overlapping pitches and apparent retriggers. Compare each suspect event with the stem and full mix. A dip under a kick can split a sustained bass note in the transcription. A genuine retrigger can occur at the same point. Check the attack and pitch continuity before merging.
4. Produce a conservative candidate clip and a short list of disputed events with bar positions and reasons. Preserve intentional timing offsets. Leave unique fills alone when the evidence is weak. Audition both versions through the same instrument at matched level.
5. Test the approach on a second passage that was held back while tuning. Compare manual cleanup time with assisted review time, including preparation. Count remaining wrong, missing and extra notes and any damaged articulations. Record one-time setup separately.

**Proposed success criterion** Halve hands-on time on the second passage at the same listening standard. If comparing against an older cleanup session, label the baseline as an estimate. Check a dense passage separately before extrapolating to the whole track.

## After the pilot

- **Drums** Group similar hits, audition representative examples and flag variations. Compare available samples at matched levels before looking for new ones.
- **Sound design** Match a single exposed sound over several pitches and velocities. Compare attack, decay, harmonic motion and stereo width. Recheck the patch in context.
- **Mix** Compare the same sections at matched loudness. Log low-end balance, dynamics, width and audible differences. Use the full mix as the final reference because separation can introduce artifacts.
