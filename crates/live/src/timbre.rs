//! Offline scoring and Archie workflow composition.
//! The stage-specific workflows keep the saved inputs for reproducibility.
mod analysis;
mod articulation;
mod envelopes;
mod layers;
mod waves;

pub use analysis::{pitch, pitch_performance, score, score_performance, score_take};
pub use articulation::{phrase, pluck, sub};
pub use envelopes::{curves, shape};
pub use layers::{discover, layers};
pub use waves::waves;

use music_performance::RATE;
use std::{io, path::Path};

fn mono(path: &Path) -> io::Result<Vec<f32>> {
    Ok(music_audio::mono(&music_audio::read_stereo(path, RATE)?))
}

fn write_mono_pair(path: &Path, samples: &[f32]) -> io::Result<()> {
    music_audio::write_dual_mono_i24(path, RATE, samples)
}

/// Keep the two repetitions separate, ignoring any pickup into the next phrase.
pub fn attacks(
    run: &music_performance::Performance,
    repeat_beats: f64,
    paths: &[std::path::PathBuf],
    presets: bool,
) -> io::Result<serde_json::Value> {
    use music_timbre::attacks::Target;
    use serde_json::json;

    let reference = music_audio::read_stereo(&run.reference, RATE)?;
    let span = repeat_beats * 60. / run.bpm * f64::from(RATE);

    if !span.is_finite() || span <= 0. || (2. * span).round() > reference.len() as f64 {
        return Err(io::Error::other("Expected two complete repetitions"));
    }

    let mut regions = [vec![], vec![]];

    for note in &run.clip.notes {
        let time = music_performance::frame_at_tick(note.start, run.clip.ppq, run.bpm);

        for (i, region) in regions.iter_mut().enumerate() {
            let end = (span * (i + 1) as f64).round() as usize;

            if time >= (span * i as f64).round() as usize && time < end {
                region.push(time);
            }
        }
    }

    let mut first = Target::new(&reference[..span.round() as usize], &regions[0])?;
    let mut second = Target::new(&reference[..(span * 2.).round() as usize], &regions[1])?;
    let mut scores = Vec::new();
    let host = presets.then(|| crate::render::open(run)).transpose()?;
    let phrase = run.phrase()?;

    for path in paths {
        let patch = if let Some(instrument) = &host {
            instrument
                .render(&phrase, Some(&std::fs::read(path)?))?
                .audio
        } else {
            music_audio::read_stereo(path, RATE)?
        };

        if patch.len() != reference.len() {
            return Err(io::Error::other(format!(
                "Length mismatch in {}",
                path.display()
            )));
        }

        scores.push(json!({
            "path":path, "peak":music_audio::peak(&patch)?, "fit":first.compare(&patch[..span.round() as usize])?,
            "validation":second.compare(&patch[..(span*2.).round() as usize])?,
        }));
    }

    Ok(json!({"fit":first.summary(),"validation":second.summary(),"scores":scores}))
}
