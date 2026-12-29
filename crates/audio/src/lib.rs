//! Headerless mono float32 captures and WAV files for offline analysis.
//! Samples retain their original level and rate. Silence is valid audio.
//! Every writer creates a new file and rejects invalid samples before opening it.

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use std::{
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};

pub type Stereo = [f32; 2];

const SCALE: f32 = 8_388_608.0;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn finite(samples: &[f32]) -> io::Result<()> {
    if samples.is_empty() || samples.iter().any(|v| !v.is_finite()) {
        return Err(invalid("Expected nonempty, finite audio"));
    }

    Ok(())
}

/// Require a stereo source at the expected rate for host workflows.
pub fn read_stereo(path: &Path, sample_rate: u32) -> io::Result<Vec<Stereo>> {
    read_frames(path, Some(sample_rate)).map(|(_, frames)| frames)
}

/// Read mono or stereo PCM16, PCM24 or float32 at its native rate.
/// Duplicate mono channels to preserve mean channel power.
pub fn read_wav(path: &Path) -> io::Result<(u32, Vec<Stereo>)> {
    read_frames(path, None)
}

fn read_frames(path: &Path, expected: Option<u32>) -> io::Result<(u32, Vec<Stereo>)> {
    let mut reader =
        WavReader::open(path).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;

    let spec = reader.spec();

    if spec.sample_rate == 0 || !matches!(spec.channels, 1 | 2) {
        return Err(invalid(
            "Expected mono or stereo WAV with a positive sample rate",
        ));
    }

    if let Some(rate) = expected
        && (rate != spec.sample_rate || spec.channels != 2)
    {
        return Err(invalid(&format!(
            "Expected {rate} Hz stereo WAV at {}",
            path.display()
        )));
    }

    fn collect(
        mut samples: impl Iterator<Item = hound::Result<f32>>,
        channels: u16,
    ) -> io::Result<Vec<Stereo>> {
        let mut frames = Vec::new();

        while let Some(left) = samples.next() {
            let left = left.map_err(io::Error::other)?;

            let right = if channels == 1 {
                left
            } else {
                samples
                    .next()
                    .ok_or_else(|| invalid("Partial stereo frame"))?
                    .map_err(io::Error::other)?
            };

            frames.push([left, right]);
        }

        finite(frames.as_flattened())?;

        Ok(frames)
    }

    let frames = match (spec.sample_format, spec.bits_per_sample) {
        (SampleFormat::Float, 32) => collect(reader.samples::<f32>(), spec.channels),
        (SampleFormat::Int, bits @ (16 | 24)) => {
            let scale = (1u32 << (bits - 1)) as f32;

            collect(
                reader
                    .samples::<i32>()
                    .map(|sample| sample.map(|v| v as f32 / scale)),
                spec.channels,
            )
        }
        _ => Err(invalid("Expected float32 or 16/24-bit PCM")),
    }?;

    Ok((spec.sample_rate, frames))
}

/// Mid signal, with unity gain for matching channels.
pub fn mono(frames: &[Stereo]) -> Vec<f32> {
    frames.iter().map(|[l, r]| l * 0.5 + r * 0.5).collect()
}

/// Decode a headerless mono take and verify its length against the performance.
pub fn read_mono_f32le(path: &Path, frames: usize) -> io::Result<Vec<f32>> {
    let bytes = fs::read(path)?;
    let (words, extra) = bytes.as_chunks::<4>();

    if words.len() != frames || !extra.is_empty() {
        return Err(invalid(&format!(
            "Expected {frames} float32 samples at {}",
            path.display()
        )));
    }

    let samples: Vec<_> = words.iter().copied().map(f32::from_le_bytes).collect();

    finite(&samples)?;

    Ok(samples)
}

/// Headerless PCM for the oscillator discovery and layer fitting pipelines.
pub fn write_mono_f32le(path: &Path, samples: &[f32]) -> io::Result<()> {
    finite(samples)?;

    let mut output = BufWriter::new(File::create_new(path)?);

    for sample in samples {
        output.write_all(&sample.to_le_bytes())?;
    }

    output.flush()
}

fn writer(
    path: &Path,
    sample_rate: u32,
    frames: usize,
    format: SampleFormat,
) -> io::Result<WavWriter<BufWriter<File>>> {
    let bits = match format {
        SampleFormat::Float => 32,
        SampleFormat::Int => 24,
    };

    // Hound uses 32-bit byte rates and RIFF lengths.
    let bytes = 2 * u32::from(bits) / 8;

    if sample_rate == 0
        || sample_rate.checked_mul(bytes).is_none()
        || frames > ((u32::MAX - 128) / bytes) as usize
    {
        return Err(invalid("Invalid WAV sample rate or frame count"));
    }

    let spec = WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: bits,
        sample_format: format,
    };

    let file = BufWriter::new(File::create_new(path)?);

    WavWriter::new(file, spec).map_err(io::Error::other)
}

/// Float output keeps headroom above full scale, including values above 1.0.
pub fn write_stereo_f32(path: &Path, sample_rate: u32, frames: &[Stereo]) -> io::Result<()> {
    finite(frames.as_flattened())?;

    let mut out = writer(path, sample_rate, frames.len(), SampleFormat::Float)?;

    for &sample in frames.as_flattened() {
        out.write_sample(sample).map_err(io::Error::other)?;
    }

    out.finalize().map_err(io::Error::other)
}

/// Duplicate each mono sample to both channels. Reject PCM24 overflow.
pub fn write_dual_mono_i24(path: &Path, sample_rate: u32, samples: &[f32]) -> io::Result<()> {
    finite(samples)?;

    if samples
        .iter()
        .any(|&x| !(-SCALE..SCALE).contains(&(x * SCALE).round()))
    {
        return Err(invalid("Sample exceeds signed PCM24 range"));
    }

    let mut out = writer(path, sample_rate, samples.len(), SampleFormat::Int)?;

    for &sample in samples {
        let value = (sample * SCALE).round() as i32;
        out.write_sample(value).map_err(io::Error::other)?;
        out.write_sample(value).map_err(io::Error::other)?;
    }

    out.finalize().map_err(io::Error::other)
}

pub fn difference(a: &[[f32; 2]], b: &[[f32; 2]]) -> io::Result<(f32, f64)> {
    if a.is_empty() || a.len() != b.len() {
        return Err(io::Error::other("Inconsistent audio lengths"));
    }

    let mut peak = 0.0_f32;
    let mut energy = 0.0;

    for (&x, &y) in a.as_flattened().iter().zip(b.as_flattened()) {
        let diff = (x - y).abs();

        if !diff.is_finite() {
            return Err(io::Error::other("Non-finite audio difference"));
        }

        peak = peak.max(diff);
        energy += f64::from(diff).powi(2);
    }

    Ok((peak, (energy / a.as_flattened().len() as f64).sqrt()))
}

pub fn peak(audio: &[[f32; 2]]) -> io::Result<f32> {
    let samples = audio.as_flattened();
    let peak = samples.iter().copied().map(f32::abs).fold(0.0, f32::max);

    if peak < 1e-6 || samples.iter().any(|x| !x.is_finite()) {
        return Err(io::Error::other("Silent or non-finite audio"));
    }

    Ok(peak)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, process};

    fn with_file(name: &str, check: impl FnOnce(&Path)) {
        let directory = env::var_os("TEST_TMPDIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(env::temp_dir)
            .join(format!("music-audio-{}-{name}", process::id()));

        fs::create_dir(&directory).unwrap();
        check(&directory.join("test.wav"));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn preserves_float_levels_and_channel_order_without_overwriting() {
        with_file("float", |path| {
            let signal = [[-0.75, 0.25], [0.125, 1.25], [0., 0.]];

            write_stereo_f32(path, 44_100, &signal).unwrap();
            assert!(read_stereo(path, 48_000).is_err());

            let error = write_stereo_f32(path, 44_100, &[[0.0; 2]]).unwrap_err();

            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);

            let stereo = read_stereo(path, 44_100).unwrap();

            assert_eq!(stereo, signal);
            assert_eq!(mono(&stereo), [-0.25, 0.6875, 0.0]);
        });
    }

    #[test]
    fn accepts_silence_and_rejects_bad_input_before_creation() {
        with_file("invalid", |path| {
            assert!(write_stereo_f32(path, 0, &[[0.; 2]]).is_err());
            assert!(write_stereo_f32(path, 48000, &[]).is_err());
            assert!(write_stereo_f32(path, 48000, &[[0., f32::NAN]]).is_err());

            for value in [-1.1, 1.0, 1.0f32.next_down(), f32::INFINITY] {
                assert!(write_dual_mono_i24(path, 48000, &[value]).is_err());
            }

            assert!(!path.exists());
            write_stereo_f32(path, 48000, &[[0., 0.]]).unwrap();
            assert_eq!(read_stereo(path, 48000).unwrap(), [[0., 0.]]);
        });
    }

    #[test]
    fn pcm24_preserves_signed_extremes_and_duplicates_channels() {
        with_file("pcm24", |path| {
            let mono = [-1., -1. / SCALE, 0., 1. - 1. / SCALE];

            write_dual_mono_i24(path, 48000, &mono).unwrap();

            assert_eq!(read_stereo(path, 48000).unwrap(), mono.map(|x| [x, x]));
        });
    }

    #[test]
    fn native_pcm16_preserves_rate_sign_and_channel_layout() {
        with_file("native", |path| {
            for channels in [1, 2] {
                let spec = WavSpec {
                    channels,
                    sample_rate: 44_100,
                    bits_per_sample: 16,
                    sample_format: SampleFormat::Int,
                };

                let mut file = WavWriter::create(path, spec).unwrap();
                file.write_sample(i16::MIN).unwrap();
                file.write_sample(16384i16).unwrap();
                file.finalize().unwrap();

                let (rate, frames) = read_wav(path).unwrap();
                assert_eq!(rate, 44_100);

                if channels == 1 {
                    assert_eq!(frames, [[-1.; 2], [0.5; 2]]);
                    assert!(read_stereo(path, rate).is_err());
                } else {
                    assert_eq!(frames, [[-1., 0.5]]);
                }
            }
        });
    }

    #[test]
    fn rejects_mono_wav_and_invalid_float_samples() {
        with_file("read", |path| {
            for channels in [1, 2] {
                let spec = WavSpec {
                    channels,
                    sample_rate: 48_000,
                    bits_per_sample: 32,
                    sample_format: SampleFormat::Float,
                };

                let mut file = WavWriter::create(path, spec).unwrap();
                file.write_sample(1.0f32).unwrap();

                if channels == 2 {
                    file.write_sample(f32::NAN).unwrap();
                }

                file.finalize().unwrap();
                assert!(read_stereo(path, 48_000).is_err());
            }
        });
    }

    #[test]
    fn validates_raw_lengths_and_byte_order() {
        with_file("raw", |path| {
            let bytes = [0, 0, 0x80, 0xbf, 0, 0, 0, 0x3f];

            fs::write(path, bytes).unwrap();
            assert_eq!(read_mono_f32le(path, 2).unwrap(), [-1., 0.5]);
            assert!(read_mono_f32le(path, 1).is_err());

            fs::write(path, &bytes[..5]).unwrap();
            assert!(read_mono_f32le(path, 1).is_err());

            fs::write(path, f32::NAN.to_le_bytes()).unwrap();
            assert!(read_mono_f32le(path, 1).is_err());
        });
    }

    #[test]
    fn mono_pcm_round_trip_is_checked_and_little_endian() {
        with_file("mono-raw", |path| {
            assert!(write_mono_f32le(path, &[f32::NAN]).is_err());

            let samples = [0.125, -2.0, 0.0];

            write_mono_f32le(path, &samples).unwrap();

            assert_eq!(
                fs::read(path).unwrap(),
                samples.map(f32::to_le_bytes).as_flattened()
            );

            assert_eq!(read_mono_f32le(path, 3).unwrap(), samples);
            assert!(write_mono_f32le(path, &samples).is_err());
        });
    }
}
