//! Fit eighth-note envelopes, then refine from the saved Combined take.
use crate::lab;
use music_timbre::shaping::Settings;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{fs, io, path::Path};

use super::{mono, write_mono_pair};

#[derive(Deserialize)]
struct ShapingFit {
    bpm: f64,
    split_beat: Option<f64>,
    takes: Vec<ShapingTake>,
}

#[derive(Deserialize)]
struct ShapingTake {
    name: String,
    settings: Settings,
}

pub fn shape(workspace: &Path, output: &Path, whole_phrase: bool) -> io::Result<Value> {
    let base = workspace.join("local/archie");
    let inputs = base.join("release-audition");
    let reference = inputs.join("Reference.wav");
    let source = inputs.join("B-tail-match.wav");
    let clip = lab::candidate(&workspace.join("local"))?;

    if output.exists() {
        return Err(io::Error::other("Choose a new output directory"));
    }

    let stereo = music_audio::read_stereo(&source, music_performance::RATE)?;

    if stereo.iter().any(|pair| pair[0] != pair[1]) {
        return Err(io::Error::other("Expected dual mono Operator capture"));
    }

    let split = (!whole_phrase).then_some(16.0);

    let takes = music_timbre::shaping::optimise(
        &mono(&reference)?,
        &music_audio::mono(&stereo),
        &clip,
        f64::from(lab::BPM),
        split,
    )
    .map_err(io::Error::other)?;

    if takes
        .iter()
        .flat_map(|take| &take.audio)
        .any(|x| !x.is_finite() || x.abs() >= 0.9999999)
    {
        return Err(io::Error::other("Invalid output or insufficient headroom"));
    }

    fs::create_dir(output)?;
    fs::copy(&reference, output.join("Reference.wav"))?;

    for take in &takes {
        let path = output.join(format!("{}.wav", take.name));

        if take.name == "B" {
            fs::copy(&source, path)?;
        } else {
            write_mono_pair(&path, &take.audio)?;
        }
    }

    let path = output.join("fit.json");
    let summary = json!({
        "path": path,
        "source": source,
        "reference": reference,
        "bpm": lab::BPM,
        "split_beat": split,
        "takes": takes,
    });

    fs::write(path, serde_json::to_vec_pretty(&summary)?)?;

    Ok(summary)
}

pub fn curves(workspace: &Path, output: &Path, whole_phrase: bool) -> io::Result<Value> {
    let base = workspace.join("local/archie");
    let inputs = base.join(if whole_phrase {
        "shaping-audition"
    } else {
        "shaping-01"
    });

    let saved: ShapingFit = serde_json::from_slice(&fs::read(inputs.join("fit.json"))?)?;
    let split = (!whole_phrase).then_some(16.0);

    if output.exists() || saved.split_beat != split || saved.bpm != f64::from(lab::BPM) {
        return Err(io::Error::other(
            "Expected a new folder and a matching shaping fit",
        ));
    }

    let settings = saved
        .takes
        .iter()
        .find(|t| t.name == "Combined")
        .ok_or_else(|| io::Error::other("Missing Combined baseline"))?
        .settings;

    let clip = lab::candidate(&workspace.join("local"))?;
    let reference = inputs.join("Reference.wav");
    let source = inputs.join("B.wav");
    let original = inputs.join("Combined.wav");
    let dry = mono(&source)?;
    let stem = mono(&reference)?;

    let takes =
        music_timbre::curves::optimise(&stem, &dry, &clip, f64::from(lab::BPM), split, settings)
            .map_err(io::Error::other)?;

    let c = mono(&original)?;

    if c.len() != takes[0].audio.len()
        || c.iter()
            .zip(&takes[0].audio)
            .any(|(a, b)| (a - b).abs() > 2e-7)
    {
        return Err(io::Error::other(
            "Could not reproduce C from the saved settings",
        ));
    }

    if takes
        .iter()
        .flat_map(|take| &take.audio)
        .any(|x| !x.is_finite() || x.abs() >= 0.9999999)
    {
        return Err(io::Error::other("Invalid output or insufficient headroom"));
    }

    fs::create_dir(output)?;
    fs::copy(&reference, output.join("Reference.wav"))?;
    fs::copy(original, output.join("C.wav"))?;

    for take in takes.iter().skip(1) {
        write_mono_pair(&output.join(format!("{}.wav", take.name)), &take.audio)?;
    }

    let path = output.join("fit.json");

    let summary = json!({
        "path": path,
        "source": source,
        "reference": reference,
        "baseline": settings,
        "bpm":lab::BPM,
        "split_beat":split,
        "takes":takes,
    });

    fs::write(path, serde_json::to_vec_pretty(&summary)?)?;

    Ok(summary)
}
