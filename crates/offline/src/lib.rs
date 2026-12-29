//! Non-realtime rendering of a supplied MIDI clip with the installed Serum 2 AU.
pub use music_performance::{BLOCK, Phrase, RATE};

mod patch;
mod unit;
pub use patch::{
    BankEntry, Patch, factory_tables, serum_preset, vst_bank, vst_layer, wavetable_bank,
};
pub use unit::Serum;
