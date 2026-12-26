# Serum 2 · Factory tables, patch recall and VST3

Keep Luke’s existing VST3 installations. The [offline Rust host](serum-offline.md) runs the Serum 2 AU. It can exchange the patches below with the installed Serum 2 VST3. The general VST3 host test used a separate local process. No Live Set or installed factory files were edited.

## Run from the repo root

Use new output directories. The installed Serum 2.1.5 instrument, Mac AU registry access and the saved bass MIDI are needed for rendering. Listing tables only needs the installed library.

```sh
bazel run -c opt //:music -- synth tables
bazel run -c opt //:music -- synth patch local/archie/new-pair \
  --table "A=Analog/Basic Shapes.wav" --position A=0.5 --level A=0.57 \
  --table "B=S2 Tables/Analog/808 Harms.wav" --position B=0.375 --level B=0.25
bazel run -c opt //:music -- synth patch local/archie/new-recall --load local/archie/new-pair/patch.vstpreset
bazel run -c opt //:music -- synth patch local/archie/new-trio --load local/archie/new-pair/patch.aupreset \
  --table "C=Vowel/Allophones.wav" --position C=0.4 --level C=0.2
bazel run -c opt //:music -- --json synth tables --verify
```

Selecting a table enables that oscillator and sets its random phase to zero. Level and position use normalised 0–1 values. The CLI starts with the initial state or one of our own trusted snapshots. It renders the current 19-note phrase and captures the resulting state from Serum. A second instance must reproduce the oscillator readback and exact stereo PCM without reapplying parameters. Successful runs write patch.aupreset, patch.vstpreset, patch.wav and report.json. The WAV is dry, 48 kHz float stereo with the original clip boundaries. This check deliberately excludes patches whose randomisation prevents exact recall.

## Evidence

- The five factory folders under `/Library/Audio/Presets/Xfer Records/Serum 2 Presets/Tables` contain 42 Analog, 56 Digital, 144 S2 Tables, 35 Spectral and 11 Vowel WAVs. User is excluded. The installed `Digital/Waveterminal.wav` has a 1024-sample cycle while the other 287 have 2048. Use the actual PCM frame count.
- `music synth tables --verify` selected all **288** on A at midpoint, checked path readback, rendered the entire clip and compared a second render from the saved state using another instance. All 288 passed, with finite nonzero output and exact matches in 34.72 s for 576 renders. Instances are reused. See `local/au-lab/verify-all.json`. This tests each table at one position, without claiming all positions sound distinct.
- `local/archie/serum-pair` is the two-oscillator example above. Separate CLI invocations loaded its AU and VST3 exports into `serum-reloaded` and `serum-vst-recall`. In each case both preset files and the WAV were byte-identical to the original. `serum-a-only` sets B level to zero. `serum-trio` adds C. All three renders differ.
- An independent Pedalboard 0.9.26 test loaded the **actual Serum 2 VST3** from `/Library/Audio/Plug-Ins/VST3/Serum2.vst3`, selecting the instrument. For A alone, the pair and the trio, each of 546207 stereo frames matched the AU exactly. The test used the same MIDI frame offsets, 512-frame blocks and 256 ms silent lead-in. The local-only harness is `python3 local/au-lab/parity.py serum-pair serum-a-only serum-trio`. Its Python packages are under ignored `local/au-lab/py`. Rust does not depend on them.
- Phase Plant VST3 loaded and exposed 95 parameters in the test host. Luke confirmed the initial patch is empty. Silence on that patch gives no evidence about oscillator rendering. Test a populated preset next time. The sandbox blocked iLok access and the normal host launch triggered Kilohearts’ automatic licence sync.

## Scope and next experiment

The [AU wrapper](../../../crates/offline/src/unit.rs) reads and writes the complete [ClassInfo property list](https://developer.apple.com/library/archive/technotes/tn2157/_index.html). The installed AU and VST3 provided identical initial processor and controller bytes. The [patch library](../../../crates/offline/src/patch.rs) packages both streams following the [Steinberg state model](https://steinbergmedia.github.io/vst3_dev_portal/pages/FAQ/Persistence.html). Import is limited to the two-chunk layout we emit. This does not implement a generic VST3 host, Xfer’s browser preset format or automation of an open instance in Live.

Factory selection uses a version-specific XferJson processor representation with a compressed CBOR body. Change only file-backed wavetable fields for the selected oscillator, preserve remaining settings and have Serum reserialize the result. Recheck this schema and audio after any update. Embedded and edited wavetables, transport-synced modulation and arbitrary third-party patches remain untested.

The examples verify state handling. They have no listening verdict. Keep [A with Saw 3](../bass/operator-waves.md) as the bass baseline. Compare Serum sources with that low end held fixed, then try a quieter second oscillator whose upper harmonics can come and go. Check sustained buzz separately from attack brightness. Validate finalists inside Live before changing the working Set.
