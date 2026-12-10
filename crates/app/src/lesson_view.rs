use std::time::Duration;

use gpui::{Animation, AnimationExt, Context, Div, FontWeight, Stateful, div, prelude::*, px};
use learning::Lesson;

use crate::Root;
use crate::cards_view;
use crate::theme::{self, Theme};

pub const FADE: Duration = Duration::from_millis(200);

const STEP_SIZE: f32 = 28.;

const STEP_GAP: f32 = 8.;

const SECTION_GAP: f32 = 10.;

const TITLE_SIZE: f32 = 16.;

const TEXT_SIZE: f32 = 14.;

const LINE_HEIGHT: f32 = 20.;

const BUTTON_HEIGHT: f32 = 32.;

const BUTTON_PADDING: f32 = 14.;

const DISABLED_OPACITY: f32 = 0.4;

const PREVIOUS: &str = "‹ Précédent";

const NEXT: &str = "Suivant ›";

const FINISH: &str = "Terminer le module";

const FINISHED: &str = "Module terminé ✓";

pub struct Shown<'a> {
    pub lessons: &'a [Lesson],
    pub current: usize,
    pub changes: usize,
    pub completed: bool,
}

fn finish_label(completed: bool) -> &'static str {
    if completed { FINISHED } else { FINISH }
}

pub fn card(theme: &Theme, shown: &Shown, cx: &mut Context<Root>) -> Div {
    let lesson = &shown.lessons[shown.current];
    let last = shown.lessons.len() - 1;
    let content = content(theme, lesson, cx);
    let content = if shown.changes == 0 {
        content.into_any_element()
    } else {
        // The id changes with the lesson, so each change plays the fade again.
        // Under Reduce motion GPUI renders the end state at once.
        content
            .with_animation(
                ("lesson-fade", shown.changes),
                Animation::new(FADE),
                |content, progress| content.opacity(progress),
            )
            .into_any_element()
    };
    cards_view::card(theme, cards_view::LESSON_TITLE)
        .gap(px(SECTION_GAP))
        .child(steps(theme, shown, cx))
        .child(
            div()
                .id("lesson-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(content),
        )
        .child(navigation(theme, shown.current, last, shown.completed, cx))
}

fn steps(theme: &Theme, shown: &Shown, cx: &mut Context<Root>) -> Div {
    let steps = (0..shown.lessons.len()).map(|index| {
        let is_current = index == shown.current;
        div()
            .id(("lesson-step", index))
            .size(px(STEP_SIZE))
            .flex()
            .flex_none()
            .justify_center()
            .items_center()
            .rounded_full()
            .text_size(px(TEXT_SIZE))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .when(is_current, |step| {
                step.bg(theme.control_text).text_color(theme.menu)
            })
            .when(!is_current, |step| {
                step.bg(theme.control)
                    .text_color(theme.control_text)
                    .hover(|hovered| hovered.bg(theme.control_hover))
            })
            .on_click(cx.listener(move |root, _, _, cx| root.show_lesson(index, cx)))
            .child((index + 1).to_string())
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(STEP_GAP))
        .children(steps)
}

fn content(theme: &Theme, lesson: &Lesson, cx: &mut Context<Root>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SECTION_GAP))
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(TITLE_SIZE))
                .child(lesson.title.clone()),
        )
        .children(lesson.paragraphs.iter().map(|paragraph| {
            div()
                .text_size(px(TEXT_SIZE))
                .line_height(px(LINE_HEIGHT))
                .child(paragraph.clone())
        }))
        .child(
            div().flex().child(
                enabled(
                    theme,
                    button(theme, "lesson-demo", format!("▶ {}", lesson.button)),
                )
                .on_click(cx.listener(|root, _, _, cx| root.play_demo(cx))),
            ),
        )
}

fn navigation(
    theme: &Theme,
    current: usize,
    last: usize,
    completed: bool,
    cx: &mut Context<Root>,
) -> Div {
    let previous = button(theme, "lesson-previous", PREVIOUS.to_owned());
    let next = button(theme, "lesson-next", NEXT.to_owned());
    div()
        .flex()
        .flex_none()
        .justify_between()
        .child(if current == 0 {
            disabled(previous)
        } else {
            enabled(theme, previous)
                .on_click(cx.listener(move |root, _, _, cx| root.show_lesson(current - 1, cx)))
        })
        .child(if current == last {
            enabled(
                theme,
                button(theme, "lesson-complete", finish_label(completed).to_owned()),
            )
            .on_click(cx.listener(|root, _, _, cx| root.toggle_module_completed(cx)))
        } else {
            enabled(theme, next)
                .on_click(cx.listener(move |root, _, _, cx| root.show_lesson(current + 1, cx)))
        })
}

fn button(theme: &Theme, id: &'static str, label: String) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(BUTTON_HEIGHT))
        .px(px(BUTTON_PADDING))
        .flex()
        .items_center()
        .rounded_full()
        .bg(theme.control)
        .text_color(theme.control_text)
        .text_size(px(TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}

fn enabled(theme: &Theme, button: Stateful<Div>) -> Stateful<Div> {
    button
        .cursor_pointer()
        .hover(|hovered| hovered.bg(theme.control_hover))
}

fn disabled(button: Stateful<Div>) -> Stateful<Div> {
    button.opacity(DISABLED_OPACITY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_lesson_button_reads_finish_then_finished() {
        assert_eq!(finish_label(false), "Terminer le module");
        assert_eq!(finish_label(true), "Module terminé ✓");
    }

    #[test]
    fn a_disabled_button_builds_without_setting_hover_twice() {
        let theme = Theme::day();
        disabled(button(&theme, "test", String::new()));
        enabled(&theme, button(&theme, "test", String::new()));
    }
}
