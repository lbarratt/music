//! Offline commands. No SDK, host environment or project defaults.
use clap::{Args, Subcommand};
use music_live_set::{Device, LiveSet};
use music_vst3::State;
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Args)]
pub struct Selection {
    /// Exact Live track name.
    #[arg(long)]
    track: Option<String>,

    /// Exact plug-in name (for example "Serum 2").
    #[arg(long)]
    plugin: Option<String>,

    /// Zero-based VST3 instance number from set list.
    #[arg(long)]
    index: Option<usize>,
}

impl Selection {
    fn resolve(&self, set: &LiveSet) -> io::Result<usize> {
        set.select(self.track.as_deref(), self.plugin.as_deref(), self.index)
    }
}

#[derive(Subcommand)]
pub enum Set {
    /// List VST3 instances and class IDs in an existing .als file.
    List {
        /// Existing Live 12 Set.
        input: PathBuf,
    },

    /// Save a minimal .vstpreset from one matching instance.
    Extract {
        /// Existing Live 12 Set.
        input: PathBuf,

        /// New .vstpreset file.
        output: PathBuf,

        #[command(flatten)]
        select: Selection,
    },

    /// Apply a matching .vstpreset to one instance and create a new .als file.
    Replace {
        /// Existing Live 12 Set containing the target plug-in.
        input: PathBuf,

        /// Version 1 .vstpreset for the same plug-in class.
        preset: PathBuf,

        /// Also replace notes in this track's single equal-length Arrangement clip.
        #[arg(long)]
        midi: Option<PathBuf>,

        /// New .als path. Keep it beside the source to retain relative media links.
        output: PathBuf,

        #[command(flatten)]
        select: Selection,
    },
}

fn describe(index: usize, device: &Device) -> Value {
    let state = device.state();

    json!({
        "index": index,
        "track": device.track,
        "plugin": device.plugin,
        "class_id": state.class_id.to_string(),
        "processor_bytes": state.processor.len(),
        "controller_bytes": state.controller.map(<[u8]>::len),
    })
}

fn output_path(root: &Path, path: PathBuf, extension: &str) -> io::Result<PathBuf> {
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case(extension))
    {
        return Err(io::Error::other(format!(
            "Expected a new .{extension} output path"
        )));
    }

    Ok(root.join(path))
}

impl Set {
    pub fn run(self, root: &Path) -> io::Result<Value> {
        match self {
            Self::List { input } => {
                let set = LiveSet::open(root.join(&input))?;

                let devices: Vec<_> = set
                    .devices()
                    .iter()
                    .enumerate()
                    .map(|(i, device)| describe(i, device))
                    .collect();

                Ok(json!({ "input": input, "devices": devices }))
            }

            Self::Extract {
                input,
                output,
                select,
            } => {
                let path = output_path(root, output, "vstpreset")?;
                let set = LiveSet::open(root.join(input))?;
                let index = select.resolve(&set)?;
                let device = &set.devices()[index];
                let bytes = device.state().to_bytes();

                State::parse(&bytes)?;

                let mut staged = NamedTempFile::new_in(path.parent().unwrap_or(root))?;

                staged.write_all(&bytes)?;
                staged.as_file().sync_all()?;
                staged.persist_noclobber(&path).map_err(|e| e.error)?;

                Ok(json!({ "path": path, "device": describe(index, device) }))
            }

            Self::Replace {
                input,
                preset,
                midi,
                output,
                select,
            } => {
                let path = output_path(root, output, "als")?;
                let set = LiveSet::open(root.join(input))?;
                let index = select.resolve(&set)?;
                let bytes = fs::read(root.join(preset))?;
                let edited = set.with_state(index, State::parse(&bytes)?)?;

                let edited = match midi {
                    Some(file) => edited.with_midi(index, &fs::read(root.join(file))?)?,
                    None => edited,
                };

                edited.save_copy(&path)?;

                Ok(json!({ "path": path, "device": describe(index, &edited.devices()[index]) }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires the local Archie lab fixtures. See docs/live-set.md."]
    fn serum_light_round_trip() -> io::Result<()> {
        let local =
            PathBuf::from(std::env::var_os("ARCHIE_TEST_LOCAL").expect("Set ARCHIE_TEST_LOCAL"));
        let assets = local.join("archie/light18");
        let input = assets.join("Init layout.als");
        let preset = assets.join("Archie Light +18.vstpreset");
        let dir = tempfile::tempdir()?;
        let copy = dir.path().join("test.als");
        let recall = dir.path().join("recall.vstpreset");
        let original = fs::read(&input)?;
        let bytes = fs::read(&preset)?;

        let select = || Selection {
            track: Some("Archie Light +18".into()),
            plugin: Some("Serum 2".into()),
            index: None,
        };

        let source = LiveSet::read(&original[..])?;
        let initial = source.devices()[select().resolve(&source)?].state();
        let patch = State::parse(&bytes)?;

        assert_ne!(initial.processor, patch.processor);
        assert_ne!(initial.controller, patch.controller);

        let replace = || {
            Set::Replace {
                input: input.clone(),
                preset: preset.clone(),
                midi: None,
                output: copy.clone(),
                select: select(),
            }
            .run(&local)
        };

        let report = replace()?;

        assert_eq!(
            report["device"]["class_id"],
            "56534558667350736572756D20320000"
        );

        assert_eq!(replace().unwrap_err().kind(), io::ErrorKind::AlreadyExists);

        Set::Extract {
            input: copy,
            output: recall.clone(),
            select: select(),
        }
        .run(&local)?;

        assert_eq!(fs::read(recall)?, bytes);
        assert_eq!(fs::read(input)?, original);

        Ok(())
    }

    #[test]
    #[ignore = "Requires the local Hosts Set and One state. See docs/performances.md."]
    fn one_replacement_preserves_serum() -> io::Result<()> {
        let local =
            PathBuf::from(std::env::var_os("ARCHIE_TEST_LOCAL").expect("Set ARCHIE_TEST_LOCAL"));
        let dir = tempfile::tempdir()?;
        let out = dir.path().join("Recall.als");
        let input = local.join("Archie Lab Project/Archie Light +18 - Hosts.als");
        let template = LiveSet::open(input)?;
        let bytes = fs::read(local.join("archie/light18/one-init/patch.vstpreset"))?;
        let patch = State::parse(&bytes)?;

        let one = template.select(Some("One - Pulse"), Some("One"), None)?;
        let serum = template.select(None, Some("Serum 2"), None)?;
        let old = template.devices()[one].state();

        assert_ne!(old.processor, patch.processor);
        assert_ne!(old.controller, patch.controller);
        assert!(template.with_state(serum, patch).is_err());

        template.with_state(one, patch)?.save_copy(&out)?;

        let copy = LiveSet::open(out)?;

        assert_eq!(copy.devices()[one].state(), patch);
        assert_eq!(
            copy.devices()[serum].state(),
            template.devices()[serum].state()
        );

        Ok(())
    }
}
