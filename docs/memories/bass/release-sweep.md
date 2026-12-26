# Archie · Saw 3 release and eighth-note motion

Start with **B, Ae Release 0.425** for the next test. The 19 MIDI notes are unchanged. The producer hears a plucked eighth-note pulse and suggested a saw-shaped filter sweep. Measurements support rhythmic changes in brightness. The original device, waveform and trigger remain unknown. No filter or gain modulation has been applied to the candidates.

## Audition

Open `local/archie/release-audition/index.html` locally. Space plays or pauses and R, A, B and C switch in place with a short gain crossfade. The same folder holds four 24-bit stereo WAVs and `metrics.json`. Each file starts at 66.3.1, runs for 546,207 frames at 48 kHz and retains the initial silence. They match the reference's mono RMS of −17.73 dBFS. Gain matching is only for audition. Use the original aligned captures for scoring.

| File | SDK value | Why listen |
| --- | ---: | --- |
| Reference.wav | — | Bass stem rendered by Live |
| A-short.wav | 0.250 | Abrupt contrast, near the lowest whole-envelope error |
| B-tail-match.wav | 0.425 | Closest paired release levels |
| C-long.wav | 0.47364 | More audible energy bridging gaps |

Try 2.47 and 3.85 seconds for endings, then the held note from 0.37 to 1.42 seconds for the missing motion. Listening preference is open. The page and measurements are snapshots in ignored local storage.

## Repeat in the capture copy

Use the [SDK build](../live-beta.md), [Max capture precautions](../unattended-capture.md) and [Operator recovery instructions](../operator.md). Start in the saved Sine state with the approved MIDI, 174 BPM, stopped transport, top-level tracks muted and Developer Mode enabled temporarily. Keep the SDK host and Live running for about three minutes.

```sh
local/tools/bazel-9.4.0-darwin-arm64 build -c opt //:music //:clip_node
(cd extension && npm run build && npm test)
bazel run -c opt //:music -- max status
bazel run -c opt //:music -- operator list
bazel run -c opt //:music -- --json operator sweep
bazel run -c opt //:music -- operator list
bazel run -c opt //:music -- max status
```

Compare the two inventory files with `cmp`. Restore any temporary mutes and Developer Mode. The CLI writes a JSON checkpoint per trial and a final report, including raw and aligned paths. The TypeScript SDK session owns device writes, readbacks and nested restoration. The Rust worker captures and scores against the same inputs as [music experiment timbre](patch-comparison.md). The command does not save the Set or create the audition page. A crash or host termination can interrupt restoration. Inspect before saving or retrying.

In this run the separate inventories `operator-1798156650089.json` and `operator-1798156815082.json` in `local/archie/` matched byte for byte. All 195 values were checked. Initial and restored Sine matched the native bounce exactly across 553,757 stereo frames. Playback stopped at beat 280.351456 with insert marker 0. The source group was reactivated and Developer Mode switched off. The lab copy may show unsaved edits.

## Search results

Report in `local/archie/release-1798156651881.json`. Seven starting values cover the shorter side of the original release. The [Rust refinement routine](../../../crates/timbre/src/search.rs) accepts all measured values and losses so far, selects the first minimum and bisects the intervals immediately adjacent to it. This experiment uses release error in dB as the loss and normalised SDK units as the search variable. No conversion to milliseconds has been calibrated.

| Round | Ae Release | Median tail dB | Paired error dB | Whole envelope error dB |
| --- | ---: | ---: | ---: | ---: |
| Initial | 0.544575 | −13.03 | 28.10 | 3.97 |
| Initial | 0.45 | −33.28 | 7.89 | 2.36 |
| Initial | 0.35 | −100.87 | 59.67 | 1.71 |
| Initial | 0.25 | −100.87 | 59.67 | 1.62 |
| Initial | 0.15 | −100.87 | 59.67 | 1.59 |
| Initial | 0.05 | −100.87 | 59.67 | 1.58 |
| Initial | 0 | −100.87 | 59.67 | 1.58 |
| 1 | 0.40 | −54.12 | 13.02 | 1.89 |
| 1 | 0.497287 | −20.97 | 20.19 | 3.21 |
| 2 | **0.425** | **−42.38** | **3.60** | **2.07** |
| 2 | 0.473644 | −26.49 | 14.72 | 2.76 |

The winning readback was 0.42499998211860657. For 14 gaps of at least 100 ms, compare 40–90 ms after note-off with the last 60 ms held. The target median is −41.33 dB. Minimise mean absolute paired error. The power floor of −120 dBFS dominates very short tails and makes their reported error gain-dependent. The whole-envelope metric floors quiet frames at −40 dB relative to passage RMS and favours very short releases. A future search should also score the first 40 ms of decay and treat tails below the reference noise floor as censored.

## Eighth-note motion

Run `bazel run -c opt //:music -- --json experiment timbre local/archie/release-audition/B-tail-match.wav`. The [Rust analysis](../../../crates/timbre/src/modulation.rs) returns reference_pulses and patch_pulses. Trim 80 ms from each end and require one beat of remaining duration. Notes 2, 5, 7, 9, 11, 14, 16 and 18 qualify. Fit an offset, linear trend, sine and cosine per note and rate. This excludes rhythmic rests and retriggered attacks.

Use 80 ms Hann RMS for overall level, and 100 ms Hann windows with 16,384-point FFTs for harmonic power within ±15 Hz of each MIDI partial. Both hop by 10 ms. Divide second and third harmonic power by fundamental power in dB to isolate changes in balance. Skip weak partials below −40 dB relative to the fundamental across the note. Leakage, pitch movement and other sources can still bias these estimates.

| Stem feature | Quarter 2.9 Hz | Eighth 5.8 Hz | Sixteenth 11.6 Hz | Eighth with shared phase |
| --- | ---: | ---: | ---: | ---: |
| Overall level | 0.23 | 0.84 | 0.39 | 0.46 |
| Second / fundamental | 0.58 | 2.86 | 1.04 | 2.62 |
| Third / fundamental | 0.77 | 3.68 | 1.72 | 3.25 |

All values are peak-to-trough dB of the fitted component. The first three columns use the median per note. The last averages complex coefficients before taking magnitude, so phase differences cancel. B measures below 0.01 dB median at 5.8 Hz for all three features. None of the release settings supplies the missing movement.

### Exploratory shape check

This additional comparison was calculated offline, separately from the CLI. Repeat on the original full mix at 262 × 60/174 seconds, downmixed at 48 kHz. At 174 BPM an eighth lasts 172.4 ms. For each feature and each phase in half-degree steps, use θ = 2π × 5.8 × time − phase. Compare sin(θ), sin(θ) + 0.5 sin(2θ) and sin(θ) − 0.5 sin(2θ). These approximate smooth, falling saw and rising saw shapes with limited bandwidth. Detrend both predictor and data within each note. Weight notes equally and fit one nonnegative scale and phase on the first four eligible notes. Freeze both for the other four. Score percentage reduction in squared residuals over a trend alone.

| Held-out feature | Sine | Falling saw | Rising saw |
| --- | ---: | ---: | ---: |
| Stem second / fundamental | 41% | 51% | 19% |
| Stem third / fundamental | 38% | 48% | 21% |
| Full mix second / fundamental | 40% | 49% | 17% |
| Full mix third / fundamental | 35% | 46% | 18% |
| Stem level | −56% | −38% | −57% |

The two-term fit peaks about 53–66 ms into the eighth for the harmonic ratios. The overall 5.8 Hz level peak shifts from about 1 ms to 52 ms between halves. The falling shape still leads for both ratios with 80 and 120 ms windows in the forward split. With halves reversed the advantage over sine weakens and can reverse for the third harmonic at 120 ms. The two halves repeat related material. The full mix checks separation artefacts and is not independent validation.

**Next experiment.** Keep B fixed and test a fast filter opening followed by slower closing against a smooth filter cycle and a gain-only control. Match static harmonic balance first. Score held-out harmonic ratios, then check broadband level and tail error separately. A static gain curve alone cannot explain the measured change in harmonic balance. A changing oscillator spectrum, filter envelope, layered source or frequency-dependent sidechain could. To investigate kick ducking, compare dips after isolated drum transients with equivalent grid phases where the kick is absent, ideally across a different phrase with less regular kicks.
