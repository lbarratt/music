//! Compare aligned recordings. Their first frame coincides with the start of the MIDI clip.
use super::mono;
use crate::lab;
use music_clip::Clip;
use music_performance::Performance;
use music_timbre::Report;
use serde_json::{Value, json};
use std::{
    io,
    path::{Path, PathBuf},
};

const LAB_REFERENCE: &str = "archie/bass-1798152809590.wav";

struct Comparison<'a> {
    clip: &'a Clip,
    bpm: f64,
    reference: &'a Path,
    stem: Vec<f32>,
}

impl<'a> Comparison<'a> {
    fn new(clip: &'a Clip, bpm: f64, reference: &'a Path) -> io::Result<Self> {
        let stem = mono(reference)?;

        Ok(Self {
            clip,
            bpm,
            reference,
            stem,
        })
    }

    fn measure(&self, patch: &Path) -> io::Result<Report> {
        music_timbre::compare(&self.stem, &mono(patch)?, self.clip, self.bpm)
            .map_err(|error| io::Error::other(format!("{}: {error}", patch.display())))
    }

    fn score(
        &self,
        patches: impl IntoIterator<Item = (String, PathBuf)>,
        detailed: bool,
    ) -> io::Result<Value> {
        let mut scores = Vec::new();

        for (name, path) in patches {
            let result = self.measure(&path)?;

            if detailed {
                scores.push(json!({"name": name, "file": path, "metrics": result}));
            } else {
                scores.push(summary(&name, &result));
            }
        }

        if scores.is_empty() {
            return Err(io::Error::other("Expected at least one aligned patch WAV"));
        }

        Ok(json!({"reference": self.reference, "patches": scores}))
    }
}

fn label(path: PathBuf) -> (String, PathBuf) {
    (path.display().to_string(), path)
}

fn summary(name: &str, result: &Report) -> Value {
    json!({
        "name": name,
        "harmonic_distance": result.harmonic_distance,
        "spectral_distances": result.spectra.iter().map(|s| s.distance).collect::<Vec<_>>(),
        "gain_to_match_db": result.gain_to_match_db,
        "envelope_mae_db": result.envelope_mae_db,
        "active_envelope_mae_db": result.active_envelope_mae_db,
        "reference_release_db": result.reference_release_db,
        "patch_release_db": result.patch_release_db,
        "release_mae_db": result.release_mae_db,
        "envelope_lag_ms": result.envelope_lag_ms,
    })
}

/// Score explicit patch recordings using the same relative MIDI timing and tempo as the render.
pub fn score_performance(
    performance: &Performance,
    patches: &[PathBuf],
    detailed: bool,
) -> io::Result<Value> {
    Comparison::new(&performance.clip, performance.bpm, &performance.reference)?
        .score(patches.iter().cloned().map(label), detailed)
}

/// Reproduce the original lab trial, including its two named default captures.
pub fn score(
    workspace: &Path,
    reference: Option<PathBuf>,
    patches: Vec<PathBuf>,
    detailed: bool,
) -> io::Result<Value> {
    let local = workspace.join("local");
    let reference = reference.unwrap_or_else(|| local.join(LAB_REFERENCE));
    let clip = lab::candidate(&local)?;
    let comparison = Comparison::new(&clip, f64::from(lab::BPM), &reference)?;

    if patches.is_empty() {
        let defaults = [
            (
                "Sine".to_owned(),
                local.join("capture/1798154858052-aligned.wav"),
            ),
            (
                "Saw 3".to_owned(),
                local.join("capture/1798154870625-aligned.wav"),
            ),
        ];

        return comparison.score(defaults, detailed);
    }

    comparison.score(patches.into_iter().map(label), detailed)
}

pub fn score_take(workspace: &Path, mut take: Value) -> io::Result<Value> {
    let path = take["aligned"]
        .as_str()
        .ok_or_else(|| io::Error::other("Missing aligned take"))?;

    let local = workspace.join("local");
    let reference = local.join(LAB_REFERENCE);
    let clip = lab::candidate(&local)?;
    let comparison = Comparison::new(&clip, f64::from(lab::BPM), &reference)?;
    let measured = comparison.measure(Path::new(path))?;

    take["metrics"] = summary(path, &measured);

    Ok(take)
}

fn analyse(clip: &Clip, bpm: f64, source: &Path, pitch: u8, window_ms: usize) -> io::Result<Value> {
    let result = music_timbre::pitch::analyse(&mono(source)?, clip, bpm, pitch, window_ms)
        .map_err(io::Error::other)?;

    Ok(json!({"source": source, "motion": result}))
}

/// Use the selected performance's reference unless a second aligned recording is supplied.
pub fn pitch_performance(
    performance: &Performance,
    input: Option<&Path>,
    pitch: u8,
    window_ms: usize,
) -> io::Result<Value> {
    analyse(
        &performance.clip,
        performance.bpm,
        input.unwrap_or(&performance.reference),
        pitch,
        window_ms,
    )
}

pub fn pitch(workspace: &Path, input: Option<PathBuf>, window_ms: usize) -> io::Result<Value> {
    let local = workspace.join("local");
    let source = input.unwrap_or_else(|| local.join("archie/envelopes-audition/Reference.wav"));
    let clip = lab::candidate(&local)?;

    analyse(&clip, f64::from(lab::BPM), &source, 27, window_ms)
}
