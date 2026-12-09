//! Music theory engine: pure data and arithmetic, no UI, no I/O.
//!
//! Everything the app displays about notes is computed here, never typed by
//! hand in a lesson. Scope grows with the modules: for now, only what the
//! "Notes" module needs.

mod fretboard;
mod note;

pub use fretboard::{Position, Tuning};
pub use note::{Notation, Note, PitchClass};
