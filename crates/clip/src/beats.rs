//! Translate MIDI ticks to host beats and verify the performance after placement.
use crate::Clip;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeatNote {
    pub pitch: u8,
    pub velocity: u8,
    pub start: f64,
    pub duration: f64,
    pub muted: bool,
}

#[derive(Debug, PartialEq)]
pub struct Verification {
    pub notes: usize,
    pub first: f64,
    pub max_error_ticks: f64,
}

impl Clip {
    pub fn duration_beats(&self) -> f64 {
        f64::from(self.length) / f64::from(self.ppq)
    }

    pub fn beat_notes(&self) -> impl Iterator<Item = BeatNote> {
        let ppq = f64::from(self.ppq);

        self.notes.iter().map(move |note| BeatNote {
            pitch: note.pitch,
            velocity: note.velocity,
            start: f64::from(note.start) / ppq,
            duration: f64::from(note.duration) / ppq,
            muted: false,
        })
    }

    /// Compare a host's readback against the source file. Allow strictly less
    /// than half a source tick of error on both the start and the duration.
    pub fn verify_notes(&self, mut actual: Vec<BeatNote>) -> Result<Verification, String> {
        if self.ppq == 0 || self.notes.is_empty() {
            return Err("Expected a nonempty MIDI clip with nonzero PPQ".into());
        }

        if actual.len() != self.notes.len() {
            return Err(format!("Unexpected note count {}", actual.len()));
        }

        let ppq = f64::from(self.ppq);
        let mut expected: Vec<_> = self.beat_notes().collect();

        // Match chord members by pitch even when the host jitters their order.
        let order = |note: &BeatNote| ((note.start * ppq).round() as u32, note.pitch);
        expected.sort_by_key(order);
        actual.sort_by_key(order);

        let mut first = f64::INFINITY;
        let mut max_error_ticks = 0.0_f64;

        for (index, (source, note)) in expected.iter().zip(&actual).enumerate() {
            let start_error = (source.start - note.start).abs() * ppq;
            let duration_error = (source.duration - note.duration).abs() * ppq;

            if note.pitch != source.pitch
                || note.velocity != source.velocity
                || note.muted
                || !start_error.is_finite()
                || !duration_error.is_finite()
                || start_error >= 0.5
                || duration_error >= 0.5
            {
                return Err(format!(
                    "Note mismatch {index}: expected {source:?}, received {note:?}"
                ));
            }

            first = first.min(note.start);
            max_error_ticks = max_error_ticks.max(start_error).max(duration_error);
        }

        Ok(Verification {
            notes: actual.len(),
            first,
            max_error_ticks,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Note;

    fn chord() -> Clip {
        Clip {
            ppq: 128,
            length: 256,
            notes: [60, 67]
                .map(|pitch| Note {
                    pitch,
                    velocity: pitch + 10,
                    start: 32,
                    duration: 64,
                })
                .into(),
        }
    }

    #[test]
    fn verifies_reordered_chords_with_small_readback_errors_at_source_resolution() {
        let clip = chord();
        let mut readback: Vec<_> = clip.beat_notes().collect();

        assert_eq!(clip.duration_beats(), 2.0);
        assert_eq!(readback[0].start, 0.25);
        assert_eq!(readback[0].duration, 0.5);

        readback.reverse();
        readback[0].start -= 0.25 / 128.0;
        readback[1].duration += 0.375 / 128.0;

        assert_eq!(
            clip.verify_notes(readback).unwrap(),
            Verification {
                notes: 2,
                first: 0.25 - 0.25 / 128.0,
                max_error_ticks: 0.375
            }
        );
    }

    #[test]
    fn rejects_musical_changes_missing_notes_and_invalid_timing() {
        let clip = chord();
        let notes: Vec<_> = clip.beat_notes().collect();

        assert!(clip.verify_notes(notes[..1].to_vec()).is_err());

        let original = notes[0];

        for changed in [
            BeatNote {
                muted: true,
                ..original
            },
            BeatNote {
                velocity: 5,
                ..original
            },
            BeatNote {
                pitch: 12,
                ..original
            },
            BeatNote {
                start: f64::NAN,
                ..original
            },
            BeatNote {
                duration: f64::INFINITY,
                ..original
            },
            BeatNote {
                start: original.start - 0.5 / 128.0,
                ..original
            },
            BeatNote {
                duration: original.duration + 0.5 / 128.0,
                ..original
            },
        ] {
            assert!(clip.verify_notes(vec![changed, notes[1]]).is_err());
        }
    }
}
