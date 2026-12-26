//! Compare retimings of an existing, clean, recorded low voice.
//! Group six repetitions into two trios, with one shared shape per trio.
pub mod phrase;
pub mod pluck;
pub mod waves;

use super::{FftPlanner, MS, RATE, TAU};
use music_clip::Clip;
use rustfft::num_complex::Complex64;
use serde::Serialize;

const EDGE: usize = 30 * MS;
const STEP: usize = 2 * MS;
const OFFSETS: [f64; 4] = [1.0, -1.0, 2.0, -2.0];

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub enum Model {
    Fixed,
    Gain,
    Pitch,
    PitchGain,
    Pair,
    FreePair,
    Triple,
    Five,
}

#[derive(Clone, Copy, Serialize)]
pub struct Shape {
    pub carrier_hz: f64,
    /// Cosine, sine, then their second harmonics, referenced to beat zero.
    pub phase_radians: [f64; 4],
    pub gain_linear: [f64; 4],
    /// Signed offset of the first additional copy. The remaining copies
    /// use the opposite and double offsets.
    pub spacing_hz: f64,
    /// In-phase and quadrature gains relative to the carrier at trio start.
    pub layers: [[f64; 2]; 4],
}

#[derive(Serialize)]
pub struct Fit {
    pub model: Model,
    pub shapes: Vec<Shape>,
    pub omitted: Vec<Trial>,
    pub mean_match: f64,
    #[serde(skip)]
    pub low: Vec<f32>,
}

#[derive(Serialize)]
pub struct Trial {
    pub note: usize,
    pub start_frame: usize,
    pub end_frame: usize,
    pub trained_on_other_two: Shape,
    pub shape_match: f64,
    pub level_correlation: Option<f64>,
}

pub struct Comparison {
    pub reference_low: Vec<f32>,
    pub fits: Vec<Fit>,
}

// Zero-phase band split, with a flat passband around the fundamental.
// Positive frequencies only give the analytic signal for phase registration.
fn isolate(samples: &[f32], hz: f64) -> Vec<Complex64> {
    partial(samples, hz, 1)
}

fn partial(samples: &[f32], hz: f64, harmonic: usize) -> Vec<Complex64> {
    let size = (samples.len() + RATE).next_power_of_two();
    let mut spectrum = vec![Complex64::default(); size];

    for (bin, &x) in spectrum.iter_mut().zip(samples) {
        bin.re = x as f64;
    }

    let mut planner = FftPlanner::new();
    planner.plan_fft_forward(size).process(&mut spectrum);

    let rise = |x: f64| 0.5 - 0.5 * (0.5 * TAU * x.clamp(0.0, 1.0)).cos();

    for (i, bin) in spectrum.iter_mut().enumerate() {
        let ratio = i as f64 * RATE as f64 / size as f64 / hz - (harmonic - 1) as f64;
        let weight = rise((ratio - 0.35) / 0.25) * rise((1.7 - ratio) / 0.36);

        *bin *= weight * 2.0 / size as f64;
    }

    planner.plan_fft_inverse(size).process(&mut spectrum);
    spectrum.truncate(samples.len());

    spectrum
}

struct Recording<'a> {
    samples: &'a [f32],
    period: f64,
    cycles: f64,
}

impl Recording<'_> {
    // Wrap only whole periods inside the sustained part of this very note.
    // Both quadratures are interpolated PCM, a quarter period apart.
    fn read(&self, cycles: f64) -> Complex64 {
        let sample = |at: f64| {
            let position = at.rem_euclid(self.cycles) * self.period;
            let i = position as usize;
            let a = self.samples[i] as f64;
            let b = self.samples[i + 1] as f64;

            a + (b - a) * position.fract()
        };

        Complex64::new(sample(cycles), sample(cycles - 0.25))
    }
}

struct Point {
    elapsed: f64,
    beat: [f64; 4],
    target: Complex64,
}

struct Segment<'a> {
    note: usize,
    start: usize,
    end: usize,
    origin: usize,
    rate: f64,
    recording: Recording<'a>,
    points: Vec<Point>,
}

fn sub_weight(length: usize, j: usize) -> f64 {
    let edge = j.min(length - 1 - j);

    0.5 - 0.5 * (0.5 * TAU * edge.min(EDGE) as f64 / EDGE as f64).cos()
}

impl Segment<'_> {
    fn point(&self, frame: usize, target: Complex64) -> Point {
        let (s, c) = (TAU * self.rate * frame as f64 / RATE as f64).sin_cos();

        Point {
            elapsed: (frame - self.origin) as f64 / RATE as f64,
            beat: [c, s, c * c - s * s, 2.0 * c * s],
            target,
        }
    }

    fn read(&self, shape: Shape, p: &Point) -> Complex64 {
        let dot = |v: [f64; 4]| v.into_iter().zip(p.beat).map(|(a, b)| a * b).sum::<f64>();
        let cycles = shape.carrier_hz * p.elapsed;
        let main = self.recording.read(cycles + dot(shape.phase_radians) / TAU);

        if shape.spacing_hz == 0.0 {
            return main * (1.0 + dot(shape.gain_linear)).max(0.0);
        }

        let mut sum = main;

        for (offset, [re, im]) in OFFSETS.into_iter().zip(shape.layers) {
            if re != 0.0 || im != 0.0 {
                let at = cycles + offset * shape.spacing_hz * p.elapsed;
                sum += self.recording.read(at) * Complex64::new(re, im);
            }
        }

        sum
    }

    // Normalised complex projection removes a constant phase and level per
    // note. The phase trajectory and relative dynamics remain testable.
    fn measure(&self, shape: Shape) -> Stats {
        let mut stats = Stats::default();

        for p in &self.points {
            let y = self.read(shape, p);
            stats.xy += p.target * y.conj();
            stats.xx += p.target.norm_sqr();
            stats.yy += y.norm_sqr();
        }

        stats
    }

    fn level_correlation(&self, shape: Shape) -> Option<f64> {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut xy = 0.0;

        for p in &self.points {
            let a = p.target.norm();
            let b = self.read(shape, p).norm();
            x += a;
            y += b;
            xy += a * b;
        }

        let stats = self.measure(shape);
        let n = self.points.len() as f64;
        let vx = stats.xx - x * x / n;
        let vy = stats.yy - y * y / n;

        if vx < stats.xx * 1e-5 || vy < stats.yy * 1e-5 {
            return None;
        }

        Some((xy - x * y / n) / (vx * vy).sqrt())
    }

    fn matched(&self, low: &[f32], shape: Shape) -> Vec<f64> {
        let stats = self.measure(shape);
        let phase = stats.xy / stats.xy.norm().max(1e-15);
        let mut replacement = Vec::with_capacity(self.end - self.start);
        let mut old_power = 0.0;
        let mut new_power = 0.0;

        for (i, &old) in low.iter().enumerate().take(self.end).skip(self.start) {
            let p = self.point(i, Complex64::default());
            let y = (self.read(shape, &p) * phase).re;
            replacement.push(y);

            if i >= self.start + EDGE && i < self.end - EDGE {
                old_power += (old as f64).powi(2);
                new_power += y * y;
            }
        }

        let gain = (old_power / new_power.max(1e-15)).sqrt();

        for y in &mut replacement {
            *y *= gain;
        }

        replacement
    }

    fn weight(&self, j: usize) -> f64 {
        sub_weight(self.end - self.start, j)
    }

    fn edit(&self, low: &mut [f32], shape: Shape) {
        for (j, y) in self.matched(low, shape).into_iter().enumerate() {
            let sample = &mut low[self.start + j];

            *sample += (self.weight(j) * (y - *sample as f64)) as f32;
        }
    }
}

#[derive(Default)]
struct Stats {
    xx: f64,
    yy: f64,
    xy: Complex64,
}

impl Stats {
    fn score(&self) -> f64 {
        self.xy.norm_sqr() / (self.xx * self.yy).max(1e-24)
    }
}

fn optimise(model: Model, notes: &[&Segment<'_>], nominal: f64) -> Shape {
    let rate = notes[0].rate;
    let layers = match model {
        Model::Pair | Model::FreePair => 1,
        Model::Triple => 2,
        Model::Five => 4,
        _ => 0,
    };

    let pitch = matches!(model, Model::Pitch | Model::PitchGain);
    let gain = matches!(model, Model::Gain | Model::PitchGain);

    let score = |shape: Shape| notes.iter().map(|n| n.measure(shape).score()).sum::<f64>();

    let mut best = Shape {
        carrier_hz: nominal,
        phase_radians: [0.0; 4],
        gain_linear: [0.0; 4],
        spacing_hz: 0.0,
        layers: [[0.0; 2]; 4],
    };

    let mut highest = score(best);

    // Coarse search through the local peaks, including either component
    // being louder. Then refine at progressively finer resolution.
    for k in -32..=32 {
        let mut trial = Shape {
            carrier_hz: nominal + k as f64 * 0.25,
            ..best
        };

        trial.layers = [[0.0; 2]; 4];
        trial.spacing_hz = 0.0;
        let value = score(trial);

        if value > highest {
            highest = value;
            best = trial;
        }

        if layers > 0 {
            for sign in [-1.0, 1.0] {
                trial.spacing_hz = sign * rate;

                for phase in 0..8 {
                    let (sin, cos) = (phase as f64 * TAU / 8.0).sin_cos();
                    trial.layers[0] = [0.65 * cos, 0.65 * sin];
                    let value = score(trial);

                    if value > highest {
                        highest = value;
                        best = trial;
                    }
                }
            }
        }
    }

    if layers > 0 && best.spacing_hz == 0.0 {
        best.spacing_hz = -rate;
    }

    enum Axis {
        Frequency,
        Phase(usize),
        Gain(usize),
        Layer(usize, usize),
        Spacing,
    }

    let mut axes = vec![(Axis::Frequency, 0.2)];

    for (i, step) in [0.2, 0.2, 0.1, 0.1].into_iter().enumerate() {
        if pitch {
            axes.push((Axis::Phase(i), step));
        }

        if gain {
            axes.push((Axis::Gain(i), step));
        }
    }

    for i in 0..layers {
        axes.extend([(Axis::Layer(i, 0), 0.2), (Axis::Layer(i, 1), 0.2)]);
    }

    if model == Model::FreePair {
        axes.push((Axis::Spacing, 0.1));
    }

    for scale in [1.0, 0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625] {
        for _ in 0..24 {
            let previous = highest;

            for (axis, step) in &axes {
                for direction in [-1.0, 1.0] {
                    let mut trial = best;
                    let change = direction * step * scale;

                    match axis {
                        Axis::Frequency => trial.carrier_hz += change,
                        Axis::Phase(i) => trial.phase_radians[*i] += change,
                        Axis::Gain(i) => trial.gain_linear[*i] += change,
                        Axis::Layer(i, j) => trial.layers[*i][*j] += change,
                        Axis::Spacing => trial.spacing_hz += change,
                    }

                    let [a, b, c, d] = trial.phase_radians;
                    let peak = rate * (a.hypot(b) + 2.0 * c.hypot(d));

                    if (trial.carrier_hz - nominal).abs() > 8.0
                        || peak > nominal * 0.48
                        || trial.layers.iter().any(|[x, y]| x * x + y * y > 1.0)
                        || (layers > 0 && (trial.spacing_hz.abs() - rate).abs() > 1.5)
                    {
                        continue;
                    }

                    let value = score(trial);

                    if value > highest {
                        highest = value;
                        best = trial;
                    }
                }
            }

            if highest == previous {
                break;
            }
        }
    }

    best
}

/// Inputs are mono 48 kHz and share beat zero. The source should be a
/// sustained sine recording of the same six notes at their nominal pitch.
pub fn compare(
    reference: &[f32],
    source: &[f32],
    clip: &Clip,
    bpm: f64,
    pitch: u8,
) -> Result<Comparison, &'static str> {
    let hz = 440.0 * 2f64.powf((f64::from(pitch) - 69.0) / 12.0);

    if clip.ppq == 0
        || !(60.0..=240.0).contains(&bpm)
        || !(30.0..=60.0).contains(&hz)
        || reference.iter().chain(source).any(|x| !x.is_finite())
    {
        return Err("Expected finite recordings, metrical MIDI, 60–240 BPM and 30–60 Hz");
    }

    let period = RATE as f64 / hz;
    let frame =
        |tick: u32| (tick as f64 * RATE as f64 * 60.0 / bpm / clip.ppq as f64).round() as usize;
    let mut notes = Vec::new();
    let mut origin = 0;
    let mut previous_end = 0;

    for (i, note) in clip
        .notes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.pitch == pitch)
    {
        let start = frame(note.start);
        let end = frame(
            note.start
                .checked_add(note.duration)
                .ok_or("Invalid note end")?,
        );

        if start < previous_end || end > reference.len().min(source.len()) || end < start + 300 * MS
        {
            return Err("Need aligned non-overlapping notes of at least 300 ms");
        }

        if notes.len() % 3 == 0 {
            origin = start;
        }

        previous_end = end;
        let samples = &source[start + 100 * MS..end - EDGE];

        if super::power(samples) < 1e-10 {
            return Err("Silent source note");
        }

        let recording = Recording {
            samples,
            period,
            cycles: ((samples.len() - 2) as f64 / period).floor(),
        };

        notes.push(Segment {
            note: i + 1,
            start,
            end,
            origin,
            rate: bpm / 30.0,
            recording,
            points: Vec::new(),
        });
    }

    if notes.len() != 6 {
        return Err("Expected six notes of the selected pitch");
    }

    let band = isolate(reference, hz);

    for n in &mut notes {
        n.points = (n.start + EDGE..n.end - EDGE)
            .step_by(STEP)
            .map(|i| n.point(i, band[i]))
            .collect();

        if n.points.iter().all(|p| p.target.norm_sqr() < 1e-10) {
            return Err("Silent reference note");
        }
    }

    let reference_low: Vec<_> = band.iter().map(|x| x.re as f32).collect();
    let mut fits = Vec::new();

    for model in [
        Model::Fixed,
        Model::Gain,
        Model::Pitch,
        Model::PitchGain,
        Model::Pair,
        Model::FreePair,
        Model::Triple,
        Model::Five,
    ] {
        let mut low = reference_low.clone();
        let mut shapes = Vec::new();
        let mut omitted = Vec::new();

        for trio in notes.as_chunks::<3>().0 {
            let shape = optimise(model, &[&trio[0], &trio[1], &trio[2]], hz);
            shapes.push(shape);

            for (i, n) in trio.iter().enumerate() {
                let training = [&trio[(i + 1) % 3], &trio[(i + 2) % 3]];
                let prediction = optimise(model, &training, hz);

                omitted.push(Trial {
                    note: n.note,
                    start_frame: n.start,
                    end_frame: n.end,
                    trained_on_other_two: prediction,
                    shape_match: n.measure(prediction).score(),
                    level_correlation: n.level_correlation(prediction),
                });

                n.edit(&mut low, shape);
            }
        }

        let mean_match = omitted.iter().map(|x| x.shape_match).sum::<f64>() / omitted.len() as f64;

        fits.push(Fit {
            model,
            shapes,
            omitted,
            mean_match,
            low,
        });
    }

    Ok(Comparison {
        reference_low,
        fits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_clip::Note;

    #[test]
    fn interpolates_and_wraps_both_quadratures() {
        let recording = Recording {
            samples: &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0],
            period: 4.0,
            cycles: 1.0,
        };

        assert_eq!(recording.read(0.125), Complex64::new(0.5, 3.5));
        assert_eq!(recording.read(-0.125), recording.read(3.875));
    }

    #[test]
    fn projection_ignores_constant_phase_and_level_only() {
        let mut stats = Stats {
            xx: 8.0,
            yy: 2.0,
            xy: Complex64::new(0.0, 4.0),
        };

        assert_eq!(stats.score(), 1.0);
        stats.xy = Complex64::new(2.0, 2.0);
        assert_eq!(stats.score(), 0.5);
        assert_eq!(Stats::default().score(), 0.0);
    }

    #[test]
    fn requires_aligned_sustained_recordings() {
        let clip = Clip {
            ppq: 480,
            length: 480,
            notes: vec![Note {
                pitch: 27,
                velocity: 100,
                start: 0,
                duration: 480,
            }],
        };

        let silence = vec![0.0; RATE];

        assert_eq!(
            compare(&silence, &silence, &clip, 174.0, 27).err(),
            Some("Silent source note")
        );

        assert_eq!(
            compare(&silence, &[], &clip, 174.0, 27).err(),
            Some("Need aligned non-overlapping notes of at least 300 ms")
        );
    }

    #[test]
    fn edit_preserves_boundaries_and_matches_interior_power() {
        let data: Vec<_> = (0..8000).map(|i| (i % 97) as f32 / 100.0).collect();

        let mut segment = Segment {
            start: 100,
            end: 7900,
            origin: 100,
            note: 1,
            rate: 5.8,
            recording: Recording {
                samples: &data,
                cycles: 6.0,
                period: 1200.0,
            },
            points: Vec::new(),
        };

        let inside = segment.start + EDGE..segment.end - EDGE;

        segment.points = inside
            .clone()
            .step_by(STEP)
            .map(|i| segment.point(i, Complex64::new(data[i] as f64, 0.0)))
            .collect();

        let mut edited = data.clone();
        let shape = optimise(Model::Fixed, &[&segment], 40.0);
        segment.edit(&mut edited, shape);

        assert_eq!(&edited[..=segment.start], &data[..=segment.start]);
        assert_eq!(&edited[segment.end - 1..], &data[segment.end - 1..]);
        assert_ne!(edited[inside.clone()], data[inside.clone()]);

        let difference = crate::power(&edited[inside.clone()]) - crate::power(&data[inside]);

        assert!(difference.abs() < 1e-7);
    }
}
