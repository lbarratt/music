//! Node-API adapters for clips, parameter sweeps and asynchronous Max capture.
pub mod audition;

use music_clip::beats::BeatNote;
use music_live::lab;
use music_timbre::search;
use napi::bindgen_prelude::{AsyncTask, Buffer};
use napi_derive::napi;
use std::path::PathBuf;

pub struct Capture {
    workspace: PathBuf,
    score: bool,
}

// Waiting for Max and comparing the take must leave the SDK event loop free.
impl napi::Task for Capture {
    type Output = String;
    type JsValue = String;

    fn compute(&mut self) -> napi::Result<String> {
        let reference = self.workspace.join("local/archie").join(lab::BASELINE);

        music_live::capture::record(&self.workspace, &reference)
            .and_then(|take| {
                if self.score {
                    music_live::timbre::score_take(&self.workspace, take)
                } else {
                    Ok(take)
                }
            })
            .map(|report| report.to_string())
            .map_err(|error| napi::Error::from_reason(error.to_string()))
    }

    fn resolve(&mut self, _: napi::Env, report: String) -> napi::Result<String> {
        Ok(report)
    }
}

#[napi]
pub fn capture_operator(workspace: String, score: Option<bool>) -> AsyncTask<Capture> {
    AsyncTask::new(Capture {
        workspace: workspace.into(),
        score: score.unwrap_or(false),
    })
}

#[napi(object)]
pub struct LiveNote {
    // Keep JS numbers intact until validation. N-API integer conversion truncates.
    pub pitch: f64,
    pub velocity: f64,
    pub start_time: f64,
    pub duration: f64,
    pub muted: Option<bool>,
}

fn read_note(note: LiveNote) -> napi::Result<BeatNote> {
    let midi = |value: f64| {
        if !(0.0..=127.0).contains(&value) || value.fract() != 0.0 {
            return Err(napi::Error::from_reason("Invalid MIDI pitch or velocity"));
        }

        Ok(value as u8)
    };

    Ok(BeatNote {
        pitch: midi(note.pitch)?,
        velocity: midi(note.velocity)?,
        start: note.start_time,
        duration: note.duration,
        muted: note.muted.unwrap_or(false),
    })
}

#[napi(object)]
pub struct Verification {
    pub notes: u32,
    pub first: f64,
    pub max_error_ticks: f64,
}

#[napi(object)]
pub struct ClipData {
    pub duration: f64,
    pub notes: Vec<LiveNote>,
}

/// Retain the immutable decoded source so readback checks never compare
/// against a JS array that was passed to the SDK for editing.
#[napi]
pub struct LiveClip {
    source: music_clip::Clip,
}

#[napi]
impl LiveClip {
    #[napi(getter)]
    pub fn ppq(&self) -> u32 {
        self.source.ppq.into()
    }

    #[napi(getter)]
    pub fn duration(&self) -> f64 {
        self.source.duration_beats()
    }

    #[napi(getter)]
    pub fn notes(&self) -> Vec<LiveNote> {
        self.source
            .beat_notes()
            .map(|n| LiveNote {
                pitch: n.pitch.into(),
                velocity: n.velocity.into(),
                start_time: n.start,
                duration: n.duration,
                muted: None,
            })
            .collect()
    }

    // Preserve the existing JSON export format for offline scripts.
    #[napi(js_name = "toJSON")]
    pub fn to_json(&self) -> ClipData {
        ClipData {
            duration: self.duration(),
            notes: self.notes(),
        }
    }

    #[napi]
    pub fn verify_notes(&self, notes: Vec<LiveNote>) -> napi::Result<Verification> {
        let notes = notes
            .into_iter()
            .map(read_note)
            .collect::<napi::Result<_>>()?;

        let result = self
            .source
            .verify_notes(notes)
            .map_err(napi::Error::from_reason)?;

        Ok(Verification {
            notes: result.notes as u32,
            first: result.first,
            max_error_ticks: result.max_error_ticks,
        })
    }
}

#[napi]
pub fn decode_clip(bytes: Buffer) -> napi::Result<LiveClip> {
    let source = music_clip::decode(&bytes).map_err(napi::Error::from_reason)?;

    Ok(LiveClip { source })
}

#[napi(object)]
pub struct Observation {
    pub value: f64,
    pub loss: f64,
}

#[napi(object)]
pub struct Refinement {
    pub best: u32,
    pub targets: Vec<f64>,
}

#[napi]
pub fn refine(trials: Vec<Observation>) -> napi::Result<Refinement> {
    let trials: Vec<_> = trials
        .into_iter()
        .map(|trial| search::Observation {
            value: trial.value,
            loss: trial.loss,
        })
        .collect();

    let result = search::refine(&trials).map_err(napi::Error::from_reason)?;

    Ok(Refinement {
        best: result.best as u32,
        targets: result.targets,
    })
}

#[napi]
pub fn load_candidate(local: String) -> napi::Result<LiveClip> {
    let source = lab::placement(std::path::Path::new(&local))
        .map_err(|e| napi::Error::from_reason(e.to_string()))?;

    Ok(LiveClip { source })
}

#[napi(object)]
pub struct LabSettings {
    pub bpm: u32,
    pub waveforms: Vec<String>,
    pub wave_release: f64,
}

#[napi]
pub fn lab_settings() -> LabSettings {
    LabSettings {
        bpm: lab::BPM,
        waveforms: lab::WAVEFORMS.map(String::from).into(),
        wave_release: lab::WAVE_RELEASE,
    }
}
