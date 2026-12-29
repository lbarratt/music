//! Offline, copy-only edits to gzip-compressed Ableton Live 12 Sets.
//! Splice VST3 state or an Arrangement clip's note data by XML byte range.
//! No Live process, plug-in binary or vendor-specific state decoder is needed.
mod xml;

#[cfg(test)]
mod tests;

use flate2::{Compression, bufread::GzDecoder, write::GzEncoder};
use music_vst3::{ClassId, State};
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;
use xml::Chunk;

const MAX_XML: u64 = 256 * 1024 * 1024;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// A single instance in document order. Indices are local to this Set.
#[derive(Debug)]
pub struct Device {
    pub track: String,
    pub plugin: String,
    pub class_id: ClassId,
    processor: Chunk,
    controller: Option<Chunk>,
}

impl Device {
    pub fn state(&self) -> State<'_> {
        State {
            class_id: self.class_id,
            processor: &self.processor.bytes,
            controller: self.controller.as_ref().map(|chunk| chunk.bytes.as_slice()),
        }
    }
}

pub struct LiveSet {
    xml: String,
    devices: Vec<Device>,
}

impl LiveSet {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::read(File::open(path)?)
    }

    pub fn read(source: impl Read) -> io::Result<Self> {
        let mut gzip = GzDecoder::new(BufReader::new(source));
        let mut xml = String::new();

        gzip.by_ref().take(MAX_XML + 1).read_to_string(&mut xml)?;

        if xml.len() as u64 > MAX_XML || !gzip.into_inner().fill_buf()?.is_empty() {
            return Err(invalid("Oversized Set or trailing gzip data"));
        }

        Self::parse(xml)
    }

    fn parse(xml: String) -> io::Result<Self> {
        let devices = xml::devices(&xml)?;

        Ok(Self { xml, devices })
    }

    pub fn devices(&self) -> &[Device] {
        &self.devices
    }

    /// Require a unique exact match. An explicit index can disambiguate
    /// duplicate track names or repeated instances of the same plug-in.
    pub fn select(
        &self,
        track: Option<&str>,
        plugin: Option<&str>,
        index: Option<usize>,
    ) -> io::Result<usize> {
        let mut matches = self.devices.iter().enumerate().filter(|(i, device)| {
            index.is_none_or(|n| n == *i)
                && track.is_none_or(|s| s == device.track)
                && plugin.is_none_or(|s| s == device.plugin)
        });

        let (i, _) = matches
            .next()
            .ok_or_else(|| invalid("No matching VST3 device"))?;

        if matches.next().is_some() {
            return Err(invalid(
                "Ambiguous VST3 selection. Specify a track or device index",
            ));
        }

        Ok(i)
    }

    /// Return a new Set. Never merge controller state from two different patches.
    pub fn with_state(&self, index: usize, state: State<'_>) -> io::Result<Self> {
        let device = self
            .devices
            .get(index)
            .ok_or_else(|| invalid("No such device"))?;

        if device.class_id != state.class_id {
            return Err(invalid(format!(
                "Class ID mismatch. {} expects {}, preset contains {}",
                device.plugin, device.class_id, state.class_id
            )));
        }

        if state.processor.is_empty() {
            return Err(invalid("Empty VST3 processor state"));
        }

        let mut edits = vec![(&device.processor, state.processor)];

        match (&device.controller, state.controller) {
            (Some(chunk), Some(bytes)) => edits.push((chunk, bytes)),
            (Some(chunk), None) if !chunk.bytes.is_empty() => {
                return Err(invalid("Preset lacks this device's controller state"));
            }
            (None, Some(bytes)) if !bytes.is_empty() => {
                return Err(invalid("Set lacks a controller state field"));
            }
            _ => {}
        }

        edits.sort_by_key(|(chunk, _)| chunk.range.start);

        let mut xml = String::new();
        let mut cursor = 0;

        for (chunk, bytes) in edits {
            xml.push_str(&self.xml[cursor..chunk.range.start]);
            chunk.write(&mut xml, bytes)?;
            cursor = chunk.range.end;
        }

        xml.push_str(&self.xml[cursor..]);

        if xml.len() as u64 > MAX_XML {
            return Err(invalid("Result exceeds the Set size limit"));
        }

        let edited = Self::parse(xml)?;
        let actual = edited
            .devices
            .get(index)
            .ok_or_else(|| invalid("Missing device after state replacement"))?
            .state();

        if actual.processor != state.processor
            || actual.controller.unwrap_or_default() != state.controller.unwrap_or_default()
        {
            return Err(invalid("Edited VST3 state failed verification"));
        }

        Ok(edited)
    }

    /// Replace the sole, full-length Arrangement clip's notes on a VST3 track.
    /// Keep its placement, name and the Set's tempo. Ignore SMF tempo metadata.
    pub fn with_midi(&self, index: usize, midi: &[u8]) -> io::Result<Self> {
        let device = self
            .devices
            .get(index)
            .ok_or_else(|| invalid("No such device"))?;

        let clip = music_clip::decode(midi).map_err(invalid)?;
        let xml = xml::replace_notes(&self.xml, device.processor.range.start, &clip)?;

        Self::parse(xml)
    }

    /// Stage beside the destination and check the compressed copy before
    /// publishing it. Even a concurrent creator cannot be overwritten.
    pub fn save_copy(&self, output: impl AsRef<Path>) -> io::Result<()> {
        let path = output.as_ref();
        let mut staging = NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
        let mut gzip = GzEncoder::new(&mut staging, Compression::default());

        gzip.write_all(self.xml.as_bytes())?;
        gzip.finish()?;
        staging.as_file().sync_all()?;

        if Self::read(staging.reopen()?)?.xml != self.xml {
            return Err(invalid("Saved Set failed verification"));
        }

        staging.persist_noclobber(path).map_err(|e| e.error)?;

        Ok(())
    }
}
