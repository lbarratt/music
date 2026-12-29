//! Local playback and snapshot export for a trusted manifest of MIDI and VST3 chains.
pub mod automation;
mod bridge;
pub mod chains;
mod playback;
mod rpc;
mod wire;

pub use bridge::serve;

#[cfg(test)]
mod integration_tests;
