//! A local manifest selects trusted bundles, patch bytes and exposed controls.
//! Both the player and offline export build the same serial signal path.
use crate::{
    automation::{self, Automation},
    playback::{Event, Playback},
    wire,
};
use music_audio::{Stereo, read_wav, write_stereo_f32};
use music_performance::{Performance, RATE, frame_at_tick};
use music_vst3_host::{Chain, Change, Instrument, Stage};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    performances: Vec<Input>,
    chains: Vec<Rack>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    name: String,
    performance: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rack {
    name: String,
    stages: Vec<Device>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Device {
    bundle: PathBuf,
    preset: Option<PathBuf>,
    #[serde(default)]
    controls: Vec<Knob>,
    #[serde(default)]
    settings: Vec<Knob>,
    #[serde(default)]
    automation: Vec<Lane>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Lane {
    performance: String,
    parameter: String,
    points: Vec<Point>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Point {
    #[serde(skip_serializing_if = "Option::is_none")]
    cue: Option<String>,
    tick: u32,
    value: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Knob {
    parameter: String,
    value: Option<f64>,
}

pub struct Catalog {
    pub(crate) performances: Vec<Take>,
    pub(crate) chains: Vec<Pathway>,
}

pub(crate) struct Take {
    name: String,
    run: Performance,
    pub phrase: music_performance::Phrase,
    pub reference: Arc<[Stereo]>,
}

impl Take {
    /// Switching a named audition preserves both the cursor and the reference trim.
    pub(crate) fn aligned_with(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
            || (self.run.start_beat == other.run.start_beat
                && self.phrase.bpm == other.phrase.bpm
                && self.phrase.frames == other.phrase.frames
                && self.reference == other.reference)
    }
}

#[derive(Serialize)]
pub(crate) struct Pathway {
    name: String,
    stages: Vec<Processor>,
}

#[derive(Serialize)]
struct Processor {
    name: String,
    controls: Vec<Control>,
    settings: Vec<Change>,
    automation: Vec<Lane>,
    #[serde(skip)]
    scheduled: Vec<(String, u64, Change)>,
    #[serde(skip)]
    cues: Vec<wire::Cue>,
    #[serde(skip)]
    bundle: PathBuf,
    #[serde(skip)]
    preset: Option<Vec<u8>>,
}

#[derive(Serialize)]
struct Control {
    name: String,
    #[serde(skip)]
    steps: i32,
    value: f64,
    #[serde(skip)]
    id: u32,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

impl Processor {
    fn load(root: &Path, config: Device, takes: &[Take]) -> io::Result<Self> {
        let bundle = root.join(config.bundle);
        let preset = config.preset.map(|p| fs::read(root.join(p))).transpose()?;

        let inventory = Instrument::open(&bundle)?
            .inventory(preset.as_deref())
            .map_err(|error| io::Error::other(format!("{}: {error}", bundle.display())))?;

        let mut controls = Vec::new();
        let mut seen = HashSet::new();

        for knob in config.controls {
            let param = inventory.find(&knob.parameter)?;
            let change = param.change(knob.value.unwrap_or(param.normalized))?;

            if !seen.insert(change.id) {
                return Err(invalid("Duplicate control on the same device"));
            }

            controls.push(Control {
                name: param.title.clone(),
                steps: param.steps,
                value: change.normalized,
                id: change.id,
            });
        }

        let mut settings = Vec::new();

        for knob in config.settings {
            let param = inventory.find(&knob.parameter)?;

            if !seen.insert(param.id) {
                return Err(invalid("Duplicate setting or control"));
            }

            settings
                .push(param.change(knob.value.ok_or_else(|| invalid("Missing setting value"))?)?);
        }

        let mut lanes = HashSet::new();
        let mut scheduled = Vec::new();
        let mut cues = Vec::new();

        for lane in &config.automation {
            let take = takes
                .iter()
                .find(|t| t.name == lane.performance)
                .ok_or_else(|| invalid("Unknown automation performance"))?;

            let param = inventory.find(&lane.parameter)?;

            if !lanes.insert((&lane.performance, param.id))
                || lane.points.is_empty()
                || controls.iter().any(|c| c.id == param.id)
            {
                return Err(invalid(
                    "Expected one nonempty lane per parameter, separate from live controls",
                ));
            }

            let mut previous = None;

            for point in &lane.points {
                let frame = frame_at_tick(point.tick, take.run.clip.ppq, take.phrase.bpm);

                if frame >= take.phrase.frames || previous.is_some_and(|last| frame <= last) {
                    return Err(invalid("Automation frames must increase within the clip"));
                }

                if let Some(name) = &point.cue {
                    cues.push(wire::Cue {
                        performance: take.name.clone(),
                        name: name.clone(),
                        frame: frame as u64,
                    });
                }

                let change = param.change(point.value)?;
                scheduled.push((take.name.clone(), frame as u64, change));
                previous = Some(frame);
            }
        }

        Ok(Self {
            name: inventory.plugin,
            settings,
            automation: config.automation,
            scheduled,
            cues,
            controls,
            bundle,
            preset,
        })
    }

    fn changes(&self, values: &[f64]) -> io::Result<Vec<Change>> {
        if self.controls.len() != values.len() || values.iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err(invalid("Expected one normalized value per exposed control"));
        }

        Ok(self
            .controls
            .iter()
            .zip(values)
            .map(|(control, &normalized)| Change {
                id: control.id,
                normalized,
            })
            .chain(self.settings.iter().copied())
            .collect())
    }
}

impl Pathway {
    pub(crate) fn defaults(&self, take: &Take) -> Automation {
        Automation {
            version: 1,
            chain: self.name.clone(),
            performance: take.name.clone(),
            frames: take.phrase.frames as u64,
            rate: RATE,
            stages: self
                .stages
                .iter()
                .map(|stage| automation::Stage {
                    name: stage.name.clone(),
                    bypass: false,
                    controls: stage
                        .controls
                        .iter()
                        .map(|c| automation::Lane {
                            id: c.id,
                            name: c.name.clone(),
                            initial: c.value,
                            points: Vec::new(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    pub(crate) fn initial(
        &self,
        take: &Take,
        bypass: &[bool],
        values: &[wire::Values],
    ) -> io::Result<Automation> {
        let mut doc = self.defaults(take);

        if bypass.len() != self.stages.len() || values.len() != self.stages.len() {
            return Err(invalid("Expected all stages"));
        }

        for ((stage, skip), row) in doc.stages.iter_mut().zip(bypass).zip(values) {
            if stage.controls.len() != row.values.len() {
                return Err(invalid("Expected one value per control"));
            }

            stage.bypass = *skip;

            for (control, value) in stage.controls.iter_mut().zip(&row.values) {
                control.initial = *value;
            }
        }

        Ok(doc)
    }

    pub(crate) fn open(
        &self,
        take: &Take,
        doc: &Automation,
        looping: bool,
    ) -> io::Result<Playback> {
        doc.validate(&self.defaults(take))?;

        let bypass = &doc.stages.iter().map(|s| s.bypass).collect::<Vec<_>>();

        let edits = self
            .stages
            .iter()
            .zip(&doc.stages)
            .map(|(device, row)| {
                device.changes(&row.controls.iter().map(|c| c.initial).collect::<Vec<_>>())
            })
            .collect::<io::Result<Vec<_>>>()?;

        let stages = self
            .stages
            .iter()
            .zip(&edits)
            .zip(bypass)
            .filter(|(_, skip)| !**skip)
            .map(|((device, changes), _)| Stage {
                bundle: &device.bundle,
                preset: device.preset.as_deref(),
                changes,
            })
            .collect::<Vec<_>>();

        let chain = Chain::open(&take.phrase, &stages)?;

        let controls = self
            .stages
            .iter()
            .zip(bypass)
            .map(|(device, skip)| (!skip).then(|| device.controls.iter().map(|c| c.id).collect()))
            .collect();

        let mut events = Vec::new();

        for (stage, (device, _)) in self
            .stages
            .iter()
            .zip(bypass)
            .filter(|(_, skip)| !**skip)
            .enumerate()
        {
            for (name, frame, change) in &device.scheduled {
                if name == &take.name {
                    events.push(Event {
                        wrap_only: false,
                        stage,
                        frame: *frame,
                        change: *change,
                    });
                }
            }
        }

        for (stage, device) in doc.stages.iter().filter(|s| !s.bypass).enumerate() {
            for lane in &device.controls {
                // The first pass already received the initial value at preroll.
                // Later passes must not inherit the previous pass's final hold.
                if looping && lane.points.first().is_some_and(|p| p.frame > 0) {
                    events.push(Event {
                        stage,
                        frame: 0,
                        wrap_only: true,
                        change: Change {
                            id: lane.id,
                            normalized: lane.initial,
                        },
                    });
                }

                events.extend(lane.points.iter().map(|p| Event {
                    stage,
                    frame: p.frame,
                    wrap_only: false,
                    change: Change {
                        id: lane.id,
                        normalized: p.value,
                    },
                }));
            }
        }

        Playback::new(chain, controls, events, take.phrase.frames, looping)
    }
}

impl Catalog {
    pub fn load(file: &Path) -> io::Result<Self> {
        let root = file.parent().unwrap_or(Path::new("."));
        let manifest: Manifest = serde_json::from_slice(&fs::read(file)?)?;

        if manifest.performances.is_empty() || manifest.chains.is_empty() {
            return Err(invalid("Need at least one performance and one chain"));
        }

        let mut performances = Vec::new();

        let mut names = HashSet::new();

        for input in manifest.performances {
            if input.name.is_empty() || !names.insert(input.name.clone()) {
                return Err(invalid("Expected distinct performance names"));
            }

            let run = Performance::load(&root.join(input.performance))?;
            let phrase = run.phrase()?;
            let (rate, reference) = read_wav(&run.reference)?;

            if rate != RATE || reference.len() != phrase.frames {
                return Err(invalid("Reference must match MIDI duration at 48 kHz"));
            }

            performances.push(Take {
                name: input.name,
                run,
                phrase,
                reference: reference.into(),
            });
        }

        let mut chains = Vec::new();

        names.clear();

        for rack in manifest.chains {
            if rack.name.is_empty() || !names.insert(rack.name.clone()) {
                return Err(invalid("Expected distinct chain names"));
            }

            if rack.stages.is_empty() {
                return Err(invalid("Empty VST3 chain"));
            }

            let stages = rack
                .stages
                .into_iter()
                .map(|device| Processor::load(root, device, &performances))
                .collect::<io::Result<Vec<_>>>()?;

            chains.push(Pathway {
                name: rack.name,
                stages,
            });
        }

        Ok(Self {
            performances,
            chains,
        })
    }

    pub(crate) fn metadata(&self, saving: bool) -> wire::Catalog {
        let performances = self
            .performances
            .iter()
            .map(|take| wire::Performance {
                name: take.name.clone(),
                frames: take.phrase.frames as u64,
                bpm: take.phrase.bpm,
                ppq: take.run.clip.ppq.into(),
                start_beat: take.run.start_beat,
                notes: take
                    .run
                    .clip
                    .notes
                    .iter()
                    .map(|n| wire::Note {
                        pitch: n.pitch.into(),
                        velocity: n.velocity.into(),
                        start: n.start,
                        duration: n.duration,
                    })
                    .collect(),
            })
            .collect();

        let chains = self
            .chains
            .iter()
            .map(|path| wire::Chain {
                name: path.name.clone(),
                stages: path
                    .stages
                    .iter()
                    .map(|processor| wire::Stage {
                        name: processor.name.clone(),
                        cues: processor.cues.clone(),
                        controls: processor
                            .controls
                            .iter()
                            .map(|c| wire::Control {
                                name: c.name.clone(),
                                value: c.value,
                            })
                            .collect(),
                    })
                    .collect(),
            })
            .collect();

        wire::Catalog {
            saving,
            auditions: Vec::new(),
            rate: RATE,
            performances,
            chains,
        }
    }

    /// Capture each processor's state and compare a second pass in fresh instances.
    pub fn render(&self, performance: usize, chain: usize, output: &Path) -> io::Result<Value> {
        let take = self
            .performances
            .get(performance)
            .ok_or_else(|| invalid("Unknown performance"))?;

        let rack = self
            .chains
            .get(chain)
            .ok_or_else(|| invalid("Unknown chain"))?;

        self.render_document(&rack.defaults(take), output)
    }

    pub(crate) fn resolve(&self, doc: &Automation) -> io::Result<(&Take, &Pathway)> {
        let take = self
            .performances
            .iter()
            .find(|t| t.name == doc.performance)
            .ok_or_else(|| invalid("Unknown take performance"))?;

        let rack = self
            .chains
            .iter()
            .find(|c| c.name == doc.chain)
            .ok_or_else(|| invalid("Unknown take chain"))?;

        doc.validate(&rack.defaults(take))?;

        Ok((take, rack))
    }

    /// Resolve one scriptable lane without silently fitting off-grid values on switches.
    pub fn continuous_lane(
        &self,
        doc: &Automation,
        stage: &str,
        control: &str,
    ) -> io::Result<(usize, usize)> {
        let (_, rack) = self.resolve(doc)?;

        let mut matches = rack
            .stages
            .iter()
            .enumerate()
            .filter(|(_, device)| device.name == stage)
            .flat_map(|(i, device)| {
                device
                    .controls
                    .iter()
                    .enumerate()
                    .filter(|(_, knob)| knob.name == control)
                    .map(move |(j, knob)| (i, j, knob.steps))
            });

        let (i, j, steps) = matches
            .next()
            .ok_or_else(|| invalid("Unknown automation lane"))?;

        if matches.next().is_some() || doc.stages[i].bypass || steps != 0 {
            return Err(invalid(
                "Expected a unique, active, continuous automation lane",
            ));
        }

        Ok((i, j))
    }

    /// Validate a take against the catalog before preparing a fit.
    pub fn reference(&self, doc: &Automation) -> io::Result<Arc<[Stereo]>> {
        let (take, _) = self.resolve(doc)?;

        Ok(take.reference.clone())
    }

    /// One fresh, non-looping render, without exporting snapshots or touching disk.
    pub fn samples(&self, doc: &Automation) -> io::Result<Vec<Stereo>> {
        let (audio, _, _) = self.pass(doc)?;

        Ok(audio)
    }

    fn pass(&self, doc: &Automation) -> io::Result<(Vec<Stereo>, usize, Vec<Event>)> {
        let (take, rack) = self.resolve(doc)?;
        let mut source = rack.open(take, doc, false)?;
        let latency = source.chain.latency();
        let mut audio = Vec::with_capacity(take.phrase.frames);

        while let Some(block) = source.next_block()? {
            audio.extend(block);
        }

        if audio.len() != take.phrase.frames {
            return Err(invalid("Incomplete chain render"));
        }

        Ok((audio, latency, source.events))
    }

    pub fn render_document(&self, doc: &Automation, output: &Path) -> io::Result<Value> {
        let (take, rack) = self.resolve(doc)?;
        let (audio, latency, events) = self.pass(doc)?;
        let peak = music_audio::peak(&audio)?;

        // Some processors serialize the last automated value. Snapshot the
        // configured patch after silent preroll, before any timed points.
        let snapshots = rack.open(take, doc, false)?.chain.initial_snapshots()?;

        let active = rack
            .stages
            .iter()
            .zip(&doc.stages)
            .enumerate()
            .filter(|(_, (_, stage))| !stage.bypass)
            .map(|(index, (device, _))| (index, device))
            .collect::<Vec<_>>();

        if snapshots.len() != active.len() {
            return Err(invalid("Incomplete chain render or state"));
        }

        let stages = active
            .iter()
            .zip(&snapshots)
            .map(|((_, device), bytes)| Stage {
                bundle: &device.bundle,
                preset: Some(bytes),
                changes: &[],
            })
            .collect::<Vec<_>>();

        let mut replay = Playback::new(
            Chain::open(&take.phrase, &stages)?,
            Vec::new(),
            events,
            take.phrase.frames,
            false,
        )?;
        let mut recalled = Vec::with_capacity(audio.len());

        while let Some(block) = replay.next_block()? {
            recalled.extend(block);
        }

        let (peak_delta, rms_delta) = music_audio::difference(&audio, &recalled)?;

        let report = json!({
            "performance":take.name, "chain":rack, "frames":audio.len(), "latency_frames":latency,
            "automation_points": doc.count(),
            "peak":peak, "recall_peak_delta":peak_delta, "recall_rms_delta":rms_delta,
        });

        fs::create_dir(output)?;
        write_stereo_f32(&output.join("chain.wav"), RATE, &audio)?;

        fs::write(
            output.join("automation.json"),
            serde_json::to_vec_pretty(doc)?,
        )?;

        for ((i, _), bytes) in active.iter().zip(&snapshots) {
            fs::write(output.join(format!("stage-{i}.vstpreset")), bytes)?;
        }

        fs::write(
            output.join("report.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;

        Ok(report)
    }
}
