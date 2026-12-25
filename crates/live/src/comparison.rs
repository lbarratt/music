//! Compare this isolated Operator passage with a known offline bounce.
//! One integer offset for the entire take. Never retime, scale or normalize it.
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::Path;

const RATE: u32 = 48_000;
const CHANNELS: usize = 2;
const WINDOW: usize = 24_000;

/// Read interleaved stereo at the lab sample rate with full-scale amplitude 1.
pub fn read_stereo_48k(path: &Path) -> io::Result<Vec<f32>> {
    let mut reader =
        WavReader::open(path).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;

    let spec = reader.spec();

    if spec.sample_rate != RATE || spec.channels != CHANNELS as u16 {
        return Err(io::Error::other("Expected a 48 kHz stereo WAV"));
    }

    let samples: Vec<f32> = match (spec.sample_format, spec.bits_per_sample) {
        (SampleFormat::Float, 32) => reader.samples::<f32>().collect::<Result<_, _>>(),
        (SampleFormat::Int, 24) => reader
            .samples::<i32>()
            .map(|sample| sample.map(|n| n as f32 / 8388608.0))
            .collect::<Result<_, _>>(),
        _ => return Err(io::Error::other("Expected float32 or 24-bit PCM")),
    }
    .map_err(io::Error::other)?;

    if samples.iter().any(|x| !x.is_finite()) {
        return Err(io::Error::other("Non-finite audio"));
    }

    Ok(samples)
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

fn align(raw: &[f32], reference: &[f32]) -> io::Result<(usize, Value)> {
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

    let metrics = json!({
        "rate": RATE,
        "frames": frames,
        "offsetFrames": offset,
        "tailLagDeltaFrames": tail as i64 - offset as i64,
        "referenceRmsDbfs": db(energy / reference.len() as f64),
        "residualRmsDbfs": db(residual / reference.len() as f64),
        "peakError": peak,
        "changedSamples": changed,
        "identical": changed == 0,
    });

    Ok((offset, metrics))
}

pub fn compare(raw: &Path, reference: &Path, output: Option<&Path>) -> io::Result<Value> {
    let capture = read_stereo_48k(raw)?;
    let baseline = read_stereo_48k(reference)?;
    let (offset, mut metrics) = align(&capture, &baseline)?;

    metrics["raw"] = json!(raw);
    metrics["reference"] = json!(reference);

    if let Some(path) = output {
        let spec = WavSpec {
            channels: CHANNELS as u16,
            sample_rate: RATE,
            bits_per_sample: 32,
            sample_format: SampleFormat::Float,
        };

        let file = BufWriter::new(File::create_new(path)?);
        let mut writer = WavWriter::new(file, spec).map_err(io::Error::other)?;

        for sample in &capture[offset * CHANNELS..][..baseline.len()] {
            writer.write_sample(*sample).map_err(io::Error::other)?;
        }

        writer.finalize().map_err(io::Error::other)?;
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

        let (lag, metrics) = align(&raw, &reference).unwrap();

        assert_eq!(lag, 213);
        assert_eq!(metrics["identical"], true);
        assert_eq!(metrics["tailLagDeltaFrames"], 0);
        assert!(metrics["residualRmsDbfs"].is_null());
    }

    #[test]
    fn reports_late_shift_without_realigning() {
        let reference = fixture();
        let mut raw = reference.clone();

        raw.splice(WINDOW * CHANNELS..WINDOW * CHANNELS, [0.0; CHANNELS]);

        let (lag, metrics) = align(&raw, &reference).unwrap();

        assert_eq!(lag, 0);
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
