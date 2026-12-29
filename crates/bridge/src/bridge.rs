//! One local audition session. The native producer stays on the macOS main thread.
//! Seeking replays the prefix to preserve instrument and effect history.
use crate::{
    automation::{Automation, Point},
    chains::Catalog,
    playback::Playback,
    rpc,
    wire::{self, reply::Result as Reply, request::Command},
};
use music_audio::Stereo;
use serde_json::{Value, json};
use std::{collections::VecDeque, io, path::Path, sync::Arc};

const PULL: usize = 1024;

enum Source {
    Reference(Arc<[Stereo]>),
    Synth {
        chain: Box<Playback>,
        pending: VecDeque<Stereo>,
    },
}

struct Stream {
    source: Source,
    cursor: usize,
    frames: usize,
    looping: bool,
    recording: Option<Automation>,
    replay: bool,
}

impl Stream {
    fn read(&mut self, count: usize) -> io::Result<Vec<Stereo>> {
        let needed = if self.looping {
            count
        } else {
            count.min(self.frames - self.cursor)
        };

        let audio = match &mut self.source {
            Source::Reference(samples) => samples
                .iter()
                .copied()
                .cycle()
                .skip(self.cursor % self.frames)
                .take(needed)
                .collect(),
            Source::Synth { chain, pending } => {
                while pending.len() < needed {
                    let frames = chain
                        .next_block()?
                        .ok_or_else(|| io::Error::other("Short VST3 stream"))?;

                    pending.extend(frames);
                }

                pending.drain(..needed).collect()
            }
        };

        self.cursor += needed;

        Ok(audio)
    }

    fn seek(&mut self, offset: usize) -> io::Result<()> {
        if offset >= self.frames || offset < self.cursor {
            return Err(io::Error::other("Invalid playback position"));
        }

        if matches!(self.source, Source::Reference(_)) {
            self.cursor = offset;
        }

        while self.cursor < offset {
            self.read((offset - self.cursor).min(PULL))?;
        }

        Ok(())
    }

    fn pull(&mut self) -> io::Result<Vec<u8>> {
        let audio = self.read(PULL)?;

        Ok(audio
            .as_flattened()
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect())
    }
}

struct Player {
    catalog: Catalog,
    auditions: Vec<wire::Audition>,
    takes: Option<std::path::PathBuf>,
    generation: u64,
    active: Option<Stream>,
}

impl Player {
    fn stream(&mut self, session: u64) -> io::Result<&mut Stream> {
        self.active
            .as_mut()
            .filter(|_| session == self.generation)
            .ok_or_else(|| io::Error::other("Playback session expired"))
    }

    fn start(&mut self, start: wire::Start) -> io::Result<Reply> {
        let take = self
            .catalog
            .performances
            .get(start.performance as usize)
            .ok_or_else(|| io::Error::other("Unknown performance"))?;

        let path = self
            .catalog
            .chains
            .get(start.chain as usize)
            .ok_or_else(|| io::Error::other("Unknown VST3 chain"))?;

        let frames = take.phrase.frames;

        if start.offset >= frames as u64 {
            return Err(io::Error::other("Invalid playback position"));
        }

        if start.record
            && (start.looping || start.reference || start.offset != 0 || start.automation.is_some())
        {
            return Err(io::Error::other("Record one instrument pass from zero"));
        }

        let replay = start.automation.is_some();

        if replay && start.reference {
            return Err(io::Error::other("A reference cannot replay automation"));
        }

        let mut recording = None;

        // Retire old instances before opening any of the same bundles.
        self.active = None;

        let (source, latency) = if start.reference {
            (Source::Reference(take.reference.clone()), 0)
        } else {
            let doc = match start.automation {
                Some(doc) => doc,
                None => path.initial(take, &start.bypass, &start.values)?,
            };

            let engine = path.open(take, &doc, start.looping)?;

            if start.record {
                recording = Some(doc);
            }

            let latency = engine.chain.latency();

            (
                Source::Synth {
                    chain: Box::new(engine),
                    pending: VecDeque::new(),
                },
                latency,
            )
        };

        let mut stream = Stream {
            source,
            cursor: 0,
            frames,
            looping: start.looping,
            recording,
            replay,
        };

        stream.seek(start.offset as usize)?;

        self.generation += 1;
        self.active = Some(stream);

        Ok(Reply::Started(wire::Started {
            session: self.generation,
            frames: frames as u64,
            latency: latency as u64,
        }))
    }

    fn request(&mut self, command: Command) -> io::Result<Reply> {
        match command {
            Command::Catalog(_) => {
                let mut metadata = self.catalog.metadata(self.takes.is_some());
                metadata.auditions.clone_from(&self.auditions);

                Ok(Reply::Catalog(metadata))
            }
            Command::Shutdown(_) => Ok(Reply::Shutdown(wire::Empty {})),
            Command::Start(start) => self.start(start),
            Command::Pull(id) => Ok(Reply::Audio(self.stream(id.session)?.pull()?)),

            Command::Automate(edit) => {
                let stream = self.stream(edit.session)?;

                if stream.replay {
                    return Err(io::Error::other(
                        "Switch to manual controls before changing a replay",
                    ));
                }

                if let Some(doc) = &stream.recording {
                    doc.check_capacity()?;
                }

                let Source::Synth { chain, .. } = &mut stream.source else {
                    return Err(io::Error::other("Cannot edit a reference stream"));
                };

                let (frame, value) = chain.automate(
                    edit.stage as usize,
                    edit.control as usize,
                    edit.value,
                    edit.frame,
                )?;

                if let Some(doc) = &mut stream.recording {
                    doc.record(
                        edit.stage as usize,
                        edit.control as usize,
                        Point { frame, value },
                    );
                }

                Ok(Reply::Applied(wire::Applied { frame, value }))
            }

            Command::Stop(id) => {
                let recording = if id.session == self.generation {
                    self.active.take().and_then(|stream| stream.recording)
                } else {
                    None
                };

                Ok(Reply::Stopped(wire::Stopped { recording }))
            }

            Command::Save(doc) => {
                let path = self
                    .takes
                    .as_deref()
                    .ok_or_else(|| io::Error::other("Start with --takes to enable saving"))?;
                self.catalog.resolve(&doc)?;
                let name = doc.save_new(path)?;

                Ok(Reply::Saved(wire::Saved { name }))
            }
        }
    }
}

fn rms(audio: &[Stereo]) -> io::Result<f64> {
    music_audio::peak(audio)?;

    let power = audio
        .as_flattened()
        .iter()
        .map(|&x| f64::from(x).powi(2))
        .sum::<f64>();

    Ok((power / audio.as_flattened().len() as f64).sqrt())
}

/// The CLI supplies trusted paths. Only names, documents and trims cross the socket.
fn auditions(
    catalog: &Catalog,
    paths: &[(String, std::path::PathBuf)],
) -> io::Result<Vec<wire::Audition>> {
    let mut results = Vec::<wire::Audition>::new();

    if paths.len() > 18 {
        return Err(io::Error::other("Use at most eighteen auditions"));
    }

    for (name, path) in paths {
        let automation = Automation::read(path)?;

        if results.iter().any(|item| item.name == *name) {
            return Err(io::Error::other("Use distinct audition names"));
        }

        if let Some(first) = results.first() {
            let (baseline, _) = catalog.resolve(&first.automation)?;
            let (candidate, _) = catalog.resolve(&automation)?;

            if !baseline.aligned_with(candidate) {
                return Err(io::Error::other(
                    "Auditions must share the Arrangement start, tempo, duration and reference audio",
                ));
            }
        }

        let gain = rms(&catalog.samples(&automation)?)?;

        results.push(wire::Audition {
            name: name.clone(),
            automation,
            gain,
            reference_gain: 1.0,
        });
    }

    if let Some(first) = results.first() {
        let reference = rms(&catalog.reference(&first.automation)?)?;
        let quietest = results
            .iter()
            .map(|item| item.gain)
            .fold(reference, f64::min);

        for item in &mut results {
            item.gain = quietest / item.gain;
            item.reference_gain = quietest / reference;
        }
    }

    Ok(results)
}

pub fn serve(
    manifest: &Path,
    takes: Option<&Path>,
    paths: &[(String, std::path::PathBuf)],
) -> io::Result<Value> {
    if let Some(path) = takes {
        std::fs::create_dir_all(path)?;
    }

    let catalog = Catalog::load(manifest)?;
    let auditions = auditions(&catalog, paths)?;

    let mut player = Player {
        catalog,
        auditions,
        takes: takes.map(Path::to_owned),
        generation: 0,
        active: None,
    };

    let html = include_str!("bridge.html")
        .replace("/* MIDI_ROLL */", include_str!("roll.mjs"))
        .replace("/* LANE_EDITOR */", include_str!("lanes.mjs"))
        .replace("/* CONNECT_CLIENT */", include_str!(env!("PLAYER_CLIENT")));

    rpc::serve(&html, |body| player.request(body))?;

    Ok(json!({"closed":true}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_seek_last_packet_and_end_of_stream() {
        let mut stream = Stream {
            source: Source::Reference(vec![[1., -0.5]; PULL + 2].into()),
            cursor: 0,
            frames: PULL + 2,
            looping: false,
            replay: false,
            recording: None,
        };

        stream.seek(1).unwrap();
        assert_eq!(stream.pull().unwrap().len(), PULL * 8);

        assert_eq!(
            stream.pull().unwrap(),
            [1f32.to_le_bytes(), (-0.5f32).to_le_bytes()].concat()
        );

        assert!(stream.pull().unwrap().is_empty());
        assert!(stream.seek(0).is_err());
    }

    #[test]
    fn stale_stop_cannot_cancel_a_new_session() {
        let mut player = Player {
            catalog: Catalog {
                performances: Vec::new(),
                chains: Vec::new(),
            },
            generation: 2,
            takes: None,
            auditions: Vec::new(),
            active: Some(Stream {
                source: Source::Reference(vec![[1., 0.]].into()),
                cursor: 0,
                frames: 1,
                looping: false,
                replay: false,
                recording: None,
            }),
        };

        let old = wire::Session { session: 1 };
        let current = wire::Session { session: 2 };

        player.request(Command::Stop(old.clone())).unwrap();
        assert!(player.request(Command::Pull(old)).is_err());
        assert!(player.request(Command::Pull(current)).is_ok());
    }

    #[test]
    fn reference_wraps_within_packets() {
        let mut stream = Stream {
            source: Source::Reference(vec![[1., 0.], [2., 0.], [3., 0.]].into()),
            cursor: 2,
            frames: 3,
            looping: true,
            replay: false,
            recording: None,
        };

        assert_eq!(
            stream.read(5).unwrap(),
            [[3., 0.], [1., 0.], [2., 0.], [3., 0.], [1., 0.]]
        );
        assert_eq!(stream.read(1).unwrap(), [[2., 0.]]);
    }
}
