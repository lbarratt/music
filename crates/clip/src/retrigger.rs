use crate::{Clip, Note};

impl Clip {
    /// Split held keys at absolute tick positions. An attack or release on
    /// a boundary is already explicit, and no notes are added during rests.
    pub fn retrigger(&self, cuts: &[u32]) -> Result<Self, &'static str> {
        if cuts.windows(2).any(|pair| pair[0] >= pair[1])
            || cuts.last().is_some_and(|&tick| tick > self.length)
        {
            return Err("expected strictly increasing tick positions within the clip");
        }

        let mut notes = Vec::with_capacity(self.notes.len());

        for note in &self.notes {
            let end = note
                .start
                .checked_add(note.duration)
                .filter(|&tick| tick <= self.length && tick > note.start)
                .ok_or("empty note or note outside clip")?;

            let mut start = note.start;
            let first = cuts.partition_point(|&tick| tick <= start);
            let last = cuts.partition_point(|&tick| tick < end);

            for stop in cuts[first..last].iter().copied().chain([end]) {
                notes.push(Note {
                    start,
                    duration: stop - start,
                    ..*note
                });

                start = stop;
            }
        }

        notes.sort_by_key(|note| (note.start, note.pitch));

        Ok(Self {
            ppq: self.ppq,
            length: self.length,
            notes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{decode, encode};

    fn chord() -> Clip {
        Clip {
            ppq: 96,
            length: 192,
            notes: vec![
                Note {
                    start: 9,
                    duration: 100,
                    pitch: 60,
                    velocity: 80,
                },
                Note {
                    start: 57,
                    duration: 48,
                    pitch: 64,
                    velocity: 90,
                },
            ],
        }
    }

    #[test]
    fn respects_offsets_partial_chords_rests_and_existing_edges() {
        let cuts = [0, 9, 57, 105, 109, 153, 192];
        let split = chord().retrigger(&cuts).unwrap();

        let rows: Vec<_> = split
            .notes
            .iter()
            .map(|n| (n.start, n.duration, n.pitch, n.velocity))
            .collect();

        assert_eq!(
            rows,
            [
                (9, 48, 60, 80),
                (57, 48, 60, 80),
                (57, 48, 64, 90),
                (105, 4, 60, 80)
            ]
        );
        assert_eq!(split.retrigger(&cuts).unwrap(), split);
        assert_eq!(decode(&encode(&split, 174.0).unwrap()).unwrap(), split);
    }

    #[test]
    fn rejects_invalid_boundaries_and_overflow() {
        for cuts in [[2, 1], [1, 1], [1, 193]] {
            assert!(chord().retrigger(&cuts).is_err());
        }

        let mut clip = chord();
        clip.notes[0].duration = u32::MAX;
        assert!(clip.retrigger(&[]).is_err());
    }
}
