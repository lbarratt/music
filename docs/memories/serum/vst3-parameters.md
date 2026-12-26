# Direct VST3 control of Light +18

Use [the performance guide](../../performances.md#inspect-and-edit-vst3-controls) to rerun these checks or edit a copy. The offline Rust host can control the installed Serum 2.1.5 VST3 without Live or its SDK. Keep [Light +18](pulse-light.md) and the [Pulse performance](../../../performances/light18.json) unchanged as the listening baseline. Keep the [Operator performance](../../../performances/operator.json) for regression tests.

## What the host sees

The [inventory](../../../local/archie/light18/parameters/inventory.json) contained **2,623 distinct IDs**. Of the 541 flagged automatable, 32 were hidden and read-only. The probe also skipped Bank and Bypass, leaving **507** controls. The other 2,082 entries lacked the automation flag. These cover 16 channels of 128 CCs, aftertouch and pitch bend plus two global aliases. Pitch Bend and Mod Wheel each occur twice. Use the numeric ID to disambiguate. The [Live SDK check](../performance-replay.md) saw only Device On in the audition Set.

| Control | VST3 ID | Normalized base | Serum display |
| --- | ---: | ---: | ---: |
| A Fine | 1000005 | 0.59 | +18 cents |
| B Fine | 1001005 | 0.59 | +18 cents |
| A WT Pos | 1000039 | 0 | 1 |
| B WT Pos | 1001039 | 0.125 | 32 |
| B Unison | 1001024 | 2/15 | 3 |
| B Uni Detune | 1001026 | 0.1 | 0.01 |
| B Uni Blend | 1001027 | 0.46 | 46 |
| B Uni Width | 1001028 | 1 | 100 |
| Filter 1 Freq | 2000003 | 0.217 | 45 Hz |
| Filter 2 Freq | 2001003 | 0.528 | 530 Hz |
| Env 1 Attack | 3000000 | 0.199054 | 10 ms |
| LFO 1 Rate | 4000000 | 0.490746 | 5.8 Hz |
| Mod 1 Amount | 6000000 | 0.709612 | 42% |

The controller reports base values. A Level and B Level both read zero even though the performance uses both oscillators. Changing either level changed the audio. The display mapping varies across controls. Use the ID, full precision normalized value and plug-in version when replaying a result.

## What changed and what survived recall

See the local [searchable table](../../../local/archie/light18/parameters/index.html) or [probe report](../../../local/archie/light18/parameters/replay/report.json). The table combines the inventory and measurements for this run. Each test rendered all 19 velocity-edited notes, 546,207 stereo frames at 48 kHz and 174 BPM. The unedited baseline repeated exactly at the start and end of the scan.

| After an isolated change | Audio changed | No measured change |
| --- | ---: | ---: |
| Value survived preset reload | 168 | 286 |
| Value reset on reload | 1 | 52 |

Both full scans agreed on every first-pass measurement. In the second scan the host also re-rendered the 169 changed presets in fresh instances without reapplying any edits. All 168 saved changes reproduced the edited stereo audio sample for sample. Pitch Bend alone differed.

- All 507 controller readbacks matched the requested value within 0.000001 normalized. 454 matched again after preset reload. The one transient control that changed the sound was Pitch Bend, ID 7. It reset to centre. The 52 other resets were A, B and C Param44–55 and FX Bus 2 Param 1–16.
- Both Fine controls, both WT positions, B unison count, detune, blend and width, sub shape, both filter cutoffs, Env 1 attack and release, LFO rates and multiple modulation amounts all affected the waveform. C Fine, Noise Fine and the eight macros gave no measured response here. Another patch or a different test value could activate them.
- The [neutral render](../../../local/archie/light18/parameters/neutral/report.json) set both Fine controls to 0.5. Loading that preset and setting them to 0.59 produced a [restored WAV](../../../local/archie/light18/parameters/restored/patch.wav) byte-identical to the [existing render](../../../local/archie/light18/final-pulse/patch.wav). The [restore report](../../../local/archie/light18/parameters/restored/report.json) records the before, readback and recalled values. Processor state bytes can vary even when the samples match exactly.

## How to use the result

The [host](../../../crates/vst3-host/src/parameters.rs) writes each base value to the edit controller and sends the processor a matching [parameter point](../../../crates/vst3-host/src/queue.rs) at sample zero of preroll. The [probe](../../../crates/live/src/probe.rs) moves one declared step, or 0.125 on continuous controls, up from below 0.5 and down otherwise. A peak absolute stereo sample difference above 0.000001 counts as changed. This is a sensitivity test. It cannot establish perceptibility or a better sound. The test settings are deliberately large and are unsuitable as listening recommendations.

Start parameter searches with controls that changed the audio and recalled reliably. Keep [Serum-specific state editing](serum-patches.md) for factory wavetable selection. WT Pos only moves within a loaded table. This inventory did not identify selectors for arbitrary table paths, custom LFO points or new modulation source and destination pairs. The render command sets static values. The later [stepped scan](../../performances.md#scan-one-control) schedules one processor control at block boundaries during a repeated note test.
