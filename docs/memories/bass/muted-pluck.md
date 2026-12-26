# Archie · Muted pluck on notes 9–11

Luke chose [phrase B](phrase-audition.md) for the baseline. He hears a muted pluck around 4.5–6.9 s and suggested track automation or changing ADSR settings on one or more layers. Luke subsequently preferred A, closely followed by T, for this passage. See the [full-phrase comparison](full-articulation.md).

## Listen and repeat

Open `local/archie/pluck-audition/index.html`. Space loops 4.42–7.19 s with a short lead-in and the following note. Use Long note for 5.81–7.19 or Whole phrase for the full 11.38 s. Compare B and A against R. Compare D and T for single versus repeated tone shaping and T and A for the amplitude changes. The graph shows centred 25 ms RMS. The player preserves take levels. A averages 0.15 dB below B in the edited section.

```sh
bazel run -c opt //:music -- experiment pluck local/archie/new-pluck
```

The [Rust fitter](../../../crates/timbre/src/sub/pluck.rs) reads the existing aligned Reference.wav, PitchGain.wav and PitchGain-low.wav in `local/archie/phrase-audition` plus `local/archie/bass-candidate.mid`. The reference provides measurements only. R is the separate original bass stem. All edits use the captured audio in B. The CLI writes fit.json and full 48 kHz dual mono WAVs with the original 66.3.1 origin. The player and metrics.json are local snapshots. No changes to Live or MIDI.

## Findings

- The sub in note 11 falls behind and catches up relative to B. Its measured timing corrections by eighth are +3.00, +0.03, −3.35, −2.08, +0.10 and +2.39 ms. Positive means reading the recording later. Cumulative phase changes cluster near eighth boundaries. The sub and upper bands move differently. A single track-wide pitch bend is a poor explanation. Phase is sensitive to filtering and interference too.
- Compare the median amplitude of each of the first three harmonics over the first and last 30% of note 11, using only complete 100 ms windows. The sub rises 0.97 dB, H2 drops 1.14 dB and H3 drops 6.02 dB. The corresponding full-mix changes are +0.96, −1.09 and −6.42 dB. On the earlier matching note 2 the stem's H3 drops 7.07 dB. B loses only 0.17 dB on note 11. A note-triggered filter or a separate upper layer with its own decay could produce this. The repeated fall makes a fixed patch envelope plausible too. Routing and parameter automation cannot be recovered from the render.
- Immediately after the first two note-offs, the stem's first 25 ms measure −44.76 and −48.90 dBFS, B measures −21.61 and −21.66, A measures −47.59 and −47.64. Similar short tails occur on notes 18 and 19. Separation can shorten tails. Earlier MIDI note-offs or gating could also explain them.
- A uses an 18 ms onset fade with a 1.5 ms blend, and starts the amplitude fade 28 ms before the two gapped note-offs. It reaches 5% at +2 ms, then restores unity from +24 to +60 ms in the quiet gap. No end fade on note 11, which leads straight into note 12. These are offline edits, not literal synth settings. The decay test estimates a hold, decay and sustain for H2 and H3 separately. The note 11 H3 correction drops from +3.77 to −1.99 dB over 426–586 ms after onset. T instead uses an early and held gain per harmonic per eighth. It has more controls than D.
- The sub edit reads B's isolated sub at a fractional offset calculated from relative phase in the held portion of each eighth. Limit to ±6 ms and interpolate with cosine transitions near each boundary. The alternative Smooth interpolates over a full eighth. It scores similarly. H2 and H3 level changes use tapered bands of B centred at the nominal harmonics. The 25 ms edge blends return these edits to B at the note boundaries.

## Measurements on the edited passage

| Key | File | Level MAE dB | Sub phase RMS ° | H2/H3 MAE dB | Waveform correlation |
| --- | --- | ---: | ---: | ---: | ---: |
| B | B | 1.462 | 31.00 | 1.93 | 0.676 |
| P | Pitch | 1.426 | 7.57 | 1.93 | 0.814 |
| D | PitchDecay | 1.436 | 7.57 | 1.45 | 0.814 |
| T | Both | 1.438 | 7.57 | 1.29 | 0.815 |
| A | Articulated | 0.639 | 7.57 | 1.29 | 0.828 |

Compare notes 9–11 including intervening gaps, from 4.5036 to 6.9429 s. Level MAE uses 25 ms RMS every 5 ms with a −50 dBFS floor. The independent checks of phase and harmonic level use Hann projections at the MIDI frequency and multiples every 2 ms within each note. Use 100 ms windows and equal note weighting. The same ranking for harmonic level and large improvement in phase persist at 70 and 130 ms. Mean apparent sub frequency RMS error drops from 1.31 Hz to 0.94 Hz. The comparisons are in-sample, with no test of listener preference or proof of source mechanism. Decay.wav and Pulse.wav are tone-only controls, Smooth.wav is the slower sub control.

Verified unchanged PCM outside the target passage, repeatable renders, no clipping and matching embedded samples. Checked controls and synchronous starts with a mock Web Audio context. Local file browser automation was unavailable. Listen before adopting.
