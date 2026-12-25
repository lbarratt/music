//! Pulse measurements on the interior of sustained notes.
//! Fit in dB with a separate offset and linear decay per note.
use super::{MS, NoteReport, RATE, Spectrum, TAU, db, median};
use rustfft::num_complex::Complex64;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Pulse {
    pub frequency_hz: f64,
    pub notes: Vec<NotePulse>,
    pub median_depth_db: Option<f64>,
    pub grid_depth_db: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct NotePulse {
    /// One-based position within the original MIDI clip.
    pub note: usize,
    /// Peak to trough of the fitted sinusoid in the level or harmonic ratio.
    pub depth_db: f64,
    /// Peak relative to the clip grid, modulo the pulse period.
    pub peak_ms: f64,
}

fn dot(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

// Project both predictors off the constant and ramp. This retains the
// correct amplitude even when a note covers a fractional number of cycles.
fn detrend(x: &mut [f64]) {
    let n = x.len() as f64;
    let mean = x.iter().sum::<f64>() / n;
    let offset = |i: usize| i as f64 - (n - 1.0) / 2.0;

    let slope = x
        .iter()
        .enumerate()
        .map(|(i, v)| offset(i) * v)
        .sum::<f64>()
        * 12.0
        / (n * (n * n - 1.0));

    for (i, value) in x.iter_mut().enumerate() {
        *value -= mean + slope * offset(i);
    }
}

fn fit(levels: &[f64], start: f64, hz: f64) -> Option<Complex64> {
    if levels.len() < 8 || hz >= 50.0 {
        return None;
    }

    let (mut sin, mut cos): (Vec<_>, Vec<_>) = (0..levels.len())
        .map(|i| (TAU * hz * (start + i as f64 * 0.01)).sin_cos())
        .unzip();

    detrend(&mut sin);
    detrend(&mut cos);

    let ss = dot(&sin, &sin);
    let cc = dot(&cos, &cos);
    let cs = dot(&cos, &sin);
    let det = ss * cc - cs * cs;

    if det <= 1e-9 {
        return None;
    }

    let a = dot(&cos, levels);
    let b = dot(&sin, levels);

    Some(Complex64::new(a * ss - b * cs, b * cc - a * cs) / det)
}

#[derive(Debug, Serialize)]
pub struct Modulation {
    pub level: Vec<Pulse>,
    pub second_over_first: Vec<Pulse>,
    pub third_over_first: Vec<Pulse>,
}

pub(super) struct Interior {
    note: usize,
    start: f64,
    pub(super) levels: Vec<f64>,
    pub(super) ratios: [Vec<f64>; 2],
}

pub(super) fn measure(
    samples: &[f32],
    envelope: &[f64],
    notes: &[NoteReport],
    bpm: f64,
) -> Modulation {
    let beat = 60.0 / bpm;
    let interiors = interiors(samples, envelope, notes, bpm);

    Modulation {
        level: pulses(&interiors, beat, |n| &n.levels),
        second_over_first: pulses(&interiors, beat, |n| &n.ratios[0]),
        third_over_first: pulses(&interiors, beat, |n| &n.ratios[1]),
    }
}

pub(super) fn interiors(
    samples: &[f32],
    envelope: &[f64],
    notes: &[NoteReport],
    bpm: f64,
) -> Vec<Interior> {
    let beat = 60.0 / bpm;
    let mut fft = Spectrum::new(100 * MS, 16384);
    let mut interiors = Vec::new();

    for (i, note) in notes.iter().enumerate() {
        // Centres are at 40 + 10*i ms. Trim 80 ms at both ends.
        if ((note.end_frame - note.start_frame) as f64) < (beat + 0.16) * RATE as f64 {
            continue;
        }

        let first = (note.start_frame + 40 * MS).div_ceil(10 * MS);
        let last = (note.end_frame - 120 * MS) / (10 * MS);
        let levels: Vec<_> = envelope[first..=last].iter().map(|x| db(x * x)).collect();
        let mut ratios = [Vec::new(), Vec::new()];
        let hz = 440.0 * 2.0_f64.powf((f64::from(note.pitch) - 69.0) / 12.0);

        // Do not interpret leakage around a missing partial as modulation.
        if hz > 30.0 && 3.0 * hz + 15.0 < RATE as f64 / 2.0 {
            let mut total = [0.0; 3];

            for frame in first..=last {
                let center = (40 + frame * 10) * MS;
                let window = &samples[center - 50 * MS..center + 50 * MS];
                let mut power = [0.0; 3];

                for (k, energy) in fft.powers(window).enumerate() {
                    let freq = k as f64 * RATE as f64 / 16384.0;

                    if freq > 3.0 * hz + 15.0 {
                        break;
                    }

                    for (j, band) in power.iter_mut().enumerate() {
                        if (freq - (j + 1) as f64 * hz).abs() <= 15.0 {
                            *band += energy;
                            total[j] += energy;
                        }
                    }
                }

                for (j, ratio) in ratios.iter_mut().enumerate() {
                    ratio.push(db(power[j + 1]) - db(power[0]));
                }
            }

            for (j, ratio) in ratios.iter_mut().enumerate() {
                if total[0] <= 1e-12 || total[j + 1] < total[0] * 1e-4 {
                    ratio.clear();
                }
            }
        }

        interiors.push(Interior {
            note: i + 1,
            start: first as f64 * 0.01 + 0.04,
            levels,
            ratios,
        });
    }

    interiors
}

fn pulses(interiors: &[Interior], beat: f64, select: fn(&Interior) -> &[f64]) -> Vec<Pulse> {
    let mut measurements = Vec::new();

    for rate in [1.0, 2.0, 4.0] {
        let hz = rate / beat;
        let mut fitted = Vec::new();
        let mut sum = Complex64::default();

        for interior in interiors {
            if let Some(coefficient) = fit(select(interior), interior.start, hz) {
                sum += coefficient;

                fitted.push(NotePulse {
                    note: interior.note,
                    depth_db: 2.0 * coefficient.norm(),
                    peak_ms: coefficient.arg().rem_euclid(TAU) * 1000.0 / (TAU * hz),
                });
            }
        }

        measurements.push(Pulse {
            frequency_hz: hz,
            median_depth_db: median(fitted.iter().map(|p| p.depth_db)),
            grid_depth_db: (!fitted.is_empty()).then(|| 2.0 * sum.norm() / fitted.len() as f64),
            notes: fitted,
        });
    }

    measurements
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_survives_an_arbitrary_start_and_decay() {
        let levels: Vec<_> = (0..41)
            .map(|i| {
                let t = 0.34 + i as f64 * 0.01;

                -4.0 - 6.0 * t + 1.5 * (TAU * 5.8 * t - 0.7).cos()
            })
            .collect();

        let result = fit(&levels, 0.34, 5.8).unwrap();

        assert!((result.norm() - 1.5).abs() < 1e-9);
        assert!((result.arg() - 0.7).abs() < 1e-9);
    }

    #[test]
    fn a_linear_decay_alone_has_no_pulse() {
        let levels: Vec<_> = (0..41).map(|i| 1.0 - 0.08 * i as f64).collect();

        assert!(fit(&levels, 0.11, 5.8).unwrap().norm() < 1e-9);
    }

    #[test]
    fn opposite_phases_cancel_on_the_grid_but_retain_local_depth() {
        let interiors = [1.0, -1.0].map(|sign| Interior {
            note: if sign > 0.0 { 1 } else { 2 },
            start: 0.0,
            levels: (0..60)
                .map(|i| sign * (TAU * 5.8 * i as f64 * 0.01).cos())
                .collect(),
            ratios: [Vec::new(), Vec::new()],
        });

        let level = pulses(&interiors, 60.0 / 174.0, |n| &n.levels);
        let absent = pulses(&interiors, 60.0 / 174.0, |n| &n.ratios[0]);

        assert!((level[1].median_depth_db.unwrap() - 2.0).abs() < 1e-9);
        assert!(level[1].grid_depth_db.unwrap() < 1e-9);
        assert!(absent[1].grid_depth_db.is_none());
    }
}
