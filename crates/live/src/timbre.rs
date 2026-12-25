//! Offline Archie comparison shared by the CLI and the Live worker.
use crate::comparison;
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

fn mono(path: &Path) -> io::Result<Vec<f32>> {
    let samples = comparison::read_stereo_48k(path)?;

    Ok(samples
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[l, r]| (l + r) * 0.5)
        .collect())
}

pub fn score(
    workspace: &Path,
    reference: Option<PathBuf>,
    patches: Vec<PathBuf>,
    detailed: bool,
) -> io::Result<Value> {
    let local = workspace.join("local");
    let reference = reference.unwrap_or_else(|| local.join("archie/bass-1798152809590.wav"));
    let midi = fs::read(local.join("archie/bass-candidate.mid"))?;
    let clip = music_clip::decode(&midi).map_err(io::Error::other)?;
    let stem = mono(&reference)?;

    let inputs = if patches.is_empty() {
        vec![
            (
                "Sine".to_owned(),
                local.join("capture/1798154858052-aligned.wav"),
            ),
            (
                "Saw 3".to_owned(),
                local.join("capture/1798154870625-aligned.wav"),
            ),
        ]
    } else {
        patches
            .into_iter()
            .map(|path| (path.display().to_string(), path))
            .collect()
    };

    let mut scores = Vec::new();

    for (name, path) in inputs {
        let result = music_timbre::compare(&stem, &mono(&path)?, &clip, 174.0)
            .map_err(|error| io::Error::other(format!("{}: {error}", path.display())))?;

        if detailed {
            scores.push(json!({"name": name, "file": path, "metrics": result}));
        } else {
            scores.push(json!({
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
            }));
        }
    }

    Ok(json!({"reference": reference, "patches": scores}))
}

pub fn score_take(workspace: &Path, mut take: Value) -> io::Result<Value> {
    let path = take["aligned"]
        .as_str()
        .ok_or_else(|| io::Error::other("Missing aligned take"))?;
    let mut scores = score(workspace, None, vec![path.into()], false)?;

    take["metrics"] = scores["patches"][0].take();

    Ok(take)
}

fn write_mono_pair(path: &Path, samples: &[f32]) -> io::Result<()> {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: 48000,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };

    let mut file = hound::WavWriter::create(path, spec).map_err(io::Error::other)?;

    for &sample in samples {
        let value = (sample * 8388608.0).round() as i32;

        for _ in 0..2 {
            file.write_sample(value).map_err(io::Error::other)?;
        }
    }

    file.finalize().map_err(io::Error::other)
}

pub fn shape(workspace: &Path, output: &Path) -> io::Result<Value> {
    let base = workspace.join("local/archie");
    let inputs = base.join("release-audition");
    let reference = inputs.join("Reference.wav");
    let source = inputs.join("B-tail-match.wav");
    let midi = fs::read(base.join("bass-candidate.mid"))?;
    let clip = music_clip::decode(&midi).map_err(io::Error::other)?;

    if output.exists() {
        return Err(io::Error::other("Choose a new output directory"));
    }

    let stereo = comparison::read_stereo_48k(&source)?;

    if stereo
        .as_chunks::<2>()
        .0
        .iter()
        .any(|pair| pair[0] != pair[1])
    {
        return Err(io::Error::other("Expected dual mono Operator capture"));
    }

    let takes =
        music_timbre::shaping::optimise(&mono(&reference)?, &mono(&source)?, &clip, 174.0, 16.0)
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
    let summary = json!({"path": path, "source": source, "reference": reference, "bpm":174, "split_beat":16, "takes":takes});
    fs::write(path, serde_json::to_vec_pretty(&summary)?)?;

    Ok(summary)
}
