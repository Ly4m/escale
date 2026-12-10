//! Music theory engine: pure data and arithmetic, no UI, no I/O.
//!
//! Everything the app displays about notes is computed here, never typed by
//! hand in a lesson. Scope grows with the modules: for now, only what the
//! "Notes" module needs.

mod keyboard;
pub mod midi;
mod neck;
mod note;

pub use keyboard::{BLACK_KEY_WIDTH, Key, Keyboard};
pub use neck::{Position, Tuning, fret_line};
pub use note::{Notation, Note, ParseNoteError, PitchClass};
