use gpui::{
    BoxShadow, Context, Div, FontWeight, MouseButton, deferred, div, point, prelude::*, px,
};

use crate::Root;
use crate::picker::{Picker, Port};
use crate::theme::{self, Theme};

const INVITATION: &str = "Choisir un clavier MIDI";

const RESCAN: &str = "Rechercher";

const NO_PORT: &str = "Aucun clavier MIDI détecté";

const CARET: &str = "▾";

const BAR_GAP: f32 = 8.;

const CONTROL_HEIGHT: f32 = 32.;

const CONTROL_PADDING_X: f32 = 14.;

const TEXT_SIZE: f32 = 13.;

const PILL_MAX_WIDTH: f32 = 320.;

const PILL_GAP: f32 = 8.;

const LIST_GAP: f32 = 6.;

const LIST_MAX_WIDTH: f32 = 360.;

const LIST_PADDING: f32 = 4.;

const LIST_RADIUS: f32 = 10.;

const LIST_SHADOW_DROP: f32 = 6.;

const LIST_SHADOW_BLUR: f32 = 20.;

const ROW_HEIGHT: f32 = 30.;

const ROW_PADDING_X: f32 = 10.;

const ROW_RADIUS: f32 = 6.;

const ROW_GAP: f32 = 8.;

const MARK_SIZE: f32 = 6.;

pub fn bar(theme: &Theme, picker: &Picker, cx: &mut Context<Root>) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(BAR_GAP))
        .font_family(theme::FONT_TEXT)
        .text_size(px(TEXT_SIZE))
        .text_color(theme.control_text)
        .child(div().relative().map(|dropdown| {
            let pill = pill(theme, picker);
            if picker.is_list_open() {
                dropdown
                    .child(pill)
                    .child(deferred(list_closed_by_any_click_outside(
                        theme, picker, cx,
                    )))
            } else {
                dropdown.child(pill.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|root, _, _, cx| root.open_port_list(cx)),
                ))
            }
        }))
        .child(control(theme).child(RESCAN).on_mouse_down(
            MouseButton::Left,
            cx.listener(|root, _, _, cx| root.rescan(cx)),
        ))
}

fn control(theme: &Theme) -> Div {
    div()
        .h(px(CONTROL_HEIGHT))
        .px(px(CONTROL_PADDING_X))
        .flex()
        .flex_none()
        .items_center()
        .rounded_full()
        .bg(theme.control)
        .hover(|control| control.bg(theme.control_hover))
        .cursor_pointer()
}

fn pill(theme: &Theme, picker: &Picker) -> Div {
    let text = match picker.chosen() {
        Some(port) => port.name.clone(),
        None => INVITATION.to_owned(),
    };
    control(theme)
        .max_w(px(PILL_MAX_WIDTH))
        .gap(px(PILL_GAP))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(text),
        )
        .child(CARET)
}

fn list_closed_by_any_click_outside(theme: &Theme, picker: &Picker, cx: &mut Context<Root>) -> Div {
    let rows: Vec<Div> = picker
        .ports()
        .iter()
        .map(|port| row(theme, port, picker.is_chosen(port), cx))
        .collect();
    div()
        .absolute()
        .top_full()
        .right_0()
        .mt(px(LIST_GAP))
        .min_w_full()
        .max_w(px(LIST_MAX_WIDTH))
        .p(px(LIST_PADDING))
        .flex()
        .flex_col()
        .rounded(px(LIST_RADIUS))
        .bg(theme.menu)
        .shadow(vec![BoxShadow {
            color: theme.panel_shadow,
            offset: point(px(0.), px(LIST_SHADOW_DROP)),
            blur_radius: px(LIST_SHADOW_BLUR),
            spread_radius: px(0.),
            inset: false,
        }])
        .occlude()
        .on_mouse_down_out(cx.listener(|root, _, _, cx| root.close_port_list(cx)))
        .when(rows.is_empty(), |list| {
            list.child(line().text_color(theme.text_soft).child(NO_PORT))
        })
        .children(rows)
}

fn line() -> Div {
    div()
        .h(px(ROW_HEIGHT))
        .px(px(ROW_PADDING_X))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(ROW_GAP))
        .rounded(px(ROW_RADIUS))
        .whitespace_nowrap()
}

fn row(theme: &Theme, port: &Port, is_chosen: bool, cx: &mut Context<Root>) -> Div {
    let id = port.id.clone();
    let mark = div()
        .size(px(MARK_SIZE))
        .flex_none()
        .rounded_full()
        .when(is_chosen, |mark| mark.bg(theme.control_text));
    line()
        .hover(|row| row.bg(theme.menu_hover))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |root, _, _, cx| root.pick_port(&id, cx)),
        )
        .child(mark)
        .child(div().min_w_0().truncate().child(port.name.clone()))
}
