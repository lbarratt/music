use clap::Subcommand;
use music_clip::{Clip, decode, encode};
use music_timbre::voicing::{self, Settings};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

#[derive(Subcommand)]
pub enum Midi {
    /// Measure candidate minus reference power around MIDI pitches in two aligned WAVs.
    Compare {
        input: PathBuf,
        reference: PathBuf,
        candidate: PathBuf,
        #[arg(long)]
        bpm: f64,
        /// Maximum analysis window from each note onset, capped at note-off.
        #[arg(long, default_value_t = 168.)]
        window_ms: f64,
        /// Number of partials per pitch, including the fundamental.
        #[arg(long, default_value_t = 1)]
        harmonics: u8,
        /// Additional fixed band in Hz. Repeat for multiple bands.
        #[arg(long = "band", value_name = "CENTRE:HALF_WIDTH", value_parser = band)]
        bands: Vec<(f64, f64)>,
    },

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

fn band(value: &str) -> Result<(f64, f64), &'static str> {
    let (centre, width) = value
        .split_once(':')
        .ok_or("Expected centre:half_width in Hz")?;

    Ok((
        centre.parse().map_err(|_| "Invalid centre frequency")?,
        width.parse().map_err(|_| "Invalid half-width")?,
    ))
}

impl Midi {
    pub fn run(self) -> io::Result<Value> {
        let (path, data, clip) = match self {
            Self::Compare {
                input,
                reference,
                candidate,
                bpm,
                window_ms,
                harmonics,
                bands,
            } => {
                let clip = decode(&fs::read(input)?).map_err(io::Error::other)?;
                let (rate, a) = music_audio::read_wav(&reference)?;
                let (other_rate, b) = music_audio::read_wav(&candidate)?;

                if rate != other_rate {
                    return Err(io::Error::other("WAV sample rates differ"));
                }

                let settings = Settings {
                    bpm,
                    window_ms,
                    harmonics,
                    bands: &bands,
                };

                let windows =
                    voicing::compare(&clip, &a, &b, rate, settings).map_err(io::Error::other)?;

                return Ok(json!({
                    "sample_rate": rate, "ppq": clip.ppq, "bpm": bpm,
                    "window_ms": window_ms, "windows": windows
                }));
            }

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
