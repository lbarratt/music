//! Replay a frozen bass treatment on aligned recordings of the same clip.
use super::{MS, isolate, pluck, sub_weight};
use crate::{NoteReport, curves, power, shaping};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
pub struct Frozen {
    pub bpm: f64,
    pub edges: pluck::Edges,
    pub notes: Vec<pluck::Automation>,
    pub baseline: shaping::Settings,
    pub pitch_trim_db: BTreeMap<u8, f64>,
    pub makeup_db: f64,
}

/// The alignment tool minimises error against Sine, so different shapes can
/// differ by a few samples. Match exact first nonzero PCM to the Saw 3 take.
pub fn align<'a>(
    control: &[f32],
    take: &'a [f32],
    frames: usize,
) -> Result<(&'a [f32], usize), &'static str> {
    let onset = |x: &[f32]| x.iter().position(|v| *v != 0.0).ok_or("Silent recording");

    let shift = onset(take)?
        .checked_sub(onset(control)?)
        .filter(|&n| n <= 16)
        .ok_or("Unexpected offset from Saw 3")?;

    let aligned = take
        .get(shift..)
        .and_then(|x| x.get(..frames))
        .ok_or("Truncated recording")?;

    Ok((aligned, shift))
}

impl Frozen {
    pub fn filter(&self, dry: &[f32], notes: &[NoteReport]) -> Result<Vec<f32>, &'static str> {
        if self.notes.len() != notes.len()
            || notes.is_empty()
            || !(90.0..=200.0).contains(&self.bpm)
        {
            return Err("Mismatched automation and note count or tempo");
        }

        let mut previous = 0;

        for (i, (n, saved)) in notes.iter().zip(&self.notes).enumerate() {
            if saved.note != i + 1
                || n.start_frame != saved.start_frame
                || n.end_frame != saved.end_frame
                || n.start_frame < previous
                || n.end_frame > dry.len()
                || n.end_frame.saturating_sub(n.start_frame) < 120 * MS
                || saved.pulses.is_empty()
                || !self.pitch_trim_db.contains_key(&n.pitch)
            {
                return Err("Frozen controls do not match the recorded phrase");
            }

            previous = n.end_frame;
        }

        let mut audio = shaping::process(dry, self.bpm, self.baseline);
        curves::apply_trims(&mut audio, notes, &self.pitch_trim_db);

        let makeup = 10.0_f64.powf(self.makeup_db / 20.0) as f32;

        for x in &mut audio {
            *x *= makeup;
        }

        Ok(audio)
    }

    /// Subtract the calibrated control before processing. The frozen saw
    /// crossover, harmonic gains and edge fades are linear for fixed settings.
    /// Adding their response to the difference preserves the exact sub in A.
    pub fn substitute(
        &self,
        original: &[f32],
        control: &[f32],
        next: &[f32],
        notes: &[NoteReport],
    ) -> Result<Vec<f32>, &'static str> {
        if original.len() != control.len() || original.len() != next.len() {
            return Err("Recordings must have equal lengths");
        }

        let delta: Vec<_> = next.iter().zip(control).map(|(a, b)| a - b).collect();
        let filtered = self.filter(&delta, notes)?;
        let mut body = filtered.clone();
        let pitches: BTreeSet<_> = notes.iter().map(|n| n.pitch).collect();

        for pitch in pitches {
            let hz = 440.0 * 2f64.powf((pitch as f64 - 69.0) / 12.0);
            let low = isolate(&filtered, hz);

            for n in notes.iter().filter(|n| n.pitch == pitch) {
                let length = n.end_frame - n.start_frame;

                for i in n.start_frame..n.end_frame {
                    body[i] -= low[i].re as f32 * sub_weight(length, i - n.start_frame) as f32;
                }
            }
        }

        let mut processed = body.clone();

        for (n, saved) in notes.iter().zip(&self.notes) {
            let hz = 440.0 * 2f64.powf((n.pitch as f64 - 69.0) / 12.0);

            pluck::tone_delta(&body, saved, hz, self.bpm, &mut processed);
        }

        pluck::apply_edges(&self.notes, &mut processed, self.edges, true);

        for (y, &x) in processed.iter_mut().zip(original) {
            *y += x;
        }

        Ok(processed)
    }
}

/// Calibrate once on the control. Retain relative oscillator levels across takes.
pub fn calibration(input: &[f32], saved: &[f32]) -> Result<f32, &'static str> {
    if input.len() != saved.len() || input.is_empty() || power(input) <= 1e-10 {
        return Err("Missing control signal");
    }

    let gain = (power(saved) / power(input)).sqrt() as f32;

    if !gain.is_finite()
        || gain <= 0.0
        || input
            .iter()
            .zip(saved)
            .any(|(&x, &y)| (x * gain - y).abs() > 3e-7)
    {
        return Err("Saw 3 control does not match the saved release recording");
    }

    Ok(gain)
}

/// Time-local log power for a frozen-phrase search. Bands 0–5 are centred
/// on each note's first six partials. The final four use fixed Hz boundaries.
pub fn fingerprint(samples: &[f32], notes: &[NoteReport]) -> Vec<[f32; 10]> {
    const WINDOW: usize = 100 * MS;
    let mut spectrum = crate::Spectrum::new(WINDOW, WINDOW);
    let mut frames = Vec::new();

    for note in notes {
        let hz = 440.0 * 2f64.powf((note.pitch as f64 - 69.0) / 12.0);

        for section in samples[note.start_frame..note.end_frame]
            .windows(WINDOW)
            .step_by(25 * MS)
        {
            let mut bands = [0.0; 10];

            for (k, p) in spectrum.powers(section).take(500).enumerate() {
                let f = k as f64 * 10.0;
                let h = (f / hz).round() as usize;

                if (1..=6).contains(&h) {
                    bands[h - 1] += p;
                }

                match k {
                    25..40 => bands[6] += p,
                    40..60 => bands[7] += p,
                    60..200 => bands[8] += p,
                    200..500 => bands[9] += p,
                    _ => {}
                }
            }

            // Hann mean square 3/8 and one-sided power.
            frames
                .push(bands.map(|p| crate::db(p * 16.0 / (3.0 * (WINDOW * WINDOW) as f64)) as f32));
        }
    }

    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alignment_retains_control_silence_and_checks_length() {
        let a = [0.0, 0.1, 0.2];
        let b = [0.0, 0.0, 0.3, 0.4];

        assert_eq!(align(&a, &b, 3).unwrap(), (&b[1..], 1));
        assert!(align(&a, &b, 4).is_err());
        assert!(align(&a, &[0.0; 4], 3).is_err());
        assert!(align(&b, &a, 2).is_err());
    }

    #[test]
    fn calibration_rejects_different_shapes_at_equal_power() {
        let raw = [0.0, 0.1, -0.1];

        assert_eq!(calibration(&raw, &[0.0, 0.2, -0.2]), Ok(2.0));
        assert!(calibration(&raw, &[0.0, -0.1, 0.1]).is_err());
    }

    #[test]
    fn fingerprint_splits_sustained_upper_energy_from_lower_partials() {
        let samples: Vec<_> = (0..6000)
            .map(|i| (std::f64::consts::TAU * i as f64 / 48.0).sin() as f32)
            .collect();

        let note = NoteReport {
            pitch: 33,
            start_frame: 0,
            end_frame: samples.len(),
            reference_bands: [0.0; 5],
            patch_bands: [0.0; 5],
            distance: 0.0,
            reference_release_db: None,
            patch_release_db: None,
        };

        let frames = fingerprint(&samples, &[note]);

        assert_eq!(frames.len(), 2);
        assert!((frames[0][8] + 3.01).abs() < 0.01);
        assert!(frames[0][3] < -90.0 && frames[1][7] < -90.0);
    }
}
