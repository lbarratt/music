//! Batch one Serum 2 instance per invocation, entirely outside Live.
use music_audio::write_stereo_f32;
use music_offline::{RATE, Serum};
use music_performance::Performance;
use serde_json::{Value, json};
use std::{fs, io, path::Path, time::Instant};

const WT_POS: u32 = 1_000_039;

pub fn sweep(
    performance: &Performance,
    output: &Path,
    steps: u16,
    save: bool,
) -> io::Result<Value> {
    let start = Instant::now();

    if !(2..=256).contains(&steps) || output.exists() {
        return Err(io::Error::other("Expected 2–256 steps and a new directory"));
    }

    let phrase = performance.phrase()?;

    let init = Instant::now();
    let mut synth = Serum::open()?;
    let load_ms = init.elapsed().as_secs_f64() * 1000.0;

    fs::create_dir(output)?;

    let mut trials = Vec::new();
    let mut first = Vec::new();
    let mut changed = false;
    let mut render_ms = 0.0;

    for i in 0..steps {
        let position = f32::from(i) / f32::from(steps - 1);
        let timer = Instant::now();
        let samples = synth.render(&phrase, &[(1_000_042, 0.0), (WT_POS, position)])?;
        let ms = timer.elapsed().as_secs_f64() * 1000.0;
        render_ms += ms;

        let pcm = samples.as_flattened();

        if pcm.iter().any(|x| !x.is_finite()) {
            return Err(io::Error::other("Non-finite Serum output"));
        }

        let peak = pcm.iter().map(|x| x.abs()).fold(0.0, f32::max);

        if peak < 1e-6 {
            return Err(io::Error::other("Silent Serum output"));
        }

        let file = save.then(|| format!("wt-{i:03}.wav"));

        if let Some(name) = &file {
            write_stereo_f32(&output.join(name), RATE, &samples)?;
        }

        trials.push(json!({
            "position": position,
            "file": file,
            "render_ms": ms,
            "peak": peak,
            "first_nonzero_frame": samples.iter().position(|s| *s != [0.0; 2]),
        }));

        if i == 0 {
            first = samples;
        } else {
            changed |= samples != first;
        }
    }

    let batch_ms = start.elapsed().as_secs_f64() * 1000.0;
    let repeated = synth.render(&phrase, &[(1_000_042, 0.0), (WT_POS, 0.0)])?;
    let identical = first == repeated;
    let path = output.join("report.json");

    let report = json!({
        "path": path,
        "sample_rate": RATE,
        "bpm": performance.bpm,
        "notes": performance.clip.notes.len(),
        "frames": first.len(),
        "parameter": "A WT Pos",
        "random_phase": 0,
        "latency_frames": synth.latency_frames(),
        "load_ms": load_ms,
        "render_ms": render_ms,
        "batch_ms_before_repeat": batch_ms,
        "repeat_identical": identical,
        "audios_differ": changed,
        "trials": trials,
    });

    fs::write(&path, serde_json::to_vec_pretty(&report)?)?;

    if !identical || !changed {
        return Err(io::Error::other(format!(
            "Serum repeat or variation check failed, inspect {}",
            path.display()
        )));
    }

    Ok(report)
}

pub fn tables(performance: Option<&Performance>) -> io::Result<Value> {
    let names = music_offline::factory_tables()?;

    let Some(performance) = performance else {
        return Ok(json!(names));
    };

    let phrase = performance.phrase()?;

    let mut source = Serum::open()?;
    let mut receiver = Serum::open()?;
    let initial = source.snapshot()?.aupreset()?;
    let mut results = Vec::new();
    let mut passed = 0;

    let start = Instant::now();

    for name in &names {
        let mut trial = || -> io::Result<f32> {
            let mut patch = music_offline::Patch::parse(&initial)?;
            patch.select(0, name)?;
            source.restore(&patch)?;

            let audio = source.render(&phrase, &[(1_000_042, 0.0), (WT_POS, 0.5)])?;
            let saved = source.snapshot()?;

            if saved.table(0)? != *name {
                return Err(io::Error::other("Table name changed after rendering"));
            }

            receiver.restore(&saved)?;

            if receiver.render(&phrase, &[])? != audio {
                return Err(io::Error::other("Repeat differed"));
            }

            let peak = audio
                .as_flattened()
                .iter()
                .map(|x| x.abs())
                .fold(0.0, f32::max);

            if !peak.is_finite() || peak < 1e-6 {
                return Err(io::Error::other("Silent or non-finite output"));
            }

            Ok(peak)
        };

        match trial() {
            Ok(peak) => {
                passed += 1;
                results.push(json!({"table":name, "peak":peak}));
            }

            Err(e) => results.push(json!({"table":name, "error":e.to_string()})),
        }
    }

    Ok(json!({
        "passed":passed,
        "total":names.len(),
        "seconds":start.elapsed().as_secs_f64(),
        "results":results,
    }))
}

fn assignment(input: &str) -> io::Result<(u8, &str)> {
    match input.split_once('=') {
        Some(("A", value)) => Ok((0, value)),
        Some(("B", value)) => Ok((1, value)),
        Some(("C", value)) => Ok((2, value)),
        _ => Err(io::Error::other("Use A=value, B=value or C=value")),
    }
}

fn describe(synth: &Serum, patch: &music_offline::Patch) -> io::Result<Vec<Value>> {
    let mut result = Vec::new();

    for index in 0..3 {
        let base = 1_000_000 + u32::from(index) * 1000;

        result.push(json!({
            "oscillator": char::from(b'A' + index),
            "enabled": synth.parameter(base)?,
            "table": patch.table(index)?,
            "position": synth.parameter(base+39)?,
            "level": synth.parameter(base+1)?,
            "random_phase": synth.parameter(base+42)?,
        }));
    }

    Ok(result)
}

pub fn patch(
    performance: &Performance,
    output: &Path,
    load: Option<&Path>,
    tables: &[String],
    positions: &[String],
    levels: &[String],
) -> io::Result<Value> {
    if output.exists() {
        return Err(io::Error::other("Choose a new output directory"));
    }

    let phrase = performance.phrase()?;
    let mut synth = Serum::open()?;

    let mut preset = match load {
        Some(path) => {
            let data = fs::read(path)?;

            if data.starts_with(b"VST3") {
                let mut patch = synth.snapshot()?;
                patch.import_vst(&data)?;

                patch
            } else {
                music_offline::Patch::parse(&data)?
            }
        }
        None => synth.snapshot()?,
    };

    let mut controls = std::collections::BTreeMap::new();

    if load.is_none() {
        controls.insert(1_000_042, 0.0);
    }

    for item in tables {
        let (index, name) = assignment(item)?;
        preset.select(index, name)?;

        let base = 1_000_000 + u32::from(index) * 1000;
        controls.insert(base, 1.0);
        controls.insert(base + 42, 0.0);
    }

    for (settings, offset) in [(positions, 39), (levels, 1)] {
        for item in settings {
            let (index, value) = assignment(item)?;
            let value = value.parse::<f32>().map_err(io::Error::other)?;
            controls.insert(1_000_000 + u32::from(index) * 1000 + offset, value);
        }
    }

    synth.restore(&preset)?;

    let changes: Vec<_> = controls.into_iter().collect();
    let audio = synth.render(&phrase, &changes)?;
    let saved = synth.snapshot()?;
    let oscillators = describe(&synth, &saved)?;

    for i in 0..3 {
        if saved.table(i)? != preset.table(i)? {
            return Err(io::Error::other("Serum did not retain the requested table"));
        }
    }

    let peak = audio
        .as_flattened()
        .iter()
        .map(|v| v.abs())
        .fold(0.0, f32::max);

    if peak < 1e-6 || audio.as_flattened().iter().any(|v| !v.is_finite()) {
        return Err(io::Error::other("Silent or non-finite patch"));
    }

    // Render in a new instance without replaying any parameter edits.
    let mut fresh = Serum::open()?;
    fresh.restore(&saved)?;

    let repeat = fresh.render(&phrase, &[])?;
    let readback = describe(&fresh, &fresh.snapshot()?)?;

    if oscillators != readback || audio != repeat {
        return Err(io::Error::other(format!(
            "Fresh instance differs. Original {oscillators:?}, restored {readback:?}, first differing frame {:?}",
            audio.iter().zip(&repeat).position(|(x, y)| x != y)
        )));
    }

    let path = output.join("report.json");

    let report = json!({
        "path": path,
        "source": load,
        "performance": performance.inputs(),
        "oscillators": oscillators,
        "frames": audio.len(),
        "sample_rate": RATE,
        "peak": peak,
        "restore_identical": true,
    });

    fs::create_dir(output)?;
    fs::write(output.join("patch.aupreset"), saved.aupreset()?)?;
    fs::write(output.join("patch.vstpreset"), saved.vstpreset()?)?;
    write_stereo_f32(&output.join("patch.wav"), RATE, &audio)?;
    fs::write(&path, serde_json::to_vec_pretty(&report)?)?;

    Ok(report)
}

pub fn bank(
    template: &Path,
    output: &Path,
    oscillator: Option<u8>,
    steps: u16,
) -> io::Result<Value> {
    let preset = fs::read(template)?;

    if let Some(index) = oscillator {
        let entries = music_offline::wavetable_bank(&preset, index, steps)?;

        return write_bank(output, entries);
    }

    write_bank(
        output,
        music_offline::vst_bank(&preset)?.into_iter().map(Ok),
    )
}

fn write_bank(
    output: &Path,
    entries: impl Iterator<Item = io::Result<music_offline::BankEntry>>,
) -> io::Result<Value> {
    let mut names = Vec::new();
    let path = output.join("tables.json");

    fs::create_dir(output)?;

    for (i, entry) in entries.enumerate() {
        let entry = entry?;

        for (j, preset) in entry.positions.iter().enumerate() {
            fs::write(output.join(format!("{i:03}-{j}.vstpreset")), preset)?;
        }

        names.push(entry.table);
    }

    fs::write(&path, serde_json::to_vec_pretty(&names)?)?;

    Ok(json!({"path":path, "count":names.len()}))
}

pub fn layer_bank(
    workspace: &Path,
    base: &Path,
    output: &Path,
    donors: &[std::path::PathBuf],
) -> io::Result<Value> {
    let base = fs::read(workspace.join(base))?;
    let folder = workspace.join(output);
    fs::create_dir(&folder)?;

    for path in donors {
        let id = path
            .file_stem()
            .and_then(|x| x.to_str())
            .ok_or_else(|| io::Error::other("Invalid donor filename"))?;

        let (both, solo) = music_offline::vst_layer(&base, &fs::read(workspace.join(path))?)?;
        let pair = folder.join(format!("{id}-AB.vstpreset"));

        if pair.exists() {
            return Err(io::Error::other("Duplicate donor filename"));
        }

        fs::write(pair, both)?;
        fs::write(folder.join(format!("{id}-B.vstpreset")), solo)?;
    }

    Ok(json!({"path":folder, "count":donors.len()}))
}

/// Convert saved state only. No installed audio unit or open editor required.
pub fn export(source: &Path, output: &Path) -> io::Result<Value> {
    use std::io::Write;

    if output.extension().and_then(|e| e.to_str()) != Some("SerumPreset") {
        return Err(io::Error::other("Use a new .SerumPreset output path"));
    }

    let name = output
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| io::Error::other("Invalid preset filename"))?;

    let native = music_offline::serum_preset(&fs::read(source)?, name)?;

    fs::File::create_new(output)?.write_all(&native)?;

    Ok(json!({"source": source, "path": output, "name": name, "bytes": native.len()}))
}
