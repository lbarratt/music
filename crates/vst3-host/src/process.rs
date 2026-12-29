use super::*;
use Event_::EventTypes_::{kNoteOffEvent, kNoteOnEvent};
use ProcessContext_::StatesAndFlags_::*;

use music_performance::PREROLL;
const INPUT: i32 = BusDirections_::kInput as i32;
const OUTPUT: i32 = BusDirections_::kOutput as i32;
const AUDIO: i32 = MediaTypes_::kAudio as i32;
const MIDI: i32 = MediaTypes_::kEvent as i32;

struct Events(Vec<Event>);

impl Class for Events {
    type Interfaces = (IEventList,);
}

impl IEventListTrait for Events {
    unsafe fn getEventCount(&self) -> i32 {
        self.0.len() as i32
    }

    unsafe fn getEvent(&self, index: i32, dst: *mut Event) -> tresult {
        let Some(event) = self.0.get(index as usize) else {
            return kInvalidArgument;
        };

        if dst.is_null() {
            return kInvalidArgument;
        }

        unsafe { dst.write(*event) };

        kResultOk
    }

    unsafe fn addEvent(&self, _: *mut Event) -> tresult {
        kNotImplemented
    }
}

fn event(offset: usize, status: u32, key: u32, velocity: u32, beat: f64) -> Event {
    let pitch = key as i16;
    let velocity = velocity as f32 / 127.0;

    let (kind, payload) = if status == 0x90 {
        let note = NoteOnEvent {
            channel: 0,
            pitch,
            tuning: 0.0,
            velocity,
            length: 0,
            noteId: -1,
        };

        (kNoteOnEvent, Event__type0 { noteOn: note })
    } else {
        let note = NoteOffEvent {
            channel: 0,
            pitch,
            tuning: 0.0,
            velocity,
            noteId: -1,
        };

        (kNoteOffEvent, Event__type0 { noteOff: note })
    };

    Event {
        busIndex: 0,
        sampleOffset: offset as i32,
        ppqPosition: beat,
        flags: 0,
        r#type: kind as u16,
        __field0: payload,
    }
}

// Even inactive auxiliary buses keep their correct channel layout. Construct
// the raw pointer arrays only while the owned channel allocations are pinned
// by the enclosing call, and never resize them during process().
struct Buses {
    samples: Vec<Vec<[f32; BLOCK]>>,
}

impl Buses {
    fn new(component: &ComPtr<IComponent>, direction: i32, active: bool) -> io::Result<Self> {
        let count = unsafe { component.getBusCount(AUDIO, direction) };

        if !(0..=64).contains(&count) {
            return Err(io::Error::other("Unsupported VST3 bus count"));
        }

        let mut samples = Vec::new();

        for index in 0..count {
            let mut bus = unsafe { std::mem::zeroed::<BusInfo>() };

            check(
                unsafe { component.getBusInfo(AUDIO, direction, index, &mut bus) },
                "getBusInfo",
            )?;

            if !(1..=64).contains(&bus.channelCount) {
                return Err(io::Error::other("Unsupported channel count"));
            }

            let main = active && index == 0;

            check(
                unsafe { component.activateBus(AUDIO, direction, index, main.into()) },
                "activate audio bus",
            )?;

            samples.push(vec![[0.0; BLOCK]; bus.channelCount as usize]);
        }

        Ok(Self { samples })
    }

    fn pointers(&mut self) -> Vec<Vec<*mut f32>> {
        self.samples
            .iter_mut()
            .map(|bus| bus.iter_mut().map(|ch| ch.as_mut_ptr()).collect())
            .collect()
    }
}

fn buffers(pointers: &mut [Vec<*mut f32>], silent: bool) -> Vec<AudioBusBuffers> {
    pointers
        .iter_mut()
        .map(|bus| AudioBusBuffers {
            numChannels: bus.len() as i32,
            silenceFlags: if silent { u64::MAX } else { 0 },
            __field0: AudioBusBuffers__type0 {
                channelBuffers32: bus.as_mut_ptr(),
            },
        })
        .collect()
}

pub(super) fn schedule(
    frames: usize,
    parameter: &Parameter,
    points: &[(usize, f64)],
) -> io::Result<Vec<(usize, Change)>> {
    if points.is_empty() || points.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return Err(io::Error::other("Expected strictly increasing scan points"));
    }

    points
        .iter()
        .map(|&(frame, value)| {
            if frame >= frames || frame % BLOCK != 0 {
                return Err(io::Error::other(
                    "Scan point outside phrase or between blocks",
                ));
            }

            Ok((frame, parameter.change(value)?))
        })
        .collect()
}

/// Activation is paired with shutdown even when opening a later slot fails.
pub(super) struct Active {
    component: ComPtr<IComponent>,
    processor: ComPtr<IAudioProcessor>,
    inputs: Buses,
    outputs: Buses,
    latency: usize,
    automation: timeline::Automation,
    delay: usize,
    stereo: Box<[[f32; BLOCK]; 2]>,
}

impl Drop for Active {
    fn drop(&mut self) {
        unsafe {
            self.processor.setProcessing(0);
            self.component.setActive(0);
        }
    }
}

impl Active {
    pub(super) fn new(
        component: &ComPtr<IComponent>,
        effect: bool,
        edits: &[Applied],
    ) -> io::Result<Self> {
        let processor = component
            .cast::<IAudioProcessor>()
            .ok_or_else(|| io::Error::other("No VST3 processor"))?;

        let mut setup = ProcessSetup {
            processMode: ProcessModes_::kRealtime as i32,
            symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
            maxSamplesPerBlock: BLOCK as i32,
            sampleRate: f64::from(RATE),
        };

        let inputs = Buses::new(component, INPUT, effect)?;
        let outputs = Buses::new(component, OUTPUT, true)?;

        if outputs.samples.first().map(Vec::len) != Some(2) {
            return Err(io::Error::other("Expected a stereo main output"));
        }

        if effect {
            if inputs.samples.first().map(Vec::len) != Some(2) {
                return Err(io::Error::other(
                    "Expected a stereo main input on the effect",
                ));
            }
        } else {
            if unsafe { component.getBusCount(MIDI, INPUT) } < 1 {
                return Err(io::Error::other("Expected an instrument accepting notes"));
            }

            check(
                unsafe { component.activateBus(MIDI, INPUT, 0, 1) },
                "activate note bus",
            )?;
        }

        unsafe {
            check(processor.setupProcessing(&mut setup), "setupProcessing")?;
            check(component.setActive(1), "setActive")?;
        }

        let mut active = Self {
            component: component.clone(),
            processor,
            inputs,
            outputs,
            latency: 0,
            automation: timeline::Automation::default(),
            delay: PREROLL,
            stereo: Box::new([[0.0; BLOCK]; 2]),
        };

        for edit in edits {
            active.automation.insert(
                0,
                Change {
                    id: edit.id,
                    normalized: edit.requested,
                },
            );
        }

        check(
            unsafe { active.processor.setProcessing(1) },
            "setProcessing",
        )?;

        active.latency = unsafe { active.processor.getLatencySamples() } as usize;

        Ok(active)
    }

    // Split only this stage. An unrelated change downstream must not
    // alter the block sizes seen by the instrument or earlier effects.
    fn process(
        &mut self,
        first: usize,
        bpm: f64,
        input: Option<&[[f32; BLOCK]; 2]>,
        mut notes: Option<&mut timeline::Notes>,
        looping: bool,
    ) -> io::Result<()> {
        let mut start = first;
        let beats_per_sample = bpm / (60.0 * f64::from(RATE));

        while start < first + BLOCK {
            let (changes, end) = self.automation.segment(start, first + BLOCK);
            let offset = start - first;
            let count = end - start;

            if let Some(input) = input {
                for (dst, src) in self.inputs.samples[0].iter_mut().zip(input) {
                    dst[..count].copy_from_slice(&src[offset..offset + count]);
                }
            }

            let events = notes.as_deref_mut().map(|notes| {
                let messages = notes
                    .before(end, looping)
                    .map(|(at, status, key, velocity)| {
                        event(
                            at - start,
                            status,
                            key,
                            velocity,
                            (at - PREROLL) as f64 * beats_per_sample,
                        )
                    })
                    .collect();

                ComWrapper::new(Events(messages))
                    .to_com_ptr::<IEventList>()
                    .unwrap()
            });

            self.segment(
                start as i64 - self.delay as i64,
                bpm,
                offset..offset + count,
                events.as_ref(),
                &changes,
            )?;

            start = end;
        }

        Ok(())
    }

    fn segment(
        &mut self,
        position: i64,
        bpm: f64,
        range: std::ops::Range<usize>,
        events: Option<&ComPtr<IEventList>>,
        changes: &[Change],
    ) -> io::Result<()> {
        let automation = queue::input(changes);
        let mut input_pointers = self.inputs.pointers();
        let mut ins = buffers(&mut input_pointers, true);

        if events.is_none() {
            ins[0].silenceFlags = 0;
        }

        self.outputs.samples[0].fill([0.0; BLOCK]);
        let mut output_pointers = self.outputs.pointers();
        let mut outs = buffers(&mut output_pointers, false);

        // Unadvertised fields are plain zero-valued timing metadata.
        let mut context = ProcessContext {
            state: kPlaying | kTempoValid | kProjectTimeMusicValid | kTimeSigValid,
            sampleRate: f64::from(RATE),
            projectTimeSamples: position,
            projectTimeMusic: position as f64 * (bpm / (60.0 * f64::from(RATE))),
            tempo: bpm,
            timeSigNumerator: 4,
            timeSigDenominator: 4,
            ..unsafe { std::mem::zeroed() }
        };

        let mut data = ProcessData {
            processMode: ProcessModes_::kRealtime as i32,
            symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
            numSamples: range.len() as i32,
            numInputs: ins.len() as i32,
            numOutputs: outs.len() as i32,
            inputs: if ins.is_empty() {
                null_mut()
            } else {
                ins.as_mut_ptr()
            },
            outputs: outs.as_mut_ptr(),
            inputParameterChanges: automation.as_ref().map_or(null_mut(), ComPtr::as_ptr),
            outputParameterChanges: null_mut(),
            inputEvents: events.map_or(null_mut(), ComPtr::as_ptr),
            outputEvents: null_mut(),
            processContext: &mut context,
        };

        check(unsafe { self.processor.process(&mut data) }, "process")?;

        for (channel, samples) in self.outputs.samples[0].iter().enumerate() {
            let output = &mut self.stereo[channel][range.clone()];

            if outs[0].silenceFlags & (1 << channel) != 0 {
                output.fill(0.0);

                continue;
            }

            output.copy_from_slice(&samples[..range.len()]);

            if output.iter().any(|v| !v.is_finite()) {
                return Err(io::Error::other("Non-finite VST3 samples"));
            }
        }

        Ok(())
    }
}

pub(super) struct Player {
    stages: Vec<Active>,
    notes: timeline::Notes,
    bpm: f64,
    first: usize,
    frames: usize,
    looping: bool,
    pub(super) latency: usize,
}

fn block_range(first: usize, start: usize, end: usize) -> std::ops::Range<usize> {
    start.saturating_sub(first).min(BLOCK)..end.saturating_sub(first).min(BLOCK)
}

impl Player {
    pub(super) fn new(
        phrase: &Phrase,
        mut stages: Vec<Active>,
        schedule: Vec<(usize, Change)>,
    ) -> io::Result<Self> {
        let notes = timeline::Notes::new(phrase)?;

        let instrument = stages
            .first_mut()
            .ok_or_else(|| io::Error::other("Missing VST3 instrument"))?;

        for (frame, change) in schedule {
            instrument.automation.insert(PREROLL + frame, change);
        }

        let mut latency = 0;

        for stage in &mut stages {
            stage.delay = PREROLL + latency;
            latency += stage.latency;

            if latency > RATE as usize * 10 {
                return Err(io::Error::other("Excessive VST3 latency"));
            }
        }

        Ok(Self {
            stages,
            notes,
            bpm: phrase.bpm,
            first: 0,
            frames: phrase.frames,
            looping: false,
            latency,
        })
    }

    pub(super) fn set_looping(&mut self, enabled: bool) -> io::Result<()> {
        if self.first != 0 {
            return Err(io::Error::other("Choose looping before processing"));
        }

        self.looping = enabled;

        Ok(())
    }

    pub(super) fn next_frame(&self, stage: usize) -> io::Result<u64> {
        let slot = self
            .stages
            .get(stage)
            .ok_or_else(|| io::Error::other("Invalid VST3 stage index"))?;

        let frame = self.first.saturating_sub(slot.delay);

        Ok(if self.looping {
            frame
        } else {
            frame.min(self.frames)
        } as u64)
    }

    pub(super) fn automate(&mut self, stage: usize, frame: u64, change: Change) -> io::Result<()> {
        let slot = self
            .stages
            .get_mut(stage)
            .ok_or_else(|| io::Error::other("Invalid VST3 stage index"))?;

        let length = (!self.looping).then_some(self.frames);
        let at = timeline::host_frame(frame, slot.delay, self.first, length)?;

        slot.automation.insert(at, change);

        Ok(())
    }

    pub(super) fn preroll(&mut self) -> io::Result<()> {
        if self.first != 0 {
            return Err(io::Error::other("Initial state requires an unplayed chain"));
        }

        self.advance(PREROLL)?;

        Ok(())
    }

    pub(super) fn next_block(&mut self) -> io::Result<Option<Vec<[f32; 2]>>> {
        self.advance(usize::MAX)
    }

    fn advance(&mut self, limit: usize) -> io::Result<Option<Vec<[f32; 2]>>> {
        let end = if self.looping {
            i64::MAX as usize - BLOCK
        } else {
            PREROLL + self.latency + self.frames
        };

        while self.first <= end && self.first < limit {
            let first = self.first;

            // Leave the player exhausted if any processor fails mid-block.
            self.first = end + 1;
            let mut upstream = None;

            for (index, stage) in self.stages.iter_mut().enumerate() {
                let notes = (index == 0).then_some(&mut self.notes);

                stage.process(first, self.bpm, upstream, notes, self.looping)?;

                upstream = Some(&*stage.stereo);
            }

            self.first = first + BLOCK;
            let range = block_range(first, PREROLL + self.latency, end);

            if !range.is_empty() {
                let stereo = upstream.unwrap();
                let frames = range.map(|i| [stereo[0][i], stereo[1][i]]).collect();

                return Ok(Some(frames));
            }
        }

        Ok(None)
    }
}

pub(super) fn render(
    component: &ComPtr<IComponent>,
    phrase: &Phrase,
    edits: &[Applied],
    schedule: Vec<(usize, Change)>,
) -> io::Result<(Vec<[f32; 2]>, usize)> {
    let synth = Active::new(component, false, edits)?;
    let mut player = Player::new(phrase, vec![synth], schedule)?;
    let mut audio = Vec::with_capacity(phrase.frames);

    while let Some(block) = player.next_block()? {
        audio.extend(block);
    }

    Ok((audio, player.latency))
}

#[test]
fn block_edges_compensate_combined_latency() {
    for latency in [0, 1, BLOCK - 1, BLOCK + 37, BLOCK * 8] {
        for frames in [1, BLOCK, BLOCK + 1, BLOCK * 3 - 7] {
            let start = PREROLL + latency;
            let end = start + frames;

            let actual: Vec<_> = (0..=end)
                .step_by(BLOCK)
                .flat_map(|first| block_range(first, start, end).map(move |i| first + i))
                .collect();

            assert_eq!(actual, (start..end).collect::<Vec<_>>());
        }
    }
}

#[test]
fn note_offsets_and_velocities_cross_the_abi() {
    let events = ComWrapper::new(Events(vec![
        event(511, 0x90, 48, 126, 1.0),
        event(0, 0x80, 48, 0, 2.0),
    ]))
    .to_com_ptr::<IEventList>()
    .unwrap();

    unsafe {
        let mut e = std::mem::zeroed();

        assert_eq!(events.getEvent(0, &mut e), kResultOk);
        assert_eq!(e.sampleOffset, 511);
        assert_eq!(e.__field0.noteOn.velocity, 126.0 / 127.0);
        assert_eq!(events.getEvent(1, &mut e), kResultOk);
        assert_eq!(e.r#type, kNoteOffEvent as u16);
        assert_eq!(e.__field0.noteOff.pitch, 48);
        assert_eq!(events.getEvent(-1, &mut e), kInvalidArgument);
    }
}
