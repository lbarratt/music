//! Run one Archie Lab command through Ableton's developer host on macOS.
pub mod audition;
pub mod capture;
pub mod comparison;
pub mod lab;
pub mod probe;
pub mod render;
pub mod serum;
pub mod timbre;

use serde_json::Value;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Inspect,
    Verify,
    Place,
    RenderBass,
    RenderBounce,
    OperatorList,
    OperatorProbe,
    OperatorSweep,
    OperatorWaves,
    SerumList,
    SerumPatch,
    SerumReference,
}

impl Action {
    fn id(self) -> &'static str {
        match self {
            Self::Inspect => "inspect",
            Self::Verify => "verify",
            Self::Place => "place",
            Self::RenderBass => "render-bass",
            Self::RenderBounce => "render-bounce",
            Self::OperatorList => "operator-list",
            Self::OperatorProbe => "operator-probe",
            Self::OperatorSweep => "operator-sweep",
            Self::OperatorWaves => "operator-waves",
            Self::SerumList => "serum-list",
            Self::SerumPatch => "serum-patch",
            Self::SerumReference => "serum-reference",
        }
    }

    fn response(self, line: &str) -> Option<io::Result<Value>> {
        let (_, message) = line.split_once("[Archie Placement]: ")?;

        if let Some(reason) = message.strip_prefix("Archie failed ") {
            return Some(Err(io::Error::other(reason.to_owned())));
        }

        let payload = message.strip_prefix("Archie complete ")?;

        Some(self.validate(payload))
    }

    fn validate(self, payload: &str) -> io::Result<Value> {
        let result: Value = serde_json::from_str(payload)?;

        if result["action"] != self.id() {
            return Err(io::Error::other(
                "Unexpected extension response. Rebuild the extension.",
            ));
        }

        if matches!(self, Self::RenderBass | Self::RenderBounce) {
            let path = result["path"]
                .as_str()
                .ok_or_else(|| io::Error::other("Missing render path"))?;

            let metadata = fs::metadata(path)?;

            if !metadata.is_file() || metadata.len() == 0 {
                return Err(io::Error::other("Expected a nonempty audio file"));
            }
        }

        Ok(result)
    }
}

/// The developer CLI normally runs until Ctrl-C. Close only the process we started.
fn stop(child: &mut Child) -> io::Result<()> {
    if child.try_wait()?.is_some() {
        return Ok(());
    }

    let interrupted = Command::new("/bin/kill")
        .args(["-INT", &child.id().to_string()])
        .status();

    if interrupted.is_ok_and(|status| status.success()) {
        let deadline = Instant::now() + Duration::from_secs(3);

        while Instant::now() < deadline {
            if child.try_wait()?.is_some() {
                return Ok(());
            }

            thread::sleep(Duration::from_millis(25));
        }
    }

    child.kill()?;
    child.wait()?;

    Err(io::Error::other(
        "SDK CLI did not shut down cleanly. Check the host before retrying.",
    ))
}

fn execute(mut command: Command, action: Action, timeout: Duration) -> io::Result<Value> {
    let (reader, writer) = io::pipe()?;

    let mut child = command.stdout(writer.try_clone()?).stderr(writer).spawn()?;

    // Release the parent's write handles so an early host exit also signals EOF.
    drop(command);

    let (sender, receiver) = mpsc::channel();

    thread::spawn(move || {
        let mut last = String::new();

        let mut lines = BufReader::new(reader).lines().map_while(Result::ok);

        for line in lines.by_ref() {
            if let Some(result) = action.response(&line) {
                let _ = sender.send(result);

                // Keep the pipe open for SDK logs during graceful shutdown.
                for _ in lines {}

                return;
            }

            if !line.trim().is_empty() {
                last = line;
            }
        }

        let _ = sender.send(Err(io::Error::other(format!(
            "SDK exited without a result. {last}"
        ))));
    });

    let result = receiver.recv_timeout(timeout);

    stop(&mut child)?;

    result.map_err(|_| io::Error::new(
        io::ErrorKind::TimedOut,
        "No SDK result. Check Beta is the first Live instance and Developer Mode is on. Inspect before retrying edits.",
    ))?
}

/// Place creates a track. Probe and sweeps temporarily edit Operator.
/// SerumPatch and SerumReference leave the selected bass source active.
pub fn run(workspace: &Path, live: &Path, action: Action) -> io::Result<Value> {
    let workspace = workspace.canonicalize()?;
    let extension = workspace.join("extension");
    let root = workspace.join("local");
    let storage = root.join("archie");
    let temp = storage.join("tmp");
    let cli = extension.join("node_modules/@ableton-extensions/cli/dist/cli.mjs");
    let node = live.join("Contents/Helpers/ExtensionHost/node");

    if !node.is_file() {
        return Err(io::Error::other(format!(
            "Missing Live ExtensionHost at {}",
            node.display()
        )));
    }

    if !cli.is_file()
        || !extension.join("dist/extension.js").is_file()
        || !extension.join("dist/clip.node").is_file()
    {
        return Err(io::Error::other(
            "Run from the repository root after building the extension.",
        ));
    }

    fs::create_dir_all(&temp)?;

    let mut command = Command::new(node);

    command
        .current_dir(extension)
        .env("ARCHIE_ROOT", root)
        .env("ARCHIE_ACTION", action.id())
        .arg(cli)
        .args(["run", ".", "--verbose", "--live"])
        .arg(live)
        .arg("--storage-directory")
        .arg(storage)
        .arg("--temp-directory")
        .arg(temp);

    // Each Max take has a 21-second deadline. Leave time for SDK startup and restoration.
    let timeout = match action {
        Action::OperatorProbe => 100,
        Action::OperatorSweep => 360,
        Action::OperatorWaves => 210,
        _ => 30,
    };

    execute(command, action, Duration::from_secs(timeout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_matching_completion_from_our_extension() {
        let verify = Action::Verify;

        assert!(
            verify
                .response("Extension Host sends greeting to Live")
                .is_none()
        );

        assert!(verify.response("[Other]: Archie complete {}").is_none());

        let line = r#"info: [Archie Placement]: Archie complete {"action":"verify","notes":19}"#;

        assert_eq!(verify.response(line).unwrap().unwrap()["notes"], 19);
        assert!(Action::Place.response(line).unwrap().is_err());
    }

    #[test]
    fn renders_require_a_file_path() {
        assert!(
            Action::RenderBass
                .validate(r#"{"action":"render-bass"}"#)
                .is_err()
        );
    }

    #[test]
    fn propagates_host_failures() {
        let line = "error: [Archie Placement]: Archie failed Error: wrong lab";
        let error = Action::Place.response(line).unwrap().unwrap_err();

        assert_eq!(error.to_string(), "Error: wrong lab");
    }

    #[test]
    fn early_exit_returns_diagnostics() {
        let mut command = Command::new("/bin/echo");
        command.arg("offline");

        let error = execute(command, Action::Verify, Duration::from_secs(3)).unwrap_err();

        assert!(error.to_string().contains("offline"));
    }

    #[test]
    fn unresponsive_host_is_stopped() {
        let mut command = Command::new("/bin/sleep");
        command.arg("10");

        let error = execute(command, Action::Inspect, Duration::from_millis(100)).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    }
}
