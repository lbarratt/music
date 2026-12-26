//! Fit a parallel upper voice without processing the approved bass track.
//! Each eighth has a level. Two shared periodic shapes control the gain
//! within an eighth. The reference contributes measurements only.
use crate::{FftPlanner, MS, NoteReport, RATE, Spectrum, TAU, db, power};
use rustfft::num_complex::Complex;
use serde::Serialize;

const STEPS: usize = 16;
const WINDOW: usize = 40 * MS;
const FLOOR: f64 = -80.0;
const ATTACK: usize = 15 * MS;

#[derive(Clone, Copy)]
struct Frame {
    bands: [f64; 4],
    active: bool,
}

impl Frame {
    fn upper(self) -> f64 {
        self.bands[1] + self.bands[2]
    }
}

#[derive(Serialize)]
pub struct Envelope {
    pub attack_frames: usize,
    pub split_eighth: usize,
    pub phase_db: [[f64; STEPS]; 2],
    pub eighth_db: Vec<f64>,
    pub threshold_db: f64,
    pub expansion: f64,
}

impl Envelope {
    fn knot(&self, k: usize) -> f64 {
        let i = k / STEPS;
        let section = usize::from(i >= self.split_eighth);

        self.eighth_db.get(i).map_or(FLOOR, |level| {
            (level + self.phase_db[section][k % STEPS]).clamp(FLOOR, 18.0)
        })
    }

    fn gain(&self, eighth: f64) -> f32 {
        let step = STEPS as f64 * eighth;
        let k = step as usize;
        let t = step.fract();
        let d = self.knot(k) * (1.0 - t) + self.knot(k + 1) * t;

        10.0_f64.powf(d / 20.0) as f32
    }
}

#[derive(Serialize)]
pub struct Metrics {
    pub upper_mae_db: f64,
    pub bright_mae_db: f64,
    pub quiet_excess_db: f64,
    pub spectral_mae_db: f64,
    pub late_correlation: f64,
    pub score: f64,
}

#[derive(Serialize)]
pub struct Take {
    pub envelope: Envelope,
    pub metrics: Metrics,
    pub steady: Metrics,
    #[serde(skip)]
    pub mix: Vec<f32>,
    #[serde(skip)]
    pub layer: Vec<f32>,
}

#[derive(Serialize)]
pub struct Fit {
    pub hp_hz: f64,
    pub lp_hz: f64,
    pub pulse: Take,
    pub accent: Take,
}

pub struct Search {
    notes: Vec<(usize, usize)>,
    original: Vec<f32>,
    tick: f64,
    split: usize,
    level: f64,
    target: Vec<Frame>,
    base: Vec<Frame>,
}

fn measure(input: &[f32], tick: f64, notes: &[(usize, usize)]) -> Vec<Frame> {
    let mut spectrum = Spectrum::new(WINDOW, WINDOW);
    let mut frames = Vec::new();
    let count = (input.len() as f64 / tick).round() as usize;
    let mut section = [0.0; WINDOW];

    for k in 0..count {
        let at = (k as f64 * tick).round() as usize;
        let start = at.saturating_sub(WINDOW / 2);
        let end = (at + WINDOW / 2).min(input.len());
        let offset = start + WINDOW / 2 - at;
        section.fill(0.0);
        section[offset..offset + end - start].copy_from_slice(&input[start..end]);

        let mut bands = [0.0; 4];

        // 25 Hz bins. Correct for Hann mean square and one-sided power.
        for (bin, p) in spectrum.powers(&section).take(140).enumerate().skip(16) {
            let band = [24, 40, 80].partition_point(|&edge| bin >= edge);
            bands[band] += p * 16.0 / (3.0 * (WINDOW * WINDOW) as f64);
        }

        let active = notes.iter().any(|&(a, b)| a <= at && at < b);
        frames.push(Frame { bands, active });
    }

    frames
}

fn bandpass(input: &[f32], hp: f64, lp: f64) -> Vec<f32> {
    let len = (input.len() + RATE).next_power_of_two();
    let mut fft = FftPlanner::<f32>::new();
    let mut bins = vec![Complex::default(); len];

    for (bin, &v) in bins.iter_mut().zip(input) {
        bin.re = v;
    }

    fft.plan_fft_forward(len).process(&mut bins);

    for (i, bin) in bins.iter_mut().enumerate() {
        let hz = i.min(len - i) as f64 * RATE as f64 / len as f64;
        let ramp = ((hz - 255.0) / 135.0).clamp(0.0, 1.0);
        let guard = 0.5 - 0.5 * (TAU * 0.5 * ramp).cos();
        let attenuation = ((1.0 + (hp / hz.max(1.0)).powi(8)) * (1.0 + (hz / lp).powi(10))).sqrt();
        *bin *= (guard / (len as f64 * attenuation)) as f32;
    }

    fft.plan_fft_inverse(len).process(&mut bins);

    bins[..input.len()].iter().map(|z| z.re).collect()
}

fn exposure(reference: f64, base: f64, donor: f64) -> f64 {
    // The voices are evaluated together again after the spectral power estimate.
    (db((reference - base).max(reference * 0.02)) - db(donor)).clamp(-55.0, 18.0)
}

impl Search {
    pub fn new(
        reference: &[f32],
        original: &[f32],
        notes: &[NoteReport],
        bpm: f64,
        split: usize,
    ) -> Result<Self, &'static str> {
        if original.len() != reference.len()
            || notes.is_empty()
            || !(90.0..=200.0).contains(&bpm)
            || reference.is_empty()
            || original.iter().chain(reference).any(|x| !x.is_finite())
            || power(original) < 1e-10
            || power(reference) < 1e-10
        {
            return Err("Invalid layer inputs");
        }

        let spans: Vec<_> = notes.iter().map(|n| (n.start_frame, n.end_frame)).collect();

        if spans.iter().any(|&(a, b)| a >= b || b > original.len()) {
            return Err("Notes outside phrase");
        }

        let tick = RATE as f64 * 30.0 / bpm / STEPS as f64;
        let level = power(original);
        let scale = (level / power(reference)).sqrt() as f32;
        let scaled: Vec<_> = reference.iter().map(|x| x * scale).collect();
        let target = measure(&scaled, tick, &spans);
        let base = measure(original, tick, &spans);

        if split == 0 || split >= target.len() / STEPS {
            return Err("Split outside phrase");
        }

        Ok(Self {
            notes: spans,
            original: original.to_vec(),
            tick,
            split,
            level,
            target,
            base,
        })
    }

    pub fn baseline(&self) -> Metrics {
        self.score(&self.base)
    }

    fn envelope(&self, donor: &[Frame], threshold: f64, expansion: f64) -> Envelope {
        let count = donor.len().div_ceil(STEPS);

        let mut env = Envelope {
            attack_frames: ATTACK,
            split_eighth: self.split,
            phase_db: [[0.0; STEPS]; 2],
            eighth_db: vec![0.0; count],
            threshold_db: threshold,
            expansion,
        };

        let mut points = Vec::new();

        for ((src, base), b) in self.target.iter().zip(&self.base).zip(donor) {
            let upper = exposure(src.upper(), base.upper(), b.upper());
            let lower = exposure(src.bands[0], base.bands[0], b.bands[0]);
            let rel = db(src.upper() / self.level);
            let subtract = expansion * (threshold - rel).max(0.0);
            let gain = (0.86 * upper + 0.14 * lower - subtract).clamp(-55.0, 15.0);

            let weight = if src.active && b.upper() > 1e-11 {
                1.0
            } else {
                0.0
            };

            points.push((gain, weight));
        }

        // Alternating weighted least squares. Give each grid cycle one
        // accent and smooth the periodic curve across neighbouring knots.
        for _ in 0..8 {
            let mut sum = [[0.0; STEPS]; 2];
            let mut weight = [[0.0; STEPS]; 2];

            for (i, chunk) in points.chunks(STEPS).enumerate() {
                let s = usize::from(i >= self.split);
                let mut total = 0.0;
                let mut mass = 0.0;

                for (j, &(v, w)) in chunk.iter().enumerate() {
                    total += w * (v - env.phase_db[s][j]);
                    mass += w;
                }

                let level = if mass > 0.0 { total / mass } else { FLOOR };
                env.eighth_db[i] = level;

                for (j, &(v, w)) in chunk.iter().enumerate() {
                    sum[s][j] += w * (v - level);
                    weight[s][j] += w;
                }
            }

            for s in 0..2 {
                let raw: [f64; STEPS] = std::array::from_fn(|j| sum[s][j] / (weight[s][j] + 0.5));

                for j in 0..STEPS {
                    let side = raw[(j + STEPS - 1) % STEPS] + raw[(j + 1) % STEPS];
                    env.phase_db[s][j] = 0.18 * side + 0.64 * raw[j];
                }
            }
        }

        env
    }

    fn score(&self, measured: &[Frame]) -> Metrics {
        let mut error = 0.0;
        let mut spec = 0.0;
        let mut bright = 0.0;
        let mut excess = 0.0;
        let mut late = [0.0; 6];
        let (mut total, mut low, mut high) = (0.0_f64, 0.0_f64, 0.0_f64);

        for (k, (t, m)) in self.target.iter().zip(measured).enumerate() {
            if !t.active {
                continue;
            }

            let a = db(t.upper() / self.level).max(-65.0);
            let b = db(m.upper() / self.level).max(-65.0);
            let delta = (a - b).abs();
            error += delta;
            total += 1.0;

            for (j, w) in [0.25, 0.35, 0.30, 0.1].into_iter().enumerate() {
                let level = |x: f64| db(x / self.level).max(-65.0);
                spec += w * (level(t.bands[j]) - level(m.bands[j])).abs();
            }

            if a >= -40.0 {
                bright += delta;
                high += 1.0;
            }

            if a <= -50.0 {
                excess += (b - a).max(0.0);
                low += 1.0;
            }

            if k >= self.split * STEPS {
                for (v, x) in late.iter_mut().zip([1.0, a, b, a * a, b * b, a * b]) {
                    *v += x;
                }
            }
        }

        let [n, x, y, xx, yy, xy] = late;
        let corr = (n * xy - x * y) / ((n * xx - x * x) * (n * yy - y * y)).max(1e-12).sqrt();
        let upper_mae_db = error / total.max(1.0);
        let bright_mae_db = bright / high.max(1.0);
        let quiet_excess_db = excess / low.max(1.0);
        let spectral_mae_db = spec / total.max(1.0);

        Metrics {
            upper_mae_db,
            bright_mae_db,
            quiet_excess_db,
            spectral_mae_db,
            late_correlation: corr,
            score: 0.35 * upper_mae_db
                + 0.32 * spectral_mae_db
                + 0.18 * bright_mae_db
                + 0.55 * quiet_excess_db
                + 2.0 * (1.0 - corr),
        }
    }

    fn mix(&self, layer: &[f32]) -> Vec<f32> {
        self.original
            .iter()
            .zip(layer)
            .map(|(a, b)| a + b)
            .collect()
    }

    // Refine the common curves and accents against the actual mixture. The
    // initial power estimate cannot account for relative oscillator phase.
    fn refine(&self, envelope: &mut Envelope, measured: &[Frame]) {
        let mut sums = [[0.0; STEPS]; 2];
        let mut weights = [[0.0; STEPS]; 2];

        for (i, chunk) in measured.chunks(STEPS).enumerate() {
            let s = usize::from(i >= self.split);
            let mut total = 0.0;
            let mut mass = 0.0;

            for (j, frame) in chunk.iter().enumerate() {
                let target = self.target[i * STEPS + j];

                if !target.active {
                    continue;
                }

                let level = db(target.upper() / self.level);
                let attenuation = envelope.expansion * (envelope.threshold_db - level).max(0.0);
                let error = level - attenuation - db(frame.upper() / self.level);
                let weight = if level >= -40.0 { 1.6 } else { 1.0 };
                let delta = weight * error.clamp(-8.0, 8.0);

                total += delta;
                mass += weight;
                sums[s][j] += delta;
                weights[s][j] += weight;
            }

            envelope.eighth_db[i] += 0.5 * total / (mass + 3.0);
        }

        for s in 0..2 {
            let delta: [f64; STEPS] = std::array::from_fn(|j| sums[s][j] / (weights[s][j] + 3.0));

            for j in 0..STEPS {
                let side = delta[(j + STEPS - 1) % STEPS] + delta[(j + 1) % STEPS];
                envelope.phase_db[s][j] += 0.36 * delta[j] + 0.07 * side;
            }
        }
    }

    fn apply(&self, filtered: &[f32], envelope: &Envelope) -> Vec<f32> {
        filtered
            .iter()
            .enumerate()
            .map(|(i, x)| x * envelope.gain(i as f64 / self.tick / STEPS as f64))
            .collect()
    }

    fn take(&self, filtered: &[f32], mut envelope: Envelope) -> Take {
        for _ in 0..3 {
            let audio = self.mix(&self.apply(filtered, &envelope));
            let measured = measure(&audio, self.tick, &self.notes);

            self.refine(&mut envelope, &measured);
        }

        // Reapply the low-frequency guard after gain modulation.
        let layer = bandpass(&self.apply(filtered, &envelope), 0.0, 1e9);

        let mix = self.mix(&layer);
        let metrics = self.score(&measure(&mix, self.tick, &self.notes));
        let gain = (power(&layer) / power(filtered)).sqrt() as f32;
        let constant: Vec<_> = filtered.iter().map(|x| x * gain).collect();
        let steady = self.score(&measure(&self.mix(&constant), self.tick, &self.notes));

        Take {
            envelope,
            layer,
            mix,
            metrics,
            steady,
        }
    }

    pub fn fit(&self, donor: &[f32], hp_hz: f64, lp_hz: f64) -> Result<Fit, &'static str> {
        if donor.len() != self.original.len()
            || donor.iter().any(|v| !v.is_finite())
            || !(300.0..=1000.0).contains(&hp_hz)
            || !(500.0..=2500.0).contains(&lp_hz)
        {
            return Err("Invalid upper oscillator");
        }

        let mut filtered = bandpass(donor, hp_hz, lp_hz);

        // Soften B's note strikes independently of the tempo-synced gain.
        // Ramp down just before retriggering to avoid a discontinuity in the tail.
        for &(onset, _) in &self.notes {
            let start = onset.saturating_sub(4 * MS);
            let end = (onset + ATTACK).min(filtered.len());

            for (i, sample) in filtered[start..end].iter_mut().enumerate() {
                let at = start + i;
                let length = if at < onset { 4 * MS } else { ATTACK };
                let phase = at.abs_diff(onset) as f64 / length as f64;

                *sample *= (0.5 - 0.5 * (TAU * 0.5 * phase).cos()) as f32;
            }
        }

        if power(&filtered) < 1e-12 {
            return Err("Silent upper oscillator");
        }

        let frames = measure(&filtered, self.tick, &self.notes);
        let pulse = self.take(&filtered, self.envelope(&frames, -46.0, 0.45));
        let accent = self.take(&filtered, self.envelope(&frames, -38.0, 0.95));

        Ok(Fit {
            hp_hz,
            lp_hz,
            pulse,
            accent,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_intermittent_treble_without_changing_the_bass() {
        let len = 8 * 9600;

        let tone = |hz: f64| {
            (0..len)
                .map(|i| (TAU * hz * i as f64 / RATE as f64).sin() as f32 * 0.2)
                .collect::<Vec<_>>()
        };

        let bass = tone(60.0);
        let upper = tone(750.0);

        let target: Vec<_> = (0..len)
            .map(|i| {
                let phase = TAU * i as f64 / 9600.0;
                let depth = if i < len / 2 { 0.01 } else { 0.04 };
                let gain = 0.0005 + depth * (0.5 - 0.5 * phase.cos()).powi(3);

                bass[i] + upper[i] * gain as f32
            })
            .collect();

        let note = NoteReport {
            pitch: 35,
            start_frame: 0,
            end_frame: len,
            reference_bands: [0.0; 5],
            patch_bands: [0.0; 5],
            distance: 0.0,
            reference_release_db: None,
            patch_release_db: None,
        };

        let search = Search::new(&target, &bass, &[note], 150.0, 4).unwrap();
        let fit = search.fit(&upper, 400.0, 1200.0).unwrap();

        assert!(fit.pulse.metrics.upper_mae_db < fit.pulse.steady.upper_mae_db);
        assert!(fit.pulse.metrics.late_correlation > 0.9);
        assert!(fit.accent.metrics.quiet_excess_db < fit.accent.steady.quiet_excess_db);
        assert!(search.fit(&vec![0.0; len], 400.0, 1200.0).is_err());

        for take in [fit.pulse, fit.accent] {
            assert_eq!(take.envelope.eighth_db.len(), 8);
            assert_eq!(take.mix.len(), len);

            for ((&x, &y), &z) in bass.iter().zip(&take.layer).zip(&take.mix) {
                assert_eq!(x + y, z);
            }

            let projection: f64 = take
                .layer
                .iter()
                .zip(&bass)
                .map(|(x, y)| f64::from(x * y))
                .sum();

            assert!((projection / len as f64).abs() < 1e-7);
        }
    }
}
