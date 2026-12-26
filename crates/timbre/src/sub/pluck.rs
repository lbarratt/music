//! Diagnose a sub timing change separately from note and pulse envelopes.
//! All edits use existing samples from the candidate and its aligned sub.
use super::{Complex64, MS, RATE, TAU, partial};
use music_clip::Clip;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

#[derive(Serialize, Deserialize)]
pub struct Pulse {
    pub grid_seconds: f64,
    pub advance_ms: f64,
    pub body_db: [f64; 2],
    pub early_db: [f64; 2],
}

#[derive(Serialize, Deserialize)]
pub struct Automation {
    pub note: usize,
    pub start_frame: usize,
    pub end_frame: usize,
    pub pulses: Vec<Pulse>,
    /// Relative times of decay start and sustain, then endpoint gains.
    pub decay: [Decay; 2],
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Decay {
    pub start_ms: f64,
    pub end_ms: f64,
    pub initial_db: f64,
    pub sustain_db: f64,
}

pub struct Edits {
    pub edges: Edges,
    pub articulated: Vec<f32>,
    pub automation: Vec<Automation>,
    pub pitch: Vec<f32>,
    pub smooth: Vec<f32>,
    pub decay: Vec<f32>,
    pub pulse: Vec<f32>,
    pub combined: Vec<f32>,
    pub combined_decay: Vec<f32>,
}

fn rise(t: f64) -> f64 {
    0.5 - 0.5 * (0.5 * TAU * t.clamp(0.0, 1.0)).cos()
}

impl Decay {
    fn gain(self, ms: f64) -> f64 {
        let mix = ((ms - self.start_ms) / (self.end_ms - self.start_ms)).clamp(0.0, 1.0);

        self.initial_db + mix * (self.sustain_db - self.initial_db)
    }
}

// Fit a single hold, decay and sustain in dB with a non-increasing constraint.
// Estimate only the held portion. Attacks and release tails stay in the audio.
fn fit_decay(points: &[(f64, f64)], duration: f64) -> Decay {
    let mean = points.iter().map(|p| p.1).sum::<f64>() / points.len() as f64;
    let mut best = Decay {
        start_ms: 0.0,
        end_ms: duration,
        initial_db: mean,
        sustain_db: mean,
    };

    let error = |d: Decay| {
        points
            .iter()
            .map(|&(ms, db)| (db - d.gain(ms)).powi(2))
            .sum::<f64>()
    };

    let mut loss = error(best);

    for a in 0..18 {
        for b in a + 3..=20 {
            let start_ms = duration * a as f64 / 20.0;
            let end_ms = duration * b as f64 / 20.0;
            let basis = |ms: f64| ((ms - start_ms) / (end_ms - start_ms)).clamp(0.0, 1.0);
            let mid = points.iter().map(|p| basis(p.0)).sum::<f64>() / points.len() as f64;
            let mut xy = 0.0;
            let mut xx = 0.0;

            for &(ms, db) in points {
                let x = basis(ms) - mid;
                xy += x * (db - mean);
                xx += x * x;
            }

            let slope = (xy / xx.max(1e-9)).min(0.0);

            let d = Decay {
                start_ms,
                end_ms,
                initial_db: (mean - mid * slope).min(6.0),
                sustain_db: (mean + (1.0 - mid) * slope).max(-10.0),
            };

            let trial = error(d);

            if trial < loss {
                loss = trial;
                best = d;
            }
        }
    }

    best
}

fn level(reference: &[Complex64], candidate: &[Complex64]) -> f64 {
    let energy = |z: &[Complex64]| z.iter().map(|x| x.norm_sqr()).sum::<f64>();
    let ratio = energy(reference).max(1e-10) / energy(candidate).max(1e-10);

    (10.0 * ratio.log10()).clamp(-10.0, 6.0)
}

fn retime(samples: &[f32], frame: usize, advance: f64) -> f64 {
    let at = (frame as f64 + advance * MS as f64).clamp(0.0, (samples.len() - 2) as f64);
    let i = at as usize;

    samples[i] as f64 + (samples[i + 1] - samples[i]) as f64 * at.fract()
}

fn adjustment(db: f64, original: Complex64) -> f64 {
    (10f64.powf(db / 20.0) - 1.0) * original.re
}

struct Controls {
    before_ms: f64,
    after_ms: f64,
    step: f64,
    blend: f64,
    gains: [f64; 2],
}

fn controls(pulses: &[Pulse], position: f64) -> Controls {
    let pulse = (position + 0.38)
        .floor()
        .clamp(0.0, (pulses.len() - 1) as f64) as usize;

    let after = &pulses[pulse];
    let before = &pulses[pulse.saturating_sub(1)];
    let t = position - pulse as f64;
    let step = rise((t - 0.12) / 0.46 + 0.5);
    let blend = rise((t - 0.12) + 0.5);
    let dip = rise(1.0 - (t - 0.12).abs() / 0.28);

    let gains = [0, 1].map(|h| {
        let steady = before.body_db[h] + step * (after.body_db[h] - before.body_db[h]);

        steady + dip * (after.early_db[h] - steady)
    });

    Controls {
        before_ms: before.advance_ms,
        after_ms: after.advance_ms,
        step,
        blend,
        gains,
    }
}

// Apply the original H2/H3 controls only to the change of upper voice.
// The edited sub in the saved A mix is never retimed a second time.
pub(super) fn tone_delta(input: &[f32], note: &Automation, hz: f64, bpm: f64, result: &mut [f32]) {
    let start = note.start_frame;
    let end = note.end_frame;
    let offset = start.saturating_sub(250 * MS);
    let section = &input[offset..input.len().min(end + 250 * MS)];
    let upper = [2, 3].map(|h| partial(section, hz, h));
    let eighth = 30.0 / bpm;
    let first = (start as f64 / RATE as f64 / eighth).round();

    for (j, sample) in result[start..end].iter_mut().enumerate() {
        let i = j + start;
        let edge = j.min(end - 1 - i) as f64 / MS as f64;
        let position = i as f64 / RATE as f64 / eighth - first;
        let gains = controls(&note.pulses, position).gains;

        let change =
            adjustment(gains[0], upper[0][i - offset]) + adjustment(gains[1], upper[1][i - offset]);

        *sample += (rise(edge / 25.0) * change) as f32;
    }
}

/// One-based note indices in a monophonic clip at a shared 48 kHz origin.
/// Learn common amplitude edges on the calibration subset. Fit sub timing
/// and upper-band envelopes on each selected note's own eighths.
pub fn fit(
    reference: &[f32],
    baseline: &[f32],
    sub: &[f32],
    clip: &Clip,
    bpm: f64,
    selection: RangeInclusive<usize>,
    calibration: RangeInclusive<usize>,
) -> Result<Edits, &'static str> {
    if clip.ppq == 0
        || !(90.0..=200.0).contains(&bpm)
        || selection.is_empty()
        || calibration.is_empty()
        || !selection.contains(calibration.start())
        || !selection.contains(calibration.end())
        || *selection.start() == 0
        || *selection.end() > clip.notes.len()
        || reference.len() != baseline.len()
        || sub.len() != baseline.len()
        || reference
            .iter()
            .chain(baseline)
            .chain(sub)
            .any(|x| !x.is_finite())
    {
        return Err("Expected aligned finite 48 kHz recordings and valid note selection");
    }

    let mut out = Edits {
        edges: Edges::default(),
        articulated: Vec::new(),
        automation: Vec::new(),
        pitch: baseline.to_vec(),
        smooth: baseline.to_vec(),
        decay: baseline.to_vec(),
        pulse: baseline.to_vec(),
        combined: baseline.to_vec(),
        combined_decay: baseline.to_vec(),
    };

    let eighth = 30.0 / bpm;
    let tick = |t: u32| t as f64 / clip.ppq as f64 * 2.0;
    let frame = |p: f64| (p * eighth * RATE as f64).round() as usize;
    let mut previous = 0;
    let last_in_clip = *selection.end() == clip.notes.len();
    let edge_range =
        calibration.start() - selection.start()..=calibration.end() - selection.start();

    for index in selection {
        let note = &clip.notes[index - 1];
        let first = tick(note.start);
        let last = tick(note.start.checked_add(note.duration).ok_or("Invalid end")?);
        let start = frame(first);
        let end = frame(last);
        let hz = 440.0 * 2f64.powf((note.pitch as f64 - 69.0) / 12.0);

        if start < previous
            || end > baseline.len()
            || !(35.0..=85.0).contains(&hz)
            || end - start < 120 * MS
            || last.round() <= first.round()
            || (first - first.round()).abs() > 0.30
            || (last - last.round()).abs() > 0.45
        {
            return Err(
                "Need sequential bass notes spanning at least one aligned eighth and 120 ms",
            );
        }

        previous = end;
        let offset = start.saturating_sub(250 * MS);
        let section = offset..baseline.len().min(end + 250 * MS);

        let bands = |audio: &[f32]| [1, 2, 3].map(|h| partial(&audio[section.clone()], hz, h));
        let target = bands(reference);
        let source = bands(baseline);
        let mut pulses = Vec::new();

        for grid in first.round() as usize..last.round() as usize {
            let grid = grid as f64;
            let from = frame(grid + 0.35).max(start + 24 * MS);
            let to = frame(grid + 0.82).min(end - 24 * MS);

            if to <= from {
                return Err("Insufficient held signal for pulse measurement");
            }

            let held = from - offset..to - offset;
            let early_start = frame(grid + 0.04).max(start + 12 * MS);
            let early =
                early_start - offset..frame(grid + 0.23).max(early_start + 12 * MS) - offset;

            let phase: Complex64 = held
                .clone()
                .map(|k| target[0][k] * source[0][k].conj())
                .sum();

            if phase.norm() < 1e-9 {
                return Err("Unmeasurable sub phase");
            }

            let gains = |range: std::ops::Range<usize>| {
                [1, 2].map(|h| level(&target[h][range.clone()], &source[h][range.clone()]))
            };

            pulses.push(Pulse {
                grid_seconds: grid * eighth,
                advance_ms: (phase.arg() * 1000.0 / (TAU * hz)).clamp(-6.0, 6.0),
                body_db: gains(held),
                early_db: gains(early),
            });
        }

        let decay = [1, 2].map(|h| {
            let points: Vec<_> = (start + 30 * MS..end - 30 * MS)
                .step_by(4 * MS)
                .map(|i| {
                    let span = i - offset - 10 * MS..i - offset + 10 * MS;
                    let db = level(&target[h][span.clone()], &source[h][span]);

                    ((i - start) as f64 / MS as f64, db)
                })
                .collect();

            fit_decay(&points, (end - start) as f64 / MS as f64)
        });

        for i in start..end {
            let ms = (i - start) as f64 / MS as f64;
            let edge = (i - start).min(end - 1 - i) as f64 / MS as f64;
            let fade = rise(edge / 25.0);
            let position = i as f64 / RATE as f64 / eighth - first.round();
            let control = controls(&pulses, position);

            let shift = |weight| {
                let advance = control.before_ms + weight * (control.after_ms - control.before_ms);

                retime(sub, i, advance * fade) - sub[i] as f64
            };

            let mut pluck = 0.0;
            let mut single = 0.0;

            for (h, d) in decay.iter().enumerate() {
                let old = source[h + 1][i - offset];

                pluck += adjustment(control.gains[h], old);
                single += adjustment(d.gain(ms), old);
            }

            let y = baseline[i] as f64;
            let moved = y + shift(control.step);
            out.pitch[i] = moved as f32;
            out.smooth[i] = (y + shift(control.blend)) as f32;
            out.decay[i] = (y + fade * single) as f32;
            out.pulse[i] = (y + fade * pluck) as f32;
            out.combined[i] = (moved + fade * pluck) as f32;
            out.combined_decay[i] = (moved + fade * single) as f32;
        }

        out.automation.push(Automation {
            note: index,
            start_frame: start,
            end_frame: end,
            pulses,
            decay,
        });
    }

    out.edges = fit_edges(&out.automation[edge_range], reference, &out.combined);
    out.articulated = out.combined.clone();

    apply_edges(
        &out.automation,
        &mut out.articulated,
        out.edges,
        last_in_clip,
    );

    Ok(out)
}

#[derive(Serialize, Deserialize, Copy, Clone, Default)]
pub struct Edges {
    pub attack_ms: usize,
    pub release_lead_ms: usize,
    pub release_end_ms: usize,
}

impl Edges {
    fn attack(&self, ms: f64) -> f64 {
        if self.attack_ms == 0 {
            return 1.0;
        }

        1.0 - rise(ms / 1.5) * (1.0 - rise(ms / self.attack_ms as f64))
    }

    fn release(&self, ms: f64) -> f64 {
        let fade = rise(
            (ms + self.release_lead_ms as f64)
                / (self.release_lead_ms + self.release_end_ms) as f64,
        );

        1.0 - 0.95 * fade * (1.0 - rise((ms - 24.0) / 36.0))
    }
}

// Compare 10 ms energy through the attack and note-off. A floor keeps
// separation leakage in very quiet bins from deciding the fit.
fn edge_error(target: &[f32], audio: &[f32], gain: impl Fn(f64) -> f64) -> f64 {
    let energy = |x: f64| 10.0 * x.max(1e-5).log10();

    target
        .as_chunks::<{ 10 * MS }>()
        .0
        .iter()
        .zip(audio.as_chunks::<{ 10 * MS }>().0)
        .enumerate()
        .map(|(j, (a, b))| {
            let power = b
                .iter()
                .enumerate()
                .map(|(i, &x)| {
                    let ms = (i + j * 10 * MS) as f64 / MS as f64;

                    (x as f64 * gain(ms)).powi(2)
                })
                .sum::<f64>()
                / b.len() as f64;

            (energy(crate::power(a)) - energy(power)).powi(2)
        })
        .sum()
}

fn fit_edges(notes: &[Automation], target: &[f32], audio: &[f32]) -> Edges {
    let mut best = Edges {
        attack_ms: 0,
        release_lead_ms: 20,
        release_end_ms: 10,
    };
    let mut loss = f64::INFINITY;

    for attack_ms in (0..=26).step_by(2) {
        let trial = Edges { attack_ms, ..best };
        let value = notes
            .iter()
            .map(|n| {
                let span = n.start_frame..n.start_frame + 30 * MS;

                edge_error(&target[span.clone()], &audio[span], |ms| trial.attack(ms))
            })
            .sum::<f64>();

        if value < loss {
            loss = value;
            best = trial;
        }
    }

    let releases: Vec<_> = notes
        .windows(2)
        .filter(|pair| pair[1].start_frame >= pair[0].end_frame + 60 * MS)
        .map(|pair| pair[0].end_frame)
        .collect();

    loss = f64::INFINITY;

    for lead in (10..=40).step_by(2) {
        for end in (2..=24).step_by(2) {
            let trial = Edges {
                release_lead_ms: lead,
                release_end_ms: end,
                ..best
            };
            let value = releases
                .iter()
                .map(|&at| {
                    let span = at - 40 * MS..at + 60 * MS;

                    edge_error(&target[span.clone()], &audio[span], |ms| {
                        trial.release(ms - 40.0)
                    })
                })
                .sum::<f64>();

            if value < loss {
                loss = value;
                best = trial;
            }
        }
    }

    best
}

// Preserve connected transitions. Only fade the final tail if the selection
// reaches the end of the clip and there is room to return to unity.
pub(super) fn apply_edges(
    notes: &[Automation],
    audio: &mut [f32],
    edges: Edges,
    last_in_clip: bool,
) {
    for (j, n) in notes.iter().enumerate() {
        if j == 0 || n.start_frame >= notes[j - 1].end_frame + 60 * MS {
            let onset = &mut audio[n.start_frame..n.start_frame + 30 * MS];

            for (i, x) in onset.iter_mut().enumerate() {
                *x *= edges.attack(i as f64 / MS as f64) as f32;
            }
        }

        let at = n.end_frame;
        let next = notes
            .get(j + 1)
            .map_or(audio.len(), |note| note.start_frame);

        if next >= at + 60 * MS && (j + 1 < notes.len() || last_in_clip) {
            for (i, x) in audio[at - 40 * MS..at + 60 * MS].iter_mut().enumerate() {
                *x *= edges.release(i as f64 / MS as f64 - 40.0) as f32;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connected_notes_share_an_edge_and_the_last_tail_can_fade() {
        let note = |index, start, end| Automation {
            note: index,
            start_frame: start,
            end_frame: end,
            pulses: Vec::new(),
            decay: [fit_decay(&[(0.0, 0.0)], 150.0); 2],
        };

        let notes = [
            note(1, 0, 150 * MS),
            note(2, 150 * MS, 300 * MS),
            note(3, 400 * MS, 550 * MS),
        ];

        let edges = Edges {
            attack_ms: 18,
            release_lead_ms: 28,
            release_end_ms: 2,
        };

        for last_in_clip in [true, false] {
            let mut audio = vec![1.0; 620 * MS];

            apply_edges(&notes, &mut audio, edges, last_in_clip);

            assert!(audio[3 * MS] < 0.1);
            assert!(audio[110 * MS..210 * MS].iter().all(|&x| x == 1.0));
            assert!(audio[305 * MS] < 0.1);
            assert!(audio[403 * MS] < 0.1);
            assert_eq!(audio[555 * MS] < 0.1, last_in_clip);
            assert_eq!(audio[615 * MS], 1.0);
        }
    }

    #[test]
    fn supports_one_eighth_with_shared_calibration() {
        let samples: Vec<_> = (0..RATE)
            .map(|i| (((i * 71 + i * i) % 12347) as f32 - 6173.0) / 12347.0)
            .collect();

        let clip = Clip {
            ppq: 480,
            length: 960,
            notes: [0, 480]
                .map(|start| music_clip::Note {
                    pitch: 37,
                    velocity: 100,
                    start,
                    duration: 240,
                })
                .into(),
        };

        let run = |selection, calibration| {
            fit(
                &samples,
                &samples,
                &samples,
                &clip,
                174.0,
                selection,
                calibration,
            )
        };

        assert!(run(1..=1, 1..=2).is_err());

        let result = run(1..=2, 1..=2).unwrap();

        assert_eq!(result.automation.len(), 2);
        assert_eq!(result.automation[0].pulses.len(), 1);
        assert_eq!(result.combined, samples);
    }

    #[test]
    fn decay_recovers_hold_and_sustain() {
        let shape = Decay {
            start_ms: 200.0,
            end_ms: 600.0,
            initial_db: 4.0,
            sustain_db: -3.0,
        };

        let points: Vec<_> = (0..=1000)
            .step_by(25)
            .map(|i| (i as f64, shape.gain(i as f64)))
            .collect();

        let fit = fit_decay(&points, 1000.0);

        assert_eq!(fit.start_ms, shape.start_ms);
        assert_eq!(fit.end_ms, shape.end_ms);
        assert!((fit.gain(350.0) - shape.gain(350.0)).abs() < 1e-8);
    }

    #[test]
    fn decay_cannot_follow_a_rising_level() {
        let fit = fit_decay(&[(0.0, -3.0), (100.0, 3.0)], 100.0);

        assert_eq!(fit.initial_db, 0.0);
        assert_eq!(fit.sustain_db, 0.0);
    }

    #[test]
    fn fractional_delay_reads_both_directions() {
        let samples = [0.0, 1.0, 2.0, 3.0, 4.0];

        assert_eq!(retime(&samples, 2, 0.5 / MS as f64), 2.5);
        assert_eq!(retime(&samples, 2, -0.5 / MS as f64), 1.5);
    }

    #[test]
    fn note_edges_return_to_the_unedited_signal() {
        let edges = Edges {
            attack_ms: 18,
            release_lead_ms: 28,
            release_end_ms: 2,
        };

        assert_eq!(edges.attack(0.0), 1.0);
        assert!(edges.attack(3.0) < 0.1);
        assert_eq!(edges.attack(20.0), 1.0);
        assert_eq!(edges.release(-30.0), 1.0);
        assert!(edges.release(5.0) < 0.06);
        assert_eq!(edges.release(60.0), 1.0);
    }
}
