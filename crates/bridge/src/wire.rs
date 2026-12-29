//! Prost bindings for music.v1 in player.proto. Keep the field numbers stable.

#[derive(Clone, PartialEq, prost::Message)]
pub struct Request {
    #[prost(oneof = "request::Command", tags = "1, 2, 3, 4, 5, 6, 8")]
    pub command: Option<request::Command>,
}

pub mod request {
    #[derive(Clone, PartialEq, prost::Oneof)]
    pub enum Command {
        #[prost(message, tag = "1")]
        Catalog(super::Empty),
        #[prost(message, tag = "2")]
        Start(super::Start),
        #[prost(message, tag = "3")]
        Automate(super::Automate),
        #[prost(message, tag = "4")]
        Pull(super::Session),
        #[prost(message, tag = "5")]
        Stop(super::Session),
        #[prost(message, tag = "6")]
        Shutdown(super::Empty),
        #[prost(message, tag = "8")]
        Save(crate::automation::Automation),
    }
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Empty {}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Session {
    #[prost(uint64, tag = "1")]
    pub session: u64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Start {
    #[prost(uint32, tag = "1")]
    pub performance: u32,
    #[prost(uint32, tag = "2")]
    pub chain: u32,
    #[prost(bool, repeated, tag = "3")]
    pub bypass: Vec<bool>,
    #[prost(message, repeated, tag = "4")]
    pub values: Vec<Values>,
    #[prost(bool, tag = "5")]
    pub reference: bool,
    #[prost(uint64, tag = "6")]
    pub offset: u64,
    #[prost(bool, tag = "7")]
    pub looping: bool,
    #[prost(bool, tag = "8")]
    pub record: bool,
    #[prost(message, optional, tag = "9")]
    pub automation: Option<crate::automation::Automation>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Stopped {
    #[prost(message, optional, tag = "1")]
    pub recording: Option<crate::automation::Automation>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Saved {
    #[prost(string, tag = "1")]
    pub name: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Values {
    #[prost(double, repeated, tag = "1")]
    pub values: Vec<f64>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Automate {
    #[prost(uint64, tag = "1")]
    pub session: u64,
    #[prost(uint32, tag = "2")]
    pub stage: u32,
    #[prost(uint32, tag = "3")]
    pub control: u32,
    #[prost(double, tag = "4")]
    pub value: f64,
    #[prost(uint64, optional, tag = "5")]
    pub frame: Option<u64>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Reply {
    #[prost(oneof = "reply::Result", tags = "1, 2, 3, 4, 5, 6, 7, 8")]
    pub result: Option<reply::Result>,
}

pub mod reply {
    #[derive(Clone, PartialEq, prost::Oneof)]
    pub enum Result {
        #[prost(message, tag = "1")]
        Catalog(super::Catalog),
        #[prost(message, tag = "2")]
        Started(super::Started),
        #[prost(message, tag = "3")]
        Applied(super::Applied),
        #[prost(bytes, tag = "4")]
        Audio(Vec<u8>),
        #[prost(message, tag = "5")]
        Stopped(super::Stopped),
        #[prost(message, tag = "6")]
        Shutdown(super::Empty),
        #[prost(string, tag = "7")]
        Error(String),
        #[prost(message, tag = "8")]
        Saved(super::Saved),
    }
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Started {
    #[prost(uint64, tag = "1")]
    pub session: u64,
    #[prost(uint64, tag = "2")]
    pub frames: u64,
    #[prost(uint64, tag = "3")]
    pub latency: u64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Applied {
    #[prost(uint64, tag = "1")]
    pub frame: u64,
    #[prost(double, tag = "2")]
    pub value: f64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Catalog {
    #[prost(uint32, tag = "1")]
    pub rate: u32,
    #[prost(message, repeated, tag = "2")]
    pub performances: Vec<Performance>,
    #[prost(message, repeated, tag = "3")]
    pub chains: Vec<Chain>,
    #[prost(bool, tag = "4")]
    pub saving: bool,
    #[prost(message, repeated, tag = "5")]
    pub auditions: Vec<Audition>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Audition {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(message, required, tag = "2")]
    pub automation: crate::automation::Automation,
    #[prost(double, tag = "3")]
    pub gain: f64,
    #[prost(double, tag = "4")]
    pub reference_gain: f64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Performance {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(uint64, tag = "2")]
    pub frames: u64,
    #[prost(double, tag = "3")]
    pub bpm: f64,
    #[prost(uint32, tag = "4")]
    pub ppq: u32,
    #[prost(message, repeated, tag = "5")]
    pub notes: Vec<Note>,
    #[prost(double, tag = "6")]
    pub start_beat: f64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Note {
    #[prost(uint32, tag = "1")]
    pub pitch: u32,
    #[prost(uint32, tag = "2")]
    pub velocity: u32,
    #[prost(uint32, tag = "3")]
    pub start: u32,
    #[prost(uint32, tag = "4")]
    pub duration: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Chain {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(message, repeated, tag = "2")]
    pub stages: Vec<Stage>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Stage {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(message, repeated, tag = "2")]
    pub controls: Vec<Control>,
    #[prost(message, repeated, tag = "3")]
    pub cues: Vec<Cue>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cue {
    #[prost(string, tag = "1")]
    pub performance: String,
    #[prost(string, tag = "2")]
    pub name: String,
    #[prost(uint64, tag = "3")]
    pub frame: u64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Control {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(double, tag = "2")]
    pub value: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    // These request bytes come from @music/player-client after the Connect B marker.
    // The empty row must survive so stage two cannot shift into stage one.
    #[test]
    fn browser_start_preserves_stage_indexes_and_loop_flag() {
        let bytes = &[
            0x12, 32, 8, 1, 16, 0, 26, 2, 0, 1, 34, 2, 10, 0, 34, 10, 10, 8, 0, 0, 0, 0, 0, 0,
            0xe0, 0x3f, 40, 0, 48, 0x95, 0xf6, 10, 56, 1,
        ];

        let expected = Start {
            performance: 1,
            chain: 0,
            bypass: vec![false, true],
            values: vec![Values::default(), Values { values: vec![0.5] }],
            reference: false,
            offset: 178_965,
            looping: true,
            ..Default::default()
        };

        assert_eq!(
            Request::decode(bytes.as_slice()).unwrap().command,
            Some(request::Command::Start(expected))
        );
    }

    #[test]
    fn live_and_scheduled_frame_zero_are_distinct_at_full_session_width() {
        for frame in [None, Some(0), Some(123456)] {
            let mut command = vec![
                8, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1, 16, 1, 24, 0, 33, 0, 0, 0, 0, 0,
                0, 0xe0, 0x3f,
            ];

            match frame {
                Some(0) => command.extend([40, 0]),
                Some(_) => command.extend([40, 0xc0, 0xc4, 7]),
                None => {}
            }

            let expected = Automate {
                session: u64::MAX,
                stage: 1,
                control: 0,
                value: 0.5,
                frame,
            };

            assert_eq!(Automate::decode(command.as_slice()).unwrap(), expected);
        }
    }

    #[test]
    fn empty_audio_packet_preserves_its_oneof_discriminator() {
        let reply = Reply {
            result: Some(reply::Result::Audio(Vec::new())),
        };

        assert_eq!(reply.encode_to_vec(), [0x22, 0]);
        assert!(Reply::decode(&[0x22, 2, 0][..]).is_err());
    }
}
