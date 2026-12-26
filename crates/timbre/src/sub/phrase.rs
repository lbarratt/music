//! Apply sub fits to a recorded monophonic phrase with a common saw layer.
use super::{EDGE, MS, Model, RATE, Recording, STEP, Segment, Shape, isolate, optimise};
use crate::power;
use music_clip::Clip;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub struct Group {
    pub pitch: u8,
    pub notes: Vec<usize>,
    pub shape: Shape,
    /// Descriptive full-fit scores, without holding out notes.
    pub agreement: Vec<f64>,
}

#[derive(Serialize)]
pub struct Take {
    pub model: Model,
    pub groups: Vec<Group>,
    #[serde(skip)]
    pub sub: Vec<f32>,
}

pub struct Phrase {
    pub body: Vec<f32>,
    pub removed: Vec<f32>,
    pub takes: Vec<Take>,
}

struct Region {
    index: usize,
    start: usize,
    end: usize,
    later: bool,
}

// Short overlapping releases can bleed into the next sine recording. Use
// the late sustain and overlap its last cycle with the first at the wrap.
fn smooth_loop(samples: &mut [f32], period: f64) -> Result<f64, &'static str> {
    let cycles = ((samples.len() - 2) as f64 / period).floor() - 1.0;

    if cycles < 1.0 {
        return Err("Need two complete periods in the recorded sustain");
    }

    for i in 0..period.ceil() as usize {
        let at = i as f64 + cycles * period;
        let k = at as usize;
        let last = samples[k] + (samples[k + 1] - samples[k]) * at.fract() as f32;
        let mix = (0.5 + 0.5 * (std::f64::consts::PI * i as f64 / period).cos()) as f32;

        samples[i] += mix * (last - samples[i]);
    }

    Ok(cycles)
}

fn segment<'a>(
    region: &Region,
    origin: usize,
    rate: f64,
    hz: f64,
    source: &'a mut [f32],
    target: &[super::Complex64],
) -> Result<Segment<'a>, &'static str> {
    let Region {
        index, start, end, ..
    } = *region;
    let period = RATE as f64 / hz;

    let (samples, cycles) = if end - start >= 300 * MS && hz < 50.0 {
        let to = source.len() - EDGE;
        let samples = &mut source[100 * MS..to];
        let cycles = ((samples.len() - 2) as f64 / period).floor();

        (samples, cycles)
    } else {
        let from = (source.len() / 2).clamp(100 * MS, 220 * MS);
        let to = source.len() - 5 * MS;
        let samples = &mut source[from..to];
        let cycles = smooth_loop(samples, period)?;

        (samples, cycles)
    };

    if power(samples) < 1e-10 {
        return Err("Silent sine recording");
    }

    let mut note = Segment {
        note: index,
        start,
        end,
        origin,
        rate,
        recording: Recording {
            samples,
            period,
            cycles,
        },
        points: Vec::new(),
    };

    note.points = (start + EDGE..end - EDGE)
        .step_by(STEP)
        .map(|i| note.point(i, target[i]))
        .collect();

    if note.points.iter().all(|p| p.target.norm_sqr() < 1e-10) {
        return Err("Silent reference note");
    }

    Ok(note)
}

/// Align all mono recordings at beat zero. Only the saw and recorded sine
/// contribute audio. Split the specified pitches by onset at the given beat.
pub fn fit(
    reference: &[f32],
    sine: &[f32],
    saw: &[f32],
    clip: &Clip,
    bpm: f64,
    split: (f64, &[u8]),
) -> Result<Phrase, &'static str> {
    if clip.ppq == 0
        || clip.notes.is_empty()
        || !(60.0..=240.0).contains(&bpm)
        || !split.0.is_finite()
        || reference.len() != saw.len()
        || reference
            .iter()
            .chain(sine)
            .chain(saw)
            .any(|x| !x.is_finite())
    {
        return Err("Expected aligned finite mono audio and metrical MIDI at 60–240 BPM");
    }

    let beat = |tick: u32| tick as f64 / clip.ppq as f64;
    let frame = |tick| (beat(tick) * RATE as f64 * 60.0 / bpm).round() as usize;
    let mut groups = BTreeMap::<u8, Vec<Region>>::new();
    let mut previous = 0;

    for (i, n) in clip.notes.iter().enumerate() {
        let start = frame(n.start);
        let end = frame(n.start.checked_add(n.duration).ok_or("Invalid note end")?);

        if start < previous || end > saw.len().min(sine.len()) || end < start + 155 * MS {
            return Err("Need complete sequential notes of at least 155 ms");
        }

        groups.entry(n.pitch).or_default().push(Region {
            index: i + 1,
            start,
            end,
            later: split.1.contains(&n.pitch) && beat(n.start) >= split.0,
        });

        previous = end;
    }

    let mut body = saw.to_vec();
    let mut removed = vec![0.0; saw.len()];

    let mut takes = [Model::Fixed, Model::PitchGain, Model::Five].map(|model| Take {
        model,
        groups: Vec::new(),
        sub: vec![0.0; saw.len()],
    });

    for (pitch, regions) in groups {
        let hz = 440.0 * 2f64.powf((f64::from(pitch) - 69.0) / 12.0);

        if !(30.0..=90.0).contains(&hz) {
            return Err("Expected bass notes between 30 and 90 Hz");
        }

        let target = isolate(reference, hz);
        let band: Vec<_> = isolate(saw, hz).iter().map(|z| z.re as f32).collect();

        for group in regions.chunk_by(|a, b| a.later == b.later) {
            let mut recordings: Vec<_> = group
                .iter()
                .map(|r| sine[r.start..r.end].to_vec())
                .collect();

            let segments = group
                .iter()
                .zip(&mut recordings)
                .map(|(r, pcm)| segment(r, group[0].start, bpm / 30.0, hz, pcm, &target))
                .collect::<Result<Vec<_>, _>>()?;

            let notes: Vec<_> = segments.iter().collect();

            for n in &notes {
                for i in n.start..n.end {
                    removed[i] = band[i] * n.weight(i - n.start) as f32;
                    body[i] -= removed[i];
                }
            }

            for take in &mut takes {
                let shape = optimise(take.model, &notes, hz);

                for n in &notes {
                    for (j, y) in n.matched(&band, shape).into_iter().enumerate() {
                        take.sub[n.start + j] = (y * n.weight(j)) as f32;
                    }
                }

                take.groups.push(Group {
                    pitch,
                    notes: notes.iter().map(|n| n.note).collect(),
                    shape,
                    agreement: notes.iter().map(|n| n.measure(shape).score()).collect(),
                });
            }
        }
    }

    Ok(Phrase {
        body,
        removed,
        takes: takes.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_clip::Note;

    #[test]
    fn rejects_insufficient_sustain() {
        assert!(smooth_loop(&mut [0.0; 100], 80.0).is_err());
    }

    #[test]
    fn seam_matches_end_of_last_complete_period() {
        let mut samples: Vec<_> = (0..240).map(|i| i as f32).collect();

        assert_eq!(smooth_loop(&mut samples, 60.25).unwrap(), 2.0);
        assert_eq!(samples[0], 120.5);
        assert_eq!(samples[61], 61.0);
    }

    #[test]
    fn split_by_onset_preserves_gaps_and_complement() {
        let samples: Vec<_> = (0..RATE)
            .map(|i| (((i * 71 + i * i) % 12347) as f32 - 6173.0) / 12347.0)
            .collect();

        let clip = Clip {
            ppq: 100,
            length: 200,
            notes: [0, 100]
                .map(|start| Note {
                    pitch: 37,
                    velocity: 100,
                    start,
                    duration: 40,
                })
                .into(),
        };

        let phrase = fit(&samples, &samples, &samples, &clip, 120.0, (1.0, &[37])).unwrap();

        for (i, (&body, &low)) in phrase.body.iter().zip(&phrase.removed).enumerate() {
            assert!((body + low - samples[i]).abs() < 1e-6);
        }

        for take in phrase.takes {
            assert_eq!(take.groups.len(), 2);
            assert_eq!(take.groups[1].notes, [2]);
            assert!(take.sub[9600..24000].iter().all(|&x| x == 0.0));
            assert!(take.sub.iter().any(|&x| x != 0.0));
        }
    }
}
