//! Compare this isolated Operator passage with a known offline bounce.
//! One integer offset for the entire take. Never retime, scale or normalize it.
use music_audio::{read_stereo, write_stereo_f32};
use music_performance::RATE;
use serde::Serialize;
use serde_json::{Value, json};
use std::{io, path::Path};

const CHANNELS: usize = 2;
const WINDOW: usize = 24_000;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Alignment {
    rate: u32,
    frames: usize,
    offset_frames: usize,
    tail_lag_delta_frames: i64,
    reference_rms_dbfs: Option<f64>,
    residual_rms_dbfs: Option<f64>,
    peak_error: f64,
    changed_samples: usize,
    identical: bool,
}

fn onset(samples: &[f32]) -> io::Result<usize> {
    samples
        .as_chunks::<CHANNELS>()
        .0
        .iter()
        .position(|frame| frame.iter().any(|x| x.abs() > 0.0001))
        .ok_or_else(|| io::Error::other("Silent audio"))
}

// Estimate the best local lag using squared error on decimated stereo frames.
// Only the first window sets alignment. The last window independently tests drift.
fn best_lag(raw: &[f32], reference: &[f32], start: usize, estimate: usize) -> usize {
    let mut best = estimate;
    let mut minimum = f64::INFINITY;
    let last = raw.len() / CHANNELS - start - WINDOW;

    for lag in estimate.saturating_sub(64)..=(estimate + 64).min(last) {
        let mut error = 0.0;

        for frame in (start..start + WINDOW).step_by(16) {
            for channel in 0..CHANNELS {
                let index = frame * CHANNELS + channel;
                let delta = raw[index + lag * CHANNELS] as f64 - reference[index] as f64;

                error += delta * delta;
            }
        }

        if error < minimum {
            minimum = error;
            best = lag;
        }
    }

    best
}

fn align(raw: &[f32], reference: &[f32]) -> io::Result<Alignment> {
    let frames = reference.len() / CHANNELS;

    if frames < WINDOW * 2 || raw.len() < reference.len() {
        return Err(io::Error::other("Insufficient audio for the comparison"));
    }

    let estimate = onset(raw)?
        .checked_sub(onset(reference)?)
        .ok_or_else(|| io::Error::other("Capture starts too late or contains earlier audio"))?;

    let offset = best_lag(raw, reference, 0, estimate);

    let aligned = raw
        .get(offset * CHANNELS..offset * CHANNELS + reference.len())
        .ok_or_else(|| io::Error::other("Incomplete capture after alignment"))?;

    let tail = best_lag(raw, reference, frames - WINDOW, offset);
    let mut energy = 0.0;
    let mut residual = 0.0;
    let mut peak = 0.0_f64;
    let mut changed = 0;

    for (a, b) in aligned.iter().zip(reference) {
        let delta = *a as f64 - *b as f64;

        energy += (*b as f64).powi(2);
        residual += delta * delta;
        peak = peak.max(delta.abs());
        changed += usize::from(delta != 0.0);
    }

    let db = |ratio: f64| (ratio > 0.0).then(|| 10.0 * ratio.log10());

    Ok(Alignment {
        rate: RATE,
        frames,
        offset_frames: offset,
        tail_lag_delta_frames: tail as i64 - offset as i64,
        reference_rms_dbfs: db(energy / reference.len() as f64),
        residual_rms_dbfs: db(residual / reference.len() as f64),
        peak_error: peak,
        changed_samples: changed,
        identical: changed == 0,
    })
}

pub fn compare(raw: &Path, reference: &Path, output: Option<&Path>) -> io::Result<Value> {
    let capture = read_stereo(raw, RATE)?;
    let baseline = read_stereo(reference, RATE)?;
    let alignment = align(capture.as_flattened(), baseline.as_flattened())?;
    let mut metrics = serde_json::to_value(&alignment)?;

    metrics["raw"] = json!(raw);
    metrics["reference"] = json!(reference);

    if let Some(path) = output {
        let aligned = &capture[alignment.offset_frames..][..baseline.len()];

        write_stereo_f32(path, RATE, aligned)?;
        metrics["aligned"] = json!(path);
    }

    Ok(metrics)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Numeric test fixtures only. Keep one channel silent to catch mono-only alignment.
    fn fixture() -> Vec<f32> {
        let mut data = vec![0.0; WINDOW * 2 * CHANNELS];

        data[16 * CHANNELS + 1] = 0.5;
        data[(WINDOW + 16) * CHANNELS + 1] = -0.5;

        data
    }

    #[test]
    fn aligns_stereo_without_counting_padding() {
        let reference = fixture();
        let mut raw = vec![0.0; 213 * CHANNELS];

        raw.extend_from_slice(&reference);
        raw.extend([0.0; 64]);

        let metrics = serde_json::to_value(align(&raw, &reference).unwrap()).unwrap();

        assert_eq!(metrics["offsetFrames"], 213);
        assert_eq!(metrics["identical"], true);
        assert_eq!(metrics["tailLagDeltaFrames"], 0);
        assert!(metrics["residualRmsDbfs"].is_null());
    }

    #[test]
    fn reports_late_shift_without_realigning() {
        let reference = fixture();
        let mut raw = reference.clone();

        raw.splice(WINDOW * CHANNELS..WINDOW * CHANNELS, [0.0; CHANNELS]);

        let metrics = serde_json::to_value(align(&raw, &reference).unwrap()).unwrap();

        assert_eq!(metrics["offsetFrames"], 0);
        assert_eq!(metrics["changedSamples"], 2);
        assert_eq!(metrics["tailLagDeltaFrames"], 1);
        assert_eq!(metrics["peakError"], 0.5);
    }

    #[test]
    fn rejects_silence_and_truncation() {
        let reference = fixture();

        assert!(align(&vec![0.0; reference.len()], &reference).is_err());
        assert!(align(&reference[2..], &reference).is_err());
    }
}
