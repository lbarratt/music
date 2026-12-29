//! Frame-domain automation shared between the recorder, player and CLI.
//! Documents contain only catalog identities and exposed values, never paths.
use prost::Message;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

const MAX_POINTS: usize = 2048;

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Automation {
    #[prost(uint32, tag = "1")]
    pub version: u32,
    #[prost(string, tag = "2")]
    pub performance: String,
    #[prost(string, tag = "3")]
    pub chain: String,
    #[prost(uint32, tag = "4")]
    pub rate: u32,
    #[prost(uint64, tag = "5")]
    pub frames: u64,
    #[prost(message, repeated, tag = "6")]
    pub stages: Vec<Stage>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(bool, tag = "2")]
    pub bypass: bool,
    #[prost(message, repeated, tag = "3")]
    pub controls: Vec<Lane>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lane {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(uint32, tag = "2")]
    pub id: u32,
    #[prost(double, tag = "3")]
    pub initial: f64,
    #[prost(message, repeated, tag = "4")]
    pub points: Vec<Point>,
}

#[derive(Clone, Copy, PartialEq, Message, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    #[prost(uint64, tag = "1")]
    pub frame: u64,
    #[prost(double, tag = "2")]
    pub value: f64,
}

impl Automation {
    pub fn read(path: &Path) -> io::Result<Self> {
        if fs::metadata(path)?.len() > 2_000_000 {
            return Err(io::Error::other("Take exceeds 2 MB"));
        }

        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    /// The CLI chooses the destination directory. Never accept a path over RPC.
    pub(crate) fn save_new(&self, directory: &Path) -> io::Result<String> {
        let bytes = serde_json::to_vec_pretty(self)?;

        for index in 1..=9999 {
            let name = format!("take-{index:04}.automation.json");

            match fs::File::create_new(directory.join(&name)) {
                Ok(mut file) => {
                    file.write_all(&bytes)?;

                    return Ok(name);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }

        Err(io::Error::other("Take directory is full"))
    }

    pub(crate) fn count(&self) -> usize {
        self.stages
            .iter()
            .flat_map(|s| &s.controls)
            .map(|l| l.points.len())
            .sum()
    }

    pub(crate) fn validate(&self, expected: &Self) -> io::Result<()> {
        if self.version != expected.version
            || self.performance != expected.performance
            || self.chain != expected.chain
            || self.rate != expected.rate
            || self.frames != expected.frames
            || self.stages.len() != expected.stages.len()
            || self.count() > MAX_POINTS
            || self.stages.first().is_none_or(|s| s.bypass)
            || self.encoded_len() > 60_000
        {
            return Err(io::Error::other(
                "Take does not match this performance or exceeds the recording limits",
            ));
        }

        for (stage, target) in self.stages.iter().zip(&expected.stages) {
            if stage.name != target.name || stage.controls.len() != target.controls.len() {
                return Err(io::Error::other("Take does not match the stage layout"));
            }

            for (lane, control) in stage.controls.iter().zip(&target.controls) {
                if lane.id != control.id
                    || lane.name != control.name
                    || !(0.0..=1.0).contains(&lane.initial)
                    || (stage.bypass && !lane.points.is_empty())
                {
                    return Err(io::Error::other("Invalid or bypassed automation control"));
                }

                if lane
                    .points
                    .iter()
                    .any(|p| p.frame >= self.frames || !(0.0..=1.0).contains(&p.value))
                    || lane
                        .points
                        .windows(2)
                        .any(|pair| pair[0].frame >= pair[1].frame)
                {
                    return Err(io::Error::other(
                        "Expected increasing frames within the phrase and values in [0, 1]",
                    ));
                }
            }
        }

        Ok(())
    }

    // Check capacity before changing the processor so no accepted edit is lost.
    pub(crate) fn check_capacity(&self) -> io::Result<()> {
        if self.count() >= MAX_POINTS {
            return Err(io::Error::other(
                "Take reached 2,048 points. Finish the pass.",
            ));
        }

        Ok(())
    }

    pub(crate) fn record(&mut self, stage: usize, control: usize, point: Point) {
        // Indices, time and normalized value have been accepted by Playback.
        let points = &mut self.stages[stage].controls[control].points;

        match points.binary_search_by_key(&point.frame, |p| p.frame) {
            Ok(index) => points[index] = point,
            Err(index) => points.insert(index, point),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> Automation {
        Automation {
            version: 1,
            performance: "Fixture".into(),
            chain: "Test".into(),
            rate: 48000,
            frames: 1025,
            stages: vec![Stage {
                name: "Synth".into(),
                bypass: false,
                controls: vec![Lane {
                    name: "Level".into(),
                    id: 0,
                    initial: 0.4,
                    points: vec![],
                }],
            }],
        }
    }

    #[test]
    fn same_frame_replaces_previous_value_and_files_are_append_only() {
        let mut doc = empty();

        for (frame, value) in [(513, 0.3), (0, 0.1), (513, 0.7)] {
            doc.record(0, 0, Point { frame, value });
        }

        doc.validate(&empty()).unwrap();
        assert_eq!(doc.count(), 2);
        assert_eq!(
            doc.stages[0].controls[0].points[1],
            Point {
                frame: 513,
                value: 0.7
            }
        );

        let dir = tempfile::tempdir().unwrap();
        let first = doc.save_new(dir.path()).unwrap();
        let second = empty().save_new(dir.path()).unwrap();
        assert_ne!(first, second);
        assert_eq!(Automation::read(&dir.path().join(first)).unwrap(), doc);
    }

    #[test]
    fn reject_mismatched_bypassed_and_invalid_lanes() {
        let mut doc = empty();
        doc.stages[0].controls[0].id = 42;
        assert!(doc.validate(&empty()).is_err());

        for (frame, value) in [(1025, 0.), (513, 1.1), (513, f64::NAN), (0, 0.3)] {
            let mut doc = empty();
            doc.stages[0].controls[0].points = vec![
                Point {
                    frame: 0,
                    value: 0.1,
                },
                Point { frame, value },
            ];
            assert!(doc.validate(&empty()).is_err());
        }

        let mut doc = empty();
        doc.stages[0].bypass = true;
        assert!(doc.validate(&empty()).is_err());
    }
}
