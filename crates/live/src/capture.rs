//! Local Max for Live device packaging and capture protocol.
use crate::comparison;
use serde_json::{Value, json};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, io, path::Path};

pub fn device(workspace: &Path, live: &Path) -> io::Result<Value> {
    let root = workspace.canonicalize()?;
    let folder = root.join("local/capture");
    let script = root.join("max/capture.js");

    fs::create_dir_all(&folder)?;
    fs::metadata(&script)?;

    let template =
        fs::read(live.join("Contents/App-Resources/Misc/Max Devices/Max Audio Effect.amxd"))?;

    let source: Value = serde_json::from_slice(&fs::read(root.join("max/Archie.maxpat"))?)?;
    let mut patch = audio_template(&template)?;

    for key in [
        "boxes",
        "lines",
        "rect",
        "openrect",
        "openinpresentation",
        "devicewidth",
    ] {
        patch["patcher"][key] = source["patcher"][key].clone();
    }

    let control = patch["patcher"]["boxes"]
        .as_array_mut()
        .and_then(|boxes| boxes.iter_mut().find(|item| item["box"]["id"] == "control"))
        .ok_or_else(|| io::Error::other("Missing Max controller"))?;

    control["box"]["text"] = json!(format!(
        "js \"{}\" \"{}\"",
        script.display(),
        root.display()
    ));

    // Unfrozen Max audio effect. The ptch length includes the final NUL.
    let mut bytes = template[..28].to_vec();
    let payload = serde_json::to_vec(&patch)?;

    bytes.extend_from_slice(&(payload.len() as u32 + 1).to_le_bytes());
    bytes.extend_from_slice(&payload);
    bytes.push(0);

    let path = root.join("local/Archie Lab Project/Archie Capture.amxd");

    fs::write(&path, bytes)?;

    Ok(json!({"path": path}))
}

fn audio_template(bytes: &[u8]) -> io::Result<Value> {
    if bytes.len() <= 32
        || !bytes.starts_with(b"ampf\x04\0\0\0aaaameta\x04\0\0\0\0\0\0\0ptch")
        || bytes.last() != Some(&0)
    {
        return Err(io::Error::other("Unexpected Max audio effect template"));
    }

    let patch: Value = serde_json::from_slice(&bytes[32..bytes.len() - 1])?;
    let project = &patch["patcher"]["project"];

    // MaxPlugLib in 12.4.25b4 crashes when this dictionary is missing.
    if !project["searchpath"].is_object() || !project["contents"].is_object() {
        return Err(io::Error::other("Incomplete Max project metadata"));
    }

    Ok(patch)
}

pub fn status(workspace: &Path) -> io::Result<Value> {
    request(workspace, "status", Duration::from_secs(5))
}

pub fn record(workspace: &Path, reference: &Path) -> io::Result<Value> {
    let baseline = reference.canonicalize()?;
    let response = request(workspace, "capture", Duration::from_secs(21))?;

    let id = response["id"]
        .as_str()
        .ok_or_else(|| io::Error::other("Missing capture ID"))?;

    let raw = workspace
        .canonicalize()?
        .join(format!("local/capture/{id}.wav"));

    let aligned = raw.with_file_name(format!("{id}-aligned.wav"));

    comparison::compare(&raw, &baseline, Some(&aligned))
}

fn request(workspace: &Path, verb: &str, timeout: Duration) -> io::Result<Value> {
    let folder = workspace.join("local/capture");

    if !folder.join("ready.json").is_file() {
        return Err(io::Error::other(
            "Load Archie Capture.amxd after Operator in the capture Set",
        ));
    }

    let lock = fs::File::create(folder.join("client.lock"))?;

    lock.try_lock()
        .map_err(|_| io::Error::other("Another capture command is running"))?;

    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_millis()
        .to_string();

    let reply = folder.join(format!("{id}.json"));
    let pending = folder.join("pending.txt");
    let request = folder.join("request.txt");

    if reply.exists() || folder.join(format!("{id}.wav")).exists() {
        return Err(io::Error::other("Capture ID already used"));
    }

    fs::write(&pending, format!("{verb} {id}\n"))?;
    fs::rename(pending, &request)?;

    let deadline = Instant::now() + timeout;

    while Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));

        let Ok(bytes) = fs::read(&reply) else {
            continue;
        };

        if !bytes.ends_with(b"\n") {
            continue;
        }

        let result: Value = serde_json::from_slice(&bytes)?;

        if result["id"] != id {
            return Err(io::Error::other("Mismatched capture response"));
        }

        if let Some(error) = result["error"].as_str() {
            return Err(io::Error::other(error.to_owned()));
        }

        return Ok(result);
    }

    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "No response. Check Archie Capture.als and its Max device.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_incomplete_project_metadata() {
        let mut bytes = b"ampf\x04\0\0\0aaaameta\x04\0\0\0\0\0\0\0ptch".to_vec();
        let payload = br#"{"patcher":{"project":{"contents":{}}}}"#;

        bytes.extend_from_slice(&(payload.len() as u32 + 1).to_le_bytes());
        bytes.extend_from_slice(payload);
        bytes.push(0);

        assert!(audio_template(&bytes).is_err());
    }
}
