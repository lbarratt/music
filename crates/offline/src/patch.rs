//! Serum 2.1.5 on macOS. The host containers are standard, the processor
//! schema is version-specific. Only edit simple file-backed WTs in that version.
mod native;

use ciborium::Value;
use music_vst3::{ClassId, State};
pub use native::serum_preset;
use ruzstd::{
    decoding::StreamingDecoder,
    encoding::{CompressionLevel, compress_to_vec},
};
use std::{
    fs,
    io::{self, Cursor, Read},
    path::{Path, PathBuf},
};

const TABLES: &str = "/Library/Audio/Presets/Xfer Records/Serum 2 Presets/Tables";
const BANKS: [&str; 5] = ["Analog", "Digital", "S2 Tables", "Spectral", "Vowel"];
const PROCESSOR: &str = "Processor State";
const CONTROLLER: &str = "Controller State";
const LIMIT: usize = 16 * 1024 * 1024;
const INSTRUMENT: ClassId = ClassId([0x56534558, 0x66735073, 0x6572756D, 0x20320000]);

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Unsupported Serum 2 patch or wavetable state",
    )
}

pub fn factory_tables() -> io::Result<Vec<String>> {
    let root = Path::new(TABLES);
    let mut dirs: Vec<PathBuf> = BANKS.iter().map(|bank| root.join(bank)).collect();
    let mut tables = Vec::new();

    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();

            if kind.is_dir() {
                dirs.push(path);
            } else if kind.is_file() && path.extension().is_some_and(|e| e == "wav") {
                tables.push(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }

    tables.sort();

    Ok(tables)
}

fn field<'a>(map: &'a mut Value, key: &str) -> io::Result<&'a mut Value> {
    map.as_map_mut()
        .and_then(|fields| fields.iter_mut().find(|(k, _)| k.as_text() == Some(key)))
        .map(|(_, v)| v)
        .ok_or_else(invalid)
}

#[derive(Clone)]
struct XferState {
    header: serde_json::Value,
    body: Value,
}

impl XferState {
    fn decode(bytes: &[u8]) -> io::Result<Self> {
        Self::component(bytes, "processor")
    }

    fn component(bytes: &[u8], expected: &str) -> io::Result<Self> {
        let stream = Self::read(bytes)?;

        if stream.header["component"] != expected {
            return Err(invalid());
        }

        Ok(stream)
    }

    fn read(bytes: &[u8]) -> io::Result<Self> {
        let mut input = bytes.strip_prefix(b"XferJson\0").ok_or_else(invalid)?;

        let mut length = [0; 8];
        input.read_exact(&mut length)?;
        let size = u64::from_le_bytes(length) as usize;
        let (header, mut input) = input.split_at_checked(size).ok_or_else(invalid)?;
        let header: serde_json::Value = serde_json::from_slice(header)?;

        input.read_exact(&mut length)?;
        let len = u32::from_le_bytes(length[..4].try_into().unwrap()) as usize;

        if len > LIMIT
            || length[4..] != 2u32.to_le_bytes()
            || header["product"] != "Serum2"
            || header["productVersion"] != "2.1.5"
        {
            return Err(invalid());
        }

        let decoder = StreamingDecoder::new(input).map_err(io::Error::other)?;
        let mut payload = Vec::new();
        decoder.take(len as u64 + 1).read_to_end(&mut payload)?;

        if payload.len() != len {
            return Err(invalid());
        }

        let body = ciborium::from_reader(&payload[..]).map_err(io::Error::other)?;

        Ok(Self { header, body })
    }

    fn encode(mut self) -> io::Result<Vec<u8>> {
        // Do not retain stale optional metadata. Save Serum's own snapshot after loading.
        self.header
            .as_object_mut()
            .ok_or_else(invalid)?
            .remove("hash");

        let header = serde_json::to_vec(&self.header)?;
        let mut payload = Vec::new();
        ciborium::into_writer(&self.body, &mut payload).map_err(io::Error::other)?;

        if payload.len() > LIMIT {
            return Err(invalid());
        }

        let mut out = b"XferJson\0".to_vec();
        out.extend((header.len() as u64).to_le_bytes());
        out.extend(header);
        out.extend((payload.len() as u32).to_le_bytes());
        out.extend(2u32.to_le_bytes());
        out.extend(compress_to_vec(&payload[..], CompressionLevel::Fastest));

        Ok(out)
    }

    fn choose_file(&mut self, index: u8, name: &str) -> io::Result<()> {
        let wav = hound::WavReader::open(Path::new(TABLES).join(name)).map_err(io::Error::other)?;
        let spec = wav.spec();

        // numFrames counts PCM samples, not cycles. Serum reads the cycle
        // length from the file (1024 for Waveterminal, 2048 on most tables).
        if spec.channels != 1 || wav.duration() == 0 {
            return Err(invalid());
        }

        let osc = self.oscillator(index)?;

        if !field(osc, "flex")?.as_map().is_some_and(Vec::is_empty) {
            return Err(invalid());
        }

        *field(osc, "relativePathToWT")? = Value::Text(name.into());
        *field(osc, "numFrames")? = wav.duration().into();
        *field(osc, "numChannels")? = spec.channels.into();
        *field(osc, "sampleRate")? = spec.sample_rate.into();

        Ok(())
    }

    fn positions(&self, controller: &[u8]) -> io::Result<Vec<Vec<u8>>> {
        let mut positions = Vec::new();

        for step in 0..=8 {
            let mut take = self.clone();
            let params = field(take.oscillator(0)?, "plainParams")?
                .as_map_mut()
                .filter(|v| v.is_empty())
                .ok_or_else(invalid)?;

            // Setting these via the host immediately after state restore
            // can leave Serum's processor using the previous phase.
            params.push(("kParamRandomPhase".into(), Value::Float(0.0)));
            params.push((
                "kParamTablePos".into(),
                Value::Float(1.0 + step as f64 * 255.0 / 8.0),
            ));

            positions.push(pack_vst(&take.encode()?, controller));
        }

        Ok(positions)
    }

    fn set_position(&mut self, index: u8, position: f64) -> io::Result<()> {
        if !(0.0..=1.0).contains(&position) {
            return Err(invalid());
        }

        let params = field(self.oscillator(index)?, "plainParams")?
            .as_map_mut()
            .ok_or_else(invalid)?;

        let key = "kParamTablePos";
        let value = Value::Float(1.0 + 255.0 * position);

        if let Some((_, old)) = params.iter_mut().find(|(k, _)| k.as_text() == Some(key)) {
            *old = value;
        } else {
            params.push((key.into(), value));
        }

        Ok(())
    }

    fn oscillator(&mut self, index: u8) -> io::Result<&mut Value> {
        if index > 2 {
            return Err(invalid());
        }

        let osc = field(&mut self.body, &format!("Oscillator{index}"))?;

        field(osc, &format!("WTOsc{index}"))
    }
}

pub struct Patch(plist::Value);

impl Patch {
    /// Read a trusted local instrument preset. Retain the whole ClassInfo dictionary.
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        let plist = plist::Value::from_reader(Cursor::new(bytes)).map_err(io::Error::other)?;
        let dict = plist.as_dictionary().ok_or_else(invalid)?;

        for (field, tag) in [
            ("manufacturer", b"XFER"),
            ("type", b"aumu"),
            ("subtype", b"Xf2X"),
        ] {
            if dict.get(field).and_then(plist::Value::as_unsigned_integer)
                != Some(u32::from_be_bytes(*tag) as u64)
            {
                return Err(invalid());
            }
        }

        let patch = Self(plist);
        patch.chunk(PROCESSOR)?;
        patch.chunk(CONTROLLER)?;

        Ok(patch)
    }

    fn chunk(&self, key: &str) -> io::Result<&[u8]> {
        self.0
            .as_dictionary()
            .and_then(|d| d.get(key))
            .and_then(plist::Value::as_data)
            .filter(|data| data.starts_with(b"XferJson\0"))
            .ok_or_else(invalid)
    }

    pub fn table(&self, index: u8) -> io::Result<String> {
        let mut processor = XferState::decode(self.chunk(PROCESSOR)?)?;
        let path = field(processor.oscillator(index)?, "relativePathToWT")?;

        path.as_text().map(str::to_owned).ok_or_else(invalid)
    }

    pub fn select(&mut self, index: u8, name: &str) -> io::Result<()> {
        if !factory_tables()?.iter().any(|s| s == name) {
            return Err(io::Error::other(format!("Unknown factory table {name}")));
        }

        let mut processor = XferState::decode(self.chunk(PROCESSOR)?)?;
        processor.choose_file(index, name)?;

        let data = processor.encode()?;
        self.0
            .as_dictionary_mut()
            .ok_or_else(invalid)?
            .insert(PROCESSOR.into(), plist::Value::Data(data));

        Ok(())
    }

    pub fn aupreset(&self) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        self.0
            .to_writer_binary(&mut out)
            .map_err(io::Error::other)?;

        Ok(out)
    }

    /// Import both Serum 2 VST3 streams into an AU template from this installation.
    pub fn import_vst(&mut self, bytes: &[u8]) -> io::Result<()> {
        let (processor, controller) = vst_chunks(bytes)?;
        XferState::decode(processor)?;

        if !controller.starts_with(b"XferJson\0") {
            return Err(invalid());
        }

        let dict = self.0.as_dictionary_mut().ok_or_else(invalid)?;
        dict.insert(PROCESSOR.into(), plist::Value::Data(processor.to_vec()));
        dict.insert(CONTROLLER.into(), plist::Value::Data(controller.to_vec()));

        Ok(())
    }

    /// The installed Serum 2 AU stores the same two streams as its VST3.
    pub fn vstpreset(&self) -> io::Result<Vec<u8>> {
        let processor = self.chunk(PROCESSOR)?;
        let controller = self.chunk(CONTROLLER)?;

        Ok(pack_vst(processor, controller))
    }
}

/// Nine fixed-phase positions of oscillator A, starting with an init preset.
pub struct BankEntry {
    pub table: String,
    pub positions: Vec<Vec<u8>>,
}

/// Substitute one file-backed oscillator, retaining phase, modulation and all
/// other voices. Yield one table at a time to bound memory for dense scans.
pub fn wavetable_bank(
    template: &[u8],
    oscillator: u8,
    steps: u16,
) -> io::Result<impl Iterator<Item = io::Result<BankEntry>> + '_> {
    if oscillator > 2 || !(2..=256).contains(&steps) {
        return Err(io::Error::other("Expected oscillator A–C and 2–256 steps"));
    }

    let (processor, controller) = vst_chunks(template)?;
    let original = XferState::decode(processor)?;

    Ok(factory_tables()?.into_iter().map(move |table| {
        let mut state = original.clone();
        state.choose_file(oscillator, &table)?;
        let mut positions = Vec::new();

        for step in 0..steps {
            state.set_position(oscillator, f64::from(step) / f64::from(steps - 1))?;
            positions.push(pack_vst(&state.clone().encode()?, controller));
        }

        Ok(BankEntry { table, positions })
    }))
}

pub fn vst_bank(template: &[u8]) -> io::Result<Vec<BankEntry>> {
    let (processor, controller) = vst_chunks(template)?;

    factory_tables()?
        .into_iter()
        .map(|name| {
            let mut state = XferState::decode(processor)?;
            state.choose_file(0, &name)?;

            let positions = state.positions(controller)?;

            Ok(BankEntry {
                table: name,
                positions,
            })
        })
        .collect()
}

/// Copy the donor's wavetable voice into B on a single-voice discovery preset.
/// Emit the pair and B alone for parallel processing with the original A.
pub fn vst_layer(base: &[u8], donor: &[u8]) -> io::Result<(Vec<u8>, Vec<u8>)> {
    let (processor, controller) = vst_chunks(base)?;
    let mut pair = XferState::decode(processor)?;
    let mut source = XferState::decode(vst_chunks(donor)?.0)?;
    *pair.oscillator(1)? = source.oscillator(0)?.clone();

    let enable = |state: &mut XferState, key: &str, value: f64| -> io::Result<()> {
        let osc = field(&mut state.body, key)?;
        let params = field(osc, "plainParams")?
            .as_map_mut()
            .filter(|p| p.is_empty())
            .ok_or_else(invalid)?;

        params.push(("kParamEnable".into(), Value::Float(value)));

        Ok(())
    };

    enable(&mut pair, "Oscillator1", 1.0)?;
    let both = pack_vst(&pair.clone().encode()?, controller);

    enable(&mut pair, "Oscillator0", 0.0)?;
    let solo = pack_vst(&pair.encode()?, controller);

    Ok((both, solo))
}

fn pack_vst(processor: &[u8], controller: &[u8]) -> Vec<u8> {
    State {
        class_id: INSTRUMENT,
        processor,
        controller: Some(controller),
    }
    .to_bytes()
}

fn vst_chunks(bytes: &[u8]) -> io::Result<(&[u8], &[u8])> {
    let state = State::parse(bytes)?;

    if state.class_id != INSTRUMENT {
        return Err(invalid());
    }

    Ok((state.processor, state.controller.ok_or_else(invalid)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ciborium::cbor;

    fn fixture() -> Patch {
        let header = serde_json::json!({
            "component":"processor",
            "product":"Serum2",
            "productVersion":"2.1.5"
        });

        let body = cbor!({
            "Oscillator0" => {"plainParams" => {}, "WTOsc0" => {"relativePathToWT" => "Test.wav", "plainParams" => {}}},
            "Oscillator1" => {"plainParams" => {}, "WTOsc1" => {}}
        })
        .unwrap();

        let data = XferState { header, body }.encode().unwrap();
        let mut dict = plist::Dictionary::new();

        for (key, id) in [
            ("type", b"aumu"),
            ("manufacturer", b"XFER"),
            ("subtype", b"Xf2X"),
        ] {
            dict.insert(key.into(), u32::from_be_bytes(*id).into());
        }

        dict.insert(PROCESSOR.into(), plist::Value::Data(data));
        dict.insert(
            CONTROLLER.into(),
            plist::Value::Data(b"XferJson\0mock".to_vec()),
        );

        Patch(plist::Value::Dictionary(dict))
    }

    #[test]
    fn updating_a_position_preserves_phase_and_the_other_voice() {
        let init = fixture();
        let mut patch = XferState::decode(init.chunk(PROCESSOR).unwrap()).unwrap();
        let a = patch.oscillator(0).unwrap().clone();
        *patch.oscillator(1).unwrap() =
            cbor!({"plainParams" => {"kParamRandomPhase" => 40.0}}).unwrap();

        patch.set_position(1, 0.).unwrap();
        patch.set_position(1, 0.5).unwrap();
        assert!(patch.set_position(1, f64::NAN).is_err());
        assert_eq!(*patch.oscillator(0).unwrap(), a);

        let params = field(patch.oscillator(1).unwrap(), "plainParams").unwrap();
        assert_eq!(params.as_map().unwrap().len(), 2);
        assert_eq!(
            field(params, "kParamTablePos").unwrap().as_float(),
            Some(128.5)
        );
        assert_eq!(
            field(params, "kParamRandomPhase").unwrap().as_float(),
            Some(40.)
        );
    }

    #[test]
    fn layer_preserves_a_and_copies_the_donor_position_into_b() {
        let patch = fixture();
        let init = XferState::decode(patch.chunk(PROCESSOR).unwrap()).unwrap();
        let controller = patch.chunk(CONTROLLER).unwrap();
        let bank = init.positions(controller).unwrap();
        let (both, solo) = vst_layer(&bank[0], &bank[4]).unwrap();

        for (preset, isolated) in [(&both, false), (&solo, true)] {
            let (data, other) = vst_chunks(preset).unwrap();
            let mut state = XferState::decode(data).unwrap();

            assert_eq!(other, controller);

            for (index, pos) in [(0, 1.0), (1, 128.5)] {
                let params = field(state.oscillator(index).unwrap(), "plainParams").unwrap();

                assert_eq!(
                    field(params, "kParamTablePos").unwrap().as_float(),
                    Some(pos)
                );
            }

            let enable = |state: &mut XferState, key| {
                let osc = field(&mut state.body, key).unwrap();
                let params = field(osc, "plainParams").unwrap();

                field(params, "kParamEnable")
                    .ok()
                    .and_then(|v| v.as_float())
            };

            assert_eq!(enable(&mut state, "Oscillator1"), Some(1.0));
            assert_eq!(enable(&mut state, "Oscillator0"), isolated.then_some(0.0));
            assert!(vst_layer(preset, &bank[0]).is_err());
        }
    }

    #[test]
    fn bank_fixes_phase_and_encodes_both_endpoints() {
        let patch = fixture();
        let init = XferState::decode(patch.chunk(PROCESSOR).unwrap()).unwrap();
        let controller = patch.chunk(CONTROLLER).unwrap();
        let bank = init.positions(controller).unwrap();

        assert_eq!(bank.len(), 9);

        for (index, expected) in [(0, 1.0), (4, 128.5), (8, 256.0)] {
            let (data, other) = vst_chunks(&bank[index]).unwrap();
            let mut state = XferState::decode(data).unwrap();
            let params = field(state.oscillator(0).unwrap(), "plainParams").unwrap();

            assert_eq!(controller, other);
            assert_eq!(
                field(params, "kParamTablePos").unwrap().as_float(),
                Some(expected)
            );
            assert_eq!(
                field(params, "kParamRandomPhase").unwrap().as_float(),
                Some(0.0)
            );
            assert!(state.positions(controller).is_err());
        }
    }

    #[test]
    fn complete_round_trip_retains_both_streams() {
        let original = fixture();
        let bytes = original.aupreset().unwrap();
        let mut patch = Patch::parse(&bytes).unwrap();

        assert_eq!(patch.table(0).unwrap(), "Test.wav");
        assert!(patch.table(1).is_err());

        let vst = patch.vstpreset().unwrap();
        let (processor, controller) = vst_chunks(&vst).unwrap();

        assert_eq!(processor, original.chunk(PROCESSOR).unwrap());
        assert_eq!(controller, original.chunk(CONTROLLER).unwrap());

        patch.import_vst(&vst).unwrap();

        assert_eq!(patch.vstpreset().unwrap(), vst);
    }

    #[test]
    fn reject_wrong_instrument_offsets_and_truncation() {
        let bytes = fixture().vstpreset().unwrap();

        for end in 0..bytes.len() {
            assert!(vst_chunks(&bytes[..end]).is_err());
        }

        for i in [0, 8, 40, bytes.len() - 16, bytes.len() - 1] {
            let mut damaged = bytes.clone();
            damaged[i] ^= 0xff;

            assert!(vst_chunks(&damaged).is_err());
        }

        assert!(XferState::decode(b"XferJson\0short").is_err());
        assert!(Patch::parse(&bytes).is_err());
    }
}
