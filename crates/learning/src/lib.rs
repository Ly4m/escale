//! Learning: everything about teaching that is pure and needs no GUI.
//!
//! Content parsing and placeholder expansion, the quiz, the stage (which
//! instrument is shown and where the quiz is answered) and the progress file.
//! Builds and tests on any OS.

mod content;
mod demo;
mod dice;
mod expand;
mod progress;
mod prompts;
mod quiz;
mod spelling;
mod stage;

pub use content::{ContentError, GearTask, Lesson, Module, Step, notes};
pub use demo::{Moves, moves};
pub use dice::Dice;
pub use progress::Progress;
pub use prompts::{QuizPrompt, RIGHT_FEEDBACK, prompt, wrong_feedback};
pub use quiz::{Outcome, Quiz, QuizState};
pub use spelling::{Lines, arturia_label, inline, note_inline, note_lines, pitch_class_lines};
pub use stage::{AnswerMethod, Instrument, Stage};
