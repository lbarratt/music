//! Isolated one-control VST3 trials. Test the controller, audio response and
//! saved parameter value independently. Never apply edits to the live Set.
use crate::render;
use music_performance::{Performance, Phrase};
use music_vst3_host::{Applied, Instrument, Parameter};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

const VALUE_EPSILON: f64 = 1e-6;
const AUDIO_EPSILON: f32 = 1e-6;

#[derive(Serialize)]
struct Response {
    edit: Applied,
    controller_changed: bool,
    controller_matched: bool,
    recalled: f64,
    recalled_display: Option<String>,
    recall_matched: bool,
    audio_changed: bool,
    max_abs_difference: f32,
    rms_difference: f64,
    replay_max_abs_difference: Option<f32>,
}

fn difference(a: &[[f32; 2]], b: &[[f32; 2]]) -> io::Result<(f32, f64)> {
    if a.is_empty() || a.len() != b.len() {
        return Err(io::Error::other("Inconsistent VST3 trial lengths"));
    }

    let mut peak = 0.0_f32;
    let mut energy = 0.0;

    for (&x, &y) in a.as_flattened().iter().zip(b.as_flattened()) {
        let diff = (x - y).abs();

        if !diff.is_finite() {
            return Err(io::Error::other("Non-finite VST3 difference"));
        }

        peak = peak.max(diff);
        energy += f64::from(diff).powi(2);
    }

    Ok((peak, (energy / a.as_flattened().len() as f64).sqrt()))
}

fn target(value: f64, steps: i32) -> f64 {
    let delta = if steps > 0 {
        1.0 / f64::from(steps)
    } else {
        0.125
    };

    if value < 0.5 {
        (value + delta).min(1.0)
    } else {
        (value - delta).max(0.0)
    }
}

fn trial(
    instrument: &Instrument,
    phrase: &Phrase,
    preset: Option<&[u8]>,
    baseline: &[[f32; 2]],
    param: &Parameter,
) -> io::Result<Response> {
    let change = param.change(target(param.normalized, param.steps))?;
    let mut take = instrument.render_with(phrase, preset, &[change])?;
    let edit = take
        .changes
        .pop()
        .ok_or_else(|| io::Error::other("Missing VST3 readback"))?;

    let (peak, rms) = difference(baseline, &take.audio)?;
    let recall = instrument.inventory(Some(&take.preset))?;
    let restored = recall.find(&edit.id.to_string())?;

    // Replaying the state without sending the edit again catches controls
    // that only affect the processor during the first performance.
    let audio_changed = peak > AUDIO_EPSILON;

    let replay_max_abs_difference = if audio_changed {
        let replay = instrument.render(phrase, Some(&take.preset))?;

        Some(difference(&take.audio, &replay.audio)?.0)
    } else {
        None
    };

    Ok(Response {
        controller_changed: (edit.readback - edit.before).abs() > VALUE_EPSILON,
        controller_matched: (edit.readback - edit.requested).abs() <= VALUE_EPSILON,
        recalled: restored.normalized,
        recalled_display: restored.display.clone(),
        recall_matched: (restored.normalized - edit.requested).abs() <= VALUE_EPSILON,
        audio_changed,
        max_abs_difference: peak,
        rms_difference: rms,
        replay_max_abs_difference,
        edit,
    })
}

/// The same input must yield repeatable audio before attributing any
/// difference to the single parameter under test.
pub fn run(
    run: &Performance,
    load: Option<&Path>,
    filter: Option<&str>,
    output: &Path,
) -> io::Result<Value> {
    if output.try_exists()? {
        return Err(io::Error::other("Choose a new probe directory"));
    }

    let source = load.or(run.preset.as_deref());
    let bytes = source.map(fs::read).transpose()?;
    let preset = bytes.as_deref();
    let phrase = run.phrase()?;
    let instrument = render::open(run)?;
    let inventory = instrument.inventory(preset)?;
    let query = filter.unwrap_or_default().to_lowercase();

    let selected: Vec<_> = inventory
        .parameters
        .iter()
        .filter(|p| p.editable() && render::matches(p, &query))
        .collect();

    if selected.is_empty() {
        return Err(io::Error::other("No matching editable VST3 controls"));
    }

    let baseline = instrument.render(&phrase, preset)?.audio;
    render::peak(&baseline)?;

    let check = || -> io::Result<f32> {
        let repeat = instrument.render(&phrase, preset)?;

        Ok(difference(&baseline, &repeat.audio)?.0)
    };

    let initial_error = check()?;

    if initial_error > AUDIO_EPSILON {
        return Err(io::Error::other(format!(
            "Baseline varies between instances (peak difference {initial_error}). Cannot isolate parameter effects"
        )));
    }

    fs::create_dir(output)?;

    // Keep completed measurements if the native module fails mid-scan.
    let mut log = fs::File::create_new(output.join("trials.jsonl"))?;
    let mut responses = Vec::new();
    let mut errors = Vec::new();

    for param in selected {
        match trial(&instrument, &phrase, preset, &baseline, param) {
            Ok(response) => {
                writeln!(log, "{}", serde_json::to_string(&response)?)?;
                responses.push(response);
            }

            Err(error) => {
                let failure =
                    json!({"id": param.id, "title": param.title, "error": error.to_string()});

                writeln!(log, "{failure}")?;
                errors.push(failure);
            }
        }
    }

    let final_error = check()?;
    let path = output.join("report.json");

    let summary = json!({
        "path": path,
        "plugin": inventory.plugin,
        "class_id": inventory.class_id,
        "source": source,
        "performance": run.inputs(),
        "filter": filter,
        "frames": phrase.frames,
        "initial_max_abs_difference": initial_error,
        "final_max_abs_difference": final_error,
        "audio_epsilon": AUDIO_EPSILON,
        "normalized_epsilon": VALUE_EPSILON,
        "tested": responses.len() + errors.len(),
        "controller_changed": responses.iter().filter(|t| t.controller_changed).count(),
        "controller_matched": responses.iter().filter(|t| t.controller_matched).count(),
        "recall_matched": responses.iter().filter(|t| t.recall_matched).count(),
        "audio_changed": responses.iter().filter(|t| t.audio_changed).count(),
        "changed_and_recalled": responses.iter().filter(|t| t.audio_changed && t.recall_matched).count(),
        "changed_and_replayed": responses.iter().filter(|t| {
            t.replay_max_abs_difference.is_some_and(|err| err <= AUDIO_EPSILON)
        }).count(),
        "errors": errors,
    });

    let mut report = summary.clone();
    report["trials"] = serde_json::to_value(responses)?;

    fs::write(&path, serde_json::to_vec_pretty(&report)?)?;

    if final_error > AUDIO_EPSILON || !errors.is_empty() {
        return Err(io::Error::other(format!(
            "Incomplete or unstable probe, inspect {}",
            path.display()
        )));
    }

    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_uses_one_step_or_an_eighth_of_the_range() {
        assert_eq!(target(0.0, 1), 1.0);
        assert_eq!(target(1.0, 1), 0.0);
        assert_eq!(target(0.5, 4), 0.25);
        assert_eq!(target(0.125, 0), 0.25);
        assert_eq!(target(1.0, 0), 0.875);
    }

    #[test]
    fn compare_every_frame_and_both_channels() {
        let baseline = [[0.0; 2]; 2];

        assert_eq!(difference(&baseline, &baseline).unwrap(), (0.0, 0.0));

        let altered = [[0.0, 0.0], [0.0, -0.5]];

        assert_eq!(difference(&baseline, &altered).unwrap(), (0.5, 0.25));
        assert!(difference(&baseline, &altered[..1]).is_err());
        assert!(difference(&[], &[]).is_err());
        assert!(difference(&baseline, &[[f32::NAN, 0.0]; 2]).is_err());
    }
}
