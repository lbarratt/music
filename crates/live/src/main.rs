use clap::{Parser, Subcommand, ValueEnum};
use music_live::{Action, capture, comparison, run};
use std::{env, path::PathBuf, process::ExitCode};

/// Control Archie Lab and the separate Max capture Set.
#[derive(Parser)]
#[command(name = "archie")]
struct Cli {
    /// Print compact JSON for scripts.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    action: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Build the Max audio effect for this checkout.
    Device,

    /// Check the Max device and transport without starting playback.
    Status,

    /// Inspect or test Operator in the isolated capture Set via the SDK.
    Operator {
        #[command(subcommand)]
        command: Operator,
    },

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

    /// Score aligned 48 kHz stereo patches against the Archie stem (offline).
    Timbre {
        /// Aligned WAVs, defaulting to the Sine and Saw 3 test captures.
        patches: Vec<PathBuf>,

        /// Override the reference WAV. All files must start at 66.3.1.
        #[arg(long)]
        reference: Option<PathBuf>,
    },

    /// Fit eighth-note effects to the saved B capture offline in a new folder.
    Shape { output: PathBuf },

    /// List Archie Lab tracks via the Extensions SDK.
    Inspect,

    /// Check the candidate MIDI against Live.
    Verify,

    /// Place the muted candidate if absent, then verify.
    Place,

    /// Render an existing audio track from 66.3.1 to 74.4.1 via the SDK.
    Render { target: Target },
}

#[derive(Subcommand)]
enum Operator {
    /// Write the complete parameter inventory to local/archie.
    List,

    /// Capture Sine, temporarily select Saw 3 and capture, restore Sine and capture.
    Probe,

    /// Sweep Saw 3 Ae Release, refine twice, then verify the original patch.
    Sweep,
}

#[derive(Clone, ValueEnum)]
enum Target {
    Bass,
    Bounce,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let workspace =
        PathBuf::from(env::var_os("BUILD_WORKSPACE_DIRECTORY").unwrap_or_else(|| ".".into()));

    let live = PathBuf::from(
        env::var_os("EXTENSION_HOST_PATH")
            .unwrap_or_else(|| "/Applications/Ableton Live 12 Beta.app".into()),
    );

    let sdk = |action| run(&workspace, &live, action);

    let baseline = || workspace.join("local/archie/operator-224807.wav");

    let outcome = match cli.action {
        Command::Device => capture::device(&workspace, &live),
        Command::Status => capture::status(&workspace),

        Command::Operator { command } => match command {
            Operator::List => sdk(Action::OperatorList),
            Operator::Probe => sdk(Action::OperatorProbe),
            Operator::Sweep => sdk(Action::OperatorSweep),
        },

        Command::Capture { reference } => {
            capture::record(&workspace, &reference.unwrap_or_else(baseline))
        }

        Command::Compare { raw, reference } => {
            comparison::compare(&raw, &reference.unwrap_or_else(baseline), None)
        }

        Command::Timbre { patches, reference } => {
            music_live::timbre::score(&workspace, reference, patches, cli.json)
        }

        Command::Shape { output } => music_live::timbre::shape(&workspace, &workspace.join(output)),

        Command::Inspect => sdk(Action::Inspect),
        Command::Verify => sdk(Action::Verify),
        Command::Place => sdk(Action::Place),

        Command::Render { target } => sdk(match target {
            Target::Bass => Action::RenderBass,
            Target::Bounce => Action::RenderBounce,
        }),
    };

    match outcome {
        Ok(result) => {
            if cli.json {
                println!("{result}");
            } else if let Some(path) = result["path"].as_str() {
                println!("{path}");
            } else {
                println!("{result:#}");
            }

            ExitCode::SUCCESS
        }

        Err(error) => {
            eprintln!("archie: {error}");
            ExitCode::FAILURE
        }
    }
}
