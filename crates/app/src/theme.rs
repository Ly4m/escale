use std::borrow::Cow;

use gpui::{Hsla, WindowAppearance, rgb};
use theory::PitchClass;

pub const FONT_DISPLAY: &str = "Sora";

pub const FONT_TEXT: &str = "Inter";

pub fn embedded_fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/sora/Sora-Bold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/inter/Inter-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/inter/Inter-SemiBold.ttf").as_slice()),
    ]
}

pub const NOTE_SATURATION: f32 = 0.55;

pub const NOTE_LIGHTNESS: f32 = 0.68;

pub const ATTENUATED_NOTE_COLOUR_SHARE: f32 = 0.40;

pub const HELD_DARKENING: f32 = 0.10;

pub const INK: Hsla = hsl(264., 0.11, 0.09);

const fn hsl(hue_degrees: f32, s: f32, l: f32) -> Hsla {
    hsla(hue_degrees, s, l, 1.)
}

const fn hsla(hue_degrees: f32, s: f32, l: f32, a: f32) -> Hsla {
    Hsla {
        h: hue_degrees / 360.,
        s,
        l,
        a,
    }
}

fn hex(rgb_value: u32) -> Hsla {
    rgb(rgb_value).into()
}

pub fn note_colour(pitch_class: PitchClass) -> Hsla {
    let hue_degrees = f32::from(pitch_class.semitones()) * 30. + 8.;
    hsl(hue_degrees, NOTE_SATURATION, NOTE_LIGHTNESS)
}

pub fn held_note_colour(pitch_class: PitchClass) -> Hsla {
    let colour = note_colour(pitch_class);
    Hsla {
        l: colour.l - HELD_DARKENING,
        ..colour
    }
}

pub fn attenuated_note_colour(pitch_class: PitchClass, resting: Hsla) -> Hsla {
    resting.blend(note_colour(pitch_class).opacity(ATTENUATED_NOTE_COLOUR_SHARE))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind {
    Day,
    Twilight,
}

impl ThemeKind {
    pub fn forced_by(env_value: &str) -> Option<Self> {
        match env_value {
            "light" => Some(Self::Day),
            "dark" => Some(Self::Twilight),
            _ => None,
        }
    }

    pub fn select(env_value: Option<&str>, appearance: WindowAppearance) -> Self {
        env_value
            .and_then(Self::forced_by)
            .unwrap_or(match appearance {
                WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Day,
                WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Twilight,
            })
    }

    pub fn theme(self) -> Theme {
        match self {
            Self::Day => Theme::day(),
            Self::Twilight => Theme::twilight(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub sky_zenith: Hsla,
    pub sky_middle: Hsla,
    pub sky_horizon: Hsla,
    pub panel: Hsla,
    pub panel_shadow: Hsla,
    pub text_soft: Hsla,
    pub white_key: Hsla,
    pub black_key: Hsla,
    pub key_border: Hsla,
    pub key_label: Hsla,
    pub control: Hsla,
    pub control_hover: Hsla,
    pub control_text: Hsla,
    pub menu: Hsla,
    pub menu_hover: Hsla,
    pub neck_wood: Hsla,
    pub neck_inlay: Hsla,
    pub neck_fret: Hsla,
    pub neck_string: Hsla,
    pub neck_nut: Hsla,
}

impl Theme {
    pub fn day() -> Self {
        Self {
            sky_zenith: hsl(214., 0.72, 0.42),
            sky_middle: hsl(204., 0.80, 0.70),
            sky_horizon: hsl(26., 0.95, 0.84),
            panel: hsla(220., 0.30, 0.98, 0.38),
            panel_shadow: hsla(222., 0.50, 0.15, 0.25),
            text_soft: hsla(222., 0.45, 0.16, 0.72),
            white_key: hsl(42., 0.55, 0.94),
            black_key: hsl(260., 0.10, 0.13),
            key_border: hsla(40., 0.15, 0.45, 0.50),
            key_label: hsl(260., 0.08, 0.45),
            control: hsla(220., 0.30, 0.98, 0.78),
            control_hover: hsla(220., 0.30, 0.98, 0.92),
            control_text: hsl(222., 0.45, 0.16),
            menu: hsl(220., 0.30, 0.98),
            menu_hover: hsl(216., 0.40, 0.91),
            neck_wood: hex(0xe9d9c2),
            neck_inlay: hex(0xcdb796),
            neck_fret: hex(0xa99a87),
            neck_string: hex(0x8a8178),
            neck_nut: hex(0x17151a),
        }
    }

    pub fn twilight() -> Self {
        Self {
            sky_zenith: hsl(244., 0.55, 0.16),
            sky_middle: hsl(272., 0.42, 0.38),
            sky_horizon: hsl(22., 0.90, 0.62),
            panel: hsla(250., 0.25, 0.10, 0.42),
            panel_shadow: hsla(250., 0.50, 0.05, 0.45),
            text_soft: hsla(40., 0.60, 0.95, 0.78),
            white_key: hsl(42., 0.40, 0.88),
            black_key: hsl(260., 0.10, 0.10),
            key_border: hsla(40., 0.15, 0.35, 0.50),
            key_label: hsl(260., 0.08, 0.42),
            control: hsla(250., 0.25, 0.10, 0.55),
            control_hover: hsla(250., 0.25, 0.10, 0.75),
            control_text: hsl(40., 0.60, 0.95),
            menu: hsl(250., 0.25, 0.14),
            menu_hover: hsl(252., 0.25, 0.22),
            neck_wood: hex(0x3a2f28),
            neck_inlay: hex(0x5a4a3e),
            neck_fret: hex(0x7b6c60),
            neck_string: hex(0xc9c0b4),
            neck_nut: hex(0xf2eee8),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hue_degrees(colour: Hsla) -> f32 {
        colour.h * 360.
    }

    #[test]
    fn escale_theme_light_forces_day_whatever_the_appearance() {
        for appearance in [WindowAppearance::Light, WindowAppearance::Dark] {
            assert_eq!(ThemeKind::select(Some("light"), appearance), ThemeKind::Day);
        }
    }

    #[test]
    fn escale_theme_dark_forces_twilight_whatever_the_appearance() {
        for appearance in [WindowAppearance::Light, WindowAppearance::Dark] {
            assert_eq!(
                ThemeKind::select(Some("dark"), appearance),
                ThemeKind::Twilight
            );
        }
    }

    #[test]
    fn without_escale_theme_the_theme_follows_the_appearance() {
        let expected = [
            (WindowAppearance::Light, ThemeKind::Day),
            (WindowAppearance::VibrantLight, ThemeKind::Day),
            (WindowAppearance::Dark, ThemeKind::Twilight),
            (WindowAppearance::VibrantDark, ThemeKind::Twilight),
        ];
        for (appearance, theme) in expected {
            assert_eq!(ThemeKind::select(None, appearance), theme);
        }
    }

    #[test]
    fn an_invalid_escale_theme_forces_nothing_and_follows_the_appearance() {
        for invalid in ["", "Dark", "LIGHT", "twilight", "auto"] {
            assert_eq!(ThemeKind::forced_by(invalid), None);
            assert_eq!(
                ThemeKind::select(Some(invalid), WindowAppearance::Light),
                ThemeKind::Day
            );
            assert_eq!(
                ThemeKind::select(Some(invalid), WindowAppearance::Dark),
                ThemeKind::Twilight
            );
        }
    }

    #[test]
    fn each_theme_kind_has_its_own_sky() {
        assert_eq!(ThemeKind::Day.theme(), Theme::day());
        assert_eq!(ThemeKind::Twilight.theme(), Theme::twilight());
        assert_ne!(Theme::day().sky_zenith, Theme::twilight().sky_zenith);
    }

    #[test]
    fn the_12_note_colours_are_distinct() {
        let colours = PitchClass::ALL.map(note_colour);
        for (i, a) in colours.iter().enumerate() {
            for b in &colours[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn note_colours_share_one_saturation_and_one_lightness() {
        for pitch_class in PitchClass::ALL {
            let colour = note_colour(pitch_class);
            assert_eq!(colour.s, 0.55);
            assert_eq!(colour.l, 0.68);
            assert_eq!(colour.a, 1.);
        }
    }

    #[test]
    fn do_is_at_8_degrees_and_la_at_278() {
        assert!((hue_degrees(note_colour(PitchClass::new(0))) - 8.).abs() < 1e-3);
        assert!((hue_degrees(note_colour(PitchClass::new(9))) - 278.).abs() < 1e-3);
    }

    #[test]
    fn a_held_key_is_the_note_colour_slightly_darker() {
        for pitch_class in PitchClass::ALL {
            let (full, held) = (note_colour(pitch_class), held_note_colour(pitch_class));
            assert_eq!((held.h, held.s, held.a), (full.h, full.s, full.a));
            assert!(held.l < full.l && held.l > 0.5);
        }
    }

    #[test]
    fn an_attenuated_key_sits_between_its_resting_colour_and_the_note_colour() {
        let theme = Theme::day();
        for resting in [theme.white_key, theme.black_key] {
            let la = PitchClass::new(9);
            let attenuated = attenuated_note_colour(la, resting);
            assert_eq!(attenuated.a, 1.);
            assert_ne!(attenuated, resting);
            assert_ne!(attenuated, note_colour(la));
            let (low, high) = (resting.l.min(NOTE_LIGHTNESS), resting.l.max(NOTE_LIGHTNESS));
            assert!(low < attenuated.l && attenuated.l < high);
        }
    }
}
