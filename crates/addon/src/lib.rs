//! Node-API adapter for MIDI decoding and asynchronous Max capture.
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
        let reference = self.workspace.join("local/archie/operator-224807.wav");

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
    pub pitch: u32,
    pub velocity: u32,
    pub start_time: f64,
    pub duration: f64,
}

#[napi(object)]
pub struct LiveClip {
    pub duration: f64,
    pub notes: Vec<LiveNote>,
}

#[napi]
pub fn decode_clip(bytes: Buffer) -> napi::Result<LiveClip> {
    let clip = music_clip::decode(&bytes).map_err(napi::Error::from_reason)?;
    let beats = |ticks: u32| f64::from(ticks) / f64::from(clip.ppq);

    Ok(LiveClip {
        duration: beats(clip.length),
        notes: clip
            .notes
            .into_iter()
            .map(|n| LiveNote {
                pitch: n.pitch.into(),
                velocity: n.velocity.into(),
                start_time: beats(n.start),
                duration: beats(n.duration),
            })
            .collect(),
    })
}
