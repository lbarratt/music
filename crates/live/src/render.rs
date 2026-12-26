//! Re-run a saved VST3 performance without Live or an audio device.
use music_audio::write_stereo_f32;
use music_performance::{BLOCK, Performance, Phrase, RATE};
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

pub(crate) fn difference(a: &[[f32; 2]], b: &[[f32; 2]]) -> io::Result<(f32, f64)> {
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

    let delta = difference(&take.audio, &repeat.audio)?.0;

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

#[derive(Clone, Copy, serde::Serialize)]
pub struct Scan {
    pub parameter: u32,
    pub steps: usize,
    pub note_index: usize,
    pub gate_blocks: usize,
    pub rest_blocks: usize,
}

impl Scan {
    fn prepare(self, phrase: &mut Phrase) -> io::Result<Vec<(usize, f64)>> {
        let Some(frames) = self
            .gate_blocks
            .checked_add(self.rest_blocks)
            .and_then(|b| b.checked_mul(BLOCK))
            .and_then(|stride| stride.checked_mul(self.steps))
            .filter(|&n| n <= 600 * RATE as usize)
        else {
            return Err(io::Error::other("Scan exceeds ten minutes"));
        };

        if self.steps < 2 || self.gate_blocks == 0 || self.rest_blocks == 0 {
            return Err(io::Error::other(
                "Need at least two steps and a positive gate and rest",
            ));
        }

        let &(_, _, key, velocity) = phrase
            .events
            .iter()
            .filter(|e| e.1 == 0x90)
            .nth(self.note_index)
            .ok_or_else(|| io::Error::other("Missing probe note in MIDI clip"))?;

        phrase.frames = frames;
        phrase.events.clear();

        let mut points = Vec::with_capacity(self.steps);

        for i in 0..self.steps {
            let at = i * (frames / self.steps);
            let start = at + self.rest_blocks * BLOCK;

            points.push((at, i as f64 / (self.steps - 1) as f64));
            phrase.events.push((start, 0x90, key, velocity));
            phrase
                .events
                .push((start + self.gate_blocks * BLOCK, 0x80, key, 0));
        }

        Ok(points)
    }
}

/// Reuse the loaded bundle and exact MIDI schedule. Always start each trial
/// from its own preset and instance so batch order cannot carry a tail over.
pub fn batch(run: &Performance, presets: &[PathBuf], output: &Path) -> io::Result<Value> {
    render_batch(run, presets, output, None)
}

pub fn render_batch(
    run: &Performance,
    presets: &[PathBuf],
    output: &Path,
    scan: Option<Scan>,
) -> io::Result<Value> {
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

    let mut phrase = run.phrase()?;
    let points = scan.map(|s| s.prepare(&mut phrase)).transpose()?;
    let instrument = open(run)?;
    let mut trials = Vec::new();

    fs::create_dir(output)?;

    for (id, source) in jobs {
        let bytes = fs::read(source)?;
        let start = Instant::now();

        let take = if let (Some(scan), Some(points)) = (scan, &points) {
            instrument.scan(&phrase, &bytes, scan.parameter, points)
        } else {
            instrument
                .render(&phrase, Some(&bytes))
                .map(|take| music_vst3_host::Probe {
                    name: take.name,
                    audio: take.audio,
                    latency: take.latency,
                })
        }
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

    let mut report = json!({
        "path": path,
        "performance": run.inputs(),
        "frames": phrase.frames,
        "sample_rate": RATE,
        "format": "mono-f32le",
        "trials": trials,
    });

    if let Some(scan) = scan {
        report["scan"] = json!(scan);
        report["block_frames"] = json!(BLOCK);
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_steps_before_retriggering_the_selected_note() {
        let mut phrase = Phrase {
            bpm: 174.0,
            frames: 100,
            events: vec![(1, 0x90, 36, 80), (5, 0x80, 36, 0), (20, 0x90, 40, 74)],
        };

        let scan = Scan {
            parameter: 42,
            steps: 3,
            note_index: 1,
            gate_blocks: 2,
            rest_blocks: 1,
        };

        for invalid in [
            Scan { steps: 1, ..scan },
            Scan {
                steps: usize::MAX,
                ..scan
            },
            Scan {
                rest_blocks: 0,
                ..scan
            },
            Scan {
                gate_blocks: usize::MAX,
                ..scan
            },
            Scan {
                note_index: 2,
                ..scan
            },
        ] {
            assert!(invalid.prepare(&mut phrase).is_err());
        }

        let points = scan.prepare(&mut phrase).unwrap();

        assert_eq!(points, [(0, 0.0), (3 * BLOCK, 0.5), (6 * BLOCK, 1.0)]);
        assert_eq!(phrase.frames, 9 * BLOCK);
        assert_eq!(phrase.events.len(), 6);
        assert_eq!(phrase.events[0], (BLOCK, 0x90, 40, 74));
        assert_eq!(phrase.events[5], (phrase.frames, 0x80, 40, 0));
    }
}
