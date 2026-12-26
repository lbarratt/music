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
    fn new(component: &ComPtr<IComponent>, direction: i32) -> io::Result<Self> {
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

            let main = direction == OUTPUT && index == 0;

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

pub fn render(
    component: &ComPtr<IComponent>,
    phrase: &Phrase,
    changes: &[Change],
    schedule: &[(usize, Change)],
) -> io::Result<(Vec<[f32; 2]>, usize)> {
    let processor = component
        .cast::<IAudioProcessor>()
        .ok_or_else(|| io::Error::other("No VST3 processor"))?;

    let mut setup = ProcessSetup {
        processMode: ProcessModes_::kRealtime as i32,
        symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
        maxSamplesPerBlock: BLOCK as i32,
        sampleRate: f64::from(RATE),
    };

    let mut inputs = Buses::new(component, INPUT)?;
    let mut outputs = Buses::new(component, OUTPUT)?;

    if outputs.samples.first().map(Vec::len) != Some(2)
        || unsafe { component.getBusCount(MIDI, INPUT) } < 1
    {
        return Err(io::Error::other(
            "Expected a stereo VST3 instrument accepting notes",
        ));
    }

    unsafe {
        check(
            component.activateBus(MIDI, INPUT, 0, 1),
            "activate note bus",
        )?;

        check(processor.setupProcessing(&mut setup), "setupProcessing")?;
        check(component.setActive(1), "setActive")?;
    }

    let result = (|| {
        check(unsafe { processor.setProcessing(1) }, "setProcessing")?;

        let latency = unsafe { processor.getLatencySamples() } as usize;

        if latency > RATE as usize * 10 {
            return Err(io::Error::other("Excessive VST3 latency"));
        }

        let mut pending = schedule.iter().peekable();
        let mut input_pointers = inputs.pointers();
        let mut audio = Vec::with_capacity(phrase.frames);
        let mut notes = phrase.events.iter().copied().peekable();
        let beats_per_sample = phrase.bpm / (60.0 * setup.sampleRate);

        let start = PREROLL + latency;
        let end = start + phrase.frames;

        for first in (0..=end).step_by(BLOCK) {
            let automation = if first == 0 {
                queue::input(changes)
            } else if let Some((_, change)) = pending.next_if(|(at, _)| first == PREROLL + at) {
                queue::input(std::slice::from_ref(change))
            } else {
                None
            };

            let mut events = Vec::new();

            while let Some(&(frame, status, key, velocity)) = notes.peek() {
                let at = frame + PREROLL;

                if at >= first + BLOCK {
                    break;
                }

                events.push(event(
                    at - first,
                    status,
                    key,
                    velocity,
                    frame as f64 * beats_per_sample,
                ));
                notes.next();
            }

            let events = ComWrapper::new(Events(events))
                .to_com_ptr::<IEventList>()
                .unwrap();

            let mut ins = buffers(&mut input_pointers, true);
            outputs.samples[0].fill([0.0; BLOCK]);

            let mut output_pointers = outputs.pointers();
            let mut outs = buffers(&mut output_pointers, false);

            // Unadvertised fields are plain zero-valued timing metadata.
            let mut context = ProcessContext {
                state: kPlaying | kTempoValid | kProjectTimeMusicValid | kTimeSigValid,
                sampleRate: setup.sampleRate,
                projectTimeSamples: first as i64 - PREROLL as i64,
                projectTimeMusic: (first as f64 - PREROLL as f64) * beats_per_sample,
                tempo: phrase.bpm,
                timeSigNumerator: 4,
                timeSigDenominator: 4,
                ..unsafe { std::mem::zeroed() }
            };

            let mut data = ProcessData {
                processMode: setup.processMode,
                symbolicSampleSize: setup.symbolicSampleSize,
                numSamples: BLOCK as i32,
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
                inputEvents: events.as_ptr(),
                outputEvents: null_mut(),
                processContext: &mut context,
            };

            check(unsafe { processor.process(&mut data) }, "process")?;

            let stereo = &outputs.samples[0];

            for frame in first.max(start)..end.min(first + BLOCK) {
                let i = frame - first;
                audio.push([stereo[0][i], stereo[1][i]]);
            }
        }

        Ok((audio, latency))
    })();

    unsafe {
        processor.setProcessing(0);
        component.setActive(0);
    }

    result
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
