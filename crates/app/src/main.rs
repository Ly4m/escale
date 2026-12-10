//! eScale — learn music theory step by step.

mod audio;
mod glow;
mod keyboard_view;
mod midi_input;
mod neck_view;
mod picker;
mod picker_view;
mod playing;
mod readout;
mod theme;

use std::time::Instant;

use gpui::{
    App, Bounds, ColorSpace, Context, Hsla, MouseButton, MouseMoveEvent, MouseUpEvent,
    Subscription, Task, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    linear_color_stop, linear_gradient, prelude::*, px, relative, size,
};
use gpui_platform::application;
use theory::midi::NoteEvent;
use theory::{Keyboard, Note};

use crate::audio::{Audio, MOUSE_VELOCITY};
use crate::glow::Glows;
use crate::midi_input::Connection;
use crate::neck_view::Instrument;
use crate::picker::{Pick, Picker, PortId, Rescan};
use crate::playing::{KeyChanges, Mouse, Playing, Source};
use crate::theme::{Theme, ThemeKind};

const THEME_VARIABLE: &str = "ESCALE_THEME";

const UPPER_SKY_HEIGHT_RATIO: f32 = 0.55;

const TOP_TO_BOTTOM_DEGREES: f32 = 180.;

const WINDOW_SIZE: (f32, f32) = (1100., 820.);

const WINDOW_MIN_SIZE: (f32, f32) = (900., 700.);

const OUTER_MARGIN: f32 = 16.;

const NECK_GAP: f32 = 16.;

const CLOSE_LIST_KEY: &str = "escape";

struct MidiLink {
    _listening: Task<()>,
    _connection: Connection,
}

/// Root view of the window. In GPUI a view is an entity that implements
/// `Render`; it is re-rendered whenever `cx.notify()` is called on it.
struct Root {
    forced_theme: Option<String>,
    theme: ThemeKind,
    instrument: Instrument,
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
        Self {
            forced_theme,
            theme,
            instrument: Instrument::default(),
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
                    self.picker.opened(opening);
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
        self.playing.release_all_midi();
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
                NoteEvent::Down { note, .. } => self.playing.key_down(Source::Midi, note),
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
        if self.instrument != instrument {
            self.instrument = instrument;
            cx.notify();
        }
    }

    fn mouse_pressed(&mut self, note: Note, cx: &mut Context<Self>) {
        let changes = self.mouse.press(note, &mut self.playing);
        self.sound_mouse_changes(changes);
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
                    .flex()
                    .flex_col()
                    .justify_center()
                    .items_center()
                    .child(readout::readout(&theme, self.playing.last_played()))
                    .child(keyboard_view::keyboard(
                        &theme,
                        panel_width,
                        &self.playing,
                        glowing_at.map(|now| (&self.glows, now)),
                        cx,
                    ))
                    .child(div().mt(px(NECK_GAP)).child(neck_view::neck(
                        &theme,
                        panel_width,
                        &self.playing,
                        self.instrument,
                        cx,
                    ))),
            )
            .child(
                div()
                    .absolute()
                    .top(px(OUTER_MARGIN))
                    .right(px(OUTER_MARGIN))
                    .child(picker_view::bar(&theme, &self.picker, cx)),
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

fn main() {
    let forced_theme = forced_theme_from_env();
    application().run(move |cx: &mut App| {
        cx.set_reduce_motion(system_reduces_motion_at_launch());
        if let Err(error) = cx.text_system().add_fonts(theme::embedded_fonts()) {
            eprintln!("could not load the embedded fonts: {error}");
        }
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
            |window, cx| cx.new(|cx| Root::new(forced_theme, window, cx)),
        )
        // `open_window` returns a `Task`: detach it and log if opening fails.
        .detach_and_log_err(cx);
        // A single-window app: closing the window quits.
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
