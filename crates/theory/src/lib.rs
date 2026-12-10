//! Music theory engine: pure data and arithmetic, no UI, no I/O.

mod keyboard;
pub mod midi;
mod neck;
mod note;

pub use keyboard::{BLACK_KEY_WIDTH, Key, Keyboard};
pub use neck::{Position, Tuning, fret_line};
pub use note::{Notation, Note, ParseNoteError, PitchClass};
