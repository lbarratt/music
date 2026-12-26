//! Re-run a saved VST3 performance without Live or an audio device.
use music_audio::write_stereo_f32;
use music_performance::{BLOCK, Performance, RATE};
use music_vst3::State;
use music_vst3_host::Instrument;
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Instant,
};

pub(crate) fn open(run: &Performance) -> io::Result<Instrument> {
    let bundle = run
        .instrument
        .as_deref()
        .ok_or_else(|| io::Error::other("Missing instrument in performance JSON"))?;

    Instrument::open(bundle)
}

pub(crate) fn peak(audio: &[[f32; 2]]) -> io::Result<f32> {
    let samples = audio.as_flattened();
    let peak = samples.iter().copied().map(f32::abs).fold(0.0, f32::max);

    if peak < 1e-6 || samples.iter().any(|x| !x.is_finite()) {
        return Err(io::Error::other("Silent or non-finite VST3 render"));
    }

    Ok(peak)
}

/// Collect audio and both state streams, and measure fresh-instance recall.
/// Random oscillators can vary. Report the difference without normalising it.
pub fn vst3(
    run: &Performance,
    load: Option<&Path>,
    output: &Path,
    edits: &[(String, f64)],
) -> io::Result<Value> {
    if output.try_exists()? {
        return Err(io::Error::other("Choose a new output directory"));
    }

    let source = load.or(run.preset.as_deref());
    let preset = source.map(fs::read).transpose()?;
    let phrase = run.phrase()?;

    let instrument = open(run)?;

    let mut changes = Vec::new();

    if !edits.is_empty() {
        let inventory = instrument.inventory(preset.as_deref())?;

        for (selector, value) in edits {
            changes.push(inventory.find(selector)?.change(*value)?);
        }
    }

    let started = Instant::now();
    let take = instrument.render_with(&phrase, preset.as_deref(), &changes)?;
    let render_ms = started.elapsed().as_secs_f64() * 1000.0;
    let original_peak = peak(&take.audio)?;
    let state = State::parse(&take.preset)?;

    let repeat = instrument.render(&phrase, Some(&take.preset))?;
    let restored = State::parse(&repeat.preset)?;
    let repeat_peak = peak(&repeat.audio)?;

    let mut recalled = Vec::new();

    if !take.changes.is_empty() {
        let inventory = instrument.inventory(Some(&take.preset))?;

        for change in &take.changes {
            let param = inventory.find(&change.id.to_string())?;

            recalled.push(json!({
                "id": param.id,
                "title": param.title,
                "normalized": param.normalized,
                "display": param.display,
                "matches_request": (param.normalized - change.requested).abs() <= 1e-6,
            }));
        }
    }

    if take.audio.len() != phrase.frames
        || repeat.audio.len() != phrase.frames
        || restored.class_id != state.class_id
    {
        return Err(io::Error::other(
            "VST3 recall changed the class or frame count",
        ));
    }

    let delta = take
        .audio
        .as_flattened()
        .iter()
        .zip(repeat.audio.as_flattened())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max);

    let velocities: Vec<_> = run.clip.notes.iter().map(|note| note.velocity).collect();
    let path = output.join("report.json");

    let report = json!({
        "path": path,
        "performance": run.inputs(),
        "source": source,
        "changes": take.changes,
        "recalled": recalled,
        "plugin": take.name,
        "class_id": state.class_id.to_string(),
        "sample_rate": RATE,
        "block_size": BLOCK,
        "frames": phrase.frames,
        "latency_frames": take.latency,
        "velocities": velocities,
        "render_ms": render_ms,
        "processor_bytes": state.processor.len(),
        "controller_bytes": state.controller.map(<[u8]>::len),
        "processor_identical_after_recall": restored.processor == state.processor,
        "controller_identical_after_recall": restored.controller == state.controller,
        "peak": original_peak,
        "repeat_peak": repeat_peak,
        "restore_identical": delta == 0.0,
        "max_abs_difference": delta,
    });

    fs::create_dir(output)?;
    write_stereo_f32(&output.join("patch.wav"), RATE, &take.audio)?;
    fs::write(output.join("patch.vstpreset"), take.preset)?;
    fs::write(&path, serde_json::to_vec_pretty(&report)?)?;

    Ok(report)
}

/// Reuse the loaded bundle and exact MIDI schedule. Always start each trial
/// from its own preset and instance so batch order cannot carry a tail over.
pub fn batch(run: &Performance, presets: &[PathBuf], output: &Path) -> io::Result<Value> {
    use std::collections::BTreeMap;

    let mut jobs = BTreeMap::new();

    for path in presets {
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| io::Error::other("Invalid preset filename"))?;

        if jobs.insert(name, path).is_some() {
            return Err(io::Error::other(format!("Duplicate take ID {name}")));
        }
    }

    if jobs.is_empty() || output.try_exists()? {
        return Err(io::Error::other(
            "Expected presets and a new output directory",
        ));
    }

    let phrase = run.phrase()?;
    let instrument = open(run)?;
    let mut trials = Vec::new();

    fs::create_dir(output)?;

    for (id, source) in jobs {
        let bytes = fs::read(source)?;
        let start = Instant::now();

        let take = instrument
            .render(&phrase, Some(&bytes))
            .map_err(|err| io::Error::other(format!("{}: {err}", source.display())))?;

        let render_ms = start.elapsed().as_secs_f64() * 1000.0;
        let audio = music_audio::mono(&take.audio);

        music_audio::write_mono_f32le(&output.join(format!("{id}.pcm")), &audio)?;

        trials.push(json!({
            "id": id,
            "source": source,
            "plugin": take.name,
            "render_ms": render_ms,
            "latency_frames": take.latency,
            "peak": audio.iter().copied().map(f32::abs).fold(0.0, f32::max),
        }));
    }

    let path = output.join("report.json");

    let report = json!({
        "path": path,
        "performance": run.inputs(),
        "frames": phrase.frames,
        "sample_rate": RATE,
        "format": "mono-f32le",
        "trials": trials,
    });

    fs::write(&path, serde_json::to_vec_pretty(&report)?)?;

    Ok(report)
}

pub(crate) fn matches(p: &music_vst3_host::Parameter, query: &str) -> bool {
    if let Ok(id) = query.parse::<u32>() {
        return p.id == id;
    }

    query.is_empty()
        || p.title.to_lowercase().contains(query)
        || p.short_title.to_lowercase().contains(query)
}

/// Keep the complete inventory machine-readable, even for instruments with
/// thousands of controls. Filters affect the rows, not the reported totals.
pub fn parameters(
    run: &Performance,
    load: Option<&Path>,
    filter: Option<&str>,
    output: Option<&Path>,
) -> io::Result<Value> {
    use std::io::Write;

    let source = load.or(run.preset.as_deref());
    let preset = source.map(fs::read).transpose()?;
    let instrument = open(run)?;
    let inventory = instrument.inventory(preset.as_deref())?;
    let all = &inventory.parameters;
    let query = filter.unwrap_or_default().to_lowercase();

    let rows: Vec<_> = all.iter().filter(|p| matches(p, &query)).collect();

    let mut report = json!({
        "plugin": inventory.plugin,
        "class_id": inventory.class_id,
        "source": source,
        "total": all.len(),
        "automatable": all.iter().filter(|p| p.automatable).count(),
        "read_only": all.iter().filter(|p| p.read_only).count(),
        "editable": all.iter().filter(|p| p.editable()).count(),
        "hidden": all.iter().filter(|p| p.hidden).count(),
        "matches": rows.len(),
        "parameters": rows,
    });

    if let Some(path) = output {
        let bytes = serde_json::to_vec_pretty(&report)?;

        fs::File::create_new(path)?.write_all(&bytes)?;

        report.as_object_mut().unwrap().remove("parameters");
        report["path"] = json!(path);
    }

    Ok(report)
}
