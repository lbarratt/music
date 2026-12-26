//! Replay the saved articulation and filter over a verified Operator sweep.
use super::{articulation::Articulation, mono, write_mono_pair};
use crate::lab;
use music_timbre::{shaping::Settings, sub::waves::Frozen};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

// Only the fields consumed by the next stage are part of the read contract.
#[derive(Deserialize)]
struct CurvesFit {
    bpm: f64,
    split_beat: Option<f64>,
    baseline: Settings,
    takes: Vec<Trim>,
}

#[derive(Deserialize)]
struct Trim {
    name: String,
    pitch_trim_db: BTreeMap<u8, f64>,
    makeup_db: f64,
}

pub(super) fn frozen(base: &Path) -> io::Result<Frozen> {
    let curves: CurvesFit =
        serde_json::from_slice(&fs::read(base.join("curves-audition/fit.json"))?)?;
    let fit: Articulation =
        serde_json::from_slice(&fs::read(base.join("articulation-phrase/fit.json"))?)?;

    if fit.bpm != lab::BPM
        || fit.sample_rate != music_performance::RATE
        || curves.bpm != f64::from(fit.bpm)
        || curves.split_beat.is_some()
    {
        return Err(io::Error::other("Expected full-phrase settings"));
    }

    let trim = curves
        .takes
        .into_iter()
        .find(|t| t.name == "C-trim")
        .ok_or_else(|| io::Error::other("Missing C-trim"))?;

    Ok(Frozen {
        bpm: curves.bpm,
        notes: fit.notes,
        edges: fit.edges,
        baseline: curves.baseline,
        pitch_trim_db: trim.pitch_trim_db,
        makeup_db: trim.makeup_db,
    })
}

#[derive(Deserialize)]
struct Check {
    identical: bool,
}

#[derive(Deserialize)]
struct Trial {
    waveform: String,
    release: f64,
    aligned: PathBuf,
}

#[derive(Deserialize)]
struct Changed {
    trials: [Trial; lab::WAVEFORMS.len()],
}

#[derive(Deserialize)]
struct Sweep {
    before: Check,
    changed: Changed,
    restored: Check,
}

impl Sweep {
    fn validate(&self) -> io::Result<()> {
        if !self.before.identical || !self.restored.identical {
            return Err(io::Error::other("Expected a verified sweep"));
        }

        for (trial, name) in self.changed.trials.iter().zip(lab::WAVEFORMS) {
            if trial.waveform != name || (trial.release - lab::WAVE_RELEASE).abs() >= 1e-6 {
                return Err(io::Error::other("Wrong waveform or release"));
            }
        }

        Ok(())
    }
}

pub fn waves(workspace: &Path, report: &Path, output: &Path) -> io::Result<Value> {
    use music_timbre::sub::waves::{align, calibration};

    let base = workspace.join("local/archie");
    let saved = base.join("articulation-phrase");
    let sweep: Sweep = serde_json::from_slice(&fs::read(report)?)?;

    if output.exists() {
        return Err(io::Error::other("Expected a new directory"));
    }

    sweep.validate()?;

    let trials = sweep.changed.trials;
    let frozen = frozen(&base)?;
    let clip = lab::candidate(&workspace.join("local"))?;
    let original = mono(&saved.join("Articulated.wav"))?;
    let dry = mono(&base.join("shaping-audition/B.wav"))?;
    let saw = mono(&base.join("envelopes-audition/C-trim.wav"))?;
    let reference = mono(&saved.join("Reference.wav"))?;
    let control = mono(&trials[0].aligned)?;
    let size = original.len();

    let gain =
        calibration(control.get(..size).unwrap_or_default(), &dry).map_err(io::Error::other)?;

    let check =
        music_timbre::compare(&reference, &dry, &clip, frozen.bpm).map_err(io::Error::other)?;

    let filtered = frozen
        .filter(&dry, &check.notes)
        .map_err(io::Error::other)?;

    if filtered.len() != saw.len() || filtered.iter().zip(&saw).any(|(a, b)| (a - b).abs() > 3e-7) {
        return Err(io::Error::other(
            "Saved filter did not reproduce the Saw 3 baseline",
        ));
    }

    fs::create_dir(output)?;
    write_mono_pair(&output.join("Reference.wav"), &reference)?;

    let mut results = Vec::new();
    let calibrated: Vec<_> = control[..size].iter().map(|x| x * gain).collect();

    for trial in trials {
        let name = trial.waveform;
        let input = mono(&trial.aligned)?;
        let (aligned, shift) = align(&control, &input, size).map_err(io::Error::other)?;
        let raw: Vec<_> = aligned.iter().map(|x| x * gain).collect();

        let filtered = frozen
            .filter(&raw, &check.notes)
            .map_err(io::Error::other)?;

        let mix = frozen
            .substitute(&original, &calibrated, &raw, &check.notes)
            .map_err(io::Error::other)?;

        let mut measures = json!({});

        for (stage, samples) in [("Dry", &raw), ("Filtered", &filtered), ("Mix", &mix)] {
            if samples
                .iter()
                .any(|v| !v.is_finite() || v.abs() >= 0.9999999)
            {
                return Err(io::Error::other("Non-finite or clipping audio"));
            }

            let file = format!("{}-{stage}.wav", name.replace(' ', ""));
            write_mono_pair(&output.join(&file), samples)?;

            let score = music_timbre::compare(&reference, samples, &clip, frozen.bpm)
                .map_err(io::Error::other)?;

            measures[stage] = json!({
                "file":file, "rms_dbfs":score.patch_dbfs, "harmonic_distance":score.harmonic_distance,
                "spectral_distances":score.spectra.iter().map(|s| s.distance).collect::<Vec<_>>(),
                "gain_to_match_db":score.gain_to_match_db
            });
        }

        results.push(json!({"waveform":name,"advance_frames":shift,"stages":measures}));
    }

    let summary = json!({"report":report,"gain":gain,"results":results});

    fs::write(
        output.join("comparison.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;

    Ok(json!({"path":output,"report":summary}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_archived_sweep_fields_and_rejects_unverified_or_reordered_trials() {
        let trials = lab::WAVEFORMS.map(|name| {
            json!({
                "waveform": name,
                "release": lab::WAVE_RELEASE,
                "aligned": "control.wav",
                "offsetFrames": 0,
            })
        });

        let mut sweep: Sweep = serde_json::from_value(json!({
            "before": {"identical": true},
            "changed": {"trials": trials},
            "restored": {"identical": true},
        }))
        .unwrap();

        sweep.validate().unwrap();

        sweep.restored.identical = false;
        assert!(sweep.validate().is_err());

        sweep.restored.identical = true;
        sweep.changed.trials.swap(0, 1);
        assert!(sweep.validate().is_err());

        sweep.changed.trials.swap(0, 1);
        sweep.changed.trials[0].release += 0.02;
        assert!(sweep.validate().is_err());
    }
}
