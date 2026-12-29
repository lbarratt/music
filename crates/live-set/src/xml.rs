use super::{Device, MAX_XML, invalid};
use music_vst3::ClassId;
use roxmltree::{Document, Node, ParsingOptions};
use std::{io, ops::Range};

fn child<'a>(parent: Node<'a, '_>, name: &str) -> io::Result<Option<Node<'a, 'a>>> {
    let mut matches = parent.children().filter(|n| n.has_tag_name(name));
    let first = matches.next();

    if matches.next().is_some() {
        return Err(invalid(format!(
            "Duplicate {name} in {}",
            parent.tag_name().name()
        )));
    }

    Ok(first)
}

fn required<'a>(parent: Node<'a, '_>, name: &str) -> io::Result<Node<'a, 'a>> {
    child(parent, name)?
        .ok_or_else(|| invalid(format!("Missing {name} in {}", parent.tag_name().name())))
}

fn value<'a>(parent: Node<'a, '_>, name: &str) -> io::Result<&'a str> {
    required(parent, name)?
        .attribute("Value")
        .ok_or_else(|| invalid(format!("Missing {name} value")))
}

fn uid(node: Node<'_, '_>) -> io::Result<ClassId> {
    let id = required(node, "Uid")?;
    if id.children().filter(Node::is_element).count() != 4 {
        return Err(invalid("Expected four VST3 UID fields"));
    }

    let mut words = [0; 4];

    for (i, word) in words.iter_mut().enumerate() {
        let field = value(id, &format!("Fields.{i}"))?;

        // Live may print the high bit as a signed decimal.
        *word = field
            .parse::<u32>()
            .or_else(|_| field.parse::<i32>().map(|n| n as u32))
            .map_err(|_| invalid("Invalid VST3 UID field"))?;
    }

    Ok(ClassId(words))
}

#[derive(Debug)]
pub(super) struct Chunk {
    pub range: Range<usize>,
    pub bytes: Vec<u8>,
    empty_tag: Option<String>,
}

impl Chunk {
    fn read(node: Node<'_, '_>) -> io::Result<Self> {
        let xml = node.document().input_text();
        let mut range = node.range();
        let element = &xml[range.clone()];

        if !node.has_children() {
            let empty_tag = if element.ends_with("/>") {
                range.start = range.end - 2;

                Some(node.tag_name().name().to_owned())
            } else {
                range.start += element
                    .rfind("</")
                    .ok_or_else(|| invalid("Malformed empty state"))?;
                range.end = range.start;

                None
            };

            return Ok(Self {
                range,
                bytes: Vec::new(),
                empty_tag,
            });
        }

        let text = node.first_child().unwrap();

        if !text.is_text() || text.next_sibling().is_some() {
            return Err(invalid("Expected only hex text in VST3 state"));
        }

        range = text.range();
        let mut bytes = Vec::new();
        let mut high = None;

        for byte in xml[range.clone()]
            .bytes()
            .filter(|b| !b.is_ascii_whitespace())
        {
            let nibble = (byte as char)
                .to_digit(16)
                .ok_or_else(|| invalid("Non-hex VST3 state"))? as u8;

            if let Some(n) = high.take() {
                bytes.push(n << 4 | nibble);
            } else {
                high = Some(nibble);
            }
        }

        if high.is_some() {
            return Err(invalid("Odd number of VST3 hex digits"));
        }

        Ok(Self {
            range,
            bytes,
            empty_tag: None,
        })
    }

    pub fn write(&self, xml: &mut String, bytes: &[u8]) -> io::Result<()> {
        const HEX: &[u8] = b"0123456789ABCDEF";

        if self.empty_tag.is_some() {
            xml.push('>');
        }

        let line = xml.rsplit_once('\n').map_or(xml.as_str(), |(_, tail)| tail);
        let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();

        let rows = bytes.len().div_ceil(40);
        let hex_size = bytes.len().saturating_mul(2);
        let padding = rows.saturating_mul(indent.len() + 2);

        if xml.len().saturating_add(hex_size).saturating_add(padding) > MAX_XML as usize {
            return Err(invalid("State exceeds the Set size limit"));
        }

        for row in bytes.chunks(40) {
            xml.push('\n');
            xml.push_str(&indent);
            xml.push('\t');

            for &byte in row {
                xml.push(HEX[(byte >> 4) as usize] as char);
                xml.push(HEX[(byte & 15) as usize] as char);
            }
        }

        xml.push('\n');
        xml.push_str(&indent);

        if let Some(tag) = &self.empty_tag {
            xml.push_str("</");
            xml.push_str(tag);
            xml.push('>');
        }

        Ok(())
    }
}

fn scan(devices: Node<'_, '_>, track: &str, result: &mut Vec<Device>) -> io::Result<()> {
    for device in devices.children().filter(Node::is_element) {
        if device.has_tag_name("PluginDevice") {
            let desc = required(device, "PluginDesc")?;

            let Some(info) = child(desc, "Vst3PluginInfo")? else {
                continue;
            };

            let preset = required(required(info, "Preset")?, "Vst3Preset")?;
            let class_id = uid(info)?;

            if uid(preset)? != class_id {
                return Err(invalid(format!("Conflicting VST3 UIDs on {track}")));
            }

            result.push(Device {
                track: track.to_owned(),
                plugin: value(info, "Name")?.to_owned(),
                class_id,
                processor: Chunk::read(required(preset, "ProcessorState")?)?,
                controller: child(preset, "ControllerState")?
                    .map(Chunk::read)
                    .transpose()?,
            });
        } else if device.tag_name().name().ends_with("GroupDevice")
            && let Some(branches) = child(device, "Branches")?
        {
            // Descend into rack chains only, never cached preset references.
            for branch in branches.children().filter(Node::is_element) {
                let chain = required(branch, "DeviceChain")?;

                scan(required(chain, "Devices")?, track, result)?;
            }
        }
    }

    Ok(())
}

fn document(xml: &str) -> io::Result<Document<'_>> {
    let options = ParsingOptions {
        nodes_limit: 4_000_000,
        ..Default::default()
    };

    let doc = Document::parse_with_options(xml, options).map_err(|e| invalid(e.to_string()))?;
    let root = doc.root_element();

    if !root.has_tag_name("Ableton")
        || root.attribute("MajorVersion") != Some("5")
        || !root
            .attribute("MinorVersion")
            .is_some_and(|v| v.starts_with("12."))
    {
        return Err(invalid("Expected a Live 12 Set (Ableton schema 5)"));
    }

    Ok(doc)
}

pub(super) fn devices(xml: &str) -> io::Result<Vec<Device>> {
    let doc = document(xml)?;
    let set = required(doc.root_element(), "LiveSet")?;
    let tracks = required(set, "Tracks")?;
    let mut result = Vec::new();

    for track in tracks
        .children()
        .filter(Node::is_element)
        .chain(child(set, "MainTrack")?)
    {
        let name = value(required(track, "Name")?, "EffectiveName")?;
        let chain = required(required(track, "DeviceChain")?, "DeviceChain")?;

        scan(required(chain, "Devices")?, name, &mut result)?;
    }

    Ok(result)
}

/// Select by the already resolved processor's byte offset. Track names may repeat.
pub(super) fn replace_notes(
    xml: &str,
    processor: usize,
    clip: &music_clip::Clip,
) -> io::Result<String> {
    use std::{collections::BTreeMap, fmt::Write};

    let doc = document(xml)?;
    let tracks = required(required(doc.root_element(), "LiveSet")?, "Tracks")?;

    let track = tracks
        .children()
        .find(|n| n.has_tag_name("MidiTrack") && n.range().contains(&processor))
        .ok_or_else(|| invalid("The selected device must be on a MIDI track"))?;

    if value(track, "Freeze")? != "false" {
        return Err(invalid("Cannot edit a frozen track"));
    }

    let mut target = track;

    for tag in [
        "DeviceChain",
        "MainSequencer",
        "ClipTimeable",
        "ArrangerAutomation",
        "Events",
        "MidiClip",
    ] {
        target = required(target, tag)?;
    }

    let number = |node, field| {
        value(node, field)?
            .parse::<f64>()
            .map_err(|_| invalid("Invalid MIDI clip boundary"))
    };

    let span = number(target, "CurrentEnd")? - number(target, "CurrentStart")?;
    let markers = required(target, "Loop")?;

    if !span.is_finite()
        || (span - clip.duration_beats()).abs() > 1e-8
        || number(markers, "StartRelative")? != 0.0
        || number(markers, "LoopStart")? != 0.0
        || number(markers, "LoopEnd")? != clip.duration_beats()
        || value(markers, "LoopOn")? != "false"
        || value(required(target, "GrooveSettings")?, "GrooveId")? != "-1"
    {
        return Err(invalid(
            "Use an equal-length MIDI clip without looping, offsets or groove",
        ));
    }

    let notes = required(target, "Notes")?;
    let expression = required(required(notes, "PerNoteEventStore")?, "EventLists")?;

    if expression.children().any(|n| n.is_element())
        || required(notes, "NoteProbabilityGroups")?
            .children()
            .any(|n| n.is_element())
    {
        return Err(invalid(
            "Cannot replace notes with expression or probability groups",
        ));
    }

    let keys = required(notes, "KeyTracks")?.range();
    let next = required(required(notes, "NoteIdGenerator")?, "NextId")?.range();

    if next.start < keys.end {
        return Err(invalid("Unexpected MIDI note layout"));
    }

    let mut pitches = BTreeMap::new();

    for (i, note) in clip.beat_notes().enumerate() {
        pitches
            .entry(note.pitch)
            .or_insert_with(Vec::new)
            .push((i + 1, note));
    }

    let mut out = String::from(&xml[..keys.start]);
    out.push_str("<KeyTracks>\n");

    for (id, (pitch, events)) in pitches.into_iter().enumerate() {
        writeln!(out, r#"<KeyTrack Id="{id}"><Notes>"#).unwrap();

        for (note_id, note) in events {
            writeln!(
                out,
                r#"<MidiNoteEvent Time="{}" Duration="{}" Velocity="{}" OffVelocity="0" NoteId="{note_id}" />"#,
                note.start, note.duration, note.velocity
            )
            .unwrap();
        }

        writeln!(out, r#"</Notes><MidiKey Value="{pitch}" /></KeyTrack>"#).unwrap();
    }

    out.push_str("</KeyTracks>");
    out.push_str(&xml[keys.end..next.start]);

    write!(out, r#"<NextId Value="{}" />"#, clip.notes.len() + 1).unwrap();
    out.push_str(&xml[next.end..]);

    if out.len() as u64 > MAX_XML {
        return Err(invalid("Result exceeds the Set size limit"));
    }

    Ok(out)
}
