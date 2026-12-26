# Short and oscillator C

Luke preferred take 3, Short, from [balance and metallic strike](balance.md). The four noise takes were unconvincing and their attack only happened at note onset. Short is the control. Luke preferred Round (2). [Warp on Round](warp-c.md) continues from that choice.

[Open the player](../../../local/archie/light18/contrast/pulse-c/index.html) · [Native presets and MIDI](../../../local/archie/light18/contrast/pulse-c/Presets.zip) · [Mixes and separate C layers](../../../local/archie/light18/contrast/pulse-c/Audio.zip) · [Measured settings](../../../local/archie/light18/contrast/pulse-c/choices.csv)

## What to hear

Use R for the stem and 1 for Short. Keys 2–4 test attack colour. Keys 5–6 demonstrate a large change between consecutive positions on one table. Try C solo on the long G0 and switch back to the mix. The player adds 12 dB in solo. Its slider adjusts the layer independently. Use 0 dB to reproduce the selected level.

| Key | Sound | Factory table | Scan step | First error | Repeat error |
| --- | --- | --- | ---: | ---: | ---: |
| 1 | Short | C off | | 3.628 | 4.643 |
| 2 | Round | Zero Feels | 191 | 3.421 | 4.376 |
| 3 | Reed | SubBass_1 | 206 | 3.522 | 4.521 |
| 4 | Chime | JF Flute | 133 | 3.598 | 4.540 |
| 5 | Step 69 | 4 Partials All Combos | 69 | 5.482 | 5.289 |
| 6 | Step 70 | 4 Partials All Combos | 70 | 3.617 | 4.677 |

These are 1-based steps over a normalized range, not counts of unique source frames. The first G0 strike on C has a 392 Hz peak for takes 2–4. In Reed the 784 Hz component is about 6 dB down. Chime has a 1,176 Hz component about 11 dB down. Take 5 peaks at 1,568 Hz. Take 6 has similar energy at 392 and 784 Hz. The last two C layers match first-pass attack RMS within 0.01 dB. Neither was picked for fit.

## Signal and checks

Use the edited Pulse MIDI at 174 BPM. C is direct, +3 octaves, zero random phase and silent at base level. Matrix slot 21 routes LFO 9 to C level. The curve peaks around 7 ms and closes by 72% of a cycle. The host supplies tempo and the rate reads 1/8. The curve restarts at each note and repeats every 172.4 ms within held notes. This is note-relative, not continuous grid sync. All five isolated C renders had six full attacks during the long G0 and silence at 130–160 ms in each cycle.

The native patches build on Forward Unison. They store the C changes. The exact Short width, EQ and decay are external. For the player, subtract the original Unison render from each stereo trial, apply the existing side gain and level calibration to the difference, then add it to the unmodified Short file. This keeps the external edits off C. The player applies the same −0.14 dB trim to all synth mixes. Each C-only WAV sums with Short at unity to reconstruct its mix within float rounding. All five fresh VST3 recalls had zero sample difference. Checked the native preset fields after export, without opening the native files in Serum. No Live Set edits.

## Scan and validation

- [Five-position pass](../../../local/archie/light18/contrast/pulse-c/rank.csv) included 1,440 full phrases plus an off control in 164 seconds with three processes. At that rate 73,728 full phrases would take around 2 h 20 min and 161 GB of raw PCM.
- [Dense scan](../../../local/archie/light18/contrast/pulse-c/screen.csv) ran all 288 tables at 256 positions in the installed VST3. Six processes took about 30 seconds for renders. Each step used 32 ms rest followed by 96 ms of isolated G0. Compare Hann-windowed 60 ms magnitude spectra by cosine distance. Of 73,440 adjacent pairs, 797 exceeded 0.1. Requiring both attacks above −80 dB left 758 such steps across 59 tables. This threshold describes a spectrum change, not an audibility test.
- [Shortlist](../../../local/archie/light18/contrast/pulse-c/fine.csv) used first-pass G0 band error, varied harmonic balances and selected neighbours. All 459 fresh full-phrase trials had first-strike magnitude cosine similarity above 0.999 to their isolated probes. Use fresh renders for ranking. The fast scan ignores phase against the base and cannot predict all notes.
- [Score](../../../local/archie/light18/contrast/pulse-c/score.py) measures weighted mean absolute band errors in dB against the separated stem. It uses 60 ms windows on 19 starts and 32 inner eighths, floors quiet bands and favours 380 Hz–2 kHz. Choose among four layer levels using the first ten notes. The other nine notes check transfer. A small error reduction cannot establish metallic character. Short was already tuned using the same phrase.

For a new [stepped scan](../../performances.md#scan-one-control), use the local [bank preparation](../../../local/archie/light18/contrast/pulse-c/bank.py) and [isolated probes](../../../local/archie/light18/contrast/pulse-c/probes.py). Keep all media local. To repeat the parallel render in zsh, build once and start a process per 48 presets.

```zsh
bazel build -c opt //:music
inputs=(local/archie/light18/contrast/pulse-c/inputs/scan???.vstpreset)
out=$(mktemp -d)
workers=()

for i in {0..5}; do
    ./bazel-bin/music synth batch performances/light18.json "$out/fullscan$i" \
        --scan 1002039 "${inputs[@]:$((48*i)):48}" &
    workers+=($!)
done

for pid in "${workers[@]}"; do
    wait "$pid" || exit 1
done
```

The local analysis scripts also expect the matching baseline at `first/off.pcm` and the five-position full phrases in sibling directories. Retain reports and derived CSVs after removing scratch PCM.
