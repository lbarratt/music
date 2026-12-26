//! Write one editable, single-channel note clip, including any trailing rest.
use crate::Clip;
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};

fn delta(ticks: u32) -> Result<midly::num::u28, &'static str> {
    midly::num::u28::try_from(ticks).ok_or("MIDI delta exceeds 28 bits")
}

/// Emit note-offs before note-ons at a shared tick so adjacent strikes stay distinct.
pub fn encode(clip: &Clip, bpm: f64) -> Result<Vec<u8>, &'static str> {
    let tempo = (60_000_000.0 / bpm).round();

    if !(1.0..=16_777_215.0).contains(&tempo) {
        return Err("tempo outside MIDI range");
    }

    if !(1..=32767).contains(&clip.ppq) || clip.notes.is_empty() {
        return Err("expected notes and a positive 15-bit PPQ");
    }

    let mut edges = Vec::with_capacity(clip.notes.len() * 2);

    for note in &clip.notes {
        let end = note
            .start
            .checked_add(note.duration)
            .ok_or("tick overflow")?;

        if note.pitch > 127 || !(1..=127).contains(&note.velocity) {
            return Err("invalid MIDI key or velocity");
        }

        if note.duration == 0 || end > clip.length {
            return Err("empty note or note outside clip");
        }

        edges.push((note.start, note.velocity, note.pitch));
        edges.push((end, 0, note.pitch));
    }

    edges.sort_unstable();

    let mut held = [false; 128];
    let mut tick = 0;

    let mut track = vec![TrackEvent {
        delta: 0.into(),
        kind: TrackEventKind::Meta(MetaMessage::Tempo((tempo as u32).into())),
    }];

    for (at, velocity, pitch) in edges {
        let active = &mut held[usize::from(pitch)];

        if velocity != 0 && *active {
            return Err("overlapping notes on the same key");
        }

        *active = velocity != 0;
        let key = pitch.into();
        let vel = velocity.into();

        let message = if *active {
            MidiMessage::NoteOn { key, vel }
        } else {
            MidiMessage::NoteOff { key, vel }
        };

        track.push(TrackEvent {
            delta: delta(at - tick)?,
            kind: TrackEventKind::Midi {
                channel: 0.into(),
                message,
            },
        });

        tick = at;
    }

    track.push(TrackEvent {
        delta: delta(clip.length - tick)?,
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });

    let file = Smf {
        header: Header::new(Format::SingleTrack, Timing::Metrical(clip.ppq.into())),
        tracks: vec![track],
    };

    let mut bytes = Vec::new();
    file.write_std(&mut bytes)
        .map_err(|_| "MIDI write failed")?;

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Note, decode};

    fn chord() -> Clip {
        let notes = [(60, 24), (64, 24), (60, 96)]
            .map(|(pitch, start)| Note {
                pitch,
                start,
                duration: 72,
                velocity: 86,
            })
            .into();

        Clip {
            ppq: 96,
            length: 192,
            notes,
        }
    }

    #[test]
    fn preserves_retriggers_chords_rests_and_tempo() {
        let mut clip = chord();
        clip.notes.reverse();

        let bytes = encode(&clip, 174.0).unwrap();
        assert_eq!(decode(&bytes).unwrap(), chord());

        let smf = Smf::parse(&bytes).unwrap();

        assert_eq!(
            smf.tracks[0][0].kind,
            TrackEventKind::Meta(MetaMessage::Tempo(344828.into()))
        );
    }

    #[test]
    fn rejects_overlaps_truncation_and_out_of_range_values() {
        let mut clip = chord();

        for bpm in [0.0, f64::NAN, 1.0, f64::INFINITY] {
            assert!(encode(&clip, bpm).is_err());
        }

        clip.notes[2].start = 95;
        assert!(encode(&clip, 120.0).is_err());

        clip = chord();
        clip.length = 167;
        assert!(encode(&clip, 120.0).is_err());

        clip = chord();
        clip.length = u32::MAX;
        assert!(encode(&clip, 120.0).is_err());

        clip = chord();
        clip.notes[0].velocity = 0;
        assert!(encode(&clip, 120.0).is_err());
    }
}
