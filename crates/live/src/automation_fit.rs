//! Fit one exposed automation lane while replaying the rest of the rack exactly.
use music_audio::{Stereo, difference, mono, peak, read_stereo};
use music_bridge::{automation::Automation, chains::Catalog};
use music_optimise::envelope::{Envelope, Model};
use music_timbre::fit::{Target, Weights};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub stage: String,
    pub control: String,
    pub envelope: Envelope,
    pub weights: Weights,
}

struct Selected<'a> {
    seed: &'a Automation,
    stage: usize,
    control: usize,
}

impl<'a> Selected<'a> {
    fn values(&self) -> Vec<f64> {
        let lane = &self.seed.stages[self.stage].controls[self.control];

        std::iter::once(lane.initial)
            .chain(lane.points.iter().map(|p| p.value))
            .collect()
    }

    fn with_values(&self, values: &[f64]) -> Automation {
        let mut doc = self.seed.clone();
        let lane = &mut doc.stages[self.stage].controls[self.control];

        lane.initial = values[0];

        if values.len() == 1 {
            lane.points.clear();

            return doc;
        }

        assert_eq!(lane.points.len(), values.len() - 1);

        for (point, value) in lane.points.iter_mut().zip(&values[1..]) {
            point.value = *value;
        }

        doc
    }
}

struct Candidate {
    name: &'static str,
    loss: f64,
    doc: Automation,
    audio: Vec<Stereo>,
}

impl Candidate {
    fn export(&self, catalog: &Catalog, target: &mut Target, output: &Path) -> io::Result<Value> {
        let path = output.join(self.name);
        let report = catalog.render_document(&self.doc, &path)?;
        let exported = read_stereo(&path.join("chain.wav"), self.doc.rate)?;
        let (delta, _) = difference(&self.audio, &exported)?;
        let recall = report["recall_peak_delta"]
            .as_f64()
            .unwrap_or(f64::INFINITY);

        if delta > 1e-6 || recall > 1e-6 {
            return Err(io::Error::other(format!(
                "{} failed render or snapshot recall",
                self.name
            )));
        }

        Ok(json!({
            "name": self.name, "score": target.score(&mono(&exported))?,
            "render_peak_delta": delta, "recall_peak_delta": recall, "peak": report["peak"]
        }))
    }
}

pub fn run(
    catalog: &Catalog,
    seed: &Automation,
    config: &Config,
    output: &Path,
) -> io::Result<Value> {
    let reference = catalog.reference(seed)?;
    let mut target = Target::new(&mono(&reference), &config.weights)?;
    let (stage, control) = catalog.continuous_lane(seed, &config.stage, &config.control)?;
    let selected = Selected {
        seed,
        stage,
        control,
    };
    let values = selected.values();

    config.envelope.validate(&values)?;

    fs::create_dir(output)?;

    fs::write(
        output.join("config.json"),
        serde_json::to_vec_pretty(config)?,
    )?;

    let mut trials = fs::File::create_new(output.join("trials.jsonl"))?;
    let mut candidates = Vec::<Candidate>::new();

    let fit = config.envelope.fit(&values, |model, index, point| {
        let doc = selected.with_values(point);
        let audio = catalog.samples(&doc)?;
        let score = target.score(&mono(&audio))?;
        let loss = score.loss;

        let name = match model {
            Model::Shift => "shift",
            Model::Constant => "constant",
            Model::Independent => "independent",
        };

        if model == Model::Shift && index == 0 {
            candidates.push(Candidate {
                name: "recorded",
                loss,
                doc: doc.clone(),
                audio: audio.clone(),
            });
        }

        let slot = candidates.iter().position(|c| c.name == name);
        let improved = slot.is_none_or(|i| loss < candidates[i].loss);

        writeln!(
            trials,
            "{}",
            json!({
                "model": model, "index": index, "values": point, "score": score,
                "peak": peak(&audio)?, "improved": improved
            })
        )?;

        if improved {
            let next = Candidate {
                name,
                loss,
                doc,
                audio,
            };

            match slot {
                Some(i) => candidates[i] = next,
                None => candidates.push(next),
            }
        }

        Ok(loss)
    })?;

    let results = candidates
        .iter()
        .map(|c| c.export(catalog, &mut target, output))
        .collect::<io::Result<Vec<_>>>()?;

    let report = json!({
        "performance":seed.performance, "chain":seed.chain, "frames":seed.frames,
        "config":config, "fit":fit, "candidates":results,
    });

    fs::write(
        output.join("report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;

    Ok(report)
}
