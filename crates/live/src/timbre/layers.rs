//! Select Serum oscillators from staged PCM takes and fit a second layer.
use crate::lab;
use music_performance::{Performance, Phrase};
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::{mono, waves::frozen, write_mono_pair};

// The frozen audio and fit have a fixed time axis. A different velocity
// treatment is valid, but shifting the notes would invalidate the comparison.
fn check_baseline(workspace: &Path, run: &Performance) -> io::Result<()> {
    let clip = lab::placement(&workspace.join("local"))?;
    let expected = Phrase::new(&clip, f64::from(lab::BPM))?;

    if run.bpm != expected.bpm
        || run.start_beat != lab::START
        || !expected.same_timing_and_pitch(&run.phrase()?)
    {
        return Err(io::Error::other(
            "Performance does not align with the frozen Archie baseline",
        ));
    }

    Ok(())
}

/// Evaluate fixed-phase, time-aligned VST3 captures. With no IDs, analyse
/// every take. Explicit IDs also export the final listening WAVs.
pub fn discover(
    workspace: &Path,
    run: &Performance,
    input: &Path,
    output: &Path,
    ids: &[String],
) -> io::Result<Value> {
    use music_timbre::sub::waves::fingerprint;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let base = workspace.join("local/archie");
    check_baseline(workspace, run)?;

    let frozen = frozen(&base)?;

    let original = mono(&base.join("articulation-phrase/Articulated.wav"))?;
    let dry = mono(&base.join("shaping-audition/B.wav"))?;
    let reference = mono(&run.reference)?;
    let buzz = mono(&base.join("wave-audition/Saw32-Mix.wav"))?;

    let notes = music_timbre::compare(&reference, &dry, &run.clip, run.bpm)
        .map_err(io::Error::other)?
        .notes;

    let energy = |x: &[f32]| x.iter().map(|&v| f64::from(v).powi(2)).sum::<f64>();
    let target = energy(&frozen.filter(&dry, &notes).map_err(io::Error::other)?);

    let mut jobs = Vec::new();

    for entry in fs::read_dir(input)? {
        let path = entry?.path();

        if path.extension().is_some_and(|s| s == "pcm") {
            let id = path.file_stem().unwrap().to_string_lossy().into_owned();

            if matches!(id.as_str(), "Saw3" | "Saw32" | "Reference") {
                return Err(io::Error::other("Reserved comparison name"));
            }

            if ids.is_empty() || ids.contains(&id) {
                jobs.push(id);
            }
        }
    }

    if jobs.is_empty() || (!ids.is_empty() && jobs.len() != ids.len()) {
        return Err(io::Error::other("Missing or duplicate take IDs"));
    }

    jobs.sort();
    fs::create_dir(output)?;

    let describe = |id: &str, audio: &[f32], gain: f32| -> io::Result<()> {
        let peak = audio.iter().map(|x| x.abs()).fold(0.0, f32::max);

        if !ids.is_empty() && id != "Saw32" {
            if peak >= 1.0 {
                return Err(io::Error::other("Clipping candidate"));
            }

            write_mono_pair(&output.join(format!("{id}.wav")), audio)?;
        }

        let report = json!({
            "id":id,"gain":gain,"peak":peak,
            "rms":(energy(audio)/audio.len() as f64).sqrt(),
            "frames":fingerprint(audio,&notes),
        });

        fs::write(
            output.join(format!("{id}.json")),
            serde_json::to_vec(&report)?,
        )
    };

    describe("Reference", &reference, 1.0)?;
    describe("Saw3", &original, 1.0)?;
    describe("Saw32", &buzz, 1.0)?;

    let next = AtomicUsize::new(0);

    let worker = || -> io::Result<()> {
        while let Some(id) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let mut x = music_audio::read_mono_f32le(&input.join(format!("{id}.pcm")), dry.len())?;
            let filtered = frozen.filter(&x, &notes).map_err(io::Error::other)?;
            let source = energy(&filtered);

            if source <= 1e-12 {
                if !ids.is_empty() {
                    return Err(io::Error::other(format!("Silent oscillator {id}")));
                }

                continue;
            }

            let gain = (target / source).sqrt() as f32;

            for sample in &mut x {
                *sample *= gain;
            }

            let audio = frozen
                .substitute(&original, &dry, &x, &notes)
                .map_err(io::Error::other)?;

            describe(id, &audio, gain)?;
        }

        Ok(())
    };

    std::thread::scope(|s| -> io::Result<()> {
        let workers: Vec<_> = (0..jobs.len().min(10)).map(|_| s.spawn(worker)).collect();

        for handle in workers {
            handle
                .join()
                .map_err(|_| io::Error::other("Processing thread failed"))??;
        }

        Ok(())
    })?;

    Ok(json!({"path":output,"count":jobs.len()}))
}

/// Compare oscillator B settings with a common frozen base. Keep every
/// trial's scores but write audio and automation only for the winners.
pub fn layers(
    workspace: &Path,
    run: &Performance,
    input: &Path,
    output: &Path,
) -> io::Result<Value> {
    use music_timbre::layer::{Fit, Search};

    let base = workspace.join("local/archie");
    check_baseline(workspace, run)?;

    let source = base.join("serum-audition");
    let reference = mono(&run.reference)?;
    let mut paths = Vec::new();

    for entry in fs::read_dir(input)? {
        let path = entry?.path();

        if path.extension().is_some_and(|x| x == "pcm") {
            paths.push(path);
        }
    }

    if paths.is_empty() {
        return Err(io::Error::other("Expected isolated oscillator B renders"));
    }

    paths.sort();
    fs::create_dir(output)?;
    write_mono_pair(&output.join("Reference.wav"), &reference)?;

    let mut reports = Vec::new();

    for (name, id) in [("WarmDull", "237-0"), ("Loquelic", "112-3")] {
        let original = mono(&source.join(format!("{id}.wav")))?;

        let notes = music_timbre::compare(&reference, &original, &run.clip, run.bpm)
            .map_err(io::Error::other)?
            .notes;

        let search =
            Search::new(&reference, &original, &notes, run.bpm, 34).map_err(io::Error::other)?;
        write_mono_pair(&output.join(format!("{name}.wav")), &original)?;

        let mut results = Vec::new();
        let mut best: Option<(f64, String, Fit)> = None;

        for jobs in paths.chunks(6) {
            std::thread::scope(|scope| -> io::Result<()> {
                let run = |path: &PathBuf| -> io::Result<Vec<Fit>> {
                    let data = music_audio::read_mono_f32le(path, original.len())?;

                    [
                        (360., 680.),
                        (360., 850.),
                        (420., 1050.),
                        (510., 830.),
                        (600., 680.),
                    ]
                    .into_iter()
                    .map(|(hp, lp)| search.fit(&data, hp, lp).map_err(io::Error::other))
                    .collect()
                };

                let workers: Vec<_> = jobs
                    .iter()
                    .map(|p| (p, scope.spawn(move || run(p))))
                    .collect();

                for (path, worker) in workers {
                    let donor = path.file_stem().unwrap().to_string_lossy();
                    let fits = worker
                        .join()
                        .map_err(|_| io::Error::other("Layer fit failed"))??;

                    for fit in fits {
                        let score = 0.8 * fit.pulse.metrics.score + 0.2 * fit.accent.metrics.score;

                        results.push(json!({
                            "donor":donor,"score":score,"hp_hz":fit.hp_hz,"lp_hz":fit.lp_hz,
                            "pulse":fit.pulse.metrics,"accent":fit.accent.metrics,
                        }));

                        if best.as_ref().is_none_or(|(loss, _, _)| score < *loss) {
                            best = Some((score, donor.to_string(), fit));
                        }
                    }
                }

                Ok(())
            })?;
        }

        let (_, donor, fit) = best.ok_or_else(|| io::Error::other("No successful fit"))?;

        for (version, take) in [("Pulse", &fit.pulse), ("Accent", &fit.accent)] {
            if take
                .mix
                .iter()
                .chain(&take.layer)
                .any(|v| !v.is_finite() || v.abs() >= 0.999999)
            {
                return Err(io::Error::other("Invalid or clipping output"));
            }

            write_mono_pair(&output.join(format!("{name}-{version}.wav")), &take.mix)?;
            write_mono_pair(&output.join(format!("{name}-{version}-B.wav")), &take.layer)?;
        }

        reports.push(json!({
            "base":id,"name":name,"donor":donor,"baseline":search.baseline(),
            "fit":fit,"trials":results
        }));
    }

    let report = json!({"sample_rate": music_performance::RATE,"bpm":lab::BPM,"takes":reports});
    fs::write(output.join("fit.json"), serde_json::to_vec_pretty(&report)?)?;

    Ok(json!({"path":output,"report":report}))
}
