//! Translate absolute performance frames to per-stage processing boundaries.
use super::*;
use music_performance::PREROLL;
use std::collections::BTreeMap;

type Midi = (usize, u32, u32, u32);

pub(super) struct Notes {
    events: Vec<Midi>,
    frames: usize,
    cycle: usize,
    index: usize,
}

impl Notes {
    pub(super) fn new(phrase: &Phrase) -> io::Result<Self> {
        if phrase.frames == 0
            || phrase.frames > RATE as usize * 600
            || !phrase.bpm.is_finite()
            || phrase.bpm <= 0.0
            || phrase.events.windows(2).any(|pair| pair[1].0 < pair[0].0)
            || phrase.events.iter().any(|&(frame, status, key, velocity)| {
                frame > phrase.frames
                    || !matches!(status, 0x90 | 0x80)
                    || key > 127
                    || velocity > 127
            })
        {
            return Err(io::Error::other("Invalid VST3 performance"));
        }

        Ok(Self {
            events: phrase.events.clone(),
            frames: phrase.frames,
            cycle: PREROLL,
            index: 0,
        })
    }

    /// Drain events before the exclusive end, with absolute host timestamps.
    /// At a wrap the outgoing note-offs precede new note-ons at the same frame.
    pub(super) fn before(&mut self, end: usize, looping: bool) -> impl Iterator<Item = Midi> + '_ {
        std::iter::from_fn(move || {
            if self.index == self.events.len() {
                if !looping || self.events.is_empty() {
                    return None;
                }

                self.cycle += self.frames;
                self.index = 0;
            }

            let (frame, status, key, velocity) = self.events[self.index];
            let at = self.cycle + frame;

            if at >= end {
                return None;
            }

            self.index += 1;

            Some((at, status, key, velocity))
        })
    }
}

#[derive(Default)]
pub(super) struct Automation {
    points: BTreeMap<usize, Vec<Change>>,
}

impl Automation {
    pub(super) fn insert(&mut self, at: usize, change: Change) {
        let row = self.points.entry(at).or_default();

        if let Some(previous) = row.iter_mut().find(|point| point.id == change.id) {
            *previous = change;
        } else {
            row.push(change);
        }
    }

    /// Return changes at the start and the next exclusive boundary. All
    /// points in a row enter the same process call with sample offset zero.
    pub(super) fn segment(&mut self, start: usize, end: usize) -> (Vec<Change>, usize) {
        let row = self.points.remove(&start).unwrap_or_default();

        let next = self
            .points
            .first_key_value()
            .map_or(end, |(&at, _)| at.min(end));

        debug_assert!(next > start);

        (row, next)
    }
}

/// The stage sees the input frame after preroll and all upstream latency.
pub(super) fn host_frame(
    frame: u64,
    delay: usize,
    first: usize,
    length: Option<usize>,
) -> io::Result<usize> {
    if length.is_some_and(|frames| frame >= frames as u64) {
        return Err(io::Error::other("Automation outside non-looping phrase"));
    }

    let at = usize::try_from(frame)
        .ok()
        .and_then(|value| value.checked_add(delay))
        .filter(|&at| at <= i64::MAX as usize - BLOCK)
        .ok_or_else(|| io::Error::other("Automation frame overflow"))?;

    if at < first {
        return Err(io::Error::other("Automation frame already processed"));
    }

    Ok(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_midi_wraps_without_preroll_or_double_notes() {
        let phrase = Phrase {
            frames: 117,
            events: vec![(0, 0x90, 55, 80), (117, 0x80, 55, 0)],
            bpm: 174.,
        };

        let mut notes = Notes::new(&phrase).unwrap();

        assert_eq!(notes.before(PREROLL, true).count(), 0);
        assert_eq!(notes.before(PREROLL + 117, true).count(), 1);

        let events: Vec<_> = notes.before(PREROLL + 352, true).collect();

        assert_eq!(events.len(), 6);

        for (n, pair) in events.as_chunks::<2>().0.iter().enumerate() {
            let at = PREROLL + (n + 1) * 117;
            assert_eq!(*pair, [(at, 0x80, 55, 0), (at, 0x90, 55, 80)]);
        }

        assert_eq!(notes.before(PREROLL + 468, true).count(), 0);

        let mut once = Notes::new(&phrase).unwrap();

        assert_eq!(once.before(PREROLL + 512, false).count(), 2);
        assert_eq!(once.before(PREROLL + 1024, false).count(), 0);
    }

    #[test]
    fn stages_account_for_upstream_latency_and_reject_past_events() {
        let delay = PREROLL + 719;
        let first = PREROLL + 1024;

        assert_eq!(host_frame(305, delay, first, None).unwrap(), first);
        assert!(host_frame(304, delay, first, None).is_err());
        assert!(host_frame(305, delay, first, Some(305)).is_err());
        assert!(host_frame(u64::MAX, delay, first, None).is_err());
    }

    #[test]
    fn split_only_at_changes_and_coalesce_same_frame_ids() {
        let mut queue = Automation::default();
        let point = |id, normalized| Change { id, normalized };

        queue.insert(BLOCK, point(5, 0.85));
        queue.insert(483, point(2, 0.0));
        queue.insert(483, point(3, 1.0));
        queue.insert(483, point(2, 0.7));
        queue.insert(484, point(2, 0.8));

        let (before, end) = queue.segment(0, BLOCK);
        assert!(before.is_empty());
        assert_eq!(end, 483);

        let (edits, end) = queue.segment(end, BLOCK);
        assert_eq!(edits.len(), 2);
        assert_eq!(edits[0].normalized, 0.7);
        assert_eq!(edits[1].normalized, 1.0);
        assert_eq!(end, 484);

        let (after, end) = queue.segment(end, BLOCK);
        assert_eq!(after[0].normalized, 0.8);
        assert_eq!(end, BLOCK);

        assert_eq!(queue.segment(BLOCK, 2 * BLOCK).0[0].id, 5);
    }
}
