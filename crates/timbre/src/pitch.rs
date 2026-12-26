//! Compare apparent pitch motion across bands on two groups of repeated notes.
//! Phase rotation can arise from filtering, beating or a real pitch bend.
use super::{MS, RATE, TAU, hann};
use music_clip::Clip;
use rustfft::num_complex::Complex64;
use serde::Serialize;

#[derive(Serialize)]
pub struct Motion {
    pub note: usize,
    pub start_seconds: f64,
    pub end_seconds: f64,
    /// Cosine and sine components of apparent frequency modulation, divided
    /// by harmonic number. Magnitudes are peak deviations, never MIDI bends.
    pub coefficients_hz: [[f64; 2]; 3],
    pub peak_hz: [f64; 3],
    pub minimum_level_db: [f64; 3],
}

#[derive(Serialize)]
pub struct Prediction {
    pub note: usize,
    pub shared: f64,
    pub low_only: f64,
}

#[derive(Serialize)]
pub struct ResultSet {
    pub nominal_hz: f64,
    pub modulation_hz: f64,
    pub window_ms: usize,
    pub notes: Vec<Motion>,
    pub per_note_rmse_hz: Vec<Prediction>,
    pub no_motion: f64,
    pub shared: f64,
    pub low_only: f64,
    pub low_fixed: f64,
    pub low_depth_only: f64,
}

// Orthogonalise against a constant, a linear phase drift and twice the
// target rate. Retain just the pair at the eighth-note rate.
fn projection(t: &[f64], rate: f64) -> Option<[Vec<f64>; 2]> {
    let mut basis: Vec<Vec<f64>> = Vec::new();
    let mut combination = Vec::new();

    for column in 0..6 {
        let mut v: Vec<_> = t
            .iter()
            .map(|&time| {
                let phase = TAU * rate * time;

                match column {
                    0 => 1.0,
                    1 => time - t[0],
                    2 => (2.0 * phase).cos(),
                    3 => (2.0 * phase).sin(),
                    4 => phase.cos(),
                    _ => phase.sin(),
                }
            })
            .collect();

        for (index, q) in basis.iter().enumerate() {
            let dot: f64 = v.iter().zip(q).map(|(x, y)| x * y).sum();

            if index == 4 {
                combination.push(dot);
            }

            for (x, y) in v.iter_mut().zip(q) {
                *x -= dot * y;
            }
        }

        let scale = v.iter().map(|x| x * x).sum::<f64>().sqrt();

        if scale < 1e-8 {
            return None;
        }

        if column >= 4 {
            combination.push(scale);
        }

        basis.push(v.into_iter().map(|x| x / scale).collect());
    }

    let mut sin = basis.pop()?;
    let mut cos = basis.pop()?;

    for (x, y) in cos.iter_mut().zip(&mut sin) {
        *y /= combination[2];
        *x = (*x - combination[1] * *y) / combination[0];
    }

    Some([cos, sin])
}

fn fit(
    samples: &[f32],
    centers: &[usize],
    rate: f64,
    f0: f64,
    size: usize,
) -> Option<([[f64; 2]; 3], [f64; 3])> {
    let t: Vec<_> = centers.iter().map(|&i| i as f64 / RATE as f64).collect();
    let [cos, sin] = projection(&t, rate)?;
    let weights = hann(size * 2 + 1);
    let norm = 2.0 / weights.iter().sum::<f64>();
    let mut result = [[0.0; 2]; 3];
    let mut levels = [0.0; 3];

    for h in 1..=3 {
        let k = h as f64;
        let omega = TAU * f0 * k;

        let kernel: Vec<_> = weights
            .iter()
            .enumerate()
            .map(|(j, w)| {
                Complex64::from_polar(w * norm, -omega * (j as f64 - size as f64) / RATE as f64)
            })
            .collect();

        let mut previous = Complex64::default();
        let mut angle = 0.0;
        let mut min_level = f64::INFINITY;

        for (j, &center) in centers.iter().enumerate() {
            let frame = &samples[center - size..=center + size];

            let local: Complex64 = frame
                .iter()
                .zip(&kernel)
                .map(|(&x, weight)| f64::from(x) * weight)
                .sum();

            let z = local * Complex64::from_polar(1.0, -omega * t[j]);
            min_level = min_level.min(z.norm());

            if j > 0 {
                angle += (z * previous.conj()).arg();
            }

            previous = z;
            // Differentiate the fitted phase analytically, converting to Hz.
            result[h - 1][0] += angle * sin[j] * rate / k;
            result[h - 1][1] -= angle * cos[j] * rate / k;
        }

        if min_level < 1e-8 {
            return None;
        }

        levels[h - 1] = 20.0 * min_level.log10();
    }

    Some((result, levels))
}

type Bands = [Complex64; 3];

fn mse(actual: Bands, predicted: Bands) -> f64 {
    actual
        .iter()
        .zip(predicted)
        .map(|(a, b)| (a - b).norm_sqr())
        .sum::<f64>()
        / 6.0
}

fn low(z: Complex64) -> Bands {
    [z, Complex64::default(), Complex64::default()]
}

fn predict(notes: &[Motion]) -> (Vec<Prediction>, [f64; 5]) {
    let data: Vec<_> = notes
        .iter()
        .map(|n| n.coefficients_hz.map(|[a, b]| Complex64::new(a, b)))
        .collect();
    let mut errors = [0.0; 5];
    let mut per_note = Vec::new();

    for (i, &observed) in data.iter().enumerate() {
        let mut same = [Complex64::default(); 3];
        let mut pooled = Complex64::default();

        for (j, example) in data.iter().enumerate() {
            if j == i {
                continue;
            }

            pooled += example[0] / 5.0;

            if i / 3 == j / 3 {
                for k in 0..3 {
                    same[k] += example[k] / 2.0;
                }
            }
        }

        let axis = Complex64::from_polar(1.0, pooled.arg());
        let depth = (same[0] * axis.conj()).re.max(0.0);
        let common = [same.iter().sum::<Complex64>() / 3.0; 3];

        let losses = [
            mse(observed, [Complex64::default(); 3]),
            mse(observed, common),
            mse(observed, low(same[0])),
            mse(observed, low(pooled)),
            mse(observed, low(axis * depth)),
        ];

        for (error, loss) in errors.iter_mut().zip(losses) {
            *error += loss / data.len() as f64;
        }

        per_note.push(Prediction {
            note: notes[i].note,
            shared: losses[1].sqrt(),
            low_only: losses[2].sqrt(),
        });
    }

    (per_note, errors.map(f64::sqrt))
}

/// Mono 48 kHz input aligned to the MIDI origin. The two triples are in
/// chronological order. Each prediction excludes the note being evaluated.
pub fn analyse(
    samples: &[f32],
    clip: &Clip,
    bpm: f64,
    pitch: u8,
    window_ms: usize,
) -> Result<ResultSet, &'static str> {
    if clip.ppq == 0
        || !(20.0..=300.0).contains(&bpm)
        || !(64..=128).contains(&window_ms)
        || samples.iter().any(|x| !x.is_finite())
    {
        return Err("Expected finite audio, metrical MIDI, 20–300 BPM and a 64–128 ms window");
    }

    let f0 = 440.0 * 2.0_f64.powf((f64::from(pitch) - 69.0) / 12.0);

    if !(35.0..=100.0).contains(&f0) {
        return Err("Expected a bass note between 35 and 100 Hz");
    }

    let rate = bpm / 30.0;
    let frame =
        |tick: u32| (tick as f64 * RATE as f64 * 60.0 / bpm / clip.ppq as f64).round() as usize;
    let mut notes = Vec::new();

    for (index, n) in clip
        .notes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.pitch == pitch)
    {
        let start = frame(n.start);
        let end = frame(n.start.checked_add(n.duration).ok_or("Invalid note end")?);

        if end > samples.len() || end - start < 128 * MS + (RATE as f64 / rate).ceil() as usize {
            return Err("Need a complete interior cycle and 64 ms margins");
        }

        let centers: Vec<_> = (start + 64 * MS..end - 64 * MS).step_by(2 * MS).collect();

        let (coefficients_hz, minimum_level_db) =
            fit(samples, &centers, rate, f0, window_ms * MS / 2)
                .ok_or("Cannot estimate phase on silent or degenerate windows")?;

        notes.push(Motion {
            note: index + 1,
            start_seconds: start as f64 / RATE as f64,
            end_seconds: end as f64 / RATE as f64,
            coefficients_hz,
            peak_hz: coefficients_hz.map(|[a, b]| a.hypot(b)),
            minimum_level_db,
        });
    }

    if notes.len() != 6 {
        return Err("Expected two groups of three notes at this pitch");
    }

    let (per_note_rmse_hz, [no_motion, shared, low_only, low_fixed, low_depth_only]) =
        predict(&notes);

    Ok(ResultSet {
        nominal_hz: f0,
        modulation_hz: rate,
        window_ms,
        notes,
        per_note_rmse_hz,
        no_motion,
        shared,
        low_only,
        low_fixed,
        low_depth_only,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_separates_drift_and_twice_the_pulse_rate() {
        let t: Vec<_> = (0..118).map(|j| 2.68 + j as f64 * 0.002).collect();
        let [cos, sin] = projection(&t, 5.8).unwrap();

        let trace: Vec<_> = t
            .iter()
            .map(|x| {
                let phase = TAU * 5.8 * x;

                1.2 * phase.cos() - 0.7 * phase.sin() + 2.3 * x + (2.0 * phase).cos()
            })
            .collect();

        let dot = |v: &[f64]| v.iter().zip(&trace).map(|(x, y)| x * y).sum::<f64>();

        assert!((dot(&cos) - 1.2).abs() < 1e-10);
        assert!((dot(&sin) + 0.7).abs() < 1e-10);
    }

    fn examples(shared: bool) -> Vec<Motion> {
        (0..6)
            .map(|i| {
                let x = if i < 3 { 1.0 } else { 2.0 };

                Motion {
                    note: i + 1,
                    start_seconds: 0.0,
                    end_seconds: 1.0,
                    coefficients_hz: if shared {
                        [[x, 0.0]; 3]
                    } else {
                        [[x, 0.0], [0.0; 2], [0.0; 2]]
                    },
                    peak_hz: [0.0; 3],
                    minimum_level_db: [0.0; 3],
                }
            })
            .collect()
    }

    #[test]
    fn distinguishes_common_and_low_only_depth_changes() {
        let (_, a) = predict(&examples(true));
        let (_, b) = predict(&examples(false));

        assert_eq!(a[1], 0.0);
        assert!(a[2] > 0.0);
        assert!(b[1] > 0.0);
        assert_eq!(b[2], 0.0);
        assert!(b[3] > 0.0);
        assert_eq!(b[4], 0.0);
    }

    #[test]
    fn a_held_out_outlier_cannot_predict_itself() {
        let mut rows = examples(false);
        rows[0].coefficients_hz[0][0] = 7.0;
        let (per_note, _) = predict(&rows);

        assert!((per_note[0].low_only - 6.0_f64.sqrt()).abs() < 1e-10);
    }
}
