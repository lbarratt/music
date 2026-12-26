//! Read VST3 preset state without loading a plug-in. The component and
//! controller payloads are opaque. Other chunks are validated but not exported.
use std::{fmt, io};

/// Four words in the order printed in a VST3 preset's 32-digit class ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClassId(pub [u32; 4]);

impl fmt::Display for ClassId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for word in self.0 {
            write!(f, "{word:08X}")?;
        }

        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct State<'a> {
    pub class_id: ClassId,
    pub processor: &'a [u8],
    pub controller: Option<&'a [u8]>,
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("Invalid VST3 preset. {reason}"),
    )
}

// Only called on fixed-width fields in a checked header or list entry.
fn number(field: &[u8]) -> io::Result<usize> {
    usize::try_from(u64::from_le_bytes(field.try_into().unwrap()))
        .map_err(|_| invalid("Offset or size exceeds address space"))
}

impl<'a> State<'a> {
    /// Follow the chunk directory, including when a host writes metadata,
    /// padding or a different order. Reject ambiguous or overlapping ranges.
    pub fn parse(bytes: &'a [u8]) -> io::Result<Self> {
        let header = bytes.get(..48).ok_or_else(|| invalid("Short header"))?;

        if &header[..8] != b"VST3\x01\0\0\0" {
            return Err(invalid("Expected a version 1 .vstpreset file"));
        }

        let mut words = [0; 4];

        for (word, digits) in words.iter_mut().zip(header[8..40].as_chunks::<8>().0) {
            if !digits.iter().all(u8::is_ascii_hexdigit) {
                return Err(invalid("Malformed class ID"));
            }

            *word = u32::from_str_radix(std::str::from_utf8(digits).unwrap(), 16).unwrap();
        }

        let end = number(&header[40..])?;

        let list = bytes
            .get(end..)
            .filter(|s| end >= 48 && s.len() >= 8 && &s[..4] == b"List")
            .ok_or_else(|| invalid("Missing chunk directory"))?;

        let count = u32::from_le_bytes(list[4..8].try_into().unwrap()) as usize;

        if count > 1024 || list.len() != 8 + count * 20 {
            return Err(invalid("Invalid chunk count or directory size"));
        }

        let mut processor = None;
        let mut controller = None;
        let mut ranges = Vec::new();

        for entry in list[8..].as_chunks::<20>().0 {
            let offset = number(&entry[4..12])?;
            let size = number(&entry[12..])?;

            if offset < 48 || offset > end || size > end - offset {
                return Err(invalid("Chunk outside payload"));
            }

            if size > 0 {
                ranges.push((offset, offset + size));
            }

            let slot = match &entry[..4] {
                b"Comp" => &mut processor,
                b"Cont" => &mut controller,
                _ => continue,
            };

            if slot.replace(&bytes[offset..offset + size]).is_some() {
                return Err(invalid("Duplicate state chunk"));
            }
        }

        ranges.sort_unstable();

        if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
            return Err(invalid("Overlapping chunks"));
        }

        let processor = processor
            .filter(|p| !p.is_empty())
            .ok_or_else(|| invalid("Missing or empty Comp chunk"))?;

        Ok(Self {
            class_id: ClassId(words),
            processor,
            controller,
        })
    }

    /// Build a minimal version 1 preset from the two state streams.
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = b"VST3\x01\0\0\0".to_vec();
        bytes.extend(self.class_id.to_string().as_bytes());

        let controller = self.controller.unwrap_or_default();
        let end = 48 + self.processor.len() + controller.len();

        bytes.extend((end as u64).to_le_bytes());
        bytes.extend(self.processor);
        bytes.extend(controller);
        bytes.extend(b"List");
        bytes.extend((1 + u32::from(self.controller.is_some())).to_le_bytes());

        let mut entry = |tag: &[u8; 4], start: usize, size: usize| {
            bytes.extend(tag);
            bytes.extend((start as u64).to_le_bytes());
            bytes.extend((size as u64).to_le_bytes());
        };

        entry(b"Comp", 48, self.processor.len());

        if self.controller.is_some() {
            entry(b"Cont", 48 + self.processor.len(), controller.len());
        }

        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATE: State<'static> = State {
        class_id: ClassId([0x1234, 0, 0xabcd, u32::MAX]),
        processor: b"abcdef",
        controller: Some(b"gui"),
    };

    #[test]
    fn round_trip_with_and_without_controller() {
        for controller in [STATE.controller, Some(&[][..]), None] {
            let state = State {
                controller,
                ..STATE
            };

            let bytes = state.to_bytes();

            assert_eq!(State::parse(&bytes).unwrap(), state);

            for end in 0..bytes.len() {
                assert!(State::parse(&bytes[..end]).is_err());
            }
        }
    }

    #[test]
    fn reordered_directory_with_metadata() {
        let mut bytes = STATE.to_bytes();
        let mut list = bytes.split_off(57);
        list[4] = 3;
        list[8..].rotate_left(20);
        bytes[40] += 3;
        bytes.extend(b"xml");
        bytes.extend(list);
        bytes.extend(b"Info");
        bytes.extend(57_u64.to_le_bytes());
        bytes.extend(3_u64.to_le_bytes());

        assert_eq!(State::parse(&bytes).unwrap(), STATE);
    }

    #[test]
    fn rejects_unsafe_or_ambiguous_layouts() {
        for (offset, value) in [
            (4, 2),
            (8, b'-'),
            (47, 255),
            (61, 255),
            (69, 0),
            (84, 255),
            (89, 49),
        ] {
            let mut bad = STATE.to_bytes();
            bad[offset] = value;

            assert!(State::parse(&bad).is_err(), "offset {offset}");
        }

        for (offset, tag) in [(65, b"Info"), (85, b"Comp")] {
            let mut bad = STATE.to_bytes();
            bad[offset..offset + 4].copy_from_slice(tag);

            assert!(State::parse(&bad).is_err());
        }
    }
}
