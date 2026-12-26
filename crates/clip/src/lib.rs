//! Lossless tick positions for single-channel, notes-only SMF clips.
pub mod beats;
mod encode;
mod retrigger;

pub use encode::encode;

use midly::{Format, MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    pub ppq: u16,
    pub length: u32,
    pub notes: Vec<Note>,
}

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub pitch: u8,
    pub velocity: u8,
    pub start: u32,
    pub duration: u32,
}

/// Decode one clip for placement on the host's beat grid. Ignore tempo metadata.
/// Reject ambiguous overlaps and unsupported performance messages explicitly.
pub fn decode(bytes: &[u8]) -> Result<Clip, &'static str> {
    let smf = Smf::parse(bytes).map_err(|_| "invalid MIDI file")?;

    let Timing::Metrical(ppq) = smf.header.timing else {
        return Err("expected PPQ timing");
    };

    if smf.header.format != Format::SingleTrack || smf.tracks.len() != 1 || ppq == 0 {
        return Err("expected format 0 with nonzero PPQ");
    }

    let mut notes = Vec::new();
    let mut held = [None; 128];
    let mut channel = None;
    let mut tick = 0u32;
    let mut ended = false;

    for event in &smf.tracks[0] {
        if ended {
            return Err("events after end of track");
        }

        tick = tick
            .checked_add(event.delta.as_int())
            .ok_or("tick overflow")?;

        let (ch, msg) = match event.kind {
            TrackEventKind::Midi { channel, message } => (channel, message),

            TrackEventKind::Meta(MetaMessage::EndOfTrack) => {
                ended = true;

                continue;
            }

            TrackEventKind::Meta(_) => continue,
            _ => return Err("unsupported system message"),
        };

        if *channel.get_or_insert(ch) != ch {
            return Err("multiple MIDI channels");
        }

        match msg {
            MidiMessage::NoteOn { key, vel } if vel > 0 => {
                if held[key.as_int() as usize]
                    .replace((tick, vel.as_int()))
                    .is_some()
                {
                    return Err("overlapping notes on the same key");
                }
            }

            MidiMessage::NoteOff { key, .. } | MidiMessage::NoteOn { key, .. } => {
                let pitch = key.as_int();
                let (start, velocity) = held[pitch as usize].take().ok_or("unmatched note off")?;

                if start == tick {
                    return Err("zero duration note");
                }

                notes.push(Note {
                    pitch,
                    velocity,
                    start,
                    duration: tick - start,
                });
            }

            _ => return Err("only note events are supported"),
        }
    }

    if !ended || notes.is_empty() || held.iter().any(Option::is_some) {
        return Err("incomplete or empty MIDI clip");
    }

    notes.sort_by_key(|n| (n.start, n.pitch));

    Ok(Clip {
        ppq: ppq.as_int(),
        length: tick,
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Isolated event fixture. Verify leading and trailing silence and running status.
    fn file(events: &[u8]) -> Vec<u8> {
        let mut bytes = b"MThd\0\0\0\x06\0\0\0\x01\x03\xc0MTrk".to_vec();
        bytes.extend((events.len() as u32).to_be_bytes());
        bytes.extend(events);

        bytes
    }

    #[test]
    fn preserves_offsets() {
        let clip = decode(&file(&[72, 144, 31, 100, 120, 31, 0, 60, 255, 47, 0])).unwrap();

        assert_eq!((clip.ppq, clip.length), (960, 252));

        assert_eq!(
            clip.notes,
            [Note {
                start: 72,
                pitch: 31,
                velocity: 100,
                duration: 120
            }]
        );
    }

    #[test]
    fn rejects_ambiguous_events() {
        assert!(
            decode(&file(&[
                0, 144, 31, 100, 1, 31, 90, 1, 31, 0, 0, 255, 47, 0
            ]))
            .is_err()
        );

        assert!(decode(&file(&[0, 144, 31, 100, 1, 255, 47, 0])).is_err());
        assert!(decode(b"").is_err());
    }
}
