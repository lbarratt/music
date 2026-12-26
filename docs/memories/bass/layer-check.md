# Archie · Shared bend, moving sub and bright layer

Luke suggested a macro varying the amount of an eighth-note LFO routed to a single oscillator's pitch. He also hears a saw-like sound coming in and out, plausibly in the 3–8 kHz region. **Start the next comparison with a separately controllable low component.** These measurements support that design choice. They cannot recover the original synth, patch, MIDI or automation routing.

## Listen

Open `local/archie/layer-check/index.html`. Press Space, then M for mix, W for mix with the bright contribution reduced, H for the isolated 3–8 kHz band of Others, O for the entire Others stem, L for 19–59 Hz and U for 59–185 Hz from the mix. Jump to either trio. Everything starts at 66.3.1, 174 BPM. The clips contain the existing audio only. All use the same ×0.5 gain for headroom. Avoid turning up isolated bands before switching back.

The player is an offline snapshot. The mix and Others were extracted from the authorised full-length WAVs at 262 × 60/174 seconds, resampled to 48 kHz and trimmed to 546,207 frames. Stereo frequency masks use cosine transitions centred on the edges, 500 Hz wide for the bright band and 14 Hz for the bass views, with a second of zero padding at each end. W subtracts H from M. These listening cuts isolate frequency ranges, which can contain several sources.

## Repeated-note test

Read [the earlier velocity and attack checks](envelope-curves.md) for background. Notes 6–8 and 15–17 are two trios at MIDI 27. The current test omits 64 ms at both ends to focus on the repeating movement rather than the first cycle of the attack.

```sh
bazel run -c opt //:music -- experiment pitch
bazel run -c opt //:music -- --json experiment pitch --window-ms 80
bazel run -c opt //:music -- experiment pitch local/archie/layer-check/Mix.wav
bazel run -c opt //:music -- experiment pitch local/archie/shaping-audition/B.wav
bazel run -c opt //:music -- experiment pitch local/archie/envelopes-audition/C.wav
```

The [Rust measurement](../../../crates/timbre/src/pitch.rs) uses a 96 ms Hann window every 2 ms and tracks complex phase around 38.89, 77.78 and 116.67 Hz. Unwrap phase relative to the nominal harmonic. Regress against a constant, linear drift, sine and cosine at 5.8 and 11.6 Hz. Differentiate only the 5.8 Hz term and divide by harmonic number. This puts the bands in fundamental-equivalent Hz. A common pitch change of a harmonic oscillator should contribute the same movement in these units. The estimate can also respond to phase changes from filtering, interference, low signal level and other instruments. Do not convert the peak values directly into MIDI bends.

Predict each omitted note's three 5.8 Hz coefficients from the other notes. Errors are RMS over a cycle, then pooled equally over bands and notes. The shared model uses the mean complex coefficient across the three bands of the other two notes in that trio. The low-only model uses the corresponding lowest-band coefficient and predicts zero periodic deviation for the other bands. Both have the same number of parameters. All results describe apparent periodic frequency movement, not waveform error.

| Model | Bass stem RMS Hz | Mix RMS Hz |
| --- | ---: | ---: |
| No periodic change | 1.737 | 1.742 |
| Shared bend per trio | 1.440 | 1.442 |
| Low only, fixed depth and timing across trios | 0.954 | 0.956 |
| Low only, depth varies between trios | 0.916 | 0.917 |
| Low only, depth and timing vary between trios | 0.850 | 0.852 |

The fixed low-only model learns from all five other notes. The depth-only model uses that pooled phase and projects its trio estimate onto the same axis, allowing nonnegative depth. The low-only model with separate timing beat the shared model on every note. Across 64, 80, 96, 112 and 128 ms windows, its pooled RMS error was 37–43% lower. An independent NumPy least-squares check reproduced the three-band coefficients. The six notes are repetitions within one short passage. No inference of statistical significance.

The lowest band's mean fitted peak deviation fell from 4.26 to 3.14 Hz between trios. Its apparent maximum occurred about 51 and 40 ms after the eighth boundary. Treat these as descriptive. C, a fixed-pitch recording processed with filter and gain automation, also has apparent movement. Its shared model scores 0.082 Hz and low-only scores 0.224 Hz. Dry B is below 0.001 Hz for both. The largest apparent shifts in the reference tend to coincide with low-band level minima. The two strongest low peaks on note 7 are near 36.7 and 42.5 Hz. On note 16 they are near 34.7 and 40.6 Hz. Beat interference and modulation sidebands are both plausible. The spectrum cannot identify two oscillators by itself.

The MIDI clip and track automation hypotheses can overlap. A bend targeting just one layer can produce the same result as local pitch modulation. A macro moving a harmonically rich oscillator would also move its own overtones. Test a relatively clean low source with the brighter part independently controlled. Keep a fixed-pitch comparison with amplitude and phase interaction. The [Live clip envelope manual](https://www.ableton.com/en/live-manual/12/clip-envelopes/) describes controller routing and its dependence on the receiving device.

## Brightness and ducking

This separate exploratory measurement used 92 ms Hann spectra, 8192 FFT points, 5 ms steps and mono averages from the stem and mix files. Exclude the first and last 60 ms per note. Fit a linear trend and a 5.8 Hz sine/cosine to dB band power. Average each band's complex coefficient across notes. Check level correlations within each note before averaging.

- Others at 3–8 kHz peaks 74–77 ms into each eighth, about 3.2–4.6 dB peak to trough. The mix's 140–173 Hz region around the fourth harmonic peaks near 60 ms on average. The 24–55 Hz band peaks near 152 ms.
- The bright trace correlates +0.76 with the fourth-harmonic region and −0.71 with the low band on average. Both signs hold for all six notes and for 64 and 120 ms windows. During the following gaps the bright band drops about 10–20 dB from the held mean, measured from 45 ms after note-off until 30 ms before the next onset.
- Side energy is about 16% of total stereo power for the bright cut and 0.4% for the low cut across the six notes. The mix contains strong pitched material outside the simple bass harmonic series. Others can include chord tones, effects and separation leakage. The band is a listening clue, with no unique saw identification.
- The Drums stem has no clear kick in these interiors. The maximum in the three measured drum bands below 131 Hz is about −75 dBFS. Automation, a silent trigger, compression or a rhythmic source remain possible. Check a drum-heavy phrase with varying kick positions before attributing the timing to kick sidechain compression.
