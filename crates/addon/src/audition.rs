//! Translate SDK snapshots to the Rust workflow without retaining SDK handles.
use super::LiveClip;
use music_live::{audition, audition::Source, lab};
use napi_derive::napi;
use std::path::Path;

#[napi]
pub fn load_pulse(local: String) -> napi::Result<LiveClip> {
    let source = lab::pulse(Path::new(&local))
        .map_err(|error| napi::Error::from_reason(error.to_string()))?;

    Ok(LiveClip { source })
}

#[napi(object)]
pub struct TrackState {
    pub name: String,
    pub muted: bool,
    pub solo: bool,
}

#[napi(object)]
pub struct MuteEdit {
    pub index: u32,
    pub expected: bool,
    pub muted: bool,
}

#[napi(object)]
pub struct AuditionPlan {
    pub patch: u32,
    pub reference: u32,
    pub group: u32,
    pub clip: String,
    pub device: String,
    pub start: f64,
    pub active: String,
    pub edits: Vec<MuteEdit>,
}

#[napi]
pub fn serum_plan(tracks: Vec<TrackState>, action: String) -> napi::Result<AuditionPlan> {
    let target = match action.as_str() {
        "serum-list" => None,
        "serum-patch" => Some(Source::Patch),
        "serum-reference" => Some(Source::Reference),
        _ => return Err(napi::Error::from_reason("Unknown Serum audition action")),
    };

    let tracks: Vec<_> = tracks
        .into_iter()
        .map(|track| audition::Track {
            name: track.name,
            muted: track.muted,
            solo: track.solo,
        })
        .collect();

    let plan = audition::plan(&tracks, target).map_err(napi::Error::from_reason)?;

    Ok(AuditionPlan {
        patch: plan.patch as u32,
        reference: plan.reference as u32,
        group: plan.group as u32,
        clip: audition::CLIP.into(),
        device: audition::DEVICE.into(),
        start: lab::START,
        active: match plan.active_after {
            Source::Patch => "patch",
            Source::Reference => "reference",
        }
        .into(),
        edits: plan
            .edits
            .into_iter()
            .map(|edit| MuteEdit {
                index: edit.index as u32,
                expected: edit.expected,
                muted: edit.muted,
            })
            .collect(),
    })
}
