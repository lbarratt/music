# Archie · Serum 2 VST3 oscillator discovery

Luke prefers VST3 as the primary plug-in format. Keep AU available for the earlier [state and parity checks](serum-patches.md). This sweep used the installed **Serum 2 instrument VST3** in Pedalboard 0.9.26. Rust generates the bank, applies A’s treatment and measures each take. The host adapter, shortlist scoring and player packaging are local experiment scripts. Live was left alone.

## Audition

Open `local/archie/serum-audition/index.html` and use Space to play. R selects the bass stem, A the original [Saw 3 articulation](../bass/full-articulation.md). Numbers 1–4 switch in sync. The section buttons loop either low trio or the muted pluck. H toggles the shared 400 Hz high cut. Hide names conceals the candidates. The local ZIP contains the six complete WAVs, four dry VST3 presets and listening notes. All tests use the approved MIDI at 174 BPM starting at 66.3.1.

| Key | ID | Factory table | Position | H4 on low notes | Sustained 600–2000 Hz |
| --- | --- | --- | ---: | ---: | ---: |
| R | Reference | Stem | | −15.6 | −39.9 |
| A | Saw3 | Operator Saw 3 | | −42.6 | −86.0 |
| 1 | 237-0 | S2 Tables/Digital/WarmDull | 0% | −18.6 | −56.5 |
| 2 | 136-4 | S2 Tables/Analog/Saw Drift 303 | 50% | −22.1 | −57.3 |
| 3 | 112-3 | S2 Tables/Analog/AT Loquelic Iteritas SS | 37.5% | −14.9 | −68.0 |
| 4 | 015-1 | Analog/Jno | 12.5% | −21.9 | −53.9 |

Both columns are dB. H4 uses the [earlier six-note method](../bass/operator-waves.md). The final column averages linear power in the sustain windows relative to total phrase power. Saw 32 measured −48.4 dB there and Luke heard sustained buzzing. Take 3 gets nearest the H4 target and has the least sustained upper energy of these four. Take 2 is a compromise across the full phrase. Take 4 retains the most sustained treble here. Neither metric establishes a listening preference. Keep A until Luke auditions the takes. The upper range is still weak relative to the reference. Test a separate intermittent layer before adding steady brightness.

## Reproduction

1. Run `local/tools/bazel-9.4.0-darwin-arm64 build -c opt //:music`. The [bank generator](../../../crates/offline/src/patch.rs) takes the original VST3 init preset. Run `bazel run -c opt //:music -- synth bank local/au-lab/serum.vstpreset local/archie/vst-nine` with a fresh output directory. The existing bank is retained. The position index 0–8 maps to 0–100% in 12.5% increments. Changing host parameters straight after preset load sometimes left the processor with random phase even when controller readback said zero. Encode phase randomness and table position directly in each VST3 state before loading.
2. The ignored `local/au-lab/discover.py` reads that bank, `local/au-lab/clip.json` decoded from bass-candidate.mid, and the local Pedalboard and CBOR packages in `local/au-lab/py`. Run `python3 local/au-lab/discover.py 0 288 1` for a serial pass. The trial used four processes with starts 0–3 and stride 4. Each processed the full phrase using 512-frame blocks and the 256 ms silent lead-in. Read back path, fixed phase and position at the first, middle and last positions. Every table passed an exact repeat of position zero.
3. Under `local/archie/discovery-dry` each take has a processor-saved preset, and each table has a JSON manifest. Of 2592 takes, four endpoints were silent and 2374 non-silent PCM payloads were unique. Retain the first ID per identical PCM digest for ranking. Non-finalist raw PCM was temporary and can be rendered again. The four finalists remain. Each input is 546207 mono f32 little-endian frames at 48 kHz. Captures were averaged across channels after checking they differed by less than 1e-5.
4. The [discover command](../../../crates/live/src/timbre.rs) reads a folder of PCM files. With no IDs it measures the bank. Run `bazel run -c opt //:music -- experiment discover local/archie/discovery-dry local/archie/new-listen 237-0 136-4 112-3 015-1` for just the finalists. It uses one constant gain per oscillator to match the filtered Saw 3 energy before the sub crossover. The [frozen substitution](../../../crates/timbre/src/sub/waves.rs) retains the existing sub signal, pitch motion, harmonic automation, pitch trims and edges. The [player](../../../local/archie/serum-audition/index.html) matches overall RMS after that. The standalone VST3 presets contain the oscillator only.
5. The initial analysis lives under `local/archie/discovery-features`. Fingerprints use 100 ms Hann windows every 25 ms inside each note, covering six harmonic bands and four fixed bands. The first two windows of each note represent attacks. The remaining 271 windows represent sustain. The local `rank.py` script compares relative levels to the stem and to A, penalises persistent upper energy against Saw 32, and explores several spectral balances. The shortlist favours lower-harmonic agreement and contrasting sounds. 1962 takes had peak below 0.99 and calibration multipliers between 0.1 and 10. These are search heuristics, not constraints for future work.

The four saved VST3 presets reproduced their dry renders exactly in a fresh VST3 process. Final mixes and measurements reproduced byte for byte. Saw 3 and the stem are unchanged. Verified the embedded PCM and exercised the player with a mock Web Audio context. No subjective listening verdict yet.
