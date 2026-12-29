//! MIDI locates analysis windows. Shared partials can contribute to any band.
//! A positive difference means more power in the candidate.
use super::hann;
use music_clip::Clip;
use rustfft::{FftPlanner, num_complex::Complex64};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct Settings<'a> {
    pub bpm: f64,
    pub window_ms: f64,
    pub harmonics: u8,
    /// Additional fixed bands as (centre Hz, half-width Hz).
    pub bands: &'a [(f64, f64)],
}

#[derive(Debug, Serialize)]
pub struct Window {
    pub start_tick: u32,
    pub start_frame: usize,
    pub frames: usize,
    pub total: Levels,
    pub notes: Vec<Voice>,
    pub bands: Vec<Band>,
}

#[derive(Debug, Serialize)]
pub struct Voice {
    pub pitch: u8,
    pub velocity: u8,
    /// Fundamental first. Omit harmonics whose bands cross Nyquist.
    pub harmonics: Vec<Band>,
    /// One-based partial numbers whose bands intersect a partial of another
    /// sounding MIDI note. These levels can be useful but are ambiguous.
    pub shared_harmonics: Vec<u8>,
}

fn fundamental(pitch: u8) -> f64 {
    440. * 2_f64.powf((f64::from(pitch) - 69.) / 12.)
}

fn half_width(hz: f64) -> f64 {
    (hz * 0.024).round().max(12.)
}

// An octave above an active note shares its second harmonic even when the
// caller only requested measurements at the fundamentals.
fn overlaps(hz: f64, other: f64, nyquist: f64) -> bool {
    let ratio = hz / other;

    [ratio.floor(), ratio.ceil()].into_iter().any(|partial| {
        let centre = partial * other;

        partial >= 1.
            && centre <= nyquist
            && (hz.round() - centre.round()).abs() <= half_width(hz) + half_width(centre)
    })
}

#[derive(Debug, Serialize)]
pub struct Band {
    pub centre_hz: f64,
    pub half_width_hz: f64,
    pub levels: Levels,
    /// Change in the band's share of total window power. Undefined for silence.
    pub relative_db: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Levels {
    pub reference_dbfs: f64,
    pub candidate_dbfs: f64,
    pub delta_db: f64,
    /// Change from stereo mean power to the mono sum (L + R) / 2, per input.
    /// Undefined when that input is silent in the measured bins.
    pub reference_fold_db: Option<f64>,
    pub candidate_fold_db: Option<f64>,
}

#[derive(Clone, Copy, Default)]
struct Power {
    mid: f64,
    side: f64,
}

impl Power {
    fn sum(bins: &[Self]) -> Self {
        bins.iter().fold(Self::default(), |mut total, bin| {
            total.mid += bin.mid;
            total.side += bin.side;

            total
        })
    }

    fn stereo(self) -> f64 {
        // M² + S² = (L² + R²) / 2 for half-gain sum and difference.
        self.mid + self.side
    }

    fn fold_db(self) -> Option<f64> {
        let stereo = self.stereo();

        (stereo > 1e-15).then(|| 10. * (self.mid / stereo).max(1e-15).log10())
    }
}

impl Levels {
    fn new(reference: Power, candidate: Power) -> Self {
        let reference_dbfs = 10. * reference.stereo().max(1e-15).log10();
        let candidate_dbfs = 10. * candidate.stereo().max(1e-15).log10();

        Self {
            reference_dbfs,
            candidate_dbfs,
            delta_db: candidate_dbfs - reference_dbfs,
            reference_fold_db: reference.fold_db(),
            candidate_fold_db: candidate.fold_db(),
        }
    }
}

fn channel_power(
    audio: &[[f32; 2]],
    weights: &[f64],
    fft: &dyn rustfft::Fft<f64>,
    buffer: &mut [Complex64],
    scratch: &mut [Complex64],
) -> Vec<Power> {
    let size = buffer.len();
    let scale = 1. / (size as f64 * weights.iter().map(|x| x * x).sum::<f64>());
    let mut power = vec![Power::default(); size / 2 + 1];

    for sign in [1., -1.] {
        buffer.fill(Complex64::default());

        for ((bin, frame), weight) in buffer.iter_mut().zip(audio).zip(weights) {
            bin.re = (f64::from(frame[0]) + sign * f64::from(frame[1])) * 0.5 * weight;
        }

        fft.process_with_scratch(buffer, scratch);

        // Only DC and the even-length Nyquist bin have no mirror.
        for (i, p) in power.iter_mut().enumerate() {
            let factor = if i == 0 || 2 * i == size { 1. } else { 2. };
            let bin = factor * scale * buffer[i].norm_sqr();

            if sign > 0. {
                p.mid = bin;
            } else {
                p.side = bin;
            }
        }
    }

    power
}

/// Compare aligned native-rate stereo frames, averaging channel powers.
/// Group chord members with identical windows. Stop at note-off or window_ms.
pub fn compare(
    clip: &Clip,
    reference: &[[f32; 2]],
    candidate: &[[f32; 2]],
    rate: u32,
    settings: Settings<'_>,
) -> Result<Vec<Window>, &'static str> {
    let nyquist = f64::from(rate) / 2.;

    if rate == 0
        || rate > 384_000
        || reference.len() != candidate.len()
        || reference.is_empty()
        || reference
            .iter()
            .chain(candidate)
            .flatten()
            .any(|x| !x.is_finite())
    {
        return Err("Expected equal nonempty finite audio at up to 384 kHz");
    }

    if clip.ppq == 0
        || clip.notes.is_empty()
        || !settings.bpm.is_finite()
        || settings.bpm <= 0.
        || !settings.window_ms.is_finite()
        || settings.window_ms <= 0.
        || settings.window_ms > 1000.
        || settings.harmonics == 0
    {
        return Err("Expected notes, positive PPQ, BPM, harmonic count and window up to 1000 ms");
    }

    if settings
        .bands
        .iter()
        .any(|&(f, w)| !(w >= 1. && f >= w && f + w <= nyquist))
    {
        return Err("Bands need half-width >= 1 Hz and must fit between DC and Nyquist");
    }

    let frames_per_tick = 60. * f64::from(rate) / settings.bpm / f64::from(clip.ppq);
    let limit = (settings.window_ms * f64::from(rate) / 1000.).round() as usize;
    let frame = |tick: u32| (f64::from(tick) * frames_per_tick).round() as usize;
    let mut groups = BTreeMap::new();
    let mut spans = Vec::new();

    for (id, note) in clip.notes.iter().enumerate() {
        let end = note
            .start
            .checked_add(note.duration)
            .ok_or("Tick overflow")?;

        let start = frame(note.start);
        let stop = frame(end).min(start.saturating_add(limit));

        if end > clip.length
            || note.pitch > 127
            || stop > reference.len()
            || stop.saturating_sub(start) < 4
        {
            return Err("Note outside clip or audio, or fewer than four analysis frames");
        }

        spans.push((start, frame(end), id, fundamental(note.pitch)));

        groups
            .entry((note.start, start, stop))
            .or_insert_with(Vec::new)
            .push(id);
    }

    spans.sort_by_key(|span| span.0);
    let mut pending = spans.into_iter().peekable();
    let mut active = Vec::new();

    // Zero padding to one second provides a 1 Hz sampling grid, not 1 Hz resolution.
    let size = rate as usize;
    let fft = FftPlanner::new().plan_fft_forward(size);
    let mut buffer = vec![Complex64::default(); size];
    let mut scratch = vec![Complex64::default(); fft.get_inplace_scratch_len()];
    let mut windows = Vec::with_capacity(groups.len());

    for ((start_tick, start_frame, stop), group) in groups {
        // Keep held notes through their actual note-off, even if their own
        // analysis window ended earlier. Check later starts inside this window too.
        while let Some(span) = pending.next_if(|span| span.0 < stop) {
            active.push(span);
        }

        active.retain(|span| span.1 > start_frame);

        let frames = stop - start_frame;
        let weights = hann(frames);

        let mut spectrum = |audio: &[[f32; 2]]| {
            channel_power(
                &audio[start_frame..stop],
                &weights,
                fft.as_ref(),
                &mut buffer,
                &mut scratch,
            )
        };

        let a = spectrum(reference);
        let b = spectrum(candidate);
        let total = Levels::new(Power::sum(&a), Power::sum(&b));

        let measure = |centre_hz: f64, half_width_hz: f64| {
            let range = (centre_hz - half_width_hz).round() as usize
                ..=((centre_hz + half_width_hz).round() as usize).min(size / 2);

            let levels = Levels::new(Power::sum(&a[range.clone()]), Power::sum(&b[range]));

            let relative_db = (total.reference_dbfs > -150. && total.candidate_dbfs > -150.)
                .then_some(levels.delta_db - total.delta_db);

            Band {
                centre_hz,
                half_width_hz,
                levels,
                relative_db,
            }
        };

        let mut notes = Vec::with_capacity(group.len());

        for id in group {
            let note = &clip.notes[id];
            let pitch_hz = fundamental(note.pitch);
            let mut harmonics = Vec::new();
            let mut shared_harmonics = Vec::new();

            for h in 1..=settings.harmonics {
                let f = pitch_hz * f64::from(h);
                let width = half_width(f);

                if f.round() + width > nyquist {
                    break;
                }

                if active.iter().any(|&(on, _, other, freq)| {
                    other != id && on < stop && overlaps(f, freq, nyquist)
                }) {
                    shared_harmonics.push(h);
                }

                harmonics.push(measure(f.round(), width));
            }

            notes.push(Voice {
                pitch: note.pitch,
                velocity: note.velocity,
                harmonics,
                shared_harmonics,
            });
        }

        let bands = settings.bands.iter().map(|&(f, w)| measure(f, w)).collect();

        windows.push(Window {
            start_tick,
            start_frame,
            frames,
            total,
            notes,
            bands,
        });
    }

    Ok(windows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_clip::Note;
    use std::f64::consts::TAU;

    fn chord() -> Clip {
        Clip {
            ppq: 100,
            length: 60,
            notes: [69, 81]
                .map(|pitch| Note {
                    pitch,
                    velocity: 95,
                    start: 10,
                    duration: 50,
                })
                .into(),
        }
    }

    fn settings() -> Settings<'static> {
        Settings {
            bpm: 60.,
            window_ms: 200.,
            harmonics: 3,
            bands: &[(880., 24.)],
        }
    }

    #[test]
    fn measures_channel_power_and_shared_partials_once_per_window() {
        let mut reference = vec![[0.; 2]; 2400];
        let mut candidate = reference.clone();

        for i in 400..2400 {
            let phase = TAU * 440. * i as f64 / 4000.;
            let low = phase.sin() as f32 * 0.5;
            let high = (phase * 2.).sin() as f32 * 0.25;
            reference[i] = [low + high, -low - high];
            candidate[i] = [low + high * 2.; 2];
        }

        let rows = compare(&chord(), &reference, &candidate, 4000, settings()).unwrap();
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!((row.start_frame, row.frames), (400, 800));
        assert_eq!(row.notes[0].shared_harmonics, [2]);
        assert_eq!(row.notes[1].shared_harmonics, [1, 2]);

        let low = &row.notes[0].harmonics[0].levels;
        assert!((low.reference_dbfs + 9.031).abs() < 0.001);
        assert!(low.delta_db.abs() < 0.001);
        assert_eq!(low.reference_fold_db, Some(-150.));
        assert_eq!(low.candidate_fold_db, Some(0.));

        let high = &row.notes[1].harmonics;
        assert_eq!(high.len(), 2);
        assert!((high[0].levels.delta_db - 6.0206).abs() < 0.001);
        assert!((high[0].relative_db.unwrap() - 3.9794).abs() < 0.001);

        assert_eq!(
            high[0].levels.delta_db,
            row.notes[0].harmonics[1].levels.delta_db
        );

        assert!((high[0].levels.delta_db - row.bands[0].levels.delta_db).abs() < 0.001);
    }

    #[test]
    fn fold_down_distinguishes_frequencies_and_ignores_gain() {
        let mut reference = vec![[0.; 2]; 2400];
        let mut candidate = reference.clone();

        for i in 400..2400 {
            let phase = TAU * 440. * i as f64 / 4000.;
            let centre = phase.sin() as f32 * 0.25;
            let left = (phase * 2.).sin() as f32 * 0.25;
            reference[i] = [centre + left, centre];
            candidate[i] = reference[i].map(|v| 0.25 * v);
        }

        let rows = compare(&chord(), &reference, &candidate, 4000, settings()).unwrap();
        let window = &rows[0];
        let low = &window.notes[0].harmonics[0].levels;
        let high = &window.bands[0].levels;

        assert!(low.candidate_fold_db.unwrap().abs() < 0.001);
        assert!((high.reference_fold_db.unwrap() + 3.0103).abs() < 0.001);
        assert_eq!(high.reference_fold_db, high.candidate_fold_db);
        assert!((window.total.candidate_fold_db.unwrap() + 0.7918).abs() < 0.001);
    }

    #[test]
    fn overlap_uses_note_lifetimes_and_excludes_touching_boundaries() {
        let audio = vec![[0.; 2]; 2400];
        let mut clip = chord();
        clip.notes[1].start = 35;
        clip.notes[1].duration = 20;
        let settings = Settings {
            harmonics: 1,
            ..settings()
        };
        let rows = compare(&clip, &audio, &audio, 4000, settings).unwrap();

        assert_eq!(rows[1].notes[0].shared_harmonics, [1]);

        clip.notes[0].duration = 25;
        let rows = compare(&clip, &audio, &audio, 4000, settings).unwrap();
        assert!(rows[1].notes[0].shared_harmonics.is_empty());

        clip.notes[0].pitch = 81;
        clip.notes[1].pitch = 69;
        clip.notes[1].start = 20;
        let rows = compare(&clip, &audio, &audio, 4000, settings).unwrap();
        assert_eq!(rows[0].notes[0].shared_harmonics, [1]);
    }

    #[test]
    fn respects_note_off_and_reports_silence_without_relative_levels() {
        let mut clip = chord();
        clip.notes[0].duration = 5;
        let audio = vec![[0.; 2]; 1200];

        let rows = compare(&clip, &audio, &audio, 4000, settings()).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].frames, 200);
        assert_eq!(rows[0].bands[0].relative_db, None);
        assert_eq!(rows[0].total.reference_dbfs, -150.);
        assert_eq!(rows[0].total.reference_fold_db, None);
        assert_eq!(rows[0].bands[0].levels.candidate_fold_db, None);
    }

    #[test]
    fn rejects_bad_clocks_bands_and_truncated_audio() {
        let audio = vec![[0.; 2]; 1200];
        let run = |args| compare(&chord(), &audio, &audio, 4000, args);

        assert!(
            run(Settings {
                bpm: f64::NAN,
                ..settings()
            })
            .is_err()
        );

        assert!(
            run(Settings {
                bands: &[(2000., 12.)],
                ..settings()
            })
            .is_err()
        );

        assert!(
            run(Settings {
                window_ms: 500.,
                ..settings()
            })
            .is_err()
        );

        assert!(compare(&chord(), &audio, &audio[1..], 4000, settings()).is_err());
    }
}
