//! Pull stereo audio from a serial chain without opening an audio device.
use super::*;
use std::collections::HashMap;

/// A trusted local module, optional .vstpreset bytes and static parameter overrides.
pub struct Stage<'a> {
    pub bundle: &'a Path,
    pub preset: Option<&'a [u8]>,
    pub changes: &'a [Change],
}

/// Keep all processors on the opening thread. Drop order is significant.
/// Deactivate processing before terminating instances and releasing modules.
pub struct Chain {
    player: process::Player,
    instances: Vec<(PClassInfo, Instance)>,
    inventories: HashMap<usize, Inventory>,
    _modules: Vec<Instrument>,
}

impl Chain {
    /// First stage receives MIDI. Subsequent stages process stereo audio in order.
    /// A repeated bundle shares one factory but each slot has a distinct instance.
    pub fn open(phrase: &Phrase, stages: &[Stage<'_>]) -> io::Result<Self> {
        let mut modules = Vec::new();
        let mut loaded = HashMap::new();
        let mut instances = Vec::new();
        let mut processors = Vec::new();

        for (i, stage) in stages.iter().enumerate() {
            let path = stage.bundle.canonicalize()?;

            let index = match loaded.get(&path) {
                Some(&index) => index,
                None => {
                    let index = modules.len();
                    modules.push(Instrument::open(&path)?);
                    loaded.insert(path, index);

                    index
                }
            };

            let (info, instance) = modules[index].load(stage.preset)?;
            let edits = instance.apply(stage.changes)?;

            let active = process::Active::new(&instance.component, i != 0, &edits)?;
            instances.push((info, instance));
            processors.push(active);
        }

        Ok(Self {
            player: process::Player::new(phrase, processors, Vec::new())?,
            instances,
            inventories: HashMap::new(),
            _modules: modules,
        })
    }

    /// Cache controller metadata on first use. Call before streaming to avoid
    /// the initial enumeration cost on a live slider's first edit. The values
    /// describe the loaded controller state and do not track processor automation.
    pub fn inventory(&mut self, stage: usize) -> io::Result<&Inventory> {
        let (info, instance) = self
            .instances
            .get(stage)
            .ok_or_else(|| io::Error::other("Invalid VST3 stage index"))?;

        if let std::collections::hash_map::Entry::Vacant(entry) = self.inventories.entry(stage) {
            entry.insert(Inventory {
                plugin: text(&info.name),
                class_id: id(info.cid).to_string(),
                parameters: instance.parameters()?,
            });
        }

        Ok(&self.inventories[&stage])
    }

    /// Repeat this phrase's MIDI with continuous transport, tails and processor
    /// state. Configure before pulling any audio. Automation does not repeat.
    pub fn set_looping(&mut self, enabled: bool) -> io::Result<()> {
        self.player.set_looping(enabled)
    }

    /// First writable absolute performance frame for a zero-based stage. This
    /// can be ahead of the returned audio because of downstream plug-in latency.
    pub fn next_frame(&self, stage: usize) -> io::Result<u64> {
        self.player.next_frame(stage)
    }

    /// Submit a single change on the continuous 48 kHz performance timeline.
    /// The last write to a parameter at a given frame wins. Processor delivery
    /// is sample-aligned, though a plug-in may smooth or delay its response.
    /// These queues do not update controller state. Save automation separately.
    pub fn automate(&mut self, stage: usize, frame: u64, change: Change) -> io::Result<()> {
        let parameter = self.inventory(stage)?.find(&change.id.to_string())?;
        let snapped = parameter.change(change.normalized)?;

        self.player.automate(stage, frame, snapped)
    }

    /// Pull at most BLOCK frames. The first call consumes preroll. A caller
    /// should buffer these blocks outside the hardware audio callback.
    pub fn next_block(&mut self) -> io::Result<Option<Vec<[f32; 2]>>> {
        self.player.next_block()
    }

    /// Total processor latency in samples, already removed from the output.
    pub fn latency(&self) -> usize {
        self.player.latency
    }

    pub fn names(&self) -> Vec<String> {
        self.instances
            .iter()
            .map(|(info, _)| text(&info.name))
            .collect()
    }

    /// Let the processors receive the static edits before snapshotting.
    /// Finish before the first note or frame-zero performance automation.
    pub fn initial_snapshots(mut self) -> io::Result<Vec<Vec<u8>>> {
        self.player.preroll()?;

        self.finish()
    }

    /// Stop the chain and capture its current .vstpreset files in serial order.
    pub fn finish(self) -> io::Result<Vec<Vec<u8>>> {
        drop(self.player);

        self.instances
            .iter()
            .map(|(info, instance)| instance.snapshot(id(info.cid)))
            .collect()
    }
}

#[test]
fn empty_chain_requires_an_instrument() {
    let phrase = Phrase {
        frames: BLOCK,
        bpm: 120.0,
        events: Vec::new(),
    };

    assert!(Chain::open(&phrase, &[]).is_err());
}
