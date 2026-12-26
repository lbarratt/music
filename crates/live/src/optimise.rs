//! Connect a bounded search to one VST3 performance and an aligned reference.
//! Only the fit region enters the search. Measure validation after selection.
use crate::render;
use music_audio::{mono, read_stereo, write_stereo_f32};
use music_optimise::{Axis, Search};
use music_performance::{Performance, RATE};
use music_timbre::fit::{Target, Weights};
use music_vst3_host::{Change, Instrument, Inventory, Render};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{self, Write},
    path::Path,
};

const EPS: f64 = 1e-6;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterRange {
    pub parameter: String,
    pub min: f64,
    pub max: f64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub search: Search,
    pub weights: Weights,
    pub parameters: Vec<ParameterRange>,
    #[serde(default)]
    /// Expected normalized base values. These controls must remain outside the search.
    pub locked: BTreeMap<String, f64>,
    /// Clip-relative beat where the validation region begins. None fits all frames.
    pub validation_from_beat: Option<f64>,
}

struct Controls {
    ids: Vec<u32>,
    axes: Vec<Axis>,
    locked: Vec<(u32, f64)>,
}

impl Controls {
    fn resolve(config: &Config, inventory: &Inventory) -> io::Result<Self> {
        let mut seen = HashSet::new();
        let mut axes = Vec::new();
        let mut ids = Vec::new();
        let mut locked = Vec::new();

        for (selector, &expected) in &config.locked {
            let p = inventory.find(selector)?;

            if !seen.insert(p.id)
                || !(0.0..=1.0).contains(&expected)
                || !p.normalized.is_finite()
                || (p.normalized - expected).abs() > EPS
            {
                return Err(io::Error::other(format!(
                    "Duplicate or mismatched lock for {}",
                    p.title
                )));
            }

            locked.push((p.id, expected));
        }

        for range in &config.parameters {
            let p = inventory.find(&range.parameter)?;

            if !seen.insert(p.id) || !p.editable() || p.steps < 0 {
                return Err(io::Error::other(format!(
                    "Locked, repeated or unavailable parameter {}",
                    p.title
                )));
            }

            let axis = Axis {
                initial: p.normalized,
                min: range.min,
                max: range.max,
                steps: p.steps as u32,
            };

            ids.push(p.id);
            axes.push(axis);
        }

        config.search.validate(&axes)?;

        Ok(Self { ids, axes, locked })
    }

    fn changes(&self, point: &[f64]) -> Vec<Change> {
        self.ids
            .iter()
            .zip(&self.axes)
            .zip(point)
            .filter(|((_, axis), value)| axis.initial != **value)
            .map(|((&id, _), &normalized)| Change { id, normalized })
            .collect()
    }

    fn verify(&self, inventory: &Inventory, point: &[f64]) -> io::Result<()> {
        let expected = self.ids.iter().copied().zip(point.iter().copied());

        for (id, value) in expected.chain(self.locked.iter().copied()) {
            let p = inventory.find(&id.to_string())?;

            if !p.normalized.is_finite() || (p.normalized - value).abs() > EPS {
                return Err(io::Error::other(format!(
                    "Preset did not recall {}",
                    p.title
                )));
            }
        }

        Ok(())
    }
}

fn boundary(beat: Option<f64>, bpm: f64, frames: usize) -> io::Result<usize> {
    let Some(at) = beat else {
        return Ok(frames);
    };

    let frame = (at * RATE as f64 * 60.0 / bpm).round() as usize;

    if frame < 4096 || frames.saturating_sub(frame) < 4096 {
        return Err(io::Error::other(
            "Both fit and validation regions need at least 4096 frames",
        ));
    }

    Ok(frame)
}

fn save(
    path: &Path,
    take: &Render,
    reference: &[f32],
    split: usize,
    weights: &Weights,
    recall_error: f32,
) -> io::Result<Value> {
    let patch = mono(&take.audio);
    let full = Target::new(reference, weights)?.score(&patch)?;
    let fit = Target::new(&reference[..split], weights)?.score(&patch[..split])?;

    let validation = if split < reference.len() {
        Some(Target::new(&reference[split..], weights)?.score(&patch[split..])?)
    } else {
        None
    };

    let report = json!({
        "fit": fit, "validation": validation, "full": full,
        "changes": take.changes, "recall_max_abs_difference": recall_error,
        "peak": render::peak(&take.audio)?,
    });

    fs::create_dir(path)?;
    write_stereo_f32(&path.join("patch.wav"), RATE, &take.audio)?;
    fs::write(path.join("patch.vstpreset"), &take.preset)?;
    fs::write(
        path.join("metrics.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;

    Ok(report)
}

fn verify_recall(
    instrument: &Instrument,
    phrase: &music_performance::Phrase,
    take: &Render,
) -> io::Result<f32> {
    let replay = instrument.render(phrase, Some(&take.preset))?;
    let error = render::difference(&take.audio, &replay.audio)?.0;

    if error > EPS as f32 {
        return Err(io::Error::other(format!(
            "Preset replay differs by {error}. Use a deterministic patch"
        )));
    }

    Ok(error)
}

pub fn run(
    performance: &Performance,
    config: &Path,
    load: Option<&Path>,
    output: &Path,
) -> io::Result<Value> {
    let settings: Config = serde_json::from_slice(&fs::read(config)?)?;

    optimise(performance, &settings, load, output)
}

/// Run an in-memory configuration against an existing performance.
/// Preserve the starting state and create only a new output directory.
pub fn optimise(
    performance: &Performance,
    settings: &Config,
    load: Option<&Path>,
    output: &Path,
) -> io::Result<Value> {
    if output.try_exists()? {
        return Err(io::Error::other("Choose a new optimisation directory"));
    }

    let source = load.or(performance.preset.as_deref());
    let preset = source.map(fs::read).transpose()?;
    let phrase = performance.phrase()?;
    let split = boundary(settings.validation_from_beat, phrase.bpm, phrase.frames)?;
    let reference = read_stereo(&performance.reference, RATE)?;

    let reference = reference
        .get(..phrase.frames)
        .ok_or_else(|| io::Error::other("Reference shorter than performance"))?;

    let mid = mono(reference);
    let mut target = Target::new(&mid[..split], &settings.weights)?;

    let instrument = render::open(performance)?;
    let inventory = instrument.inventory(preset.as_deref())?;
    let controls = Controls::resolve(settings, &inventory)?;
    let baseline = instrument.render(&phrase, preset.as_deref())?;
    let repeat = instrument.render(&phrase, preset.as_deref())?;

    if render::difference(&baseline.audio, &repeat.audio)?.0 > EPS as f32 {
        return Err(io::Error::other("Baseline varies across fresh instances"));
    }

    render::peak(&baseline.audio)?;

    if split < phrase.frames {
        // Reject a silent or unusable validation region before a lengthy search.
        Target::new(&mid[split..], &settings.weights)?.score(&mono(&baseline.audio[split..]))?;
    }

    let base_error = verify_recall(&instrument, &phrase, &baseline)?;

    fs::create_dir(output)?;
    fs::write(
        output.join("config.json"),
        serde_json::to_vec_pretty(settings)?,
    )?;

    let mut log = fs::File::create_new(output.join("trials.jsonl"))?;
    let mut best = None;
    let mut best_loss = f64::INFINITY;

    let outcome = settings.search.minimise(&controls.axes, |index, point| {
        let candidate = if index == 0 {
            None
        } else {
            Some(instrument.render_with(&phrase, preset.as_deref(), &controls.changes(point))?)
        };

        let take = candidate.as_ref().unwrap_or(&baseline);

        for edit in &take.changes {
            if (edit.readback - edit.requested).abs() > EPS {
                return Err(io::Error::other(format!(
                    "Controller rejected {}",
                    edit.title
                )));
            }
        }

        let score = target.score(&mono(&take.audio[..split]))?;
        let improved = score.loss < best_loss;

        let trial = json!({
            "index": index, "values": point, "fit": score, "improved": improved,
            "peak": render::peak(&take.audio)?,
        });

        writeln!(log, "{trial}")?;

        if improved {
            best_loss = score.loss;
            best = candidate;
        }

        Ok(score.loss)
    })?;

    let winner = best.as_ref().unwrap_or(&baseline);
    let recalled = instrument.inventory(Some(&winner.preset))?;

    controls.verify(&recalled, &outcome.values)?;

    let error = verify_recall(&instrument, &phrase, winner)?;
    let before = save(
        &output.join("baseline"),
        &baseline,
        &mid,
        split,
        &settings.weights,
        base_error,
    )?;
    let after = save(
        &output.join("best"),
        winner,
        &mid,
        split,
        &settings.weights,
        error,
    )?;

    let path = output.join("report.json");

    let report = json!({
        "path": path, "performance": performance.inputs(), "source": source,
        "plugin": inventory.plugin, "class_id": inventory.class_id,
        "config": settings, "ids": controls.ids, "axes": controls.axes,
        "frames": phrase.frames, "fit_frames": split, "sample_rate": RATE,
        "search": outcome, "baseline": before, "best": after,
    });

    fs::write(&path, serde_json::to_vec_pretty(&report)?)?;

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_vst3_host::Parameter;

    #[test]
    fn split_is_clip_relative_and_requires_complete_windows() {
        assert_eq!(boundary(Some(17.0), 174.0, 546207).unwrap(), 281379);
        assert_eq!(boundary(None, 174.0, 546207).unwrap(), 546207);

        for beat in [-1.0, 0.0, 0.01, 32.9, 33.0, 40.0, f64::NAN] {
            assert!(boundary(Some(beat), 174.0, 546207).is_err());
        }
    }

    #[test]
    fn locks_and_ranges_resolve_to_distinct_ids() {
        let mut cfg: Config = serde_json::from_value(json!({
            "search": {"rounds": 1, "budget": 3, "initial_step": 0.25},
            "weights": {"spectrum": 1.0, "envelope": 0.0, "bands": []},
            "parameters": [{"parameter": "Filter", "min": 0, "max": 1}],
            "locked": {"Tune": 0.59}
        }))
        .unwrap();

        let control = |id, name: &str, normalized| Parameter {
            index: 0,
            id,
            title: name.to_string(),
            short_title: String::new(),
            units: String::new(),
            unit_id: 0,
            steps: 0,
            flags: 1,
            automatable: true,
            read_only: false,
            hidden: false,
            program_change: false,
            list: false,
            bypass: false,
            default_normalized: 0.0,
            normalized,
            display: None,
        };

        let inventory = Inventory {
            plugin: "Test".into(),
            class_id: String::new(),
            parameters: vec![control(1, "Tune", 0.59), control(2, "Filter", 0.26)],
        };

        let controls = Controls::resolve(&cfg, &inventory).unwrap();

        assert!(controls.changes(&[0.26]).is_empty());
        assert_eq!(controls.changes(&[0.3])[0].id, 2);
        assert!(controls.verify(&inventory, &[0.26]).is_ok());
        assert!(controls.verify(&inventory, &[0.3]).is_err());

        cfg.parameters[0].parameter = "1".into();

        assert!(Controls::resolve(&cfg, &inventory).is_err());

        cfg.parameters[0].parameter = "2".into();
        cfg.locked.insert("Tune".into(), 0.5);

        assert!(Controls::resolve(&cfg, &inventory).is_err());
    }
}
