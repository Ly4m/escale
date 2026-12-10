mod audio;
mod cards_view;
mod gear_view;
mod glow;
mod header_view;
mod instrument_view;
mod keyboard_view;
mod lesson_view;
mod midi_input;
mod neck_view;
mod picker;
mod picker_view;
mod playing;
mod progress;
mod quiz_view;
mod readout;
mod surface;
mod theme;

use std::time::Instant;

use gpui::{
    App, Bounds, ColorSpace, Context, Hsla, KeyBinding, Menu, MenuItem, MouseButton,
    MouseMoveEvent, MouseUpEvent, Subscription, Task, TitlebarOptions, Window, WindowBounds,
    WindowOptions, actions, div, linear_color_stop, linear_gradient, prelude::*, px, relative,
    size,
};
use gpui_platform::application;
use learning::{AnswerMethod, Dice, Instrument, Module, Moves, Outcome, Progress, Quiz, Stage};
use theory::midi::NoteEvent;
use theory::{Keyboard, Note};

use crate::audio::{Audio, MOUSE_VELOCITY};
use crate::glow::Glows;
use crate::midi_input::Connection;
use crate::picker::{Pick, Picker, PortId, Rescan};
use crate::playing::{KeyChanges, Mouse, Playing, Source};
use crate::quiz_view::{Feedback, Motion};
use crate::theme::{Theme, ThemeKind};

const THEME_VARIABLE: &str = "ESCALE_THEME";

const UPPER_SKY_HEIGHT_RATIO: f32 = 0.55;

const TOP_TO_BOTTOM_DEGREES: f32 = 180.;

const WINDOW_SIZE: (f32, f32) = (1440., 900.);

const WINDOW_MIN_SIZE: (f32, f32) = (1200., 840.);

const OUTER_MARGIN: f32 = 16.;

const CLOSE_LIST_KEY: &str = "escape";

actions!(escale, [Quit]);

struct MidiLink {
    _listening: Task<()>,
    _connection: Connection,
}

struct Root {
    forced_theme: Option<String>,
    theme: ThemeKind,
    stage: Stage,
    progress: Progress,
    module: Module,
    lesson: usize,
    lesson_changes: usize,
    demo: Option<Task<()>>,
    quiz: Quiz,
    dice: Dice,
    quiz_feedback: Option<Feedback>,
    quiz_stopped_by_learner: bool,
    question_motion: Motion,
    question_motions: usize,
    next_question: Option<Task<()>>,
    playing: Playing,
    mouse: Mouse,
    glows: Glows,
    picker: Picker,
    midi: Option<MidiLink>,
    audio: Option<Audio>,
    _appearance: Subscription,
    _keystrokes: Subscription,
}

impl Root {
    fn new(forced_theme: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let theme = ThemeKind::select(forced_theme.as_deref(), window.appearance());
        let appearance = cx.observe_window_appearance(window, |root, window, cx| {
            root.theme = ThemeKind::select(root.forced_theme.as_deref(), window.appearance());
            cx.notify();
        });
        let keystrokes = cx.observe_keystrokes(|root, event, _, cx| {
            if event.keystroke.key == CLOSE_LIST_KEY {
                root.close_port_list(cx);
            }
        });
        let module = learning::notes().expect("the embedded Notes content is checked by tests");
        let mut progress = progress::load();
        progress.retain_known_gear(&module.gear);
        let quiz = Quiz::new(progress.best_streak);
        Self {
            forced_theme,
            theme,
            stage: Stage::new(progress.instrument),
            progress,
            module,
            lesson: 0,
            lesson_changes: 0,
            demo: None,
            quiz,
            dice: Dice::new(clock_seed()),
            quiz_feedback: None,
            quiz_stopped_by_learner: false,
            question_motion: Motion::Still,
            question_motions: 0,
            next_question: None,
            playing: Playing::default(),
            mouse: Mouse::default(),
            glows: Glows::default(),
            picker: Picker::new(midi_input::scan()),
            midi: None,
            audio: audio::start(),
            _appearance: appearance,
            _keystrokes: keystrokes,
        }
    }

    fn reopen_remembered_port(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.progress.midi_port.clone() {
            self.pick_port(&PortId(id), cx);
        }
    }

    fn open_port_list(&mut self, cx: &mut Context<Self>) {
        self.picker.open_list();
        cx.notify();
    }

    fn close_port_list(&mut self, cx: &mut Context<Self>) {
        if self.picker.is_list_open() {
            self.picker.close_list();
            cx.notify();
        }
    }

    fn pick_port(&mut self, id: &PortId, cx: &mut Context<Self>) {
        if let Pick::Open(opening) = self.picker.pick(id) {
            self.disconnect_midi();
            match midi_input::open(&opening.port().id, self.audio.as_ref().map(Audio::sound)) {
                Ok(connection) => {
                    self.midi = Some(Self::listen_to(connection, cx));
                    let id = opening.port().id.0.clone();
                    self.picker.opened(opening);
                    if self.progress.midi_port.as_deref() != Some(id.as_str()) {
                        self.progress.midi_port = Some(id);
                        progress::save(&self.progress);
                    }
                }
                Err(error) => {
                    let name = &opening.port().name;
                    eprintln!("could not open the MIDI port {name:?}: {error}");
                    self.picker.refused(opening, midi_input::scan());
                }
            }
        }
        cx.notify();
    }

    fn rescan(&mut self, cx: &mut Context<Self>) {
        if self.picker.rescanned(midi_input::scan()) == Rescan::Close {
            self.disconnect_midi();
        }
        cx.notify();
    }

    fn disconnect_midi(&mut self) {
        self.midi = None;
        if let Some(audio) = &self.audio {
            audio.sound().send(synth::Event::ReleaseAll(Source::Midi));
        }
        self.playing.release_all(Source::Midi);
    }

    fn listen_to(connection: Connection, cx: &mut Context<Self>) -> MidiLink {
        let events = connection.events();
        let listening = cx.spawn(async move |root, cx| {
            while let Ok(first) = events.recv().await {
                let mut pending = vec![first];
                while let Ok(next) = events.try_recv() {
                    pending.push(next);
                }
                let applied = root.update(cx, |root, cx| root.midi_played(&pending, cx));
                if applied.is_err() {
                    break;
                }
            }
        });
        MidiLink {
            _listening: listening,
            _connection: connection,
        }
    }

    fn midi_played(&mut self, events: &[NoteEvent], cx: &mut Context<Self>) {
        for event in events {
            match *event {
                NoteEvent::Down { note, .. } => {
                    self.playing.key_down(Source::Midi, note);
                    self.answer(note, AnswerMethod::MidiKeyboard, cx);
                }
                NoteEvent::Up(note) => self.playing.key_up(Source::Midi, note),
            }
        }
        cx.notify();
    }

    fn glows_follow_held_keys(&mut self, window: &Window) -> Instant {
        let now = Instant::now();
        let held_keys = self
            .playing
            .held_notes()
            .filter(|note| Keyboard::KEYS_37.has_key(*note));
        self.glows.follow(held_keys, now);
        if self.glows.is_moving(now) {
            window.request_animation_frame();
        }
        now
    }

    fn sound_mouse_changes(&self, changes: KeyChanges) {
        let Some(audio) = &self.audio else {
            return;
        };
        let sound = audio.sound();
        if let Some(note) = changes.released {
            sound.send(synth::Event::Up {
                source: Source::Mouse,
                note,
            });
        }
        if let Some(note) = changes.pressed {
            sound.send(synth::Event::Down {
                source: Source::Mouse,
                note,
                velocity: MOUSE_VELOCITY,
            });
        }
    }

    fn select_instrument(&mut self, instrument: Instrument, cx: &mut Context<Self>) {
        self.stage.show(instrument);
        self.save_instrument_if_changed();
        cx.notify();
    }

    fn answer_on(&mut self, method: AnswerMethod, cx: &mut Context<Self>) {
        self.stage.answer_on(method);
        self.save_instrument_if_changed();
        cx.notify();
    }

    fn save_instrument_if_changed(&mut self) {
        let shown = self.stage.instrument();
        if self.progress.instrument != shown {
            self.progress.instrument = shown;
            progress::save(&self.progress);
        }
    }

    fn toggle_gear(&mut self, id: &str, cx: &mut Context<Self>) {
        self.progress.toggle_gear(id);
        progress::save(&self.progress);
        cx.notify();
    }

    fn toggle_module_completed(&mut self, cx: &mut Context<Self>) {
        self.progress.toggle_completed(self.module.id);
        progress::save(&self.progress);
        cx.notify();
    }

    fn start_quiz(&mut self, cx: &mut Context<Self>) {
        self.next_question = None;
        self.quiz.start(&mut self.dice);
        self.quiz_feedback = None;
        self.quiz_stopped_by_learner = false;
        self.move_question(Motion::FadeIn);
        cx.notify();
    }

    fn stop_quiz(&mut self, cx: &mut Context<Self>) {
        self.next_question = None;
        self.quiz.stop();
        self.quiz_feedback = None;
        self.quiz_stopped_by_learner = true;
        self.move_question(Motion::Still);
        cx.notify();
    }

    fn answer(&mut self, note: Note, press: AnswerMethod, cx: &mut Context<Self>) {
        if !self.stage.accepts(press) {
            return;
        }
        match self.quiz.answer(note) {
            Outcome::Ignored => {}
            Outcome::Right => {
                self.quiz_feedback = Some(Feedback::Right);
                self.move_question(Motion::Pulse);
                if self.quiz.best_changed() {
                    self.progress.best_streak = self.quiz.best();
                    progress::save(&self.progress);
                }
                self.next_question = Some(cx.spawn(async move |root, cx| {
                    cx.background_executor().timer(quiz_view::PAUSE).await;
                    root.update(cx, |root, cx| root.ask_next_question(cx)).ok();
                }));
            }
            Outcome::Wrong(played) => {
                self.quiz_feedback = Some(Feedback::Wrong(played));
                self.move_question(Motion::Shake);
            }
        }
        cx.notify();
    }

    fn ask_next_question(&mut self, cx: &mut Context<Self>) {
        self.quiz.next(&mut self.dice);
        self.quiz_feedback = None;
        self.move_question(Motion::FadeIn);
        cx.notify();
    }

    fn move_question(&mut self, motion: Motion) {
        self.question_motion = motion;
        self.question_motions += 1;
    }

    fn show_lesson(&mut self, index: usize, cx: &mut Context<Self>) {
        if index != self.lesson && index < self.module.lessons.len() {
            self.stop_demo();
            self.lesson = index;
            self.lesson_changes += 1;
            cx.notify();
        }
    }

    fn play_demo(&mut self, cx: &mut Context<Self>) {
        self.stop_demo();
        let lesson = &self.module.lessons[self.lesson];
        let (steps, pace) = (lesson.demo.clone(), lesson.pace);
        self.demo = Some(cx.spawn(async move |root, cx| {
            let mut n = 0;
            while let Some(moves) = learning::moves(&steps, n) {
                if root
                    .update(cx, |root, cx| root.demo_step(moves, cx))
                    .is_err()
                {
                    break;
                }
                if n == steps.len() {
                    break;
                }
                cx.background_executor().timer(pace).await;
                n += 1;
            }
        }));
        cx.notify();
    }

    fn stop_demo(&mut self) {
        self.demo = None;
        if let Some(audio) = &self.audio {
            audio.sound().send(synth::Event::ReleaseAll(Source::Demo));
        }
        self.playing.release_all(Source::Demo);
    }

    fn demo_step(&mut self, moves: Moves, cx: &mut Context<Self>) {
        let sound = self.audio.as_ref().map(Audio::sound);
        if let Some(note) = moves.release {
            self.playing.key_up(Source::Demo, note);
            if let Some(sound) = &sound {
                sound.send(synth::Event::Up {
                    source: Source::Demo,
                    note,
                });
            }
        }
        if let Some(note) = moves.press {
            self.playing.key_down(Source::Demo, note);
            if let Some(sound) = &sound {
                sound.send(synth::Event::Down {
                    source: Source::Demo,
                    note,
                    velocity: MOUSE_VELOCITY,
                });
            }
        }
        cx.notify();
    }

    fn mouse_pressed(&mut self, note: Note, instrument: AnswerMethod, cx: &mut Context<Self>) {
        let changes = self.mouse.press(note, &mut self.playing);
        self.sound_mouse_changes(changes);
        self.answer(note, instrument, cx);
        cx.notify();
    }

    fn mouse_moved_over_key(&mut self, event: &MouseMoveEvent, note: Note, cx: &mut Context<Self>) {
        cx.stop_propagation();
        self.mouse_moved(event, Some(note), cx);
    }

    fn mouse_moved_off_keys(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        self.mouse_moved(event, None, cx);
    }

    fn mouse_moved(&mut self, event: &MouseMoveEvent, over: Option<Note>, cx: &mut Context<Self>) {
        if !self.mouse.is_playing() {
            return;
        }
        let release_was_missed = !event.dragging();
        let changes = if release_was_missed {
            self.mouse.release(&mut self.playing)
        } else {
            self.mouse.drag_to(over, &mut self.playing)
        };
        self.sound_mouse_changes(changes);
        cx.notify();
    }

    fn mouse_released(&mut self, cx: &mut Context<Self>) {
        if self.mouse.is_playing() {
            let changes = self.mouse.release(&mut self.playing);
            self.sound_mouse_changes(changes);
            cx.notify();
        }
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.theme();
        let panel_width = window.viewport_size().width - px(2. * OUTER_MARGIN);
        let motion_allowed = !cx.reduce_motion();
        let glowing_at = motion_allowed.then(|| self.glows_follow_held_keys(window));
        let note_names = self.quiz.state() == learning::QuizState::Off;
        div()
            .relative()
            .size_full()
            .on_mouse_move(cx.listener(|root, event, _, cx| root.mouse_moved_off_keys(event, cx)))
            // The release, wherever it happens. Two listeners, because each
            // only hears part of it: the first when the pointer is over this
            // view, the second when it is not, that is over a black key
            // (which occludes everything behind it) or outside the window.
            .capture_any_mouse_up(cx.listener(|root, event: &MouseUpEvent, _, cx| {
                if event.button == MouseButton::Left {
                    root.mouse_released(cx);
                }
            }))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|root, _, _, cx| root.mouse_released(cx)),
            )
            .child(sky(&theme))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .p(px(OUTER_MARGIN))
                    .flex()
                    .flex_col()
                    .child(header_view::header(
                        &theme,
                        &self.picker,
                        self.progress.is_completed(self.module.id),
                        cx,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .justify_center()
                            .child(readout::readout(
                                &theme,
                                self.playing.last_played().filter(|_| note_names),
                            )),
                    )
                    .child(div().mb(px(cards_view::GAP)).child(instrument_view::panel(
                        &theme,
                        panel_width,
                        &self.playing,
                        self.stage.instrument(),
                        glowing_at.map(|now| (&self.glows, now)),
                        note_names,
                        cx,
                    )))
                    .child(cards_view::row(
                        lesson_view::card(
                            &theme,
                            &lesson_view::Shown {
                                lessons: &self.module.lessons,
                                current: self.lesson,
                                changes: self.lesson_changes,
                                completed: self.progress.is_completed(self.module.id),
                            },
                            cx,
                        ),
                        quiz_view::card(
                            &theme,
                            &quiz_view::Shown {
                                quiz: &self.quiz,
                                method: self.stage.method(),
                                midi_port_open: self.midi.is_some(),
                                feedback: self.quiz_feedback,
                                stopped_by_learner: self.quiz_stopped_by_learner,
                                motion: if motion_allowed {
                                    self.question_motion
                                } else {
                                    Motion::Still
                                },
                                motion_count: self.question_motions,
                            },
                            cx,
                        ),
                        gear_view::card(
                            &theme,
                            &gear_view::Shown {
                                tasks: &self.module.gear,
                                done: &self.progress.gear_done,
                            },
                            cx,
                        ),
                    )),
            )
    }
}

fn sky(theme: &Theme) -> impl IntoElement {
    let layer = |from: Hsla, to: Hsla| {
        linear_gradient(
            TOP_TO_BOTTOM_DEGREES,
            linear_color_stop(from, 0.),
            linear_color_stop(to, 1.),
        )
        .color_space(ColorSpace::Oklab)
    };
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .h(relative(UPPER_SKY_HEIGHT_RATIO))
                .bg(layer(theme.sky_zenith, theme.sky_middle)),
        )
        .child(
            div()
                .w_full()
                .flex_1()
                .bg(layer(theme.sky_middle, theme.sky_horizon)),
        )
}

fn clock_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as u64)
}

fn forced_theme_from_env() -> Option<String> {
    let value = std::env::var_os(THEME_VARIABLE)?;
    let valid = value
        .to_str()
        .filter(|unicode| ThemeKind::forced_by(unicode).is_some());
    if valid.is_none() {
        eprintln!(
            "{THEME_VARIABLE}={value:?} ignored: expected `light` or `dark`, following the system"
        );
    }
    valid.map(str::to_owned)
}

#[cfg(target_os = "macos")]
fn system_reduces_motion_at_launch() -> bool {
    objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

#[cfg(not(target_os = "macos"))]
fn system_reduces_motion_at_launch() -> bool {
    false
}

fn install_app_menu(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    cx.set_menus([Menu::new("eScale").items([MenuItem::action("Quitter eScale", Quit)])]);
}

fn main() {
    let forced_theme = forced_theme_from_env();
    application().run(move |cx: &mut App| {
        cx.set_reduce_motion(system_reduces_motion_at_launch());
        if let Err(error) = cx.text_system().add_fonts(theme::embedded_fonts()) {
            eprintln!("could not load the embedded fonts: {error}");
        }
        install_app_menu(cx);
        let bounds = Bounds::centered(None, size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("eScale".into()),
                    ..Default::default()
                }),
                window_min_size: Some(size(px(WINDOW_MIN_SIZE.0), px(WINDOW_MIN_SIZE.1))),
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    let mut root = Root::new(forced_theme, window, cx);
                    root.reopen_remembered_port(cx);
                    root
                })
            },
        )
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
