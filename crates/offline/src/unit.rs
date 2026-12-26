//! Minimal AUv2 host. The private FFI mirrors the macOS AudioToolbox headers.
use super::{BLOCK, Phrase, RATE};
use std::{ffi::c_void, io, ptr};

type Handle = *mut c_void;

// AudioUnitProperties.h and the installed Serum 2 global parameter list.
const STREAM_FORMAT: u32 = 8;
const LATENCY: u32 = 12;
const MAXIMUM_FRAMES_PER_SLICE: u32 = 14;
const OFFLINE_RENDER: u32 = 37;

#[repr(C)]
struct Buffer {
    channels: u32,
    bytes: u32,
    data: *mut f32,
}

#[repr(C)]
struct Stereo {
    count: u32,
    buffers: [Buffer; 2],
}

#[repr(C)]
#[derive(Default)]
struct Timestamp {
    sample: f64,
    host: u64,
    rate: f64,
    clock: u64,
    smpte: [u32; 6],
    flags: u32,
    reserved: u32,
}

#[repr(C)]
struct Format {
    rate: f64,
    id: u32,
    flags: u32,
    packet_bytes: u32,
    packet_frames: u32,
    frame_bytes: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioComponentFindNext(previous: Handle, description: *const [u32; 5]) -> Handle;
    fn AudioComponentInstanceNew(component: Handle, instance: *mut Handle) -> i32;
    fn AudioComponentInstanceDispose(unit: Handle) -> i32;
    fn AudioUnitInitialize(unit: Handle) -> i32;
    fn AudioUnitUninitialize(unit: Handle) -> i32;
    fn AudioUnitReset(unit: Handle, scope: u32, bus: u32) -> i32;

    fn AudioUnitSetProperty(
        unit: Handle,
        id: u32,
        scope: u32,
        bus: u32,
        data: *const c_void,
        size: u32,
    ) -> i32;

    fn AudioUnitGetProperty(
        unit: Handle,
        id: u32,
        scope: u32,
        bus: u32,
        data: *mut c_void,
        size: *mut u32,
    ) -> i32;

    fn AudioUnitSetParameter(
        unit: Handle,
        id: u32,
        scope: u32,
        bus: u32,
        value: f32,
        offset: u32,
    ) -> i32;

    fn AudioUnitGetParameter(unit: Handle, id: u32, scope: u32, bus: u32, value: *mut f32) -> i32;

    fn MusicDeviceMIDIEvent(unit: Handle, status: u32, key: u32, velocity: u32, offset: u32)
    -> i32;

    fn AudioUnitRender(
        unit: Handle,
        flags: *mut u32,
        time: *const Timestamp,
        bus: u32,
        frames: u32,
        out: *mut Stereo,
    ) -> i32;
}

fn check(operation: &str, status: i32) -> io::Result<()> {
    match status {
        0 => Ok(()),
        _ => Err(io::Error::other(format!(
            "{operation} failed with OSStatus {status}"
        ))),
    }
}

/// A private plug-in instance. Construct and use on the main thread.
pub struct Serum {
    unit: Handle,
    initialized: bool,
    latency: usize,
}

impl Drop for Serum {
    fn drop(&mut self) {
        // SAFETY: only a successful instance creation constructs Self.
        unsafe {
            if self.initialized {
                AudioUnitUninitialize(self.unit);
            }

            AudioComponentInstanceDispose(self.unit);
        }
    }
}

impl Serum {
    pub fn open() -> io::Result<Self> {
        let desc = [
            u32::from_be_bytes(*b"aumu"),
            u32::from_be_bytes(*b"Xf2X"),
            u32::from_be_bytes(*b"XFER"),
            0,
            0,
        ];

        // SAFETY: five UInt32 fields of AudioComponentDescription, no previous component.
        let component = unsafe { AudioComponentFindNext(ptr::null_mut(), &desc) };

        if component.is_null() {
            return Err(io::Error::other(
                "Serum 2 instrument is absent from the AU registry",
            ));
        }

        let mut unit = ptr::null_mut();

        // SAFETY: component is registered, unit points to writable handle storage.
        check("open", unsafe {
            AudioComponentInstanceNew(component, &mut unit)
        })?;

        let mut synth = Self {
            unit,
            initialized: false,
            latency: 0,
        };

        let format = Format {
            rate: RATE as f64,
            id: u32::from_be_bytes(*b"lpcm"),
            flags: 1 | 8 | 32, // float, packed, non-interleaved
            packet_bytes: 4,
            packet_frames: 1,
            frame_bytes: 4,
            channels: 2,
            bits: 32,
            reserved: 0,
        };

        // SAFETY: all property buffers have the layout and byte size required
        // by AudioUnitProperties.h. Bus zero is the main stereo output.
        unsafe {
            check(
                "stream format",
                AudioUnitSetProperty(
                    unit,
                    STREAM_FORMAT,
                    2,
                    0,
                    ptr::from_ref(&format).cast(),
                    size_of::<Format>() as u32,
                ),
            )?;

            check(
                "maximum frames",
                AudioUnitSetProperty(
                    unit,
                    MAXIMUM_FRAMES_PER_SLICE,
                    0,
                    0,
                    ptr::from_ref(&(BLOCK as u32)).cast(),
                    4,
                ),
            )?;

            check(
                "offline mode",
                AudioUnitSetProperty(unit, OFFLINE_RENDER, 0, 0, ptr::from_ref(&1u32).cast(), 4),
            )?;

            check("initialization", AudioUnitInitialize(unit))?;
            synth.initialized = true;
        }

        let mut seconds = 0f64;
        let mut bytes = 8;

        // SAFETY: kAudioUnitProperty_Latency returns Float64 seconds.
        check("latency", unsafe {
            AudioUnitGetProperty(
                unit,
                LATENCY,
                0,
                0,
                ptr::from_mut(&mut seconds).cast(),
                &mut bytes,
            )
        })?;

        if bytes != 8 || !(0.0..=2.0).contains(&seconds) {
            return Err(io::Error::other("Invalid latency"));
        }

        synth.latency = (seconds * RATE as f64).round() as usize;

        Ok(synth)
    }

    pub fn latency_frames(&self) -> usize {
        self.latency
    }

    fn set(&mut self, parameter: u32, value: f32) -> io::Result<()> {
        if !(0.0..=1.0).contains(&value) {
            return Err(io::Error::other("Expected a normalized parameter in 0..=1"));
        }

        let mut readback = f32::NAN;

        // SAFETY: valid instance, global parameter on bus zero and writable Float32.
        unsafe {
            check(
                "set parameter",
                AudioUnitSetParameter(self.unit, parameter, 0, 0, value, 0),
            )?;

            check(
                "read parameter",
                AudioUnitGetParameter(self.unit, parameter, 0, 0, &mut readback),
            )?;
        }

        if !readback.is_finite() || (readback - value).abs() > 1e-5 {
            return Err(io::Error::other(format!(
                "Parameter {parameter} read back {readback} instead of {value}"
            )));
        }

        Ok(())
    }

    /// Reset the AU and render without a device clock. Unspecified controls persist.
    /// Compensate reported latency and return exactly the clip range, excluding release tail.
    pub fn render(
        &mut self,
        phrase: &Phrase,
        controls: &[(u32, f32)],
    ) -> io::Result<Vec<[f32; 2]>> {
        // SAFETY: global reset on an initialized instance between render calls.
        check("reset", unsafe { AudioUnitReset(self.unit, 0, 0) })?;

        for &(parameter, value) in controls {
            self.set(parameter, value)?;
        }

        let mut output = Vec::with_capacity(phrase.frames);
        let mut events = phrase.events.iter().copied().peekable();
        let mut channels = [[0f32; BLOCK]; 2];

        // Reset alone left a residual after changing wavetable position.
        // Let the AU settle for 256 ms before the clip starts.
        let preroll = music_performance::PREROLL;
        let skip = preroll + self.latency;
        let end = phrase.frames + skip;

        // Render through the last note-off even if it falls at the clip boundary.
        for first in (0..=end).step_by(BLOCK) {
            let count = (end + 1 - first).min(BLOCK);

            while let Some(&(at, status, key, velocity)) = events.peek() {
                let at = at + preroll;

                if at >= first + count {
                    break;
                }

                // SAFETY: checked channel-one events, offset in this block.
                check("MIDI", unsafe {
                    MusicDeviceMIDIEvent(self.unit, status, key, velocity, (at - first) as u32)
                })?;

                events.next();
            }

            let time = Timestamp {
                sample: first as f64,
                flags: 1,
                ..Default::default()
            };

            let mut out = Stereo {
                count: 2,
                buffers: channels.each_mut().map(|ch| Buffer {
                    channels: 1,
                    bytes: (count * 4) as u32,
                    data: ch.as_mut_ptr(),
                }),
            };

            // SAFETY: two disjoint, live, non-interleaved buffers of at least count frames.
            check("render", unsafe {
                AudioUnitRender(self.unit, &mut 0, &time, 0, count as u32, &mut out)
            })?;

            for i in skip.saturating_sub(first)..count.min(end - first) {
                output.push([channels[0][i], channels[1][i]]);
            }
        }

        Ok(output)
    }
}

const CLASS_INFO: u32 = 0;
const BINARY_PLIST: isize = 200;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: Handle);
    fn CFDataCreate(allocator: Handle, data: *const u8, len: isize) -> Handle;
    fn CFDataGetLength(data: Handle) -> isize;
    fn CFDataGetBytePtr(data: Handle) -> *const u8;

    fn CFPropertyListCreateData(
        allocator: Handle,
        plist: Handle,
        format: isize,
        options: usize,
        error: *mut Handle,
    ) -> Handle;

    fn CFPropertyListCreateWithData(
        allocator: Handle,
        data: Handle,
        options: usize,
        format: *mut isize,
        error: *mut Handle,
    ) -> Handle;
}

struct Owned(Handle);

impl Owned {
    fn new(raw: Handle) -> io::Result<Self> {
        if raw.is_null() {
            return Err(io::Error::other("Could not convert AU state"));
        }

        Ok(Self(raw))
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: each instance owns one non-null Create or ClassInfo reference.
        unsafe { CFRelease(self.0) }
    }
}

impl Serum {
    pub fn snapshot(&self) -> io::Result<super::Patch> {
        let mut plist: Handle = ptr::null_mut();
        let mut size = size_of::<Handle>() as u32;

        // SAFETY: ClassInfo returns a retained CFPropertyListRef to the caller.
        check("get ClassInfo", unsafe {
            AudioUnitGetProperty(
                self.unit,
                CLASS_INFO,
                0,
                0,
                ptr::from_mut(&mut plist).cast(),
                &mut size,
            )
        })?;

        let plist = Owned::new(plist)?;

        // SAFETY: plist is alive through serialization. No custom allocator.
        let data = Owned::new(unsafe {
            CFPropertyListCreateData(ptr::null_mut(), plist.0, BINARY_PLIST, 0, ptr::null_mut())
        })?;

        // SAFETY: data owns these immutable bytes for the duration of parsing.
        let bytes = unsafe {
            let len = CFDataGetLength(data.0);

            if len <= 0 {
                return Err(io::Error::other("Empty AU state"));
            }

            std::slice::from_raw_parts(CFDataGetBytePtr(data.0), len as usize)
        };

        super::Patch::parse(bytes)
    }

    pub fn restore(&mut self, patch: &super::Patch) -> io::Result<()> {
        let bytes = patch.aupreset()?;

        // SAFETY: CFDataCreate copies the slice. The property list and data
        // remain alive until AudioUnitSetProperty returns.
        unsafe {
            let data = Owned::new(CFDataCreate(
                ptr::null_mut(),
                bytes.as_ptr(),
                bytes.len() as isize,
            ))?;

            let plist = Owned::new(CFPropertyListCreateWithData(
                ptr::null_mut(),
                data.0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
            ))?;

            check(
                "restore ClassInfo",
                AudioUnitSetProperty(
                    self.unit,
                    CLASS_INFO,
                    0,
                    0,
                    ptr::from_ref(&plist.0).cast(),
                    size_of::<Handle>() as u32,
                ),
            )
        }
    }

    pub fn parameter(&self, id: u32) -> io::Result<f32> {
        let mut value = 0.0;

        // SAFETY: valid unit, writable Float32 on global scope, element zero.
        check("get parameter", unsafe {
            AudioUnitGetParameter(self.unit, id, 0, 0, &mut value)
        })?;

        Ok(value)
    }
}
