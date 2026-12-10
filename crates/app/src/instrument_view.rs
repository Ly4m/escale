use std::time::Instant;

use gpui::{Context, Div, FontWeight, Pixels, div, prelude::*, px};
use learning::Instrument;

use crate::Root;
use crate::glow::Glows;
use crate::playing::Playing;
use crate::theme::{self, Theme};
use crate::{keyboard_view, neck_view, surface};

pub const PANEL_HEIGHT: f32 = 300.;

pub const PANEL_PADDING: f32 = 12.;

const HEADER_HEIGHT: f32 = 40.;

pub const BODY_HEIGHT: f32 = PANEL_HEIGHT - 2. * PANEL_PADDING - HEADER_HEIGHT;

const CAPTION_SIZE: f32 = 13.;

const CAPTION_GAP: f32 = 16.;

const SWITCH_HEIGHT: f32 = 28.;

const SWITCH_PADDING: f32 = 3.;

const SWITCH_SEGMENT_WIDTH: f32 = 84.;

const SWITCH_TEXT_SIZE: f32 = 13.;

pub fn panel(
    theme: &Theme,
    panel_width: Pixels,
    playing: &Playing,
    instrument: Instrument,
    glows: Option<(&Glows, Instant)>,
    note_names: bool,
    cx: &mut Context<Root>,
) -> Div {
    let inner_width = panel_width - px(2. * PANEL_PADDING);
    let body = match instrument.tuning() {
        Some(tuning) => neck_view::neck(
            theme,
            inner_width,
            playing,
            instrument,
            tuning,
            note_names,
            cx,
        ),
        None => keyboard_view::keyboard(theme, inner_width, playing, glows, note_names, cx),
    };
    surface::panel(theme)
        .w(panel_width)
        .h(px(PANEL_HEIGHT))
        .flex_none()
        .p(px(PANEL_PADDING))
        .flex()
        .flex_col()
        .child(header(theme, instrument, note_names, cx))
        .child(body.h(px(BODY_HEIGHT)).flex_none())
}

fn header(theme: &Theme, shown: Instrument, note_names: bool, cx: &mut Context<Root>) -> Div {
    div()
        .h(px(HEADER_HEIGHT))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(CAPTION_GAP))
        .font_family(theme::FONT_TEXT)
        .text_size(px(CAPTION_SIZE))
        .text_color(theme.text_soft)
        .child(instrument_switch(theme, shown, cx))
        .children(
            shown
                .tuning()
                .filter(|_| note_names)
                .map(neck_view::tuning_caption),
        )
}

fn instrument_switch(theme: &Theme, selected: Instrument, cx: &mut Context<Root>) -> Div {
    let segments = Instrument::ALL.into_iter().map(|instrument| {
        let is_selected = instrument == selected;
        div()
            .id(instrument.label())
            .w(px(SWITCH_SEGMENT_WIDTH))
            .h_full()
            .flex()
            .justify_center()
            .items_center()
            .rounded_full()
            .text_size(px(SWITCH_TEXT_SIZE))
            .font_weight(FontWeight::SEMIBOLD)
            .when(is_selected, |segment| {
                segment.bg(theme.control_text).text_color(theme.menu)
            })
            .when(!is_selected, |segment| {
                segment
                    .text_color(theme.control_text)
                    .cursor_pointer()
                    .hover(|hovered| hovered.bg(theme.control_hover))
                    .on_click(cx.listener(move |root, _, _, cx| {
                        root.select_instrument(instrument, cx);
                    }))
            })
            .child(instrument.label())
    });
    div()
        .h(px(SWITCH_HEIGHT + 2. * SWITCH_PADDING))
        .flex_none()
        .flex()
        .items_center()
        .p(px(SWITCH_PADDING))
        .rounded_full()
        .bg(theme.control)
        .children(segments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_fills_what_the_header_and_padding_leave_of_the_300_px_panel() {
        assert_eq!(PANEL_HEIGHT, 300.);
        assert_eq!(BODY_HEIGHT, 236.);
    }
}
