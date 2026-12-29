//! Compare aligned performances. Use voicing for polyphonic native-rate audio.
//! The bass analysis below expects monophonic MIDI at 48 kHz.
//! Inputs start on the same Arrangement beat. No time shifting or retuning.
pub mod attacks;
pub mod curves;
pub mod fit;
pub mod layer;
pub mod modulation;
pub mod pitch;
pub mod search;
pub mod shaping;
pub mod sub;
pub mod voicing;

use music_clip::Clip;
use rustfft::{FftPlanner, num_complex::Complex};
use serde::Serialize;
use std::f64::consts::TAU;

const RATE: usize = 48_000;
const MS: usize = RATE / 1_000;
const BODY: usize = 160 * MS;
const HOP: usize = 20 * MS;

/// Fractions of total power below 1.5, 2.5, 3.5, 6.5 times MIDI f0,
/// and above the last boundary. A silent note has five zeros.
pub type Bands = [f64; 5];

#[derive(Debug, Serialize)]
pub struct Report {
    pub frames: usize,
    pub reference_dbfs: f64,
    pub patch_dbfs: f64,
    pub gain_to_match_db: f64,
    pub harmonic_distance: f64,
    pub reference_bands: Bands,
    pub patch_bands: Bands,
    pub spectra: Vec<Scale>,
    pub envelope_mae_db: f64,
    pub active_envelope_mae_db: f64,
    pub envelope_lag_ms: Option<i32>,
    pub gap_count: usize,
    pub reference_release_db: Option<f64>,
    pub patch_release_db: Option<f64>,
    pub release_mae_db: Option<f64>,
    pub reference_pulses: modulation::Modulation,
    pub patch_pulses: modulation::Modulation,
    pub notes: Vec<NoteReport>,
}

#[derive(Debug, Serialize)]
pub struct Scale {
    pub fft_size: usize,
    pub active_windows: usize,
    pub distance: f64,
}

#[derive(Debug, Serialize)]
pub struct NoteReport {
    pub pitch: u8,
    pub start_frame: usize,
    pub end_frame: usize,
    pub reference_bands: Bands,
    pub patch_bands: Bands,
    pub distance: f64,
    pub reference_release_db: Option<f64>,
    pub patch_release_db: Option<f64>,
}

fn power(samples: &[f32]) -> f64 {
    samples.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>() / samples.len() as f64
}

fn db(power: f64) -> f64 {
    10.0 * power.max(1e-12).log10()
}

fn hann(size: usize) -> Vec<f64> {
    (0..size)
        .map(|i| 0.5 - 0.5 * (TAU * i as f64 / (size - 1) as f64).cos())
        .collect()
}

// Hellinger distance on power distributions. Silence against signal costs one.
fn distance(a: &[f64], b: &[f64]) -> f64 {
    let left = a.iter().sum::<f64>();
    let right = b.iter().sum::<f64>();

    if left == 0.0 || right == 0.0 {
        return f64::from(left != right);
    }

    let sum = a
        .iter()
        .zip(b)
        .map(|(x, y)| ((x / left).sqrt() - (y / right).sqrt()).powi(2))
        .sum::<f64>();

    (0.5 * sum).sqrt()
}

struct Spectrum {
    fft: std::sync::Arc<dyn rustfft::Fft<f64>>,
    window: Vec<f64>,
    buffer: Vec<Complex<f64>>,
    scratch: Vec<Complex<f64>>,
}

impl Spectrum {
    fn new(length: usize, size: usize) -> Self {
        let fft = FftPlanner::new().plan_fft_forward(size);
        let scratch = vec![Complex::default(); fft.get_inplace_scratch_len()];

        Self {
            fft,
            scratch,
            window: hann(length),
            buffer: vec![Complex::default(); size],
        }
    }

    fn powers(&mut self, samples: &[f32]) -> impl Iterator<Item = f64> + '_ {
        self.buffer.fill(Complex::default());

        for ((bin, &sample), &weight) in self.buffer.iter_mut().zip(samples).zip(&self.window) {
            bin.re = f64::from(sample) * weight;
        }

        self.fft
            .process_with_scratch(&mut self.buffer, &mut self.scratch);

        self.buffer[..=self.buffer.len() / 2]
            .iter()
            .map(|z| z.norm_sqr())
    }

    fn bands(&mut self, samples: &[f32], pitch: u8) -> Bands {
        let fundamental = 440.0 * 2.0_f64.powf((f64::from(pitch) - 69.0) / 12.0);
        let step = RATE as f64 / self.buffer.len() as f64 / fundamental;
        let mut sums = [0.0; 5];

        // Include both edges, including the last full window before note-off.
        let span = samples.len() - BODY;
        let intervals = span.div_ceil(HOP);

        for i in 0..=intervals {
            let start = i * span / intervals.max(1);

            for (k, power) in self.powers(&samples[start..start + BODY]).enumerate() {
                let band = [1.5, 2.5, 3.5, 6.5].partition_point(|&limit| limit <= k as f64 * step);
                sums[band] += power;
            }
        }

        let total = sums.iter().sum::<f64>();

        if total == 0.0 {
            return sums;
        }

        sums.map(|v| v / total)
    }
}

fn scale(reference: &[f32], patch: &[f32], size: usize) -> Scale {
    let mut fft = Spectrum::new(size, size);
    let mut frames = Vec::new();
    let mut peak = 0.0_f64;
    let mut a = Vec::new();
    let mut b = Vec::new();

    for (left, right) in reference
        .windows(size)
        .zip(patch.windows(size))
        .step_by(HOP)
    {
        a.clear();
        b.clear();

        a.extend(fft.powers(left));
        b.extend(fft.powers(right));

        let energy = a.iter().sum::<f64>();
        peak = peak.max(energy);

        frames.push((energy, distance(&a, &b)));
    }

    // Use a reference-only gate 20 dB below the peak frame at this scale.
    frames.retain(|(power, _)| *power >= peak * 0.01);

    Scale {
        fft_size: size,
        active_windows: frames.len(),
        distance: frames.iter().map(|(_, d)| d).sum::<f64>() / frames.len() as f64,
    }
}

fn envelope(samples: &[f32], mean_power: f64) -> Vec<f64> {
    let weights = hann(80 * MS);
    let norm = weights.iter().sum::<f64>() * mean_power;

    samples
        .windows(weights.len())
        .step_by(10 * MS)
        .map(|frame| {
            let energy = frame
                .iter()
                .zip(&weights)
                .map(|(&sample, &weight)| f64::from(sample).powi(2) * weight)
                .sum::<f64>();

            (energy / norm).sqrt()
        })
        .collect()
}

// Diagnostic only. Positive lag means the candidate envelope follows the reference.
fn lag(reference: &[f64], patch: &[f64]) -> Option<i32> {
    if reference.len() <= 10 {
        return None;
    }

    let n = reference.len() - 10;
    let left = &reference[5..5 + n];
    let mean = left.iter().sum::<f64>() / n as f64;

    (-5..=5)
        .filter_map(|shift| {
            let start = (5 + shift) as usize;
            let right = &patch[start..start + n];
            let other = right.iter().sum::<f64>() / n as f64;
            let mut covariance = 0.0;
            let mut variance = 0.0;

            for (x, y) in left.iter().zip(right) {
                covariance += (x - mean) * (y - other);
                variance += (y - other).powi(2);
            }

            (variance > 0.0 && covariance > 0.0).then(|| (covariance / variance.sqrt(), shift * 10))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, ms)| ms)
}

fn release(samples: &[f32], off: usize) -> f64 {
    let held = power(&samples[off - 60 * MS..off]);
    let tail = power(&samples[off + 40 * MS..off + 90 * MS]);

    db(tail) - db(held)
}

fn median(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut values: Vec<_> = values.collect();

    if values.is_empty() {
        return None;
    }

    values.sort_by(f64::total_cmp);

    Some((values[(values.len() - 1) / 2] + values[values.len() / 2]) * 0.5)
}

/// Evaluate the complete MIDI span. Extra release audio is ignored. The first
/// band includes all sub-fundamental energy, the last includes noise above H6.
pub fn compare(
    reference: &[f32],
    patch: &[f32],
    clip: &Clip,
    bpm: f64,
) -> Result<Report, &'static str> {
    if clip.ppq == 0 || !bpm.is_finite() || bpm <= 0.0 || clip.notes.is_empty() {
        return Err("Expected metrical MIDI with notes and a positive tempo");
    }

    let frame = |tick: u32| {
        (f64::from(tick) * RATE as f64 * 60.0 / f64::from(clip.ppq) / bpm).round() as usize
    };
    let frames = frame(clip.length);

    if frames < 8192 || frames > reference.len().min(patch.len()) {
        return Err("Both inputs must cover the full clip of at least 8192 frames");
    }

    let reference = &reference[..frames];
    let patch = &patch[..frames];
    let reference_power = power(reference);
    let patch_power = power(patch);

    if !reference_power.is_finite()
        || !patch_power.is_finite()
        || reference_power.min(patch_power) <= 1e-12
    {
        return Err("Silent or non-finite input");
    }

    let mut fft = Spectrum::new(BODY, 16384);
    let mut notes = Vec::new();

    for (index, note) in clip.notes.iter().enumerate() {
        let start_frame = frame(note.start);
        let off = note
            .start
            .checked_add(note.duration)
            .ok_or("Note tick overflow")?;
        let end_frame = frame(off);
        let next = clip.notes.get(index + 1);

        if off > clip.length
            || next.is_some_and(|other| other.start < off)
            || end_frame - start_frame < BODY
            || note.pitch > 127
        {
            return Err("Expected sorted monophonic notes of at least 160 ms within the clip");
        }

        let gap = next.is_some_and(|other| {
            frame(other.start) - end_frame >= 100 * MS && other.start <= clip.length
        });
        let a = fft.bands(&reference[start_frame..end_frame], note.pitch);
        let b = fft.bands(&patch[start_frame..end_frame], note.pitch);

        notes.push(NoteReport {
            pitch: note.pitch,
            start_frame,
            end_frame,
            reference_bands: a,
            patch_bands: b,
            distance: distance(&a, &b),
            reference_release_db: gap.then(|| release(reference, end_frame)),
            patch_release_db: gap.then(|| release(patch, end_frame)),
        });
    }

    let a = envelope(reference, reference_power);
    let b = envelope(patch, patch_power);
    let mut error = 0.0;
    let mut active_error = 0.0;
    let mut active = 0;

    for (left, right) in a.iter().zip(&b) {
        let delta = (db(left * left).max(-40.0) - db(right * right).max(-40.0)).abs();
        error += delta;

        if *left >= 0.1 {
            active_error += delta;
            active += 1;
        }
    }

    if active == 0 {
        return Err("No active envelope frames");
    }

    let count = notes.len() as f64;

    let average = |select: fn(&NoteReport) -> Bands| {
        std::array::from_fn(|i| notes.iter().map(|n| select(n)[i]).sum::<f64>() / count)
    };

    let gaps: Vec<_> = notes
        .iter()
        .filter_map(|n| n.reference_release_db.zip(n.patch_release_db))
        .collect();

    Ok(Report {
        reference_pulses: modulation::measure(reference, &a, &notes, bpm),
        patch_pulses: modulation::measure(patch, &b, &notes, bpm),
        frames,
        reference_dbfs: db(reference_power),
        patch_dbfs: db(patch_power),
        gain_to_match_db: db(reference_power) - db(patch_power),
        harmonic_distance: notes.iter().map(|n| n.distance).sum::<f64>() / count,
        reference_bands: average(|n| n.reference_bands),
        patch_bands: average(|n| n.patch_bands),
        spectra: [2048, 4096, 8192]
            .map(|size| scale(reference, patch, size))
            .into(),
        envelope_mae_db: error / a.len() as f64,
        active_envelope_mae_db: active_error / active as f64,
        envelope_lag_ms: lag(&a, &b),
        gap_count: gaps.len(),
        reference_release_db: median(gaps.iter().map(|(a, _)| *a)),
        patch_release_db: median(gaps.iter().map(|(_, b)| *b)),
        release_mae_db: (!gaps.is_empty())
            .then(|| gaps.iter().map(|(a, b)| (a - b).abs()).sum::<f64>() / gaps.len() as f64),
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_clip::Note;

    fn span() -> Clip {
        Clip {
            ppq: 1000,
            length: 500,
            notes: vec![Note {
                start: 0,
                duration: 200,
                pitch: 31,
                velocity: 100,
            }],
        }
    }

    #[test]
    fn separates_spectral_shape_from_gain_and_polarity() {
        let mut data = vec![0.0; RATE / 2];
        data[1024] = 0.5;
        data[8192] = -0.25;

        let scaled: Vec<_> = data.iter().map(|x| -x * 0.5).collect();
        let result = compare(&data, &scaled, &span(), 60.0).unwrap();

        assert!((result.gain_to_match_db - 6.0206).abs() < 0.001);
        assert!(result.harmonic_distance < 1e-10);
        assert!(result.spectra.iter().all(|s| s.distance < 1e-10));
        assert!(result.envelope_mae_db < 1e-10);
        assert_eq!(result.release_mae_db, None);
    }

    #[test]
    fn distances_cover_disjoint_and_missing_energy() {
        assert_eq!(distance(&[1.0, 0.0], &[0.0, 2.0]), 1.0);
        assert_eq!(distance(&[1.0], &[0.0]), 1.0);
        assert_eq!(distance(&[0.0], &[0.0]), 0.0);
    }

    #[test]
    fn release_uses_note_off_and_excludes_the_final_tail() {
        let mut clip = span();

        clip.notes.push(Note {
            start: 300,
            duration: 200,
            pitch: 29,
            velocity: 100,
        });

        let mut data = vec![0.5; RATE / 2];
        data[200 * MS..300 * MS].fill(0.05);

        let mut patch = data.clone();
        patch[200 * MS..300 * MS].fill(0.005);
        patch.extend([1.0; 1000]);

        let result = compare(&data, &patch, &clip, 60.0).unwrap();

        assert_eq!(result.gap_count, 1);
        assert!((result.reference_release_db.unwrap() + 20.0).abs() < 0.001);
        assert!((result.patch_release_db.unwrap() + 40.0).abs() < 0.001);
        assert!((result.release_mae_db.unwrap() - 20.0).abs() < 0.001);
        assert_eq!(result.harmonic_distance, 0.0);
    }

    #[test]
    fn lag_is_positive_when_the_patch_is_late() {
        let mut a = [0.0; 40];
        let mut b = a;
        a[12] = 1.0;
        b[14] = 1.0;

        assert_eq!(lag(&a, &b), Some(20));
        assert_eq!(lag(&b, &a), Some(-20));
    }

    #[test]
    fn rejects_invalid_inputs_and_short_notes() {
        let data = vec![0.1; RATE / 2];
        let mut clip = span();

        assert!(compare(&data, &[], &clip, 60.0).is_err());
        assert!(compare(&data, &vec![0.0; data.len()], &clip, 60.0).is_err());
        assert!(compare(&data, &data, &clip, f64::NAN).is_err());

        clip.notes[0].duration = 159;

        assert!(compare(&data, &data, &clip, 60.0).is_err());
    }
}
