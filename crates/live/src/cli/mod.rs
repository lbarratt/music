pub mod midi;
pub mod set;

use clap::{Subcommand, ValueEnum};
use music_live::{Action, capture, comparison};
use music_performance::Performance;
use serde_json::Value;
use std::{
    io,
    path::{Path, PathBuf},
};

#[derive(Subcommand)]
pub enum Live {
    /// List Archie Lab tracks via the Extensions SDK.
    Inspect,

    /// Inspect Serum 2's SDK parameters on the checked Light +18 audition Set.
    SerumList,

    /// Select the Serum bass in the checked audition Set.
    SerumPatch,

    /// Select the reference bass in the checked audition Set.
    SerumReference,

    /// Check the candidate MIDI against Live.
    Verify,

    /// Place the muted candidate if absent, then verify.
    Place,

    /// Verify a performance on a named lab track. Use --place to create it muted if absent.
    Clip {
        performance: PathBuf,
        #[arg(long)]
        track: String,
        #[arg(long)]
        place: bool,
    },

    /// Render an existing audio track from 66.3.1 to 74.4.1 via the SDK.
    Render { target: Target },
}

#[derive(Clone, ValueEnum)]
pub enum Target {
    Bass,
    Bounce,
}

impl Live {
    pub fn run(self, workspace: &Path, live: &Path) -> io::Result<Value> {
        let action = match self {
            Self::Clip {
                performance,
                track,
                place,
            } => {
                return music_live::run_clip(workspace, live, &performance, &track, place);
            }

            Self::Inspect => Action::Inspect,
            Self::SerumList => Action::SerumList,
            Self::SerumPatch => Action::SerumPatch,
            Self::SerumReference => Action::SerumReference,
            Self::Verify => Action::Verify,
            Self::Place => Action::Place,

            Self::Render { target } => match target {
                Target::Bass => Action::RenderBass,
                Target::Bounce => Action::RenderBounce,
            },
        };

        music_live::run(workspace, live, action)
    }
}

#[derive(Subcommand)]
pub enum Max {
    /// Build the Max audio effect for this checkout.
    Device,

    /// Check the Max device and transport without starting playback.
    Status,

    /// Record Operator in the muted capture Set and compare the aligned take.
    Capture {
        /// Offline Operator WAV, defaults to the lab's native float bounce.
        #[arg(long)]
        reference: Option<PathBuf>,
    },

    /// Compare a recorded take with a bounce without touching Live.
    Compare {
        raw: PathBuf,

        /// Offline Operator WAV, defaults to the lab's native float bounce.
        #[arg(long)]
        reference: Option<PathBuf>,
    },
}

impl Max {
    pub fn run(self, workspace: &Path, live: &Path) -> io::Result<Value> {
        let baseline = || {
            workspace
                .join("local/archie")
                .join(music_live::lab::BASELINE)
        };

        match self {
            Self::Device => capture::device(workspace, live),
            Self::Status => capture::status(workspace),

            Self::Capture { reference } => {
                capture::record(workspace, &reference.unwrap_or_else(baseline))
            }

            Self::Compare { raw, reference } => {
                comparison::compare(&raw, &reference.unwrap_or_else(baseline), None)
            }
        }
    }
}

fn parse_edit(input: &str) -> Result<(String, f64), String> {
    let (selector, value) = input
        .rsplit_once('=')
        .ok_or("expected NAME_OR_ID=NORMALIZED")?;

    if selector.trim().is_empty() {
        return Err("missing VST3 parameter name or ID".into());
    }

    let value = value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| (0.0..=1.0).contains(v))
        .ok_or("expected a normalized value between 0 and 1")?;

    Ok((selector.trim().into(), value))
}

fn audition_file(input: &str) -> Result<(String, PathBuf), String> {
    let (name, file) = input.split_once('=').ok_or("Expected NAME=PATH")?;

    if name.trim().is_empty() || file.is_empty() {
        return Err("Expected a nonempty audition name and path".into());
    }

    Ok((name.trim().into(), PathBuf::from(file)))
}

#[derive(Subcommand)]
pub enum Synth {
    /// Serve a local browser player for the performances and chains in a trusted manifest.
    Bridge {
        manifest: PathBuf,

        /// Allow new numbered automation files in this directory.
        #[arg(long)]
        takes: Option<PathBuf>,

        /// Preload named takes for RMS-matched comparison across chains and aligned MIDI performances.
        #[arg(long, value_name = "NAME=PATH", value_parser = audition_file)]
        audition: Vec<(String, PathBuf)>,
    },

    /// Render a trusted serial VST3 chain, snapshot each stage and verify recall.
    Chain {
        manifest: PathBuf,
        output: PathBuf,

        /// Replay a saved take using its named chain and performance.
        #[arg(long, conflicts_with_all=["performance","chain"])]
        automation: Option<PathBuf>,

        /// Zero-based performance index.
        #[arg(long, default_value_t = 0)]
        performance: usize,

        /// Zero-based chain index.
        #[arg(long, default_value_t = 0)]
        chain: usize,
    },

    /// Export a Serum 2.1.5 VST3 snapshot to a new native .SerumPreset file.
    ExportSerum {
        source: PathBuf,

        /// The filename without its extension becomes the displayed preset name.
        output: PathBuf,
    },

    /// Fit one recorded control lane to its performance reference.
    OptimiseAutomation {
        manifest: PathBuf,
        take: PathBuf,
        config: PathBuf,

        /// New directory for editable takes, WAVs and search results.
        output: PathBuf,
    },

    /// Fit VST3 parameters to a reference with a bounded, reproducible search.
    Optimise {
        performance: PathBuf,

        /// JSON search bounds, score weights and evaluation budget.
        config: PathBuf,

        /// New directory for trials, WAVs, VST3 presets and recall checks.
        output: PathBuf,

        /// Override the configured base preset.
        #[arg(long)]
        load: Option<PathBuf>,
    },

    /// List the loaded VST3 controller's parameter IDs, flags and current values.
    Parameters {
        performance: PathBuf,

        /// Override the configured preset.
        #[arg(long)]
        load: Option<PathBuf>,

        /// Search titles, short titles and decimal IDs.
        #[arg(long)]
        filter: Option<String>,

        /// Write the inventory to a new JSON file.
        #[arg(long)]
        output: Option<PathBuf>,
    },

    /// Probe each eligible control in isolation and measure recall and audio changes.
    Probe {
        performance: PathBuf,

        /// New directory for the measurements. No trial audio is written.
        output: PathBuf,

        #[arg(long)]
        load: Option<PathBuf>,

        /// Limit the probe to matching names or one numeric ID.
        #[arg(long)]
        filter: Option<String>,
    },

    /// Render a trusted VST3 performance and check recall in a fresh instance.
    Render {
        /// JSON file with MIDI, tempo, instrument and optional preset.
        performance: PathBuf,

        /// New directory for the WAV, state snapshot and report.
        output: PathBuf,

        /// Override the configured preset with another .vstpreset.
        #[arg(long)]
        load: Option<PathBuf>,

        /// Set a base value in [0, 1] by full title or decimal VST3 ID. Repeat per control.
        #[arg(long = "set", value_name = "NAME_OR_ID=NORMALIZED", value_parser = parse_edit)]
        edits: Vec<(String, f64)>,
    },

    /// Render explicit presets into mono PCM for experiment discover or layers.
    Batch {
        performance: PathBuf,
        output: PathBuf,

        /// Step one VST3 parameter ID from 0 to 1 on a repeated MIDI probe.
        #[arg(long)]
        scan: Option<u32>,

        #[arg(long, requires = "scan", default_value_t = 256)]
        steps: usize,

        /// Zero-based note-on index in the performance.
        #[arg(long, requires = "scan", default_value_t = 0)]
        note_index: usize,

        #[arg(long, requires = "scan", default_value_t = 9)]
        gate_blocks: usize,

        /// Allow this many blocks for the control to settle before every note.
        #[arg(long, requires = "scan", default_value_t = 3)]
        rest_blocks: usize,

        #[arg(required = true)]
        presets: Vec<PathBuf>,
    },

    /// Place each discovery voice on Serum oscillator B and export paired and solo VST3 states.
    LayerBank {
        base: PathBuf,
        output: PathBuf,

        #[arg(required = true)]
        donors: Vec<PathBuf>,
    },

    /// Build factory table variants of a Serum 2 VST3 preset.
    Bank {
        template: PathBuf,
        output: PathBuf,

        /// Preserve the patch and vary this oscillator. Omit for the fixed-phase init A bank.
        #[arg(long, value_parser = ["A", "B", "C"])]
        oscillator: Option<String>,

        /// Evenly spaced positions, including endpoints (2–256, default 9).
        #[arg(long, requires = "oscillator", value_parser = clap::value_parser!(u16).range(2..=256))]
        steps: Option<u16>,
    },

    /// List installed Serum 2 factory tables by relative path.
    Tables {
        /// JSON performance for verification. Uses the original Operator timing by default.
        #[arg(long, requires = "verify")]
        performance: Option<PathBuf>,

        /// Render every table on A, check its path and repeat from a saved state.
        #[arg(long)]
        verify: bool,
    },

    /// Render and save an offline Serum 2 patch with optional A/B/C overrides.
    Patch {
        /// JSON performance and optional preset. An explicit --load takes priority.
        #[arg(long)]
        performance: Option<PathBuf>,

        /// New directory for the AU and VST3 presets, WAV and report.
        output: PathBuf,

        /// Start with a trusted .aupreset or .vstpreset saved by this command.
        #[arg(long)]
        load: Option<PathBuf>,

        /// Select and enable an oscillator with fixed phase, e.g. --table "A=Analog/Acid.wav".
        #[arg(long)]
        table: Vec<String>,

        /// Normalised wavetable position, e.g. --position A=0.5.
        #[arg(long)]
        position: Vec<String>,

        /// Normalised oscillator level, e.g. --level B=0.25.
        #[arg(long)]
        level: Vec<String>,
    },

    /// Bounce the saved MIDI offline across Serum 2's initial oscillator A wavetable.
    Serum {
        /// JSON performance for the initial oscillator sweep (MIDI and tempo only).
        #[arg(long)]
        performance: Option<PathBuf>,

        /// New output directory for the timing report and 48 kHz stereo WAVs.
        output: PathBuf,

        /// Evenly spaced wavetable positions, including both endpoints.
        #[arg(long, default_value_t = 9, value_parser = clap::value_parser!(u16).range(2..=256))]
        steps: u16,

        /// Measure the render loop without writing WAVs.
        #[arg(long)]
        measure_only: bool,
    },
}

impl Synth {
    pub fn run(self, workspace: &Path) -> io::Result<Value> {
        let inputs = |path: Option<PathBuf>| {
            let file = path.unwrap_or_else(|| "performances/operator.json".into());

            Performance::load(&workspace.join(file))
        };

        match self {
            Self::Bridge {
                manifest,
                takes,
                audition,
            } => music_bridge::serve(&manifest, takes.as_deref(), &audition),

            Self::Chain {
                manifest,
                output,
                performance,
                chain,
                automation,
            } => {
                let catalog = music_bridge::chains::Catalog::load(&manifest)?;

                if let Some(file) = automation {
                    let doc = music_bridge::automation::Automation::read(&file)?;

                    return catalog.render_document(&doc, &output);
                }

                catalog.render(performance, chain, &output)
            }

            Self::ExportSerum { source, output } => {
                music_live::serum::export(&workspace.join(source), &workspace.join(output))
            }

            Self::OptimiseAutomation {
                manifest,
                take,
                config,
                output,
            } => {
                let catalog = music_bridge::chains::Catalog::load(&workspace.join(manifest))?;
                let seed = music_bridge::automation::Automation::read(&workspace.join(take))?;
                let settings = serde_json::from_slice(&std::fs::read(workspace.join(config))?)?;

                music_live::automation_fit::run(&catalog, &seed, &settings, &workspace.join(output))
            }

            Self::Optimise {
                performance,
                config,
                output,
                load,
            } => {
                let run = inputs(Some(performance))?;
                let source = load.map(|path| workspace.join(path));

                music_live::optimise::run(
                    &run,
                    &workspace.join(config),
                    source.as_deref(),
                    &workspace.join(output),
                )
            }

            Self::Probe {
                performance,
                output,
                load,
                filter,
            } => {
                let run = inputs(Some(performance))?;
                let source = load.map(|path| workspace.join(path));

                music_live::probe::run(
                    &run,
                    source.as_deref(),
                    filter.as_deref(),
                    &workspace.join(output),
                )
            }

            Self::Parameters {
                performance,
                load,
                filter,
                output,
            } => {
                let run = inputs(Some(performance))?;
                let source = load.map(|path| workspace.join(path));
                let out = output.map(|path| workspace.join(path));

                music_live::render::parameters(
                    &run,
                    source.as_deref(),
                    filter.as_deref(),
                    out.as_deref(),
                )
            }

            Self::Render {
                performance,
                output,
                load,
                edits,
            } => {
                let run = inputs(Some(performance))?;
                let source = load.map(|path| workspace.join(path));

                music_live::render::vst3(&run, source.as_deref(), &workspace.join(output), &edits)
            }

            Self::Batch {
                performance,
                output,
                presets,
                scan,
                steps,
                note_index,
                gate_blocks,
                rest_blocks,
            } => {
                let run = inputs(Some(performance))?;
                let files: Vec<_> = presets.iter().map(|path| workspace.join(path)).collect();

                let scan = scan.map(|parameter| music_live::render::Scan {
                    parameter,
                    steps,
                    note_index,
                    gate_blocks,
                    rest_blocks,
                });

                music_live::render::render_batch(&run, &files, &workspace.join(output), scan)
            }

            Self::LayerBank {
                base,
                output,
                donors,
            } => music_live::serum::layer_bank(workspace, &base, &output, &donors),

            Self::Bank {
                template,
                output,
                oscillator,
                steps,
            } => music_live::serum::bank(
                &workspace.join(template),
                &workspace.join(output),
                oscillator.map(|v| v.as_bytes()[0] - b'A'),
                steps.unwrap_or(9),
            ),

            Self::Tables {
                verify,
                performance,
            } => {
                let run = verify.then(|| inputs(performance)).transpose()?;

                music_live::serum::tables(run.as_ref())
            }

            Self::Patch {
                performance,
                output,
                load,
                table,
                position,
                level,
            } => {
                let run = inputs(performance)?;
                let source = load
                    .map(|p| workspace.join(p))
                    .or_else(|| run.preset.clone());

                music_live::serum::patch(
                    &run,
                    &workspace.join(output),
                    source.as_deref(),
                    &table,
                    &position,
                    &level,
                )
            }

            Self::Serum {
                performance,
                output,
                steps,
                measure_only,
            } => music_live::serum::sweep(
                &inputs(performance)?,
                &workspace.join(output),
                steps,
                !measure_only,
            ),
        }
    }
}

#[derive(Subcommand)]
pub enum Experiment {
    /// Compare stereo chord attacks and mono fold-down at MIDI onsets.
    Attacks {
        performance: PathBuf,

        /// Split at this beat, with equal-length fit and validation regions.
        #[arg(long)]
        repeat_beats: f64,

        /// Render VST3 snapshots in memory with the configured instrument instead of reading WAVs.
        #[arg(long)]
        presets: bool,

        #[arg(required = true)]
        patches: Vec<PathBuf>,
    },

    /// Fit a parallel upper voice over WarmDull and Loquelic from VST3 B renders.
    Layers {
        input: PathBuf,
        output: PathBuf,

        /// Aligned performance matching the archived base notes.
        #[arg(long, default_value = "performances/discovery.json")]
        performance: PathBuf,
    },

    /// Replay frozen A on 48 kHz mono float VST3 captures. Supply take IDs to export WAVs.
    Discover {
        input: PathBuf,
        output: PathBuf,
        ids: Vec<String>,

        /// Aligned performance matching the frozen A treatment.
        #[arg(long, default_value = "performances/discovery.json")]
        performance: PathBuf,
    },

    /// Score aligned 48 kHz stereo patches against the Archie stem (offline).
    Timbre {
        /// JSON performance with an aligned reference. Requires at least one patch WAV.
        #[arg(long, conflicts_with = "reference", requires = "patches")]
        performance: Option<PathBuf>,

        /// Aligned WAVs, defaulting to the Sine and Saw 3 test captures.
        patches: Vec<PathBuf>,

        /// Override the original lab reference. Align to 66.3.1.
        #[arg(long)]
        reference: Option<PathBuf>,
    },

    /// Fit eighth-note effects to the saved B capture offline in a new folder.
    Shape {
        output: PathBuf,

        /// Fit to both halves for audition, leaving no held-out notes.
        #[arg(long)]
        whole_phrase: bool,
    },

    /// Learn periodic gain and cutoff curves from the corresponding saved C fit.
    Curves {
        output: PathBuf,

        /// Use the full-phrase C baseline and fit both halves.
        #[arg(long)]
        whole_phrase: bool,
    },

    /// Fit variable-speed and fixed-speed layers to the six recorded low notes.
    Sub {
        /// New directory for the aligned WAVs and the per-note fit report.
        output: PathBuf,

        /// Fit the entire phrase and combine the sub with filtered Saw 3.
        #[arg(long)]
        whole_phrase: bool,
    },

    /// Replay the frozen full-phrase A settings on a saved Operator waveform sweep.
    Waves {
        /// JSON report from operator waves.
        report: PathBuf,

        /// New directory for dry, filtered and combined WAVs.
        output: PathBuf,
    },

    /// Compare sub timing and harmonic decay edits on notes 9–11 of phrase B.
    Pluck {
        /// New directory for full-length WAVs and fitted controls.
        output: PathBuf,

        /// Extend A and T to every note using the original articulation settings.
        #[arg(long)]
        whole_phrase: bool,
    },

    /// Compare low-only and shared eighth-note pitch motion on six matching bass notes.
    Pitch {
        /// JSON performance with an aligned reference.
        #[arg(long)]
        performance: Option<PathBuf>,

        /// MIDI key with two triples of long notes at 35–100 Hz. Defaults to 27.
        #[arg(long, requires = "performance", value_parser = clap::value_parser!(u8).range(0..=127))]
        key: Option<u8>,

        /// Aligned stereo WAV at 48 kHz, defaulting to the bass reference.
        input: Option<PathBuf>,

        #[arg(long, default_value_t = 96)]
        window_ms: usize,
    },
}

impl Experiment {
    pub fn run(self, workspace: &Path, json: bool) -> io::Result<Value> {
        match self {
            Self::Attacks {
                performance,
                repeat_beats,
                patches,
                presets,
            } => {
                let run = Performance::load(&workspace.join(performance))?;

                music_live::timbre::attacks(&run, repeat_beats, &patches, presets)
            }

            Self::Layers {
                input,
                output,
                performance,
            } => music_live::timbre::layers(
                workspace,
                &Performance::load(&workspace.join(performance))?,
                &workspace.join(input),
                &workspace.join(output),
            ),

            Self::Discover {
                input,
                output,
                ids,
                performance,
            } => music_live::timbre::discover(
                workspace,
                &Performance::load(&workspace.join(performance))?,
                &workspace.join(input),
                &workspace.join(output),
                &ids,
            ),

            Self::Timbre {
                patches,
                performance: Some(path),
                ..
            } => {
                let run = Performance::load(&workspace.join(path))?;
                let paths: Vec<_> = patches.iter().map(|p| workspace.join(p)).collect();

                music_live::timbre::score_performance(&run, &paths, json)
            }

            Self::Timbre {
                patches, reference, ..
            } => music_live::timbre::score(workspace, reference, patches, json),

            Self::Shape {
                output,
                whole_phrase,
            } => music_live::timbre::shape(workspace, &workspace.join(output), whole_phrase),

            Self::Curves {
                output,
                whole_phrase,
            } => music_live::timbre::curves(workspace, &workspace.join(output), whole_phrase),

            Self::Sub {
                output,
                whole_phrase,
            } => {
                let folder = workspace.join(output);

                if whole_phrase {
                    music_live::timbre::phrase(workspace, &folder)
                } else {
                    music_live::timbre::sub(workspace, &folder)
                }
            }

            Self::Waves { report, output } => music_live::timbre::waves(
                workspace,
                &workspace.join(report),
                &workspace.join(output),
            ),

            Self::Pluck {
                output,
                whole_phrase,
            } => music_live::timbre::pluck(workspace, &workspace.join(output), whole_phrase),

            Self::Pitch {
                performance: Some(path),
                input,
                key,
                window_ms,
            } => {
                let run = Performance::load(&workspace.join(path))?;
                let file = input.map(|p| workspace.join(p));

                music_live::timbre::pitch_performance(
                    &run,
                    file.as_deref(),
                    key.unwrap_or(27),
                    window_ms,
                )
            }

            Self::Pitch {
                input, window_ms, ..
            } => music_live::timbre::pitch(workspace, input, window_ms),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_live::lab;
    use std::{env, fs};

    #[test]
    fn inputs_resolve_from_the_config_and_validate_the_range() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("run.json");

        // One note in a one-beat, 128 PPQ clip with leading and trailing rests.
        fs::write(dir.path().join("take.mid"),
            b"MThd\0\0\0\x06\0\0\0\x01\0\x80MTrk\0\0\0\x0c\x20\x90\x3c\x5a\x40\x80\x3c\0\x20\xff\x2f\0")?;

        let config = serde_json::json!({
            "midi": "take.mid", "reference": "ref.wav", "instrument": "test.vst3",
            "preset": "patch.vstpreset", "bpm": 120.5, "start_beat": 17, "end_beat": 18
        });

        fs::write(&file, config.to_string())?;

        let run = Performance::load(&file)?;
        let base = dir.path().canonicalize()?;

        assert_eq!(run.reference, base.join("ref.wav"));
        assert_eq!(run.instrument, Some(base.join("test.vst3")));
        assert_eq!(run.preset, Some(base.join("patch.vstpreset")));
        assert_eq!(run.phrase()?.events[0], (5975, 0x90, 60, 90));

        for (key, value) in [
            ("end_beat", 19),
            ("start_beat", -1),
            ("bpm", 0),
            ("bpmm", 120),
        ] {
            let mut invalid = config.clone();
            invalid[key] = value.into();

            fs::write(&file, invalid.to_string())?;
            assert!(Performance::load(&file).is_err());
        }

        Ok(())
    }

    #[test]
    #[ignore = "Requires the ignored Archie assets and performance JSON files"]
    fn pulse_and_operator_share_exact_note_boundaries() -> io::Result<()> {
        let local = PathBuf::from(env::var_os("ARCHIE_TEST_LOCAL").expect("Set ARCHIE_TEST_LOCAL"));
        let root = local.parent().unwrap().join("performances");
        let operator = Performance::load(&root.join("operator.json"))?;
        let light = Performance::load(&root.join("light18.json"))?;
        let discovery = Performance::load(&root.join("discovery.json"))?;

        assert_eq!(operator.clip, lab::placement(&local)?);
        assert_eq!(operator.clip, discovery.clip);
        assert!(operator.clip.notes.iter().all(|note| note.velocity == 100));
        assert_eq!(light.clip, lab::pulse(&local)?);

        let before = operator.phrase()?;
        let after = light.phrase()?;

        assert_eq!(before.frames, 546207);
        assert_eq!(before.events.len(), 38);
        assert!(before.same_timing_and_pitch(&after));
        assert_ne!(before.events, after.events);

        Ok(())
    }
}
