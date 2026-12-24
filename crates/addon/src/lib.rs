//! Narrow Node-API adapter. All timing arithmetic stays in ticks until this boundary.
use napi::bindgen_prelude::Buffer;
use napi_derive::napi;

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
