//! The same tick automation drives live audio and offline snapshot checks.
//! Frame numbers remain absolute across loops, including after a seek.
use music_audio::Stereo;
use music_performance::BLOCK;
use music_vst3_host::{Chain, Change};
use std::io;

pub(crate) struct Event {
    pub wrap_only: bool,
    pub stage: usize,
    pub frame: u64,
    pub change: Change,
}

pub(crate) struct Playback {
    pub chain: Chain,
    controls: Vec<Option<Vec<u32>>>,
    pub events: Vec<Event>,
    cycle: Option<u64>,
    frames: u64,
    looping: bool,
}

impl Playback {
    pub fn new(
        mut chain: Chain,
        controls: Vec<Option<Vec<u32>>>,
        events: Vec<Event>,
        frames: usize,
        looping: bool,
    ) -> io::Result<Self> {
        chain.set_looping(looping)?;

        // Inventory reads can be expensive. Keep them off the drag path.
        for (slot, ids) in controls.iter().flatten().enumerate() {
            if !ids.is_empty() {
                chain.inventory(slot)?;
            }
        }

        Ok(Self {
            chain,
            controls,
            cycle: (!events.is_empty()).then_some(0),
            events,
            frames: frames as u64,
            looping,
        })
    }

    pub fn automate(
        &mut self,
        stage: usize,
        control: usize,
        value: f64,
        frame: Option<u64>,
    ) -> io::Result<(u64, f64)> {
        let id = self
            .controls
            .get(stage)
            .and_then(Option::as_ref)
            .and_then(|ids| ids.get(control))
            .ok_or_else(|| io::Error::other("Unknown or bypassed control"))?;

        let slot = self.controls[..stage].iter().flatten().count();
        let next = self.chain.next_frame(slot)?;
        let at = frame.unwrap_or(next);

        if at >= next + self.frames {
            return Err(io::Error::other("Schedule within the next phrase"));
        }

        let change = self
            .chain
            .inventory(slot)?
            .find(&id.to_string())?
            .change(value)?;

        self.chain.automate(slot, at, change)?;

        Ok((at, change.normalized))
    }

    pub fn next_block(&mut self) -> io::Result<Option<Vec<Stereo>>> {
        // The first call can also consume latency compensation blocks. Slot 0
        // is always furthest ahead. Queue every cycle intersecting that work.
        if self.cycle.is_some() {
            let horizon = self.chain.next_frame(0)? + (BLOCK + self.chain.latency()) as u64;

            while let Some(start) = self.cycle.filter(|&frame| frame < horizon) {
                for event in &self.events {
                    if start == 0 && event.wrap_only {
                        continue;
                    }

                    self.chain
                        .automate(event.stage, start + event.frame, event.change)?;
                }

                self.cycle = self.looping.then_some(start + self.frames);
            }
        }

        self.chain.next_block()
    }
}
