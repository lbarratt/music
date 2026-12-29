use super::*;
use std::fs;

const PATCH: State<'static> = State {
    class_id: ClassId([1, 2, 3, u32::MAX]),
    processor: &[0, 4, 255],
    controller: Some(&[0xab, 0xcd]),
};

fn instance() -> String {
    let uid = r#"<Uid><Fields.0 Value="1"/><Fields.1 Value="2"/><Fields.2 Value="3"/><Fields.3 Value="-1"/></Uid>"#;

    format!(
        r#"<PluginDevice><PluginDesc><Vst3PluginInfo>
        <Name Value="Mock Synth"/>{uid}
        <Preset><Vst3Preset>{uid}
        <ControllerState>  0a Bc </ControllerState>
        <!-- unmanaged data must survive -->
        <ProcessorState>0011</ProcessorState>
        </Vst3Preset></Preset>
        </Vst3PluginInfo></PluginDesc></PluginDevice>"#
    )
}

fn fixture(devices: &str) -> String {
    format!(
        r#"<Ableton MajorVersion="5" MinorVersion="12.0_12402"><LiveSet>
        <Tracks><MidiTrack Id="33">
            <Name><EffectiveName Value="A &amp; B 🎛"/></Name>
            <DeviceChain><DeviceChain><Devices>{devices}</Devices></DeviceChain></DeviceChain>
            <LastPresetRef>{}</LastPresetRef>
        </MidiTrack></Tracks></LiveSet></Ableton>"#,
        instance()
    )
}

#[test]
fn scoped_edit_preserves_surrounding_xml_and_other_instances() {
    let rack = format!(
        "<InstrumentGroupDevice><Branches><InstrumentBranch><DeviceChain><Devices>{}</Devices></DeviceChain></InstrumentBranch></Branches></InstrumentGroupDevice>",
        instance()
    );

    let xml = fixture(&(instance() + &rack));
    let set = LiveSet::parse(xml.clone()).unwrap();

    assert_eq!(set.devices().len(), 2);
    assert!(set.select(Some("A & B 🎛"), None, None).is_err());
    assert!(set.select(None, Some("Wrong"), Some(1)).is_err());
    assert!(set.select(None, None, Some(2)).is_err());

    let index = set
        .select(Some("A & B 🎛"), Some("Mock Synth"), Some(1))
        .unwrap();

    let edited = set.with_state(index, PATCH).unwrap();

    assert_eq!(edited.devices()[index].state(), PATCH);
    assert_eq!(edited.devices()[0].state(), set.devices()[0].state());
    assert_eq!(
        set.devices()[index].state().controller,
        Some(&[10, 188][..])
    );

    assert_eq!(set.xml, xml);

    let mut restored = edited.xml.clone();
    let before = &set.devices()[index];
    let after = &edited.devices()[index];

    for (new, old) in [
        (&after.processor, &before.processor),
        (
            after.controller.as_ref().unwrap(),
            before.controller.as_ref().unwrap(),
        ),
    ] {
        restored.replace_range(new.range.clone(), &xml[old.range.clone()]);
    }

    assert_eq!(restored, xml);
}

#[test]
fn refuses_wrong_plugin_malformed_state_and_unsupported_schema() {
    let xml = fixture(&instance());
    let set = LiveSet::parse(xml.clone()).unwrap();

    let wrong = State {
        class_id: ClassId([9; 4]),
        ..PATCH
    };

    assert!(set.with_state(0, wrong).is_err());
    assert!(set.with_state(1, PATCH).is_err());
    assert!(
        set.with_state(
            0,
            State {
                controller: None,
                ..PATCH
            }
        )
        .is_err()
    );

    for broken in [
        xml.replace("12.0_", "11.0_"),
        xml.replacen("Fields.1 Value=\"2\"", "Fields.1 Value=\"3\"", 1),
        xml.replace("0011", "A00"),
        xml.replace("0011", "zz"),
        xml.replace("0011", "<Child/>"),
        xml.replace("0011", "00</ProcessorState><ProcessorState>00"),
        xml.replace("Vst3Preset", "Unknown"),
        xml.replace("Fields.3", "Unknown"),
        xml.replace("</Uid>", "<Fields.4 Value=\"0\"/></Uid>"),
    ] {
        assert!(LiveSet::parse(broken).is_err());
    }
}

#[test]
fn empty_and_absent_controller_are_distinct() {
    for tag in [
        "<ControllerState />",
        "<ControllerState></ControllerState>",
        "",
    ] {
        let xml = fixture(&instance().replace("<ControllerState>  0a Bc </ControllerState>", tag));
        let set = LiveSet::parse(xml).unwrap();

        if tag.is_empty() {
            let mono = State {
                controller: None,
                ..PATCH
            };

            assert!(set.with_state(0, PATCH).is_err());
            assert_eq!(set.with_state(0, mono).unwrap().devices()[0].state(), mono);
        } else {
            assert_eq!(
                set.with_state(0, PATCH).unwrap().devices()[0].state(),
                PATCH
            );
        }
    }
}

#[test]
fn verified_gzip_copy_never_overwrites_input_or_output() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input.als");
    let output = dir.path().join("copy.als");
    let xml = fixture(&instance());
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());

    encoder.write_all(xml.as_bytes()).unwrap();

    let source = encoder.finish().unwrap();

    fs::write(&input, &source).unwrap();

    let edited = LiveSet::open(&input).unwrap().with_state(0, PATCH).unwrap();

    assert!(edited.save_copy(&input).is_err());
    edited.save_copy(&output).unwrap();
    assert!(edited.save_copy(&output).is_err());
    assert_eq!(fs::read(&input).unwrap(), source);
    assert_eq!(LiveSet::open(&output).unwrap().devices()[0].state(), PATCH);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    assert!(LiveSet::read(&source[..source.len() - 1]).is_err());
    assert!(LiveSet::read([&source[..], b"junk"].concat().as_slice()).is_err());
}

fn midi_fixture() -> String {
    let sequencer = r#"<Freeze Value="false" /><DeviceChain>
        <MainSequencer><ClipTimeable><ArrangerAutomation><Events>
        <MidiClip Time="5"><CurrentStart Value="5"/><CurrentEnd Value="7"/>
        <Loop><LoopStart Value="0"/><StartRelative Value="0"/>
        <LoopEnd Value="2"/><LoopOn Value="false"/></Loop>
        <GrooveSettings><GrooveId Value="-1"/></GrooveSettings>
        <Notes><KeyTracks/><PerNoteEventStore><EventLists/></PerNoteEventStore>
        <NoteProbabilityGroups/><NoteIdGenerator><NextId Value="1"/></NoteIdGenerator>
        </Notes></MidiClip></Events></ArrangerAutomation></ClipTimeable>
        </MainSequencer><DeviceChain>"#;

    fixture(&instance()).replacen("<DeviceChain><DeviceChain>", sequencer, 1)
}

fn midi_bytes() -> Vec<u8> {
    let note = |pitch, start, velocity| music_clip::Note {
        pitch,
        start,
        duration: 48,
        velocity,
    };

    let clip = music_clip::Clip {
        ppq: 96,
        length: 192,
        notes: vec![note(66, 24, 23), note(57, 24, 80), note(57, 72, 105)],
    };

    music_clip::encode(&clip, 120.0).unwrap()
}

#[test]
fn midi_and_patch_keep_clip_placement_and_adjacent_strikes() {
    let original = LiveSet::parse(midi_fixture()).unwrap();
    let preset = original.with_state(0, PATCH).unwrap();
    let edited = preset.with_midi(0, &midi_bytes()).unwrap();

    assert_eq!(edited.devices()[0].state(), PATCH);
    assert!(edited.xml.contains(r#"<MidiClip Time="5">"#));
    assert!(edited.xml.contains(r#"<NextId Value="4" />"#));
    assert!(original.xml.contains("<KeyTracks/>"));

    let doc = roxmltree::Document::parse(&edited.xml).unwrap();

    let rows = doc
        .descendants()
        .filter(|n| n.has_tag_name("MidiNoteEvent"))
        .map(|n| {
            let track = n.parent().unwrap().parent().unwrap();
            let key = track
                .children()
                .find(|k| k.has_tag_name("MidiKey"))
                .unwrap();
            let attr = |field| n.attribute(field).unwrap();

            (
                key.attribute("Value").unwrap(),
                attr("Time"),
                attr("Duration"),
                attr("Velocity"),
                attr("NoteId"),
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(
        rows,
        [
            ("57", "0.25", "0.5", "80", "1"),
            ("57", "0.75", "0.5", "105", "3"),
            ("66", "0.25", "0.5", "23", "2"),
        ]
    );
}

#[test]
fn refuse_ambiguous_or_incompatible_midi_destinations() {
    for (from, to) in [
        ("MidiTrack", "AudioTrack"),
        ("<Freeze Value=\"false\"", "<Freeze Value=\"true\""),
        ("<Events>", "<Events><MidiClip/>"),
        ("CurrentEnd Value=\"7\"", "CurrentEnd Value=\"8\""),
        ("LoopOn Value=\"false\"", "LoopOn Value=\"true\""),
        ("StartRelative Value=\"0\"", "StartRelative Value=\"1\""),
        ("GrooveId Value=\"-1\"", "GrooveId Value=\"1\""),
        ("<EventLists/>", "<EventLists><EventList/></EventLists>"),
        (
            "<NoteProbabilityGroups/>",
            "<NoteProbabilityGroups><Group/></NoteProbabilityGroups>",
        ),
    ] {
        let xml = midi_fixture().replace(from, to);
        let set = LiveSet::parse(xml).unwrap();

        assert!(set.with_midi(0, &midi_bytes()).is_err(), "{to}");
    }
}
