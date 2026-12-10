use gpui::{Div, FontWeight, div, prelude::*, px};

use crate::surface;
use crate::theme::{self, Theme};

pub const GAP: f32 = 16.;

const CARD_PADDING: f32 = 16.;

const TITLE_SIZE: f32 = 15.;

pub const LESSON_TITLE: &str = "Leçon";

pub const QUIZ_TITLE: &str = "Quiz : trouve la note";

pub const GEAR_TITLE: &str = "À faire sur ton matos";

pub fn row(lesson: Div, quiz: Div, gear: Div) -> Div {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .gap(px(GAP))
        .child(lesson)
        .child(quiz)
        .child(gear)
}

pub fn card(theme: &Theme, title: &'static str) -> Div {
    surface::panel(theme)
        .flex_1()
        .min_w_0()
        .p(px(CARD_PADDING))
        .flex()
        .flex_col()
        .font_family(theme::FONT_TEXT)
        .text_color(theme.control_text)
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(TITLE_SIZE))
                .child(title),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cards_are_lesson_quiz_and_gear_in_that_order() {
        assert_eq!(
            [LESSON_TITLE, QUIZ_TITLE, GEAR_TITLE],
            ["Leçon", "Quiz : trouve la note", "À faire sur ton matos"]
        );
    }
}
