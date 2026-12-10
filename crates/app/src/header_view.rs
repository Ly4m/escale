use gpui::{Context, Div, FontWeight, div, prelude::*, px};

use crate::Root;
use crate::picker::Picker;
use crate::picker_view;
use crate::theme::{self, Theme};

pub const HEADER_HEIGHT: f32 = 56.;

const TITLE: &str = "eScale";

const SOON: &str = "bientôt";

const MODULES: [(&str, bool); 5] = [
    ("Notes", true),
    ("Intervalles", false),
    ("Gammes", false),
    ("Accords", false),
    ("Rythme", false),
];

const PATH_HEIGHT: f32 = 40.;

const PATH_PADDING_X: f32 = 8.;

const PATH_GAP: f32 = 10.;

const TITLE_SIZE: f32 = 22.;

const TITLE_PADDING_X: f32 = 8.;

const MODULE_HEIGHT: f32 = 28.;

const MODULE_PADDING_X: f32 = 12.;

const MODULE_GAP: f32 = 6.;

const MODULE_TEXT_SIZE: f32 = 13.;

const TAG_SIZE: f32 = 10.;

const TAG_PADDING_X: f32 = 6.;

pub fn header(theme: &Theme, picker: &Picker, cx: &mut Context<Root>) -> Div {
    div()
        .h(px(HEADER_HEIGHT))
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .child(module_path(theme))
        .child(picker_view::bar(theme, picker, cx))
}

fn module_path(theme: &Theme) -> Div {
    div()
        .h(px(PATH_HEIGHT))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(PATH_GAP))
        .px(px(PATH_PADDING_X))
        .rounded_full()
        .bg(theme.control)
        .font_family(theme::FONT_TEXT)
        .text_color(theme.control_text)
        .child(
            div()
                .px(px(TITLE_PADDING_X))
                .font_family(theme::FONT_DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(TITLE_SIZE))
                .child(TITLE),
        )
        .children(
            MODULES
                .iter()
                .map(|&(name, available)| module(theme, name, available)),
        )
}

fn module(theme: &Theme, name: &'static str, available: bool) -> Div {
    div()
        .h(px(MODULE_HEIGHT))
        .px(px(MODULE_PADDING_X))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(MODULE_GAP))
        .rounded_full()
        .text_size(px(MODULE_TEXT_SIZE))
        .whitespace_nowrap()
        .when(available, |item| {
            item.font_weight(FontWeight::SEMIBOLD)
                .bg(theme.control_text)
                .text_color(theme.menu)
        })
        .when(!available, |item| {
            item.text_color(theme.text_soft).child(name).child(
                div()
                    .px(px(TAG_PADDING_X))
                    .rounded_full()
                    .bg(theme.control_hover)
                    .text_size(px(TAG_SIZE))
                    .child(SOON),
            )
        })
        .when(available, |item| item.child(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_is_the_only_module_available_and_comes_first() {
        assert_eq!(MODULES[0], ("Notes", true));
        assert!(MODULES[1..].iter().all(|(_, available)| !available));
    }

    #[test]
    fn the_four_next_modules_are_listed_in_order() {
        let names: Vec<_> = MODULES[1..].iter().map(|(name, _)| *name).collect();
        assert_eq!(names, ["Intervalles", "Gammes", "Accords", "Rythme"]);
    }
}
