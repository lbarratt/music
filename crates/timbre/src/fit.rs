//! Gain-invariant, time-aligned audio loss. Cache the reference once for a
//! search. No assumptions about MIDI pitch, polyphony or the instrument.
use super::{HOP, RATE, Spectrum, distance, power};
use serde::{Deserialize, Serialize};
use std::{io, ops::Range};

const SIZE: usize = 4096;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Band {
    pub low_hz: f64,
    pub high_hz: f64,
    pub weight: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Weights {
    pub spectrum: f64,
    pub envelope: f64,
    pub bands: Vec<Band>,
}

#[derive(Debug, Serialize)]
pub struct Score {
    pub loss: f64,
    pub spectrum: f64,
    pub envelope_mae_db: f64,
    pub band_mae_db: Vec<f64>,
    pub gain_to_match_db: f64,
    pub active_windows: usize,
}

struct Frame {
    start: usize,
    bins: Vec<f64>,
    energy: f64,
}

pub struct Target {
    size: usize,
    mean: f64,
    frames: Vec<Frame>,
    bands: Vec<Range<usize>>,
    weights: Weights,
    fft: Spectrum,
}

fn sum(bins: &[f64]) -> f64 {
    bins.iter().sum()
}

fn mean(samples: &[f32]) -> io::Result<f64> {
    let p = power(samples);

    if !p.is_finite() || p <= 1e-12 {
        return Err(io::Error::other(
            "Silent or non-finite audio in scoring region",
        ));
    }

    Ok(p)
}

impl Target {
    pub fn new(reference: &[f32], weights: &Weights) -> io::Result<Self> {
        let coeffs = [weights.spectrum, weights.envelope]
            .into_iter()
            .chain(weights.bands.iter().map(|b| b.weight));

        if reference.len() < SIZE
            || weights.bands.len() > 128
            || coeffs.clone().any(|w| !w.is_finite() || w < 0.0)
            || !coeffs.clone().any(|w| w > 0.0)
        {
            return Err(io::Error::other(
                "Need >=4096 samples, <=128 bands and finite nonnegative weights with at least one positive",
            ));
        }

        let bin = |hz: f64| (hz * SIZE as f64 / RATE as f64).ceil() as usize;
        let mut bands = Vec::new();

        for b in &weights.bands {
            if !(0.0..=RATE as f64 / 2.0).contains(&b.low_hz)
                || !(b.low_hz..=RATE as f64 / 2.0).contains(&b.high_hz)
                || bin(b.low_hz) >= bin(b.high_hz)
            {
                return Err(io::Error::other(
                    "Expected an in-range band containing at least one FFT bin",
                ));
            }

            bands.push(bin(b.low_hz)..bin(b.high_hz));
        }

        let mean = mean(reference)?;
        let mut fft = Spectrum::new(SIZE, SIZE);
        let mut frames = Vec::new();
        let mut peak = 0.0_f64;

        for start in (0..=reference.len() - SIZE).step_by(HOP) {
            let bins: Vec<_> = fft.powers(&reference[start..start + SIZE]).collect();
            let energy = sum(&bins);
            peak = peak.max(energy);

            frames.push(Frame {
                start,
                bins,
                energy,
            });
        }

        if peak <= 0.0 {
            return Err(io::Error::other("No active reference windows"));
        }

        frames.retain(|f| f.energy >= 0.01 * peak);

        Ok(Self {
            size: reference.len(),
            frames,
            fft,
            mean,
            bands,
            weights: weights.clone(),
        })
    }

    pub fn score(&mut self, patch: &[f32]) -> io::Result<Score> {
        if patch.len() != self.size {
            return Err(io::Error::other("Patch and target must have equal lengths"));
        }

        let power_ratio = self.mean / mean(patch)?;
        let count = self.frames.len() as f64;
        let mut spectrum = 0.0;
        let mut envelope = 0.0;
        let mut errors = vec![0.0; self.bands.len()];
        let mut bins = Vec::with_capacity(SIZE / 2 + 1);

        // Common floor 55 dB below the reference segment's mean power.
        // Convert time-domain power to the one-sided Hann spectrum scale.
        let floor = self.mean * (SIZE * SIZE) as f64 * (3.0 / 16.0) * 10f64.powf(-5.5);

        let delta =
            |a: f64, b: f64| 10.0 * (a.max(floor) / (b * power_ratio).max(floor)).log10().abs();

        for frame in &self.frames {
            bins.clear();
            bins.extend(self.fft.powers(&patch[frame.start..frame.start + SIZE]));

            spectrum += distance(&frame.bins, &bins);
            envelope += delta(frame.energy, sum(&bins));

            for (error, band) in errors.iter_mut().zip(&self.bands) {
                *error += delta(sum(&frame.bins[band.clone()]), sum(&bins[band.clone()]));
            }
        }

        spectrum /= count;
        envelope /= count;

        let mut loss = self.weights.spectrum * spectrum + self.weights.envelope * envelope;

        for (error, band) in errors.iter_mut().zip(&self.weights.bands) {
            *error /= count;
            loss += *error * band.weight;
        }

        if !loss.is_finite() {
            return Err(io::Error::other("Non-finite fit loss"));
        }

        Ok(Score {
            loss,
            spectrum,
            envelope_mae_db: envelope,
            band_mae_db: errors,
            gain_to_match_db: 10.0 * power_ratio.log10(),
            active_windows: self.frames.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weights() -> Weights {
        Weights {
            spectrum: 10.0,
            envelope: 1.0,
            bands: vec![Band {
                low_hz: 120.0,
                high_hz: 300.0,
                weight: 0.5,
            }],
        }
    }

    fn tone(hz: f64) -> Vec<f32> {
        (0..SIZE * 4)
            .map(|i| (i as f64 * std::f64::consts::TAU * hz / RATE as f64).sin() as f32)
            .collect()
    }

    #[test]
    fn ignores_gain_but_tracks_timbre_and_time() {
        let reference = tone(180.0);
        let mut target = Target::new(&reference, &weights()).unwrap();
        let mut quieter: Vec<_> = reference.iter().map(|x| x * 0.5).collect();
        let quiet = target.score(&quieter).unwrap();

        assert!(quiet.loss < 1e-10);
        assert!((quiet.gain_to_match_db - 6.0206).abs() < 0.001);

        let different = target.score(&tone(520.0)).unwrap();

        assert!(different.band_mae_db[0] > 40.0);
        assert!(different.spectrum > 0.9);

        quieter[..SIZE].fill(0.0);

        assert!(target.score(&quieter).unwrap().envelope_mae_db > 1.0);
        assert_eq!(target.score(&reference).unwrap().loss, 0.0);
    }

    #[test]
    fn invalid_weights_regions_and_audio_fail() {
        let reference = tone(180.0);
        let mut w = weights();
        let mut target = Target::new(&reference, &w).unwrap();

        assert!(target.score(&reference[1..]).is_err());
        assert!(target.score(&vec![0.0; reference.len()]).is_err());
        assert!(Target::new(&[0.0; SIZE], &w).is_err());
        assert!(Target::new(&[0.2; SIZE - 1], &w).is_err());

        w.bands[0].weight = -1.0;

        assert!(Target::new(&reference, &w).is_err());

        w.bands[0].weight = 1.0;
        w.bands[0].high_hz = 121.0;

        assert!(Target::new(&reference, &w).is_err());
    }
}
