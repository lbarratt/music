//! A file-backed, clip-relative performance and a shared sample-accurate
//! schedule. The Arrangement origin never adds silence to an offline render.
use music_clip::Clip;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inputs {
    pub midi: PathBuf,
    pub reference: PathBuf,
    pub bpm: f64,
    pub start_beat: f64,
    pub end_beat: f64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub instrument: Option<PathBuf>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<PathBuf>,
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    fs::read(path).map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))
}

pub struct Performance {
    pub clip: Clip,
    inputs: Inputs,
}

impl std::ops::Deref for Performance {
    type Target = Inputs;

    fn deref(&self) -> &Self::Target {
        &self.inputs
    }
}

impl Performance {
    /// Resolve every relative input from the JSON file's own directory.
    pub fn load(file: &Path) -> io::Result<Self> {
        let bytes = read(file)?;
        let inputs: Inputs = serde_json::from_slice(&bytes).map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: {e}", file.display()),
            )
        })?;

        let base = file
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .canonicalize()?;

        inputs.resolve(&base)
    }

    pub fn inputs(&self) -> &Inputs {
        &self.inputs
    }

    pub fn phrase(&self) -> io::Result<Phrase> {
        Phrase::new(&self.clip, self.bpm)
    }
}

impl Inputs {
    pub fn resolve(mut self, base: &Path) -> io::Result<Performance> {
        if [&self.midi, &self.reference]
            .into_iter()
            .chain(&self.preset)
            .chain(&self.instrument)
            .any(|p| p.as_os_str().is_empty())
        {
            return Err(io::Error::other("Empty input path"));
        }

        self.midi = base.join(self.midi);
        self.reference = base.join(self.reference);
        self.instrument = self.instrument.map(|path| base.join(path));
        self.preset = self.preset.map(|path| base.join(path));

        let clip = music_clip::decode(&read(&self.midi)?).map_err(io::Error::other)?;

        self.validate(&clip)?;

        Ok(Performance { clip, inputs: self })
    }

    fn validate(&self, clip: &Clip) -> io::Result<()> {
        let beats = self.end_beat - self.start_beat;

        if !self.start_beat.is_finite()
            || self.start_beat < 0.0
            || !beats.is_finite()
            || beats <= 0.0
            || (beats - clip.duration_beats()).abs() * f64::from(clip.ppq) >= 0.5
        {
            return Err(io::Error::other(
                "Arrangement span must match the MIDI clip length within half a tick",
            ));
        }

        Phrase::new(clip, self.bpm)?;

        Ok(())
    }
}

pub const RATE: u32 = 48_000;
pub const BLOCK: usize = 512;
pub const PREROLL: usize = 24 * BLOCK;

/// Convert an absolute MIDI tick using the same rounding for notes and automation.
/// The clip loader validates tempo and PPQ before constructing a phrase.
pub fn frame_at_tick(tick: u32, ppq: u16, bpm: f64) -> usize {
    (tick as f64 * (RATE * 60) as f64 / (ppq as f64 * bpm)).round() as usize
}

pub struct Phrase {
    pub events: Vec<(usize, u32, u32, u32)>,
    pub frames: usize,
    pub bpm: f64,
}

impl Phrase {
    /// Compare pitch and every note boundary independently of MIDI velocity.
    pub fn same_timing_and_pitch(&self, other: &Self) -> bool {
        let timing = |&(at, status, key, _): &(usize, u32, u32, u32)| (at, status, key);

        self.frames == other.frames
            && self
                .events
                .iter()
                .map(timing)
                .eq(other.events.iter().map(timing))
    }

    /// Use absolute ticks so rounding error cannot accumulate over a long clip.
    pub fn new(clip: &Clip, bpm: f64) -> io::Result<Self> {
        if !bpm.is_finite() || bpm <= 0.0 || clip.ppq == 0 || clip.notes.is_empty() {
            return Err(io::Error::other("Missing tempo, PPQ or notes"));
        }

        let frame = |tick| frame_at_tick(tick, clip.ppq, bpm);

        let frames = frame(clip.length);

        if frames == 0 || frames > RATE as usize * 600 {
            return Err(io::Error::other("Expected a clip of at most ten minutes"));
        }

        let mut events = Vec::new();

        for n in &clip.notes {
            let start = frame(n.start);
            let tick = n
                .start
                .checked_add(n.duration)
                .filter(|t| *t <= clip.length)
                .ok_or_else(|| io::Error::other("Note extends beyond the MIDI clip"))?;

            let end = frame(tick);

            if end <= start || end > frames || n.pitch > 127 || !(1..128).contains(&n.velocity) {
                return Err(io::Error::other("Invalid note for this time range"));
            }

            events.push((start, 0x90, n.pitch as u32, n.velocity as u32));
            events.push((end, 0x80, n.pitch as u32, 0));
        }

        // At a shared frame, send note-offs before retriggering.
        events.sort_unstable();

        Ok(Self {
            events,
            frames,
            bpm,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_clip::Note;

    #[test]
    fn absolute_ticks_keep_gaps_and_order_at_retriggers() {
        let note = |start| Note {
            start,
            duration: 960,
            pitch: 48,
            velocity: 88,
        };

        let clip = Clip {
            ppq: 960,
            length: 960 * 33,
            notes: vec![note(960), note(1920)],
        };

        let phrase = Phrase::new(&clip, 174.0).unwrap();

        assert_eq!(phrase.frames, 546207);
        assert_eq!(phrase.events[0], (16552, 0x90, 48, 88));
        assert_eq!(phrase.events[1], (33103, 0x80, 48, 0));
        assert_eq!(phrase.events[2], (33103, 0x90, 48, 88));
        assert!(Phrase::new(&clip, 0.0).is_err());
    }
}
