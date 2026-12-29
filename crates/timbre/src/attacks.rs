//! Phase-insensitive comparisons of stereo chord attacks at 48 kHz.
//! Score one window per distinct onset, so large chords do not get extra votes.
use super::{MS, RATE, Spectrum, distance};
use serde::Serialize;
use std::io;

const N: usize = 4096;
const OFFSET: usize = 12 * MS;
const HIT: usize = 25 * MS;
const EDGES: [usize; 7] = [250, 500, 1000, 2000, 4000, 8000, 12000];

#[derive(Serialize, Debug)]
pub struct Summary {
    pub onsets: usize,
    pub side_mid_db: f64,
    pub early_side_mid_db: f64,
    pub mid_hit_db: f64,
    pub bands_db: [f64; 6],
}

#[derive(Serialize, Debug)]
pub struct Comparison {
    pub patch: Summary,
    pub spectrum: f64,
    pub mono_spectrum: f64,
    pub band_mae_db: f64,
    pub width_mae_db: f64,
    pub early_width_mae_db: f64,
    pub mid_hit_mae_db: f64,
    pub early_mono_spectrum: f64,
}

struct Frame {
    stereo: Vec<f64>,
    mono: Vec<f64>,
    bands: [f64; 6],
    width: f64,
    early_mid: Vec<f64>,
    early_width: f64,
    mid_hit: f64,
}

fn bin(hz: usize) -> usize {
    (hz * N).div_ceil(RATE)
}

fn sum(powers: &[f64]) -> f64 {
    powers.iter().sum()
}

fn ratio(value: f64, reference: f64) -> f64 {
    10.0 * (value / reference).max(1e-6).log10()
}

fn measure(fft: &mut Spectrum, short: &mut Spectrum, samples: &[[f32; 2]]) -> io::Result<Frame> {
    let channel = |sign: f32| {
        samples[..OFFSET + N]
            .iter()
            .map(|[l, r]| (l + r * sign) * 0.5)
            .collect::<Vec<_>>()
    };

    let centre = channel(1.);
    let difference = channel(-1.);
    let mid = fft.powers(&centre[OFFSET..]).collect::<Vec<_>>();
    let side = fft.powers(&difference[OFFSET..]).collect::<Vec<_>>();
    let stereo = mid
        .iter()
        .zip(&side)
        .map(|(m, s)| m + s)
        .collect::<Vec<_>>();

    let region = bin(EDGES[0])..bin(EDGES[6]);
    let total = sum(&stereo[region.clone()]);

    if !total.is_finite() || total <= 0.0 {
        return Err(io::Error::other("Silent or invalid attack"));
    }

    let width_band = bin(500)..bin(6000);
    let m = sum(&mid[width_band.clone()]);
    let s = sum(&side[width_band]);

    if m + s <= 0. {
        return Err(io::Error::other("Silent width band"));
    }

    let bands =
        std::array::from_fn(|i| ratio(sum(&stereo[bin(EDGES[i])..bin(EDGES[i + 1])]), total));

    // Same 25 ms Hann and 500–6000 Hz bins for the strike and two body windows.
    let band = (500 * HIT).div_ceil(RATE)..(6000 * HIT).div_ceil(RATE);
    let mut slice = |x: &[f32], ms: usize| {
        short
            .powers(&x[ms * MS..ms * MS + HIT])
            .skip(band.start)
            .take(band.len())
            .collect::<Vec<_>>()
    };

    let early_mid = slice(&centre, 0);
    let early_side = sum(&slice(&difference, 0));
    let body = (sum(&slice(&centre, 50)) + sum(&slice(&centre, 70))) * 0.5;
    let bounded = |a: f64, b: f64| ratio(a, b).min(60.);

    Ok(Frame {
        stereo: stereo[region.clone()].to_vec(),
        mono: mid[region].to_vec(),
        bands,
        width: ratio(s, m).min(60.),
        early_width: bounded(early_side, sum(&early_mid)),
        mid_hit: bounded(sum(&early_mid), body),
        early_mid,
    })
}

fn summary(frames: &[Frame]) -> Summary {
    let mean = |f: &dyn Fn(&Frame) -> f64| frames.iter().map(f).sum::<f64>() / frames.len() as f64;

    Summary {
        onsets: frames.len(),
        side_mid_db: mean(&|f| f.width),
        early_side_mid_db: mean(&|f| f.early_width),
        mid_hit_db: mean(&|f| f.mid_hit),
        bands_db: std::array::from_fn(|i| mean(&|f| f.bands[i])),
    }
}

pub struct Target {
    size: usize,
    starts: Vec<usize>,
    frames: Vec<Frame>,
    fft: Spectrum,
    short: Spectrum,
}

impl Target {
    pub fn new(reference: &[[f32; 2]], onsets: &[usize]) -> io::Result<Self> {
        let mut starts = onsets.to_vec();
        starts.sort_unstable();
        starts.dedup();

        if starts.is_empty()
            || starts
                .iter()
                .any(|s| reference.len().saturating_sub(*s) < OFFSET + N)
        {
            return Err(io::Error::other(
                "Expected complete windows after each onset",
            ));
        }

        let mut fft = Spectrum::new(N, N);
        let mut short = Spectrum::new(HIT, HIT);

        let frames = starts
            .iter()
            .map(|s| measure(&mut fft, &mut short, &reference[*s..]))
            .collect::<io::Result<Vec<_>>>()?;

        Ok(Self {
            size: reference.len(),
            starts,
            frames,
            fft,
            short,
        })
    }

    pub fn summary(&self) -> Summary {
        summary(&self.frames)
    }

    pub fn compare(&mut self, audio: &[[f32; 2]]) -> io::Result<Comparison> {
        if audio.len() != self.size {
            return Err(io::Error::other("Attack comparison needs aligned audio"));
        }

        let mut frames = Vec::with_capacity(self.starts.len());
        let mut spectrum = 0.0;
        let mut mono_spectrum = 0.0;
        let mut band_error = 0.0;
        let mut width_error = 0.0;
        let mut early_width_error = 0.0;
        let mut mid_hit_error = 0.0;
        let mut early_spectrum = 0.0;

        for (start, target) in self.starts.iter().zip(&self.frames) {
            let frame = measure(&mut self.fft, &mut self.short, &audio[*start..])?;

            early_spectrum += distance(&target.early_mid, &frame.early_mid);
            mid_hit_error += (target.mid_hit - frame.mid_hit).abs();
            early_width_error += (target.early_width - frame.early_width).abs();
            spectrum += distance(&target.stereo, &frame.stereo);
            mono_spectrum += distance(&target.mono, &frame.mono);
            width_error += (target.width - frame.width).abs();

            for (a, b) in target.bands.iter().zip(frame.bands) {
                band_error += (a - b).abs();
            }

            frames.push(frame);
        }

        let n = frames.len() as f64;

        Ok(Comparison {
            patch: summary(&frames),
            spectrum: spectrum / n,
            mono_spectrum: mono_spectrum / n,
            band_mae_db: band_error / (6. * n),
            width_mae_db: width_error / n,
            early_mono_spectrum: early_spectrum / n,
            mid_hit_mae_db: mid_hit_error / n,
            early_width_mae_db: early_width_error / n,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amplitude_polarity_channel_order_and_duplicate_onsets_do_not_bias_shape() {
        let a = (0..N + OFFSET)
            .map(|i| {
                let t = i as f32 * 0.17;

                [t.sin(), 0.5 * t.cos()]
            })
            .collect::<Vec<_>>();

        let b = a
            .iter()
            .map(|[l, r]| [-2. * r, -2. * l])
            .collect::<Vec<_>>();
        let mut target = Target::new(&a, &[0, 0]).unwrap();
        let score = target.compare(&b).unwrap();
        assert_eq!(score.patch.onsets, 1);
        assert!(score.spectrum < 1e-8 && score.mono_spectrum < 1e-8);
        assert!(score.width_mae_db < 1e-8 && score.band_mae_db < 1e-8);
        assert!(score.early_mono_spectrum < 1e-8 && score.mid_hit_mae_db < 1e-8);
        assert!(score.early_width_mae_db < 1e-8);

        let mut transient = a.clone();

        for frame in &mut transient[..HIT] {
            let mid = (frame[0] + frame[1]) * 0.5;
            frame[0] += mid;
            frame[1] += mid;
        }

        let hit = target.compare(&transient).unwrap();
        assert!((hit.mid_hit_mae_db - 6.0206).abs() < 0.001);
        assert!((hit.early_width_mae_db - 6.0206).abs() < 0.001);

        let mono = a.iter().map(|[l, _]| [*l, *l]).collect::<Vec<_>>();
        assert!(target.compare(&mono).unwrap().width_mae_db > 40.);
        assert!(Target::new(&a, &[1]).is_err());
        assert!(target.compare(&a[1..]).is_err());
    }
}
