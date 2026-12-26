//! Convert the two Serum 2 VST3 streams into one native preset.
//! Verified against the corresponding Serum-authored Light +18 file.
use super::{Value, XferState, field, invalid, io, vst_chunks};

/// Preserve audio fields. Merge UI companions by key and by FX chain index.
/// Refuse incompatible layouts rather than guessing which side should win.
fn merge(audio: &mut Value, ui: Value) -> io::Result<()> {
    if ui == Value::Null || *audio == ui {
        return Ok(());
    }

    match (audio, ui) {
        (Value::Map(left), Value::Map(right)) => {
            for (key, value) in right {
                if key.as_text() == Some("defaultPlainValues") {
                    continue;
                }

                if let Some((_, child)) = left.iter_mut().find(|(k, _)| *k == key) {
                    merge(child, value)?;
                } else {
                    left.push((key, value));
                }
            }

            left.sort_by(|a, b| a.0.as_text().cmp(&b.0.as_text()));
        }

        (Value::Array(left), Value::Array(right)) if left.len() == right.len() => {
            for (child, value) in left.iter_mut().zip(right) {
                merge(child, value)?;
            }
        }

        _ => return Err(invalid()),
    }

    Ok(())
}

fn check(stream: &mut XferState, role: &str) -> io::Result<()> {
    if stream.header["version"].as_f64() != Some(11.0)
        || field(&mut stream.body, "version")?.as_float() != Some(11.0)
        || field(&mut stream.body, "component")?.as_text() != Some(role)
        || field(&mut stream.body, "product")?.as_text() != Some("Serum2")
        || field(&mut stream.body, "productVersion")?.as_text() != Some("2.1.5")
    {
        return Err(invalid());
    }

    Ok(())
}

/// Build a native preset in memory. The caller owns the output path.
pub fn serum_preset(vst: &[u8], name: &str) -> io::Result<Vec<u8>> {
    if name.trim().is_empty() || name.chars().any(char::is_control) {
        return Err(io::Error::other("Invalid Serum preset name"));
    }

    let (processor, controller) = vst_chunks(vst)?;
    let mut sound = XferState::decode(processor)?;
    let mut ui = XferState::component(controller, "controller")?;

    check(&mut sound, "processor")?;
    check(&mut ui, "controller")?;

    // Session locks and editor dirty state are absent from native presets.
    let fields = sound.body.as_map_mut().ok_or_else(invalid)?;

    fields.retain(|(key, _)| {
        !matches!(
            key.as_text(),
            Some("component" | "scalarCurvesLocked" | "modMatrixLocked")
        )
    });

    fields.push(("fileType".into(), "SerumPreset".into()));

    let fields = ui.body.as_map_mut().ok_or_else(invalid)?;
    fields.retain(|(key, _)| !matches!(key.as_text(), Some("component" | "presetHasBeenEdited")));

    merge(&mut sound.body, ui.body)?;
    *field(&mut sound.body, "presetName")? = name.into();

    let header = ui.header.as_object_mut().ok_or_else(invalid)?;
    header.remove("component");

    ui.header["fileType"] = "SerumPreset".into();
    ui.header["presetName"] = name.into();
    ui.header["tags"] = serde_json::json!([]);

    sound.header = ui.header;

    sound.encode()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::pack_vst;
    use ciborium::cbor;

    fn stream(component: &str, body: Value) -> Vec<u8> {
        let header = serde_json::json!({
            "component": component,
            "product": "Serum2",
            "productVersion": "2.1.5",
            "version": 11.0,
            "presetName": "Original"
        });

        XferState { header, body }.encode().unwrap()
    }

    #[test]
    fn export_combines_sound_and_editor_fields_and_renames_both() {
        let sound = cbor!({
            "component" => "processor", "product" => "Serum2",
            "productVersion" => "2.1.5", "version" => 11.0,
            "modMatrixLocked" => false, "scalarCurvesLocked" => [false, false],
            "FXRack0" => {"FX" => [{"type" => 8}]},
            "LFO0" => {"rate" => 5.8}
        })
        .unwrap();

        let ui = cbor!({
            "component" => "controller", "product" => "Serum2",
            "productVersion" => "2.1.5", "version" => 11.0,
            "presetName" => "Original", "presetHasBeenEdited" => true,
            "FXRack0" => {"FX" => [{"defaultPlainValues" => {}, "kUIParamMixOrGain" => 0}]},
            "LFO0" => null
        })
        .unwrap();

        let vst = pack_vst(&stream("processor", sound), &stream("controller", ui));
        let native = serum_preset(&vst, "Forward 0").unwrap();
        let mut data = XferState::read(&native).unwrap();

        assert_eq!(data.header["fileType"], "SerumPreset");
        assert_eq!(data.header["presetName"], "Forward 0");
        assert!(data.header.get("component").is_none());
        assert!(data.header.get("hash").is_none());

        let body = &mut data.body;

        assert_eq!(
            field(body, "presetName").unwrap().as_text(),
            Some("Forward 0")
        );
        assert_eq!(
            field(body, "fileType").unwrap().as_text(),
            Some("SerumPreset")
        );
        assert_eq!(
            field(body, "LFO0").unwrap(),
            &cbor!({"rate" => 5.8}).unwrap()
        );

        for key in [
            "component",
            "presetHasBeenEdited",
            "modMatrixLocked",
            "scalarCurvesLocked",
        ] {
            assert!(field(body, key).is_err());
        }

        let rack = field(body, "FXRack0").unwrap();
        let fx = field(rack, "FX").unwrap().as_array_mut().unwrap();

        assert_eq!(
            fx[0],
            cbor!({"kUIParamMixOrGain" => 0, "type" => 8}).unwrap()
        );
        assert!(serum_preset(&vst, " ").is_err());
    }

    #[test]
    #[ignore = "Requires Light +18 as saved by Serum and the matching VST3 snapshot"]
    fn matches_serum_authored_body() {
        use std::{env, fs, path::PathBuf};

        let root = PathBuf::from(env::var_os("ARCHIE_TEST_LOCAL").expect("Set ARCHIE_TEST_LOCAL"));
        let base = root.join("archie/light18/Archie Light +18");
        let reference = fs::read(base.with_extension("SerumPreset")).unwrap();
        let vst = fs::read(base.with_extension("vstpreset")).unwrap();
        let exported = serum_preset(&vst, "Archie Light +18").unwrap();

        let native = XferState::read(&reference).unwrap();
        let converted = XferState::read(&exported).unwrap();

        assert!(native.body == converted.body, "Native preset bodies differ");

        for key in [
            "fileType",
            "product",
            "productVersion",
            "presetName",
            "version",
        ] {
            assert_eq!(native.header[key], converted.header[key]);
        }
    }

    #[test]
    fn rejects_conflicting_values_and_mismatched_chain_lengths() {
        let mut sound = cbor!({"FX" => [{"type" => 1}]}).unwrap();

        assert!(merge(&mut sound, cbor!({"FX" => []}).unwrap()).is_err());
        assert!(merge(&mut sound, cbor!({"FX" => [{"type" => 2}]}).unwrap()).is_err());
        assert!(serum_preset(b"bad data", "test").is_err());
    }
}
