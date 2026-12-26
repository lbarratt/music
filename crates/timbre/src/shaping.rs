//! Offline eighth-note effects for a fixed, aligned mono recording.
//! All control phases are relative to the beginning of the clip.
use super::{NoteReport, RATE, compare, db, envelope, modulation, power};
use modulation::Interior;
use music_clip::Clip;
use serde::Serialize;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, Serialize, serde::Deserialize)]
pub struct Settings {
    pub center_hz: Option<f64>,
    pub q: f64,
    pub sweep_octaves: f64,
    pub cutoff_peak_cycle: f64,
    pub gain_depth_db: f64,
    pub gain_peak_cycle: f64,
    pub gain_rise_cycle: f64,
}

const DRY: Settings = Settings {
    center_hz: None,
    q: 0.707,
    sweep_octaves: 0.0,
    cutoff_peak_cycle: 0.0,
    gain_depth_db: 0.0,
    gain_peak_cycle: 0.0,
    gain_rise_cycle: 0.5,
};

// A continuous reset avoids a gain jump at the cycle boundary.
pub(super) fn ramp(phase: f64, peak: f64, rise: f64) -> f64 {
    let x = (phase - peak).rem_euclid(1.0);

    if x < 1.0 - rise {
        0.5 - x / (1.0 - rise)
    } else {
        0.5 - (1.0 - x) / rise
    }
}

pub(super) fn process(input: &[f32], bpm: f64, p: Settings) -> Vec<f32> {
    process_curves(input, bpm, p.q, |phase| {
        let cutoff = p.center_hz.map(|center| {
            let sweep = ramp(phase, p.cutoff_peak_cycle, 0.05);

            center * (p.sweep_octaves * sweep).exp2()
        });

        let gain = p.gain_depth_db * ramp(phase, p.gain_peak_cycle, p.gain_rise_cycle);

        (cutoff, gain)
    })
}

pub(super) fn process_curves(
    input: &[f32],
    bpm: f64,
    q: f64,
    control: impl Fn(f64) -> (Option<f64>, f64),
) -> Vec<f32> {
    let step = bpm / (30.0 * RATE as f64);
    let mut s1 = 0.0;
    let mut s2 = 0.0;
    let k = 1.0 / q;
    let mut out = Vec::with_capacity(input.len());

    for (i, &sample) in input.iter().enumerate() {
        let phase = i as f64 * step;
        let mut y = f64::from(sample);

        let (cutoff, gain) = control(phase);

        if let Some(hz) = cutoff {
            // Two-integrator state-variable low-pass, trapezoidal integration.
            let g = (PI * hz / RATE as f64).tan();
            let band = (s1 + g * (y - s2)) / (1.0 + g * (g + k));
            let low = s2 + g * band;

            s1 = 2.0 * band - s1;
            s2 = 2.0 * low - s2;
            y = low;
        }

        if gain != 0.0 {
            y *= 10.0_f64.powf(gain / 20.0);
        }

        out.push(y as f32);
    }

    out
}

#[derive(Debug, Serialize)]
pub struct Errors {
    pub level_motion_db: f64,
    pub ratio_motion_db: f64,
    pub ratio_bias_db: f64,
    pub loss: f64,
}

// Return within-note variation of the error and squared mean offset separately.
fn moments(a: &[f64], b: &[f64]) -> (f64, f64) {
    let n = a.len() as f64;
    let mut sum = 0.0;
    let mut squares = 0.0;

    for (x, y) in a.iter().zip(b) {
        let error = x - y;
        sum += error;
        squares += error * error;
    }

    let bias = (sum / n).powi(2);

    ((squares / n - bias).max(0.0), bias)
}

pub(super) fn errors(target: &[Interior], result: &[Interior]) -> Option<Errors> {
    if target.is_empty() || target.len() != result.len() {
        return None;
    }

    let n = target.len() as f64;
    let mut level = 0.0;
    let mut ratios = 0.0;
    let mut bias = 0.0;

    for (a, b) in target.iter().zip(result) {
        level += moments(&a.levels, &b.levels).0 / n;

        for (left, right) in a.ratios.iter().zip(&b.ratios) {
            if left.is_empty() || left.len() != right.len() {
                return None;
            }

            let (motion, offset) = moments(left, right);
            ratios += motion / (2.0 * n);
            bias += offset / (2.0 * n);
        }
    }

    Some(Errors {
        level_motion_db: level.sqrt(),
        ratio_motion_db: ratios.sqrt(),
        ratio_bias_db: bias.sqrt(),
        loss: level + ratios / 9.0 + bias / 36.0,
    })
}

pub(super) fn features(samples: &[f32], notes: &[NoteReport], bpm: f64) -> Vec<Interior> {
    modulation::interiors(samples, &envelope(samples, 1.0), notes, bpm)
}

struct Training<'a> {
    input: &'a [f32],
    notes: &'a [NoteReport],
    target: Vec<Interior>,
    bpm: f64,
}

impl Training<'_> {
    fn loss(&self, settings: Settings) -> f64 {
        let audio = process(self.input, self.bpm, settings);
        let measured = features(&audio, self.notes, self.bpm);

        errors(&self.target, &measured).map_or(f64::INFINITY, |e| e.loss)
    }

    fn search(&self, seeds: Vec<Settings>, axes: &[Axis]) -> Settings {
        let mut ranked: Vec<_> = seeds.into_iter().map(|s| (self.loss(s), s)).collect();
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));

        // Refine several starting points to allow interactions between
        // resonance, cutoff, depth and the two independent phases.
        ranked.truncate(3);

        for (score, best) in &mut ranked {
            for scale in [1.0, 0.5, 0.25, 0.125, 0.0625] {
                for _ in 0..3 {
                    let previous = *score;

                    for axis in axes {
                        let origin = *best;

                        for step in [-scale, scale] {
                            let trial = axis.move_by(origin, step);
                            let loss = self.loss(trial);

                            if loss < *score {
                                *score = loss;
                                *best = trial;
                            }
                        }
                    }

                    if *score == previous {
                        break;
                    }
                }
            }
        }

        ranked
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
            .1
    }
}

#[derive(Clone, Copy)]
enum Axis {
    Cutoff,
    Q,
    Sweep,
    FilterPeak,
    Depth,
    GainPeak,
    Rise,
}

impl Axis {
    fn move_by(self, mut p: Settings, step: f64) -> Settings {
        match self {
            Self::Cutoff => {
                p.center_hz = p
                    .center_hz
                    .map(|hz| (hz * (0.2 * step).exp2()).clamp(50.0, 400.0))
            }
            Self::Q => p.q = (p.q + 0.15 * step).clamp(0.4, 1.6),
            Self::Sweep => p.sweep_octaves = (p.sweep_octaves + 0.25 * step).clamp(0.0, 2.5),
            Self::FilterPeak => {
                p.cutoff_peak_cycle = (p.cutoff_peak_cycle + 0.1 * step).rem_euclid(1.0)
            }
            Self::Depth => p.gain_depth_db = (p.gain_depth_db + 0.75 * step).clamp(0.0, 8.0),
            Self::GainPeak => p.gain_peak_cycle = (p.gain_peak_cycle + 0.1 * step).rem_euclid(1.0),
            Self::Rise => p.gain_rise_cycle = (p.gain_rise_cycle + 0.2 * step).clamp(0.05, 0.95),
        }

        p
    }
}

fn gain_seeds(base: Settings) -> Vec<Settings> {
    let mut seeds = vec![base];

    for i in 0..8 {
        for rise in [0.05, 0.5, 0.95] {
            seeds.push(Settings {
                gain_depth_db: 1.5,
                gain_peak_cycle: i as f64 / 8.0,
                gain_rise_cycle: rise,
                ..base
            });
        }
    }

    seeds
}

#[derive(Serialize)]
pub struct Candidate {
    pub name: &'static str,
    pub settings: Settings,
    pub training: Errors,
    pub validation: Option<Errors>,
    pub makeup_db: f64,
    #[serde(skip)]
    pub audio: Vec<f32>,
}

/// Optionally reserve a second phrase starting at a beat boundary for validation.
/// Only complete notes on either side contribute.
/// Match global RMS after fitting, keeping a common level for audition.
pub fn optimise(
    reference: &[f32],
    input: &[f32],
    clip: &Clip,
    bpm: f64,
    split_beat: Option<f64>,
) -> Result<Vec<Candidate>, &'static str> {
    use Axis::*;

    let report = compare(reference, input, clip, bpm)?;
    let split = split_beat.map_or(report.frames, |beat| {
        (beat * RATE as f64 * 60.0 / bpm).round() as usize
    });

    if split == 0 || (split_beat.is_some() && split >= report.frames) {
        return Err("Expected a split inside the passage");
    }

    let reference = &reference[..report.frames];
    let input = &input[..report.frames];
    let train = &report.notes[..report.notes.partition_point(|note| note.end_frame <= split)];
    let test = &report.notes[report
        .notes
        .partition_point(|note| note.start_frame < split)..];

    let training = Training {
        input: &input[..split],
        notes: train,
        target: features(&reference[..split], train, bpm),
        bpm,
    };

    let validation = features(reference, test, bpm);

    if training.target.len() < 2 || (split_beat.is_some() && validation.len() < 2) {
        return Err("Need at least two sustained notes in each partition");
    }

    if errors(&training.target, &features(training.input, train, bpm)).is_none() {
        return Err("Both signals must have measurable first, second and third harmonics");
    }

    let mut tones = Vec::new();

    for hz in [65.0, 90.0, 120.0, 160.0, 210.0] {
        for q in [0.5, 0.7, 1.0, 1.3] {
            tones.push(Settings {
                center_hz: Some(hz),
                q,
                ..DRY
            });
        }
    }

    let tone = training.search(tones, &[Cutoff, Q]);
    let volume = training.search(gain_seeds(DRY), &[Depth, GainPeak, Rise]);
    let mut filters = vec![tone];

    for i in 0..8 {
        for sweep in [0.5, 1.0, 1.5] {
            filters.push(Settings {
                sweep_octaves: sweep,
                cutoff_peak_cycle: i as f64 / 8.0,
                ..tone
            });
        }
    }

    let filter = training.search(filters, &[Sweep, FilterPeak, Cutoff, Q]);
    let mut seeds = gain_seeds(filter);
    seeds.extend(gain_seeds(Settings {
        sweep_octaves: 0.9,
        ..filter
    }));

    let both = training.search(
        seeds,
        &[Depth, GainPeak, Rise, Sweep, FilterPeak, Cutoff, Q],
    );
    let mut results = Vec::new();

    for (name, settings) in [
        ("B", DRY),
        ("Static", tone),
        ("Volume", volume),
        ("Filter", filter),
        ("Combined", both),
    ] {
        let mut audio = process(input, bpm, settings);
        let evaluate = |target: &[Interior], notes| {
            errors(target, &features(&audio, notes, bpm)).ok_or("Missing harmonic features")
        };

        let training = evaluate(&training.target, train)?;
        let validation = split_beat
            .map(|_| evaluate(&validation, test))
            .transpose()?;
        let makeup_db = db(power(reference)) - db(power(&audio));
        let gain = 10.0_f64.powf(makeup_db / 20.0) as f32;

        for x in &mut audio {
            *x *= gain;
        }

        results.push(Candidate {
            name,
            settings,
            training,
            validation,
            makeup_db,
            audio,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_peak_trough_and_wrap_follow_the_grid() {
        for rise in [0.05, 0.5, 0.95] {
            let peak = 0.18;

            assert!((ramp(peak, peak, rise) - 0.5).abs() < 1e-12);
            assert!((ramp(peak - rise, peak, rise) + 0.5).abs() < 1e-12);
            assert!((ramp(0.1, peak, rise) - ramp(8.1, peak, rise)).abs() < 1e-12);
        }
    }

    #[test]
    fn bypass_preserves_samples_and_filter_is_causal() {
        let mut input = vec![0.0; 8192];
        input[240] = 0.5;

        assert_eq!(process(&input, 174.0, DRY), input);

        let filtered = process(
            &input,
            174.0,
            Settings {
                center_hz: Some(100.0),
                sweep_octaves: 1.5,
                gain_depth_db: 3.0,
                ..DRY
            },
        );

        assert_eq!(input.len(), filtered.len());
        assert!(filtered[..240].iter().all(|x| *x == 0.0));
        assert!(filtered[240] > 0.0);
        assert!(filtered.iter().all(|x| x.is_finite() && x.abs() < 1.0));
    }

    #[test]
    fn motion_error_separates_constant_offsets_from_timing() {
        let a = [0.0, 1.0, 2.0, 1.0];

        assert_eq!(moments(&a, &[3.0, 4.0, 5.0, 4.0]), (0.0, 9.0));
        assert_eq!(moments(&a, &[2.0, 1.0, 0.0, 1.0]), (2.0, 0.0));
    }
}
