//! Controller metadata is a description of a particular loaded state.
//! Use the stable VST3 ID for edits. Enumeration indices can change.
use super::*;
use ParameterInfo_::ParameterFlags_::*;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Inventory {
    pub plugin: String,
    pub class_id: String,
    pub parameters: Vec<Parameter>,
}

#[derive(Debug, Serialize)]
pub struct Parameter {
    pub index: i32,
    pub id: u32,
    pub title: String,
    pub short_title: String,
    pub units: String,
    pub unit_id: i32,
    pub steps: i32,
    pub flags: i32,
    pub automatable: bool,
    pub read_only: bool,
    pub hidden: bool,
    pub program_change: bool,
    pub list: bool,
    pub bypass: bool,
    pub default_normalized: f64,
    pub normalized: f64,
    pub display: Option<String>,
}

fn string(buffer: &String128) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());

    String::from_utf16_lossy(&buffer[..end])
}

fn display(controller: &ComPtr<IEditController>, id: u32, value: f64) -> Option<String> {
    let mut buffer = [0; 128];

    // The plug-in owns the value conversion. Some controls provide no text.
    let result = unsafe { controller.getParamStringByValue(id, value, &mut buffer) };

    (result == kResultOk).then(|| string(&buffer))
}

impl Instance {
    pub(super) fn controller(&self) -> io::Result<&ComPtr<IEditController>> {
        self.controller
            .as_ref()
            .ok_or_else(|| io::Error::other("No VST3 edit controller"))
    }

    pub(super) fn parameters(&self) -> io::Result<Vec<Parameter>> {
        let controller = self.controller()?;
        let count = unsafe { controller.getParameterCount() };

        if !(0..=100_000).contains(&count) {
            return Err(io::Error::other("Unexpected VST3 parameter count"));
        }

        let mut parameters = Vec::with_capacity(count as usize);

        for index in 0..count {
            // ParameterInfo contains only primitive values and UTF-16 arrays.
            let mut info = unsafe { std::mem::zeroed::<ParameterInfo>() };

            check(
                unsafe { controller.getParameterInfo(index, &mut info) },
                "getParameterInfo",
            )?;

            let normalized = unsafe { controller.getParamNormalized(info.id) };
            let flag = |bit| info.flags & bit != 0;

            parameters.push(Parameter {
                index,
                id: info.id,
                title: string(&info.title),
                short_title: string(&info.shortTitle),
                units: string(&info.units),
                unit_id: info.unitId,
                steps: info.stepCount,
                flags: info.flags,
                automatable: flag(kCanAutomate),
                read_only: flag(kIsReadOnly),
                hidden: flag(kIsHidden),
                program_change: flag(kIsProgramChange),
                list: flag(kIsList),
                bypass: flag(kIsBypass),
                default_normalized: info.defaultNormalizedValue,
                normalized,
                display: display(controller, info.id, normalized),
            });
        }

        Ok(parameters)
    }
}

impl Instrument {
    /// Enumerate after restoring the component and controller, without playback.
    pub fn inventory(&self, preset: Option<&[u8]>) -> io::Result<Inventory> {
        let (info, instance) = self.load(preset)?;

        Ok(Inventory {
            plugin: text(&info.name),
            class_id: id(info.cid).to_string(),
            parameters: instance.parameters()?,
        })
    }
}

/// A single VST3 base value. Changes do not remove a patch's own modulations.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Change {
    pub id: u32,
    pub normalized: f64,
}

#[derive(Debug, Serialize)]
pub struct Applied {
    pub id: u32,
    pub title: String,
    pub before: f64,
    pub before_display: Option<String>,
    pub requested: f64,
    pub readback: f64,
    pub display: Option<String>,
}

impl Parameter {
    /// Exclude bank switches, bypass, and hidden, read-only or non-automatable controls.
    pub fn editable(&self) -> bool {
        self.automatable && !self.hidden && !self.read_only && !self.program_change && !self.bypass
    }

    pub fn change(&self, normalized: f64) -> io::Result<Change> {
        if !self.editable() {
            return Err(io::Error::other(format!(
                "{} is unavailable for edits",
                self.title
            )));
        }

        if !(0.0..=1.0).contains(&normalized) {
            return Err(io::Error::other("Expected a normalized value in [0, 1]"));
        }

        // Snap stepped parameters before sending the same point to both halves.
        let normalized = if self.steps > 0 {
            let steps = f64::from(self.steps);

            (normalized * steps).round() / steps
        } else {
            normalized
        };

        Ok(Change {
            id: self.id,
            normalized,
        })
    }
}

impl Inventory {
    pub fn find(&self, selector: &str) -> io::Result<&Parameter> {
        let id = selector.parse::<u32>().ok();

        let mut matches = self.parameters.iter().filter(|p| match id {
            Some(id) => p.id == id,
            None => p.title.eq_ignore_ascii_case(selector),
        });

        match (matches.next(), matches.next()) {
            (Some(p), None) => Ok(p),
            (None, _) => Err(io::Error::other(format!(
                "Unknown VST3 parameter {selector:?}"
            ))),
            _ => Err(io::Error::other(format!(
                "Ambiguous VST3 parameter {selector:?}, specify the numeric ID"
            ))),
        }
    }
}

impl Instance {
    pub(super) fn apply(&self, changes: &[Change]) -> io::Result<Vec<Applied>> {
        if changes.is_empty() {
            return Ok(Vec::new());
        }

        let controller = self.controller()?;
        let parameters = self.parameters()?;
        let mut seen = std::collections::HashSet::new();
        let mut targets = Vec::new();

        for change in changes {
            let id = change.id;

            if !seen.insert(id) {
                return Err(io::Error::other(format!("Duplicate VST3 edit for ID {id}")));
            }

            let mut entries = parameters.iter().filter(|p| p.id == id);

            let (Some(p), None) = (entries.next(), entries.next()) else {
                return Err(io::Error::other(format!(
                    "Missing or ambiguous VST3 ID {id}"
                )));
            };

            targets.push((p, p.change(change.normalized)?));
        }

        for (_, change) in &targets {
            check(
                unsafe { controller.setParamNormalized(change.id, change.normalized) },
                "setParamNormalized",
            )?;
        }

        let mut results = Vec::new();

        for (p, change) in targets {
            let readback = unsafe { controller.getParamNormalized(p.id) };

            if !(0.0..=1.0).contains(&readback) {
                return Err(io::Error::other(format!(
                    "Invalid controller readback for {}",
                    p.title
                )));
            }

            results.push(Applied {
                id: p.id,
                title: p.title.clone(),
                before: p.normalized,
                before_display: p.display.clone(),
                requested: change.normalized,
                readback,
                display: display(controller, p.id, readback),
            });
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_stop_at_nul_or_the_buffer_end() {
        let mut buffer = [65; 128];

        assert_eq!(string(&buffer), "A".repeat(128));

        buffer[..4].copy_from_slice(&[0x0394, 0xd83c, 0xdfb9, 0]);

        assert_eq!(string(&buffer), "Δ🎹");
    }

    fn parameter(id: u32, title: &str) -> Parameter {
        Parameter {
            index: 0,
            id,
            title: title.into(),
            short_title: String::new(),
            units: String::new(),
            unit_id: 0,
            steps: 0,
            flags: kCanAutomate,
            automatable: true,
            read_only: false,
            hidden: false,
            program_change: false,
            list: false,
            bypass: false,
            default_normalized: 0.0,
            normalized: 0.0,
            display: None,
        }
    }

    #[test]
    fn select_by_id_or_unique_full_title() {
        let inventory = Inventory {
            plugin: "Test".into(),
            class_id: String::new(),
            parameters: vec![
                parameter(7, "Pitch Bend"),
                parameter(45, "Pitch Bend"),
                parameter(10, "A Fine"),
            ],
        };

        assert_eq!(inventory.find("a fine").unwrap().id, 10);
        assert_eq!(inventory.find("45").unwrap().title, "Pitch Bend");
        assert!(inventory.find("Pitch Bend").is_err());
        assert!(inventory.find("Fine").is_err());
        assert!(inventory.find("0").is_err());
    }

    #[test]
    fn normalize_before_sending_to_controller_and_processor() {
        let mut p = parameter(42, "Test");

        for invalid in [f64::NAN, f64::INFINITY, -0.1, 1.001] {
            assert!(p.change(invalid).is_err());
        }

        assert_eq!(p.change(0.59).unwrap().normalized, 0.59);

        p.steps = 4;

        assert_eq!(p.change(0.59).unwrap().normalized, 0.5);
        assert_eq!(p.change(1.0).unwrap().normalized, 1.0);
        assert_eq!(p.change(0.0).unwrap().normalized, 0.0);
    }

    #[test]
    fn scan_points_are_ordered_aligned_and_validated() {
        let mut p = parameter(19, "Scan");
        p.steps = 4;

        let points = process::schedule(2 * BLOCK, &p, &[(0, 0.0), (BLOCK, 0.59)]).unwrap();

        assert_eq!(points[1].0, BLOCK);
        assert_eq!(points[1].1.id, 19);
        assert_eq!(points[1].1.normalized, 0.5);

        for invalid in [
            vec![],
            vec![(0, 0.0), (0, 1.0)],
            vec![(BLOCK, 1.0), (0, 0.0)],
            vec![(BLOCK + 1, 0.0)],
            vec![(2 * BLOCK, 0.0)],
            vec![(0, f64::NAN)],
        ] {
            assert!(process::schedule(2 * BLOCK, &p, &invalid).is_err());
        }

        p.read_only = true;

        assert!(process::schedule(BLOCK, &p, &[(0, 0.0)]).is_err());
    }

    #[test]
    fn refuse_protected_parameters() {
        let protected = [
            Parameter {
                automatable: false,
                ..parameter(1, "CC")
            },
            Parameter {
                hidden: true,
                ..parameter(2, "Hidden")
            },
            Parameter {
                read_only: true,
                ..parameter(3, "Read only")
            },
            Parameter {
                program_change: true,
                ..parameter(4, "Bank")
            },
            Parameter {
                bypass: true,
                ..parameter(5, "Bypass")
            },
        ];

        for p in protected {
            assert!(p.change(0.5).is_err());
        }
    }
}
