use gpui::{Div, FontWeight, div, prelude::*, px};
use theory::{Notation, Note};

use crate::theme::{self, Theme};

const READOUT_HEIGHT: f32 = 132.;

const HINT: &str = "Clique sur une touche";

const SOLFEGE_SIZE: f32 = 40.;
const SOLFEGE_LINE_HEIGHT: f32 = 50.;

const LETTERS_SIZE: f32 = 18.;
const LETTERS_LINE_HEIGHT: f32 = 24.;

const PILL_PADDING_X: f32 = 36.;
const PILL_PADDING_Y: f32 = 12.;

#[derive(Debug, PartialEq, Eq)]
pub struct Lines {
    pub solfege: String,
    pub letters: String,
}

pub fn lines(note: Note) -> Lines {
    let pitch_class = note.pitch_class();
    let octave = note.octave();
    let line = |notation: Notation| {
        let sharp = pitch_class.name(notation);
        if pitch_class.is_natural() {
            format!("{sharp}{octave}")
        } else {
            let flat = pitch_class.flat_name(notation);
            format!("{sharp}{octave} / {flat}{octave}")
        }
    };
    Lines {
        solfege: line(Notation::Solfege),
        letters: line(Notation::Letters),
    }
}

pub fn readout(theme: &Theme, last_played: Option<Note>) -> impl IntoElement {
    let area = div()
        .h(px(READOUT_HEIGHT))
        .flex()
        .flex_none()
        .items_center()
        .font_family(theme::FONT_TEXT);
    match last_played {
        Some(note) => area.child(pill(note)),
        None => area.text_xl().text_color(theme.text_soft).child(HINT),
    }
}

fn pill(note: Note) -> Div {
    let lines = lines(note);
    div()
        .flex()
        .flex_col()
        .items_center()
        .px(px(PILL_PADDING_X))
        .py(px(PILL_PADDING_Y))
        .rounded_full()
        .bg(theme::note_colour(note.pitch_class()))
        .text_color(theme::INK)
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(SOLFEGE_SIZE))
                .line_height(px(SOLFEGE_LINE_HEIGHT))
                .child(lines.solfege),
        )
        .child(
            div()
                .text_size(px(LETTERS_SIZE))
                .line_height(px(LETTERS_LINE_HEIGHT))
                .child(lines.letters),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines_of(midi: u8) -> (String, String) {
        let lines = lines(Note::from_midi(midi));
        (lines.solfege, lines.letters)
    }

    #[test]
    fn a_natural_note_has_one_name_per_line_with_its_octave() {
        assert_eq!(lines_of(69), ("La4".into(), "A4".into()));
    }

    #[test]
    fn middle_do_is_do4_and_c4() {
        assert_eq!(lines_of(60), ("Do4".into(), "C4".into()));
    }

    #[test]
    fn another_note_shows_both_spellings_sharp_first_with_the_octave_on_each() {
        assert_eq!(lines_of(61), ("Do♯4 / Ré♭4".into(), "C♯4 / D♭4".into()));
    }
}
