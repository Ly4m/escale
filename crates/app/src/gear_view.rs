use std::collections::BTreeSet;

use gpui::{Context, Div, FontWeight, HighlightStyle, Stateful, StyledText, div, prelude::*, px};
use learning::GearTask;

use crate::Root;
use crate::cards_view;
use crate::theme::Theme;

const SECTION_GAP: f32 = 10.;

const ROW_GAP: f32 = 10.;

const ROW_PADDING: f32 = 6.;

const TEXT_SIZE: f32 = 14.;

const LINE_HEIGHT: f32 = 20.;

const NOTE_SIZE: f32 = 12.;

const CHECKBOX_SIZE: f32 = 18.;

const CHECKBOX_BORDER: f32 = 2.;

const CHECKBOX_TOP: f32 = 1.;

const CHECK: &str = "✓";

const CHECK_SIZE: f32 = 13.;

pub const NOTE: &str = "Tes cases cochées, ton record, ton instrument, ton clavier MIDI et les modules terminés restent sur ce Mac.";

pub struct Shown<'a> {
    pub tasks: &'a [GearTask],
    pub done: &'a BTreeSet<String>,
}

pub fn card(theme: &Theme, shown: &Shown, cx: &mut Context<Root>) -> Div {
    let rows = shown
        .tasks
        .iter()
        .enumerate()
        .map(|(index, task)| row(theme, index, task, shown.done.contains(&task.id), cx));
    cards_view::card(theme, cards_view::GEAR_TITLE)
        .gap(px(SECTION_GAP))
        .child(
            div()
                .id("gear-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(div().flex().flex_col().children(rows)),
        )
        .child(
            div()
                .flex_none()
                .text_size(px(NOTE_SIZE))
                .text_color(theme.text_soft)
                .child(NOTE),
        )
}

fn row(
    theme: &Theme,
    index: usize,
    task: &GearTask,
    done: bool,
    cx: &mut Context<Root>,
) -> Stateful<Div> {
    let id = task.id.clone();
    div()
        .id(("gear-task", index))
        .flex()
        .gap(px(ROW_GAP))
        .py(px(ROW_PADDING))
        .cursor_pointer()
        .text_size(px(TEXT_SIZE))
        .line_height(px(LINE_HEIGHT))
        .when(done, |row| row.text_color(theme.text_soft))
        .on_click(cx.listener(move |root, _, _, cx| root.toggle_gear(&id, cx)))
        .child(checkbox(theme, done))
        .child(div().flex_1().min_w_0().child(label(task)))
}

fn label(task: &GearTask) -> StyledText {
    let gear_end = task.gear.len();
    StyledText::new(format!("{} : {}", task.gear, task.text)).with_highlights([(
        0..gear_end,
        HighlightStyle {
            font_weight: Some(FontWeight::SEMIBOLD),
            ..Default::default()
        },
    )])
}

fn checkbox(theme: &Theme, done: bool) -> Div {
    div()
        .mt(px(CHECKBOX_TOP))
        .size(px(CHECKBOX_SIZE))
        .flex_none()
        .flex()
        .justify_center()
        .items_center()
        .rounded(px(4.))
        .border(px(CHECKBOX_BORDER))
        .border_color(if done {
            theme.control_text
        } else {
            theme.text_soft
        })
        .when(done, |checkbox| {
            checkbox
                .bg(theme.control_text)
                .text_color(theme.menu)
                .text_size(px(CHECK_SIZE))
                .font_weight(FontWeight::BOLD)
                .child(CHECK)
        })
}
