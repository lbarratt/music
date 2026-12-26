//! Offline scoring and Archie workflow composition.
//! The stage-specific workflows keep the saved inputs for reproducibility.
mod analysis;
mod articulation;
mod envelopes;
mod layers;
mod waves;

pub use analysis::{pitch, pitch_performance, score, score_performance, score_take};
pub use articulation::{phrase, pluck, sub};
pub use envelopes::{curves, shape};
pub use layers::{discover, layers};
pub use waves::waves;

use music_performance::RATE;
use std::{io, path::Path};

fn mono(path: &Path) -> io::Result<Vec<f32>> {
    Ok(music_audio::mono(&music_audio::read_stereo(path, RATE)?))
}

fn write_mono_pair(path: &Path, samples: &[f32]) -> io::Result<()> {
    music_audio::write_dual_mono_i24(path, RATE, samples)
}
