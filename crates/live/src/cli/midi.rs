use clap::Subcommand;
use music_clip::{Clip, decode, encode};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

#[derive(Subcommand)]
pub enum Midi {
    /// Write a new format 0 MIDI file from a JSON clip in ticks.
    Encode {
        input: PathBuf,
        output: PathBuf,
        #[arg(long)]
        bpm: f64,
    },

    /// Write notes, PPQ and length in ticks to a new JSON file. Tempo is external.
    Decode { input: PathBuf, output: PathBuf },

    /// Split sustained MIDI notes at a JSON array of ascending absolute ticks.
    Retrigger {
        input: PathBuf,
        cuts: PathBuf,
        output: PathBuf,
        #[arg(long)]
        bpm: f64,
    },
}

impl Midi {
    pub fn run(self) -> io::Result<Value> {
        let (path, data, clip) = match self {
            Self::Encode { input, output, bpm } => {
                let clip: Clip = serde_json::from_slice(&fs::read(input)?)?;
                let bytes = encode(&clip, bpm).map_err(io::Error::other)?;

                (output, bytes, clip)
            }

            Self::Retrigger {
                input,
                cuts,
                output,
                bpm,
            } => {
                let source = decode(&fs::read(input)?).map_err(io::Error::other)?;
                let ticks: Vec<u32> = serde_json::from_slice(&fs::read(cuts)?)?;
                let clip = source.retrigger(&ticks).map_err(io::Error::other)?;
                let bytes = encode(&clip, bpm).map_err(io::Error::other)?;

                (output, bytes, clip)
            }

            Self::Decode { input, output } => {
                let clip = decode(&fs::read(input)?).map_err(io::Error::other)?;

                (output, serde_json::to_vec_pretty(&clip)?, clip)
            }
        };

        fs::File::create_new(&path)?.write_all(&data)?;

        Ok(json!({
            "path": path, "notes": clip.notes.len(), "ppq": clip.ppq, "beats": clip.duration_beats()
        }))
    }
}
