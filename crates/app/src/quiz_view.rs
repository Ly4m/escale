use std::f32::consts::PI;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, Div, FontWeight, SharedString, Stateful, div, prelude::*, px,
};
use learning::{
    AnswerMethod, Quiz, QuizPrompt, QuizState, RIGHT_FEEDBACK, pitch_class_lines, prompt,
    wrong_feedback,
};
use theory::PitchClass;

use crate::Root;
use crate::cards_view;
use crate::theme::{self, Theme};

pub const PAUSE: Duration = Duration::from_millis(750);

const SHAKE: Duration = Duration::from_millis(300);

const FADE_IN: Duration = Duration::from_millis(200);

const SHAKE_DISTANCE: f32 = 8.;

const SHAKE_WOBBLES: f32 = 3.;

const PULSE_DEPTH: f32 = 0.35;

const SECTION_GAP: f32 = 8.;

const TEXT_SIZE: f32 = 13.;

const PROMPT_LINE_HEIGHT: f32 = 18.;

const SELECTOR_HEIGHT: f32 = 26.;

const SELECTOR_PADDING: f32 = 3.;

const SELECTOR_SEGMENT_WIDTH: f32 = 96.;

const SOLFEGE_SIZE: f32 = 28.;

const SOLFEGE_LINE_HEIGHT: f32 = 34.;

const LETTERS_SIZE: f32 = 14.;

const LETTERS_LINE_HEIGHT: f32 = 18.;

const PILL_PADDING_X: f32 = 28.;

const PILL_PADDING_Y: f32 = 4.;

const STAT_VALUE_SIZE: f32 = 18.;

const STAT_LABEL_SIZE: f32 = 11.;

const BUTTON_HEIGHT: f32 = 32.;

const BUTTON_PADDING: f32 = 18.;

const UNASKED: &str = "?";

const START: &str = "Commencer";

const STOP: &str = "Arrêter";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
    Right,
    Wrong(PitchClass),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Still,
    FadeIn,
    Pulse,
    Shake,
}

pub struct LineInputs {
    pub state: QuizState,
    pub method: AnswerMethod,
    pub midi_port_open: bool,
    pub feedback: Option<Feedback>,
    pub stopped_by_learner: bool,
}

pub fn line(inputs: &LineInputs) -> String {
    match inputs.feedback {
        Some(Feedback::Right) => RIGHT_FEEDBACK.to_owned(),
        Some(Feedback::Wrong(played)) => wrong_feedback(played),
        None => prompt(match inputs.state {
            QuizState::Off if inputs.stopped_by_learner => QuizPrompt::Paused,
            QuizState::Off => QuizPrompt::Idle,
            QuizState::Asking { .. } | QuizState::Found { .. } => {
                QuizPrompt::asking(inputs.method, inputs.midi_port_open)
            }
        })
        .to_owned(),
    }
}

pub struct Shown<'a> {
    pub quiz: &'a Quiz,
    pub method: AnswerMethod,
    pub midi_port_open: bool,
    pub feedback: Option<Feedback>,
    pub stopped_by_learner: bool,
    pub motion: Motion,
    pub motion_count: usize,
}

pub fn card(theme: &Theme, shown: &Shown, cx: &mut Context<Root>) -> Div {
    let quiz = shown.quiz;
    let line = line(&LineInputs {
        state: quiz.state(),
        method: shown.method,
        midi_port_open: shown.midi_port_open,
        feedback: shown.feedback,
        stopped_by_learner: shown.stopped_by_learner,
    });
    let running = quiz.state() != QuizState::Off;
    cards_view::card(theme, cards_view::QUIZ_TITLE)
        .gap(px(SECTION_GAP))
        .child(selector(theme, shown.method, cx))
        .child(question(theme, shown))
        .child(
            div()
                .flex_none()
                .flex()
                .justify_center()
                .text_center()
                .text_size(px(TEXT_SIZE))
                .line_height(px(PROMPT_LINE_HEIGHT))
                .child(SharedString::from(line)),
        )
        .child(stats(theme, quiz))
        .child(
            div()
                .flex_none()
                .flex()
                .justify_center()
                .child(start_stop(theme, running, cx)),
        )
}

fn selector(theme: &Theme, selected: AnswerMethod, cx: &mut Context<Root>) -> Div {
    let segments = AnswerMethod::ALL.into_iter().map(|method| {
        let is_selected = method == selected;
        div()
            .id(("answer-method", method as usize))
            .w(px(SELECTOR_SEGMENT_WIDTH))
            .h_full()
            .flex()
            .justify_center()
            .items_center()
            .rounded_full()
            .text_size(px(TEXT_SIZE))
            .font_weight(FontWeight::SEMIBOLD)
            .when(is_selected, |segment| {
                segment.bg(theme.control_text).text_color(theme.menu)
            })
            .when(!is_selected, |segment| {
                segment
                    .text_color(theme.control_text)
                    .cursor_pointer()
                    .hover(|hovered| hovered.bg(theme.control_hover))
                    .on_click(cx.listener(move |root, _, _, cx| root.answer_on(method, cx)))
            })
            .child(method.label())
    });
    div().flex_none().flex().justify_center().child(
        div()
            .h(px(SELECTOR_HEIGHT + 2. * SELECTOR_PADDING))
            .flex()
            .items_center()
            .p(px(SELECTOR_PADDING))
            .rounded_full()
            .bg(theme.control)
            .children(segments),
    )
}

fn question(theme: &Theme, shown: &Shown) -> Div {
    let area = div()
        .flex_1()
        .min_h_0()
        .flex()
        .justify_center()
        .items_center();
    let Some(target) = shown.quiz.target() else {
        return area.child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(SOLFEGE_SIZE))
                .text_color(theme.text_soft)
                .child(UNASKED),
        );
    };
    let lines = pitch_class_lines(target);
    let pill = div()
        .flex()
        .flex_col()
        .items_center()
        .px(px(PILL_PADDING_X))
        .py(px(PILL_PADDING_Y))
        .rounded_full()
        .bg(theme::note_colour(target))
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
        );
    area.child(moving(pill, shown.motion, shown.motion_count))
}

/// A new `count` is a new GPUI animation id, so the effect plays again; under
/// Reduce motion GPUI renders the end state at once.
fn moving(pill: Div, motion: Motion, count: usize) -> gpui::AnyElement {
    match motion {
        Motion::Still => pill.into_any_element(),
        Motion::FadeIn => pill
            .with_animation(
                ("question-fade", count),
                Animation::new(FADE_IN),
                |pill, progress| pill.opacity(progress),
            )
            .into_any_element(),
        Motion::Pulse => pill
            .with_animation(
                ("question-pulse", count),
                Animation::new(PAUSE),
                |pill, progress| pill.opacity(pulse_opacity(progress)),
            )
            .into_any_element(),
        Motion::Shake => pill
            .relative()
            .with_animation(
                ("question-shake", count),
                Animation::new(SHAKE),
                |pill, progress| pill.left(px(shake_offset(progress))),
            )
            .into_any_element(),
    }
}

fn pulse_opacity(progress: f32) -> f32 {
    1. - PULSE_DEPTH * (PI * progress).sin()
}

fn shake_offset(progress: f32) -> f32 {
    SHAKE_DISTANCE * (1. - progress) * (2. * PI * SHAKE_WOBBLES * progress).sin()
}

fn stats(theme: &Theme, quiz: &Quiz) -> Div {
    div()
        .flex_none()
        .flex()
        .justify_around()
        .child(stat(theme, "justes", quiz.right()))
        .child(stat(theme, "essais", quiz.attempts()))
        .child(stat(theme, "série", quiz.streak()))
        .child(stat(theme, "record", quiz.best()))
}

fn stat(theme: &Theme, label: &'static str, value: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(STAT_VALUE_SIZE))
                .child(value.to_string()),
        )
        .child(
            div()
                .text_size(px(STAT_LABEL_SIZE))
                .text_color(theme.text_soft)
                .child(label),
        )
}

fn start_stop(theme: &Theme, running: bool, cx: &mut Context<Root>) -> Stateful<Div> {
    div()
        .id("quiz-start-stop")
        .h(px(BUTTON_HEIGHT))
        .px(px(BUTTON_PADDING))
        .flex()
        .items_center()
        .rounded_full()
        .bg(theme.control)
        .text_color(theme.control_text)
        .text_size(px(TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(|hovered| hovered.bg(theme.control_hover))
        .on_click(cx.listener(move |root, _, _, cx| {
            if running {
                root.stop_quiz(cx);
            } else {
                root.start_quiz(cx);
            }
        }))
        .child(if running { STOP } else { START })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(semitones: u8) -> PitchClass {
        PitchClass::new(semitones)
    }

    fn inputs(state: QuizState) -> LineInputs {
        LineInputs {
            state,
            method: AnswerMethod::Keyboard,
            midi_port_open: false,
            feedback: None,
            stopped_by_learner: false,
        }
    }

    fn asking() -> QuizState {
        QuizState::Asking { target: pc(0) }
    }

    #[test]
    fn idle_before_the_first_start() {
        assert_eq!(
            line(&inputs(QuizState::Off)),
            "Appuie sur Commencer, puis joue la note demandée."
        );
    }

    #[test]
    fn after_arreter_the_pause_prompt_shows() {
        let stopped = LineInputs {
            stopped_by_learner: true,
            ..inputs(QuizState::Off)
        };
        assert_eq!(line(&stopped), "Pause. Ton record est gardé.");
    }

    #[test]
    fn asking_names_where_to_answer() {
        let with = |method| LineInputs {
            method,
            ..inputs(asking())
        };
        assert_eq!(
            line(&with(AnswerMethod::Keyboard)),
            "Clique cette note sur le clavier (n'importe quelle octave)."
        );
        assert_eq!(
            line(&with(AnswerMethod::Neck)),
            "Clique cette note sur le manche (n'importe quelle case)."
        );
    }

    #[test]
    fn midi_asks_to_plug_in_the_keyboard_until_a_port_is_open() {
        let midi = |midi_port_open| LineInputs {
            method: AnswerMethod::MidiKeyboard,
            midi_port_open,
            ..inputs(asking())
        };
        assert_eq!(
            line(&midi(false)),
            "Branche ton clavier MIDI avec le sélecteur en haut à droite."
        );
        assert_eq!(
            line(&midi(true)),
            "Joue cette note sur ton clavier MIDI (n'importe quelle octave)."
        );
    }

    #[test]
    fn feedback_replaces_the_prompt() {
        let right = LineInputs {
            feedback: Some(Feedback::Right),
            ..inputs(QuizState::Found { target: pc(0) })
        };
        assert_eq!(line(&right), "Juste !");
        let wrong = LineInputs {
            feedback: Some(Feedback::Wrong(pc(2))),
            ..inputs(asking())
        };
        assert_eq!(line(&wrong), "Non, ça c'est Ré (D). Réessaie.");
    }
}
