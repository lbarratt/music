//! Learn two periodic automation curves on a fixed recording. The filter,
//! grid, note timing and resonance stay identical to the supplied baseline.
use super::modulation::Interior;
use super::shaping::{Errors, Settings, errors, features, process, process_curves, ramp};
use super::{MS, NoteReport, RATE, compare, db, envelope, power};
use music_clip::Clip;
use serde::Serialize;
use std::collections::BTreeMap;

// Uniform periodic Catmull-Rom interpolation keeps the slope continuous
// through the loop boundary. A cutoff unit is one sixth of an octave.
fn spline(knots: &[f64], phase: f64) -> f64 {
    let n = knots.len();
    let x = phase.rem_euclid(1.0) * n as f64;
    let i = x.floor() as usize;
    let t = x.fract();
    let [a, b, c, d] = [n - 1, 0, 1, 2].map(|j| knots[(i + j) % n]);

    b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
}

#[derive(Clone, Serialize)]
pub struct Curves {
    pub cutoff_hz: Vec<f64>,
    pub gain_db: Vec<f64>,
}

fn controls(knots: &[f64], phase: f64) -> (Option<f64>, f64) {
    let (cutoff, gain) = knots.split_at(knots.len() / 2);
    let hz = 100.0 * (spline(cutoff, phase) / 6.0).exp2();

    (
        Some(hz.clamp(40.0, 240.0)),
        spline(gain, phase).clamp(-5.0, 5.0),
    )
}

fn initial(p: Settings, count: usize) -> Vec<f64> {
    let mut v = vec![0.0; 2 * count];

    for i in 0..count {
        let phase = i as f64 / count as f64;
        let depth = p.sweep_octaves * ramp(phase, p.cutoff_peak_cycle, 0.05);
        v[i] = 6.0 * ((p.center_hz.unwrap() / 100.0).log2() + depth);
        v[i + count] = p.gain_depth_db * ramp(phase, p.gain_peak_cycle, p.gain_rise_cycle);
    }

    v
}

// Squared residuals reproduce the original shaping loss, including
// equal weighting of notes with different durations.
fn residuals(target: &[Interior], measured: &[Interior]) -> Option<Vec<f64>> {
    if target.is_empty() || target.len() != measured.len() {
        return None;
    }

    let mut out = Vec::new();
    let n = target.len() as f64;

    for (a, b) in target.iter().zip(measured) {
        for (i, (x, y)) in std::iter::once((&a.levels, &b.levels))
            .chain(a.ratios.iter().zip(&b.ratios))
            .enumerate()
        {
            if x.is_empty() || y.len() != x.len() {
                return None;
            }

            let m = x.len() as f64;
            let mean = (y.iter().sum::<f64>() - x.iter().sum::<f64>()) / m;
            let weight = if i == 0 { 1.0 } else { 18.0 };
            let norm = (n * m * weight).sqrt();

            out.extend(x.iter().zip(y).map(|(x, y)| (y - x - mean) / norm));

            if i != 0 {
                out.push(mean / (72.0 * n).sqrt());
            }
        }
    }

    Some(out)
}

fn cost(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum()
}

// Solve a damped local least-squares problem by cycling through the
// columns of the numerical Jacobian and updating the residual in place.
fn direction(mut r: Vec<f64>, jacobian: &[Vec<f64>]) -> Vec<f64> {
    let mut step = vec![0.0; jacobian.len()];
    let ridge = 0.0005;

    for _ in 0..32 {
        for (column, delta) in jacobian.iter().zip(&mut step) {
            let gradient = column.iter().zip(&r).map(|(v, e)| v * e).sum::<f64>();
            let change = -(gradient + ridge * *delta) / (cost(column) + ridge);
            *delta += change;

            for (e, v) in r.iter_mut().zip(column) {
                *e += change * v;
            }
        }
    }

    step
}

fn refine(mut knots: Vec<f64>, evaluate: impl Fn(&[f64]) -> Option<Vec<f64>>) -> Option<Vec<f64>> {
    let mut r = evaluate(&knots)?;

    for _ in 0..7 {
        let mut columns = Vec::new();

        for i in 0..knots.len() {
            let mut trial = knots.clone();
            trial[i] += 0.01;
            let next = evaluate(&trial)?;

            columns.push(next.iter().zip(&r).map(|(a, b)| (a - b) / 0.01).collect());
        }

        let step = direction(r.clone(), &columns);
        let old = cost(&r);

        for scale in [1.0, 0.5, 0.25, 0.125] {
            let trial: Vec<_> = knots
                .iter()
                .zip(&step)
                .map(|(a, b)| a + scale * b)
                .collect();

            if let Some(next) = evaluate(&trial)
                && cost(&next) < old
            {
                r = next;
                knots = trial;

                break;
            }
        }

        if old - cost(&r) < 1e-6 {
            break;
        }
    }

    Some(knots)
}

fn train(
    input: &[f32],
    notes: &[NoteReport],
    target: &[Interior],
    bpm: f64,
    p: Settings,
    count: usize,
) -> Option<Vec<f64>> {
    refine(initial(p, count), |knots| {
        let audio = process_curves(input, bpm, p.q, |phase| controls(knots, phase));
        let mut r = residuals(target, &features(&audio, notes, bpm))?;

        // Penalise excessive curvature so a smoothed measurement cannot
        // reward large, poorly resolved excursions between analysis hops.
        for row in knots.chunks_exact(count) {
            for i in 0..count {
                let bend = row[(i + count - 1) % count] - 2.0 * row[i] + row[(i + 1) % count];
                r.push(0.025 * bend / (count as f64).sqrt());
            }
        }

        Some(r)
    })
}

// Diagnostic only. Estimate one constant trim per pitch on the interior
// of every training note, including notes too short for the pulse fit.
fn trims(reference: &[f32], audio: &[f32], notes: &[NoteReport]) -> BTreeMap<u8, f64> {
    let mut values = BTreeMap::new();

    for note in notes {
        let span = note.start_frame + 55 * MS..note.end_frame - 45 * MS;
        let delta = db(power(&reference[span.clone()])) - db(power(&audio[span]));
        let entry = values.entry(note.pitch).or_insert((0.0, 0.0));
        entry.0 += delta;
        entry.1 += 1.0;
    }

    values
        .into_iter()
        .map(|(key, (sum, n))| (key, (sum / n).clamp(-6.0, 6.0)))
        .collect()
}

pub(super) fn apply_trims(audio: &mut [f32], notes: &[NoteReport], gains: &BTreeMap<u8, f64>) {
    let mut previous = 0.0;

    for (i, note) in notes.iter().enumerate() {
        let end = notes
            .get(i + 1)
            .map_or(audio.len(), |next| next.start_frame);
        let gain = gains.get(&note.pitch).copied().unwrap_or(0.0);

        for (frame, sample) in audio[note.start_frame..end].iter_mut().enumerate() {
            let t = (frame as f64 / (8 * MS) as f64).min(1.0);
            *sample *= 10.0_f64.powf((previous + (gain - previous) * t) / 20.0) as f32;
        }

        previous = gain;
    }
}

// The motion objective removes note means. Report those errors separately,
// fixing the level calibration on the training partition alone.
fn note_level_error(reference: &[f64], output: &[f64], notes: &[NoteReport]) -> f64 {
    let mut total = 0.0;

    for note in notes {
        let first = (note.start_frame + 15 * MS).div_ceil(10 * MS);
        let last = (note.end_frame - 85 * MS) / (10 * MS);
        let mut delta = 0.0;

        for i in first..=last {
            delta += db(reference[i].powi(2)) - db(output[i].powi(2));
        }

        total += delta.abs() / (last - first + 1) as f64;
    }

    total / notes.len() as f64
}

#[derive(Serialize)]
pub struct Take {
    pub name: String,
    pub curves: Option<Curves>,
    pub pitch_trim_db: BTreeMap<u8, f64>,
    pub makeup_db: f64,
    pub training: Errors,
    pub validation: Option<Errors>,
    pub training_note_level_mae_db: f64,
    pub validation_note_level_mae_db: Option<f64>,
    #[serde(skip)]
    pub audio: Vec<f32>,
}

/// Initialise from the saved combined fit for the same partition. A split
/// reserves complete later notes for validation. No pitch trims are learned
/// from those notes, and unseen pitches receive unity gain.
pub fn optimise(
    reference: &[f32],
    input: &[f32],
    clip: &Clip,
    bpm: f64,
    split_beat: Option<f64>,
    p: Settings,
) -> Result<Vec<Take>, &'static str> {
    let report = compare(reference, input, clip, bpm)?;
    let split = split_beat.map_or(report.frames, |beat| {
        (beat * 60.0 * RATE as f64 / bpm).round() as usize
    });

    if split == 0
        || split > report.frames
        || !p.center_hz.is_some_and(|hz| (50.0..=400.0).contains(&hz))
        || !(0.4..=1.6).contains(&p.q)
        || !(0.05..=0.95).contains(&p.gain_rise_cycle)
        || !(0.0..=2.5).contains(&p.sweep_octaves)
        || !(0.0..=8.0).contains(&p.gain_depth_db)
        || !p.cutoff_peak_cycle.is_finite()
        || !p.gain_peak_cycle.is_finite()
    {
        return Err("Invalid split or filter baseline");
    }

    let reference = &reference[..report.frames];
    let input = &input[..report.frames];
    let notes = &report.notes;
    let fit = &notes[..notes.partition_point(|n| n.end_frame <= split)];
    let test = &notes[notes.partition_point(|n| n.start_frame < split)..];
    let target = features(reference, fit, bpm);
    let check = features(reference, test, bpm);

    if target.len() < 2 || (split_beat.is_some() && check.len() < 2) {
        return Err("Need two sustained notes per partition");
    }

    let reference_level = envelope(reference, power(&reference[..split]));
    let mut takes = Vec::new();

    for (name, count) in [("C", 0), ("Smooth", 6), ("Detail", 12)] {
        let (audio, curves) = if count == 0 {
            (process(input, bpm, p), None)
        } else {
            let knots = train(&input[..split], fit, &target, bpm, p, count)
                .ok_or("Missing harmonics in curve fit")?;

            let curves = Curves {
                cutoff_hz: knots[..count]
                    .iter()
                    .map(|x| 100.0 * (x / 6.0).exp2())
                    .collect(),
                gain_db: knots[count..].to_vec(),
            };

            (
                process_curves(input, bpm, p.q, |phase| controls(&knots, phase)),
                Some(curves),
            )
        };

        for adjusted in [false, true] {
            let mut output = audio.clone();
            let mut gains = BTreeMap::new();

            if adjusted {
                gains = trims(reference, &audio, fit);
                apply_trims(&mut output, notes, &gains);
            }

            let training =
                errors(&target, &features(&output, fit, bpm)).ok_or("Missing training features")?;

            let validation = split_beat
                .map(|_| {
                    errors(&check, &features(&output, test, bpm))
                        .ok_or("Missing validation features")
                })
                .transpose()?;

            let level = envelope(&output, power(&output[..split]));
            let training_note_level_mae_db = note_level_error(&reference_level, &level, fit);

            let validation_note_level_mae_db =
                split_beat.map(|_| note_level_error(&reference_level, &level, test));

            let makeup_db = db(power(reference)) - db(power(&output));
            let gain = 10.0_f64.powf(makeup_db / 20.0) as f32;

            for x in &mut output {
                *x *= gain;
            }

            takes.push(Take {
                name: if adjusted {
                    format!("{name}-trim")
                } else {
                    name.to_owned()
                },
                curves: curves.clone(),
                pitch_trim_db: gains,
                makeup_db,
                training,
                validation,
                training_note_level_mae_db,
                validation_note_level_mae_db,
                audio: output,
            });
        }
    }

    Ok(takes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spline_interpolates_knots_and_loops_with_a_continuous_slope() {
        let k = [0.5, 1.2, -0.5, -0.1, 1.4, 0.3];

        for (i, expected) in k.iter().enumerate() {
            let phase = i as f64 / k.len() as f64;

            assert!((spline(&k, phase + 1.0) - expected).abs() < 1e-10);
        }

        let h = 1e-6;
        let left = (spline(&k, 1.0) - spline(&k, 1.0 - h)) / h;
        let right = (spline(&k, h) - spline(&k, 0.0)) / h;

        assert!((left - right).abs() < 1e-3);
    }

    #[test]
    fn refinement_solves_coupled_controls() {
        let result = refine(vec![1.0, 1.0], |v| {
            Some(vec![v[0] - v[1] + 2.0, v[0] + v[1] - 1.0])
        })
        .unwrap();

        assert!((result[0] + 0.5).abs() < 1e-6);
        assert!((result[1] - 1.5).abs() < 1e-6);
    }

    #[test]
    fn unseen_pitch_gets_unity_after_the_ramp() {
        let note = NoteReport {
            pitch: 37,
            start_frame: 0,
            end_frame: 160 * MS,
            reference_bands: [0.0; 5],
            patch_bands: [0.0; 5],
            distance: 0.0,
            reference_release_db: None,
            patch_release_db: None,
        };

        let mut audio = vec![0.25; note.end_frame];
        apply_trims(&mut audio, &[note], &BTreeMap::from([(31, 4.0)]));

        assert!(audio.iter().all(|x| *x == 0.25));
    }
}
