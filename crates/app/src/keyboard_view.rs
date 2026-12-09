use std::time::Instant;

use gpui::{
    BoxShadow, Context, Div, FontWeight, Hsla, MouseButton, MouseMoveEvent, Pixels, div, point,
    prelude::*, px,
};
use theory::{Key, Keyboard, Notation, Note, PitchClass};

use crate::Root;
use crate::glow::Glows;
use crate::playing::{KeyLook, Playing};
use crate::theme::{self, Theme};

const PANEL_HEIGHT: f32 = 210.;

const PANEL_PADDING: f32 = 12.;

const PANEL_RADIUS: f32 = 16.;

const KEY_RADIUS: f32 = 5.;

const BLACK_KEY_HEIGHT_RATIO: f32 = 0.62;

const HELD_OFFSET: f32 = 2.;

/// Rings rather than a shadow, which GPUI would also paint over the key's face.
const HALO_RING_OPACITIES: [f32; 4] = [0.85, 0.5, 0.25, 0.1];

const HALO_RING_WIDTH: f32 = 2.;

const LABEL_SIZE: f32 = 11.;

const LABEL_LINE_HEIGHT: f32 = 14.;

const LABEL_BOTTOM: f32 = 8.;

const DO: PitchClass = PitchClass::new(0);

fn label(note: Note, notation: Notation) -> String {
    let pitch_class = note.pitch_class();
    let name = pitch_class.name(notation);
    if pitch_class == DO {
        format!("{name}{}", note.octave())
    } else {
        name.to_owned()
    }
}

fn fill(note: Note, look: KeyLook, resting: Hsla) -> Hsla {
    let pitch_class = note.pitch_class();
    match look {
        KeyLook::Held => theme::held_note_colour(pitch_class),
        KeyLook::LastPlayed => theme::note_colour(pitch_class),
        KeyLook::Attenuated => theme::attenuated_note_colour(pitch_class, resting),
        KeyLook::Resting => resting,
    }
}

pub fn keyboard(
    theme: &Theme,
    panel_width: Pixels,
    playing: &Playing,
    glows: Option<(&Glows, Instant)>,
    cx: &mut Context<Root>,
) -> impl IntoElement {
    let keyboard = Keyboard::KEYS_37;
    let scale = (panel_width - px(2. * PANEL_PADDING)) / keyboard.width();
    let white_height = px(PANEL_HEIGHT - 2. * PANEL_PADDING);
    let place = |key: &Key, height: Pixels, resting: Hsla| {
        let note = key.note;
        let stationary_mouse_target = div()
            .absolute()
            .top_0()
            .left(scale * key.x)
            .w(scale * key.width)
            .h(height)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |root, _, _, cx| root.mouse_pressed(note, cx)),
            )
            .on_mouse_move(cx.listener(move |root, event: &MouseMoveEvent, _, cx| {
                root.mouse_moved_over_key(event, note, cx);
            }));
        stationary_mouse_target.child(painted_face(key, playing.look(note), resting, theme))
    };
    // No z-index in GPUI: later siblings paint on top, so every white key
    // comes first, then every black key, then every halo.
    let (black, white): (Vec<Key>, Vec<Key>) = keyboard.keys().partition(|key| key.is_black);
    let white_keys: Vec<Div> = white
        .iter()
        .map(|key| place(key, white_height, theme.white_key))
        .collect();
    let black_keys: Vec<Div> = black
        .iter()
        .map(|key| place(key, white_height * BLACK_KEY_HEIGHT_RATIO, theme.black_key).occlude())
        .collect();
    let halos: Vec<Div> = glows
        .into_iter()
        .flat_map(|(glows, now)| {
            white.iter().chain(&black).filter_map(move |key| {
                let strength = glows.strength(key.note, now);
                (strength > 0.).then_some((key, strength))
            })
        })
        .map(|(key, strength)| {
            let height = if key.is_black {
                white_height * BLACK_KEY_HEIGHT_RATIO
            } else {
                white_height
            };
            let lowered_by = lowered_by(playing.look(key.note));
            halo(key.note, strength)
                .top(px(lowered_by))
                .left(scale * key.x)
                .w(scale * key.width)
                .h(height)
        })
        .collect();
    div()
        .w(panel_width)
        .h(px(PANEL_HEIGHT))
        .p(px(PANEL_PADDING))
        .rounded(px(PANEL_RADIUS))
        .bg(theme.panel)
        .shadow(vec![BoxShadow {
            color: theme.panel_shadow,
            offset: point(px(0.), px(8.)),
            blur_radius: px(28.),
            spread_radius: px(0.),
            inset: false,
        }])
        .child(
            div()
                .relative()
                .size_full()
                .children(white_keys)
                .children(black_keys)
                .children(halos),
        )
}

fn lowered_by(look: KeyLook) -> f32 {
    if look == KeyLook::Held {
        HELD_OFFSET
    } else {
        0.
    }
}

fn halo(note: Note, strength: f32) -> Div {
    let colour = theme::note_colour(note.pitch_class());
    let rings = HALO_RING_OPACITIES.iter().zip(1u8..).map(|(share, rank)| {
        let outset = f32::from(rank) * HALO_RING_WIDTH;
        div()
            .absolute()
            .top(px(-outset))
            .bottom(px(-outset))
            .left(px(-outset))
            .right(px(-outset))
            .rounded_b(px(KEY_RADIUS + outset))
            .border(px(HALO_RING_WIDTH))
            .border_color(colour.opacity(share * strength))
    });
    div().absolute().children(rings)
}

fn painted_face(key: &Key, look: KeyLook, resting: Hsla, theme: &Theme) -> Div {
    div()
        .absolute()
        .top(px(lowered_by(look)))
        .left_0()
        .size_full()
        .rounded_b(px(KEY_RADIUS))
        .border_1()
        .border_color(theme.key_border)
        .bg(fill(key.note, look, resting))
        .when(!key.is_black, |face| {
            face.child(labels(key.note, look, theme))
        })
}

fn labels(note: Note, look: KeyLook, theme: &Theme) -> Div {
    let ink = if look == KeyLook::Resting {
        theme.key_label
    } else {
        theme::INK
    };
    div()
        .absolute()
        .bottom(px(LABEL_BOTTOM))
        .left_0()
        .right_0()
        .flex()
        .flex_col()
        .items_center()
        .font_family(theme::FONT_TEXT)
        .text_size(px(LABEL_SIZE))
        .line_height(px(LABEL_LINE_HEIGHT))
        .text_color(ink)
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(label(note, Notation::Solfege)),
        )
        .child(label(note, Notation::Letters))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label_pair(midi: u8) -> (String, String) {
        let note = Note::from_midi(midi);
        (
            label(note, Notation::Solfege),
            label(note, Notation::Letters),
        )
    }

    #[test]
    fn middle_do_is_labelled_with_its_octave_on_both_lines() {
        assert_eq!(label_pair(60), ("Do4".into(), "C4".into()));
    }

    #[test]
    fn the_first_and_last_keys_are_do3_and_do6() {
        let keys: Vec<_> = Keyboard::KEYS_37.keys().collect();
        let (first, last) = (keys[0].note.midi(), keys[keys.len() - 1].note.midi());
        assert_eq!(label_pair(first), ("Do3".into(), "C3".into()));
        assert_eq!(label_pair(last), ("Do6".into(), "C6".into()));
    }

    #[test]
    fn the_other_white_keys_carry_no_octave() {
        let expected = [
            (62, "Ré", "D"),
            (64, "Mi", "E"),
            (65, "Fa", "F"),
            (67, "Sol", "G"),
            (69, "La", "A"),
            (71, "Si", "B"),
        ];
        for (midi, solfege, letter) in expected {
            assert_eq!(label_pair(midi), (solfege.into(), letter.into()));
        }
    }
}
