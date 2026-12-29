mod cli;

use clap::{CommandFactory, Parser, Subcommand};
use cli::{Experiment, Live, Max, Synth, set::Set};
use music_live::{Action, run};
use std::{env, path::PathBuf, process::ExitCode};

/// Edit Live Sets, control the lab and run offline sound experiments.
#[derive(Parser)]
#[command(name = "music")]
struct Cli {
    /// Print compact JSON for scripts.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    action: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Inspect, extract or replace VST3 state in a saved Set without launching Live.
    #[command(subcommand)]
    Set(Set),

    /// Inspect the running Live Beta Set and work with Arrangement clips.
    #[command(subcommand)]
    Live(Live),

    /// Edit notes-only MIDI and compare aligned audio by note.
    #[command(subcommand)]
    Midi(cli::midi::Midi),

    /// Build and control the Max capture device.
    #[command(subcommand)]
    Max(Max),

    /// Inspect or test Operator in the isolated capture Set.
    #[command(subcommand)]
    Operator(Operator),

    /// Render VST3 instruments and prepare Serum 2 patches offline.
    #[command(subcommand)]
    Synth(Synth),

    /// Analyse and fit sounds using the saved Archie experiments.
    #[command(subcommand)]
    Experiment(Experiment),
}

#[derive(Subcommand)]
enum Operator {
    /// Write the complete parameter inventory to local/archie.
    List,

    /// Capture Sine, temporarily select Saw 3 and capture, restore Sine and capture.
    Probe,

    /// Sweep Saw 3 Ae Release, refine twice, then verify the original patch.
    Sweep,

    /// Capture Saw 3, 8, 16, 32 and D at A's release, then verify restoration.
    Waves,
}

fn print_parameters(report: &serde_json::Value) {
    let rows = report["parameters"].as_array().unwrap();

    println!(
        "{}   {} / {} matching   {} editable overall",
        report["plugin"].as_str().unwrap(),
        rows.len(),
        report["total"],
        report["editable"]
    );

    println!(
        "{:>10}  {:<26} {:>10}  Display",
        "ID", "Title", "Normalized"
    );

    for row in rows {
        println!(
            "{:>10}  {:<26} {:>10.6}  {}",
            row["id"].as_u64().unwrap(),
            row["title"].as_str().unwrap(),
            row["normalized"].as_f64().unwrap_or(f64::NAN),
            row["display"].as_str().unwrap_or("—").trim(),
        );
    }
}

fn main() -> ExitCode {
    if env::args_os().len() == 1 {
        Cli::command().print_help().expect("Write help");

        return ExitCode::SUCCESS;
    }

    let cli = Cli::parse();

    let workspace =
        PathBuf::from(env::var_os("BUILD_WORKSPACE_DIRECTORY").unwrap_or_else(|| ".".into()));

    // Bazel starts in the runfiles tree. Resolve relative CLI paths and
    // paths passed to child processes from the repository root.
    if let Err(error) = env::set_current_dir(&workspace) {
        eprintln!("music: cannot enter {}: {error}", workspace.display());

        return ExitCode::FAILURE;
    }

    let live = PathBuf::from(
        env::var_os("EXTENSION_HOST_PATH")
            .unwrap_or_else(|| "/Applications/Ableton Live 12 Beta.app".into()),
    );

    let sdk = |action| run(&workspace, &live, action);

    let table = matches!(
        &cli.action,
        Command::Synth(Synth::Parameters { output: None, .. })
    );

    let outcome = match cli.action {
        Command::Midi(task) => task.run(),
        Command::Set(task) => task.run(&workspace),
        Command::Live(task) => task.run(&workspace, &live),
        Command::Max(task) => task.run(&workspace, &live),
        Command::Synth(task) => task.run(&workspace),
        Command::Experiment(task) => task.run(&workspace, cli.json),

        Command::Operator(command) => match command {
            Operator::List => sdk(Action::OperatorList),
            Operator::Probe => sdk(Action::OperatorProbe),
            Operator::Sweep => sdk(Action::OperatorSweep),
            Operator::Waves => sdk(Action::OperatorWaves),
        },
    };

    match outcome {
        Ok(result) => {
            if cli.json {
                println!("{result}");
            } else if table {
                print_parameters(&result);
            } else if let Some(path) = result["path"].as_str() {
                println!("{path}");
            } else {
                println!("{result:#}");
            }

            ExitCode::SUCCESS
        }

        Err(error) => {
            eprintln!("music: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Cli {
        Cli::try_parse_from(args.split_whitespace()).unwrap()
    }

    #[test]
    fn commands_require_a_group() {
        Cli::command().debug_assert();

        for group in Cli::command().get_subcommands() {
            assert!(group.has_subcommands());
            assert!(!group.is_hide_set());
        }

        for args in ["inspect", "capture", "serum folder", "pitch"] {
            let command = format!("music {args}");

            assert!(Cli::try_parse_from(command.split_whitespace()).is_err());
        }
    }

    #[test]
    fn groups_parse_their_options_and_global_flags() {
        let clip = parse("music live clip input.json --track Keys");

        assert!(matches!(
            clip.action,
            Command::Live(Live::Clip { place: false, .. })
        ));

        let synth = parse("music synth serum folder --steps 14 --json");
        let experiment = parse("music --json experiment pitch");

        assert!(synth.json && experiment.json);

        assert!(matches!(
            synth.action,
            Command::Synth(Synth::Serum { steps: 14, .. })
        ));

        assert!(matches!(
            experiment.action,
            Command::Experiment(Experiment::Pitch { .. })
        ));

        assert!(matches!(
            parse("music max capture --reference take").action,
            Command::Max(Max::Capture { .. })
        ));

        assert!(matches!(
            parse("music live verify").action,
            Command::Live(Live::Verify)
        ));

        assert!(matches!(
            parse("music operator probe").action,
            Command::Operator(Operator::Probe)
        ));

        assert!(matches!(
            parse("music set replace a.als b.vstpreset c.als --index 1").action,
            Command::Set(Set::Replace { .. })
        ));
    }

    #[test]
    fn normalized_edits_accept_titles_and_ids() {
        let args = [
            "music",
            "synth",
            "render",
            "performance.json",
            "out",
            "--set",
        ];
        let cli =
            Cli::try_parse_from(
                args.into_iter()
                    .chain(["A Fine=0.5", "--set", "1001005=0.59"]),
            )
            .unwrap();

        let Command::Synth(Synth::Render { edits, .. }) = cli.action else {
            panic!("expected a synth render");
        };

        assert_eq!(edits, [("A Fine".into(), 0.5), ("1001005".into(), 0.59)]);

        for bad in ["A Fine", "=0.5", "A Fine=18", "10=-0.1", "10=NaN", "10=inf"] {
            assert!(Cli::try_parse_from(args.into_iter().chain([bad])).is_err());
        }

        parse("music synth export-serum source.vstpreset new.SerumPreset");
        parse("music synth optimise perf.json search.json out --load start.vstpreset");
        parse("music synth optimise-automation rack.json take.json search.json out");
        parse("music synth bridge rack.json --audition one=a.json --audition two=b.json");
        parse("music synth parameters perf.json --filter Fine --output summary.json");
        parse("music synth probe perf.json out --load light.vstpreset --filter 1001005");
    }

    #[test]
    fn performance_flags_require_a_consistent_input_set() {
        for args in [
            "synth tables --performance perf.json",
            "synth batch perf.json output",
            "synth optimise perf.json search.json",
            "synth optimise-automation rack.json take.json search.json",
            "synth bridge rack.json --audition =oops",
            "synth bridge rack.json --audition no-name",
            "experiment timbre --performance perf.json",
            "experiment timbre --performance perf.json --reference r.wav take.wav",
            "experiment pitch --key 30",
            "experiment pitch --performance perf.json --key 128",
        ] {
            let command = format!("music {args}");

            assert!(
                Cli::try_parse_from(command.split_whitespace()).is_err(),
                "{args}"
            );
        }

        parse("music synth render perf.json out --load a.vstpreset");
        parse("music synth batch perf.json out 1.vstpreset 2.vstpreset");
        parse("music synth patch out --performance perf.json");
        parse("music experiment pitch --key 27 --performance perf.json");
        parse("music experiment timbre --performance perf.json take.wav");
    }
}
