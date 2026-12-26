//! Shared inputs for the original Archie lab, separate from general MIDI,
//! plug-in and Set I/O. The Serum audition has its own velocity-edited MIDI.
use music_clip::Clip;
use std::{fs, io, path::Path};

pub const BPM: u32 = 174;
pub const BASELINE: &str = "operator-224807.wav";
pub const WAVEFORMS: [&str; 5] = ["Saw 3", "Saw 8", "Saw 16", "Saw 32", "Saw D"];
pub const WAVE_RELEASE: f64 = 0.425;

pub fn candidate(local: &Path) -> io::Result<Clip> {
    let bytes = fs::read(local.join("archie/bass-candidate.mid"))?;

    music_clip::decode(&bytes).map_err(io::Error::other)
}

/// Guard the fixed placement experiment before issuing any Live SDK calls.
pub fn placement(local: &Path) -> io::Result<Clip> {
    let clip = candidate(local)?;

    if clip.duration_beats() != 33.0
        || clip.notes.len() != 19
        || clip.beat_notes().next().map(|n| n.start) != Some(0.075)
    {
        return Err(io::Error::other("Unexpected Archie MIDI input"));
    }

    Ok(clip)
}

pub const START: f64 = 262.0;

/// The approved Pulse performance retains the original note timing and
/// replaces the uniform Operator velocities with two distinct passes.
pub fn pulse(local: &Path) -> io::Result<Clip> {
    let bytes = fs::read(local.join("archie/native-audition/Pulse 174.mid"))?;
    let clip = music_clip::decode(&bytes).map_err(io::Error::other)?;
    let original = placement(local)?;

    let velocities = [
        45, 59, 48, 60, 55, 37, 39, 30, 57, 45, 126, 121, 118, 90, 102, 108, 92, 106, 126,
    ];

    if clip.duration_beats() != original.duration_beats()
        || clip.notes.iter().map(|n| n.velocity).ne(velocities)
    {
        return Err(io::Error::other("Unexpected Pulse performance"));
    }

    let mut expected = original;

    for (note, velocity) in expected.notes.iter_mut().zip(velocities) {
        note.velocity = velocity;
    }

    expected
        .verify_notes(clip.beat_notes().collect())
        .map_err(io::Error::other)?;

    Ok(clip)
}
