//! The historical sub, phrase and muted-pluck experiments.
use crate::lab;
use music_timbre::sub::pluck::{Automation, Edges};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::{mono, write_mono_pair};

pub fn sub(workspace: &Path, output: &Path) -> io::Result<Value> {
    let base = workspace.join("local/archie");
    let reference = base.join("envelopes-audition/Reference.wav");
    let source = base.join(lab::BASELINE);
    let clip = lab::candidate(&workspace.join("local"))?;

    if output.exists() {
        return Err(io::Error::other("Expected a new output folder"));
    }

    let stem = mono(&reference)?;

    let result = music_timbre::sub::compare(&stem, &mono(&source)?, &clip, f64::from(lab::BPM), 27)
        .map_err(io::Error::other)?;

    let mut takes = vec![("Reference".to_owned(), &result.reference_low)];
    takes.extend(
        result
            .fits
            .iter()
            .map(|f| (format!("{:?}", f.model), &f.low)),
    );

    fs::create_dir(output)?;

    for (name, low) in takes {
        let context: Vec<_> = stem
            .iter()
            .zip(&result.reference_low)
            .zip(low)
            .map(|((&x, &old), &new)| x + (new - old))
            .collect();

        if context
            .iter()
            .chain(low)
            .any(|x| !x.is_finite() || x.abs() >= 0.9999999)
        {
            return Err(io::Error::other("Invalid or clipping audio"));
        }

        write_mono_pair(&output.join(format!("{name}.wav")), &context)?;
        write_mono_pair(&output.join(format!("{name}-low.wav")), low)?;
    }

    let report = json!({
        "reference": reference, "source": source, "bpm": f64::from(lab::BPM), "pitch": 27,
        "sample_rate": music_performance::RATE, "fits": result.fits,
    });

    fs::write(output.join("fit.json"), serde_json::to_vec_pretty(&report)?)?;

    Ok(json!({"path": output, "report": report}))
}

pub fn phrase(workspace: &Path, output: &Path) -> io::Result<Value> {
    if output.exists() {
        return Err(io::Error::other("Expected a new output folder"));
    }

    let base = workspace.join("local/archie");
    let reference = base.join("envelopes-audition/Reference.wav");
    let source = base.join(lab::BASELINE);
    let filtered = base.join("envelopes-audition/C-trim.wav");
    let clip = lab::candidate(&workspace.join("local"))?;
    let stem = mono(&reference)?;
    let saw = mono(&filtered)?;
    let split = (16.0, &[27, 29, 31][..]);

    let result = music_timbre::sub::phrase::fit(
        &stem,
        &mono(&source)?,
        &saw,
        &clip,
        f64::from(lab::BPM),
        split,
    )
    .map_err(io::Error::other)?;

    let write = |name: &str, samples: &[f32]| {
        if samples
            .iter()
            .any(|x| !x.is_finite() || x.abs() >= 0.9999999)
        {
            return Err(io::Error::other("Invalid or clipping audio"));
        }

        write_mono_pair(&output.join(format!("{name}.wav")), samples)
    };

    fs::create_dir(output)?;
    write("Reference", &stem)?;
    write("Saw", &saw)?;
    write("Body", &result.body)?;
    write("Saw-low", &result.removed)?;

    for take in &result.takes {
        let mix: Vec<_> = result
            .body
            .iter()
            .zip(&take.sub)
            .map(|(a, b)| a + b)
            .collect();

        write(&format!("{:?}", take.model), &mix)?;
        write(&format!("{:?}-low", take.model), &take.sub)?;
    }

    let report = json!({
        "reference": reference, "source": source, "saw": filtered, "bpm": f64::from(lab::BPM),
        "sample_rate": music_performance::RATE, "split_beat": split.0, "split_pitches": split.1, "takes": result.takes,
    });

    fs::write(output.join("fit.json"), serde_json::to_vec_pretty(&report)?)?;

    Ok(json!({"path": output, "report": report}))
}

/// Persist the automation needed when replacing the oscillator in later sweeps.
#[derive(Serialize, Deserialize)]
pub(super) struct Articulation {
    inputs: PathBuf,
    pub(super) bpm: u32,
    pub(super) sample_rate: u32,
    pub(super) notes: Vec<Automation>,
    pub(super) edges: Edges,
}

pub fn pluck(workspace: &Path, output: &Path, whole_phrase: bool) -> io::Result<Value> {
    if output.exists() {
        return Err(io::Error::other("Expected a new output folder"));
    }

    let base = workspace.join("local/archie");
    let inputs = base.join("phrase-audition");
    let clip = lab::candidate(&workspace.join("local"))?;
    let reference = mono(&inputs.join("Reference.wav"))?;
    let b = mono(&inputs.join("PitchGain.wav"))?;
    let low = mono(&inputs.join("PitchGain-low.wav"))?;

    let calibration = 9..=11;

    let selection = if whole_phrase {
        1..=clip.notes.len()
    } else {
        calibration.clone()
    };

    let edits = music_timbre::sub::pluck::fit(
        &reference,
        &b,
        &low,
        &clip,
        f64::from(lab::BPM),
        selection,
        calibration,
    )
    .map_err(io::Error::other)?;

    let takes = [
        ("Reference", &reference),
        ("B", &b),
        ("Pitch", &edits.pitch),
        ("Smooth", &edits.smooth),
        ("Decay", &edits.decay),
        ("Pulse", &edits.pulse),
        ("Both", &edits.combined),
        ("Articulated", &edits.articulated),
        ("PitchDecay", &edits.combined_decay),
    ];

    for (_, samples) in takes {
        if samples
            .iter()
            .any(|x| !x.is_finite() || x.abs() >= 0.9999999)
        {
            return Err(io::Error::other("Invalid or clipping audio"));
        }
    }

    fs::create_dir(output)?;

    for (name, samples) in takes {
        write_mono_pair(&output.join(format!("{name}.wav")), samples)?;
    }

    let report = serde_json::to_value(Articulation {
        inputs,
        bpm: lab::BPM,
        sample_rate: music_performance::RATE,
        notes: edits.automation,
        edges: edits.edges,
    })?;

    fs::write(output.join("fit.json"), serde_json::to_vec_pretty(&report)?)?;

    Ok(json!({"path": output, "report": report}))
}
