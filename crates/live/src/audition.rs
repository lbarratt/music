//! Plan the two mute edits for the saved Light +18 lab arrangements.
//! The host validates clip and device identity against the selected objects
//! and applies the plan synchronously. Planning never contacts Live.

pub const CLIP: &str = "Archie Light +18";
pub const DEVICE: &str = "Serum 2";

#[derive(Debug, Clone)]
pub struct Track {
    pub name: String,
    pub muted: bool,
    pub solo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Patch,
    Reference,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MuteEdit {
    pub index: usize,
    pub expected: bool,
    pub muted: bool,
}

#[derive(Debug)]
pub struct Plan {
    pub patch: usize,
    pub reference: usize,
    pub group: usize,
    pub active_after: Source,
    pub edits: Vec<MuteEdit>,
}

/// Match exactly one of the two saved track labels. Never guess by index,
/// switch an ambiguous pair, change the full mix or clear a user's solos.
pub fn plan(tracks: &[Track], requested: Option<Source>) -> Result<Plan, String> {
    let unique = |names: &[&str]| {
        let mut matches = tracks
            .iter()
            .enumerate()
            .filter(|(_, track)| names.contains(&track.name.as_str()));

        match (matches.next(), matches.next()) {
            (Some((index, _)), None) => Ok(index),
            _ => Err(format!(
                "Expected exactly one track named {}",
                names.join(" or ")
            )),
        }
    };

    let patch = unique(&["Serum 2 - Light +18", CLIP])?;
    let reference = unique(&["Bass Archie"])?;
    let full = unique(&["Source Full Track"])?;
    let group = unique(&["Source Track Stems"])?;

    if !tracks[full].muted || tracks[group].muted || tracks.iter().any(|track| track.solo) {
        return Err("Expected muted full mix, active stem group and no soloed tracks".into());
    }

    let current = match (tracks[patch].muted, tracks[reference].muted) {
        (false, true) => Source::Patch,
        (true, false) => Source::Reference,
        _ => return Err("Expected exactly one active bass source".into()),
    };

    let active_after = requested.unwrap_or(current);
    let mut edits = Vec::new();

    if active_after != current {
        let (outgoing, incoming) = match current {
            Source::Patch => (patch, reference),
            Source::Reference => (reference, patch),
        };

        // Mute first so both sources can never briefly play together.
        for index in [outgoing, incoming] {
            edits.push(MuteEdit {
                index,
                expected: tracks[index].muted,
                muted: index == outgoing,
            });
        }
    }

    Ok(Plan {
        patch,
        reference,
        group,
        active_after,
        edits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracks() -> Vec<Track> {
        [
            ("Bass Archie", true),
            ("Source Full Track", true),
            ("Serum 2 - Light +18", false),
            ("Source Track Stems", false),
        ]
        .into_iter()
        .map(|(name, muted)| Track {
            name: name.into(),
            muted,
            solo: false,
        })
        .collect()
    }

    #[test]
    fn inspection_and_reselection_are_read_only() {
        for name in [CLIP, "Serum 2 - Light +18"] {
            let mut tracks = tracks();
            tracks[2].name = name.into();

            for target in [None, Some(Source::Patch)] {
                let plan = plan(&tracks, target).unwrap();

                assert_eq!(plan.active_after, Source::Patch);
                assert!(plan.edits.is_empty());
            }
        }
    }

    #[test]
    fn switch_and_reverse_only_change_the_matching_pair() {
        let mut tracks = tracks();

        for (target, indices) in [(Source::Reference, [2, 0]), (Source::Patch, [0, 2])] {
            let proposed = plan(&tracks, Some(target)).unwrap();

            assert_eq!(proposed.active_after, target);
            assert_eq!(proposed.edits.len(), 2);

            for (edit, index) in proposed.edits.iter().zip(indices) {
                assert_eq!(edit.index, index);
                assert_eq!(edit.expected, tracks[index].muted);
                assert_ne!(edit.muted, edit.expected);

                tracks[index].muted = edit.muted;
            }

            assert!(plan(&tracks, Some(target)).unwrap().edits.is_empty());
        }
    }

    #[test]
    fn missing_duplicate_or_renamed_tracks_are_rejected() {
        for index in 0..tracks().len() {
            let mut tracks = tracks();
            let track = tracks.remove(index);

            assert!(plan(&tracks, None).is_err());

            tracks.push(track.clone());
            tracks.push(track);

            assert!(plan(&tracks, None).is_err());

            tracks.pop();
            tracks.last_mut().unwrap().name.push_str(" Copy");

            assert!(plan(&tracks, None).is_err());
        }

        let mut tracks = tracks();

        tracks.push(Track {
            name: CLIP.into(),
            ..tracks[2].clone()
        });

        assert!(plan(&tracks, None).is_err());
    }

    #[test]
    fn unexpected_mix_states_are_rejected() {
        for index in 0..tracks().len() {
            let mut tracks = tracks();
            tracks[index].muted = !tracks[index].muted;

            assert!(plan(&tracks, Some(Source::Reference)).is_err());
        }

        let mut tracks = tracks();
        tracks[0].solo = true;

        assert!(plan(&tracks, Some(Source::Patch)).is_err());
    }
}
