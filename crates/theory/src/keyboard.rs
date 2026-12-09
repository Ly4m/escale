use crate::note::Note;

/// Width of a black key, in white-key widths.
pub const BLACK_KEY_WIDTH: f32 = 0.6;

/// A span of keys, from `first` to `last` included. Both ends are white
/// keys, as on a real instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Keyboard {
    first: Note,
    last: Note,
}

/// One key of a [`Keyboard`], with its place along the keyboard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub note: Note,
    pub is_black: bool,
    /// Left edge, in white-key widths from the left of the keyboard.
    pub x: f32,
    /// Width, in white-key widths: 1.0 for a white key.
    pub width: f32,
}

impl Keyboard {
    /// The on-screen 37-key keyboard: Do3 (MIDI 48) to Do6 (MIDI 84).
    /// Three octaves, plus the closing Do.
    pub const KEYS_37: Keyboard = Keyboard {
        first: Note::from_midi(48),
        last: Note::from_midi(84),
    };

    /// Whether this keyboard has a key for `note`.
    pub fn has_key(&self, note: Note) -> bool {
        (self.first.midi()..=self.last.midi()).contains(&note.midi())
    }

    /// Every key, lowest note first.
    pub fn keys(&self) -> impl Iterator<Item = Key> + use<> {
        let mut whites_before = 0u8;
        (self.first.midi()..=self.last.midi()).map(move |midi| {
            let note = Note::from_midi(midi);
            let boundary = f32::from(whites_before);
            if note.pitch_class().is_natural() {
                whites_before += 1;
                Key {
                    note,
                    is_black: false,
                    x: boundary,
                    width: 1.0,
                }
            } else {
                Key {
                    note,
                    is_black: true,
                    x: boundary - BLACK_KEY_WIDTH / 2.0,
                    width: BLACK_KEY_WIDTH,
                }
            }
        })
    }

    /// Total width in white-key widths (22.0 for [`Keyboard::KEYS_37`]):
    /// only white keys take up room, black keys sit on top of them.
    pub fn width(&self) -> f32 {
        self.keys().filter(|key| !key.is_black).count() as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::PitchClass;

    fn keys() -> Vec<Key> {
        Keyboard::KEYS_37.keys().collect()
    }

    fn key(midi: u8) -> Key {
        keys()
            .into_iter()
            .find(|key| key.note.midi() == midi)
            .expect("key on the 37-key keyboard")
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn thirty_seven_keys_lowest_first() {
        let midi: Vec<u8> = keys().iter().map(|key| key.note.midi()).collect();
        assert_eq!(midi, (48..=84).collect::<Vec<u8>>());
    }

    #[test]
    fn has_a_key_for_its_own_notes_only() {
        assert!(keys().iter().all(|key| Keyboard::KEYS_37.has_key(key.note)));
        assert!(!Keyboard::KEYS_37.has_key(Note::from_midi(47)));
        assert!(!Keyboard::KEYS_37.has_key(Note::from_midi(85)));
    }

    #[test]
    fn twenty_two_white_fifteen_black() {
        let black = keys().iter().filter(|key| key.is_black).count();
        assert_eq!(black, 15);
        assert_eq!(keys().len() - black, 22);
    }

    #[test]
    fn white_keys_sit_side_by_side() {
        assert!(close(key(48).x, 0.0));
        assert!(close(key(84).x, 21.0));
        assert!(close(key(60).x, 7.0));
        assert!(
            keys()
                .iter()
                .filter(|key| !key.is_black)
                .all(|key| key.width == 1.0)
        );
    }

    #[test]
    fn black_key_straddles_its_two_white_neighbours() {
        let do_sharp = key(49);
        assert!(do_sharp.is_black);
        assert!(close(do_sharp.x, 0.7));
        assert!(close(do_sharp.width, BLACK_KEY_WIDTH));
        assert!(close(key(58).x, 5.7));
    }

    #[test]
    fn no_black_key_between_mi_fa_or_si_do() {
        let (mi, si) = (PitchClass::new(4), PitchClass::new(11));
        let keys = keys();
        for pair in keys.windows(2) {
            let lower = pair[0].note.pitch_class();
            if lower == mi || lower == si {
                assert!(!pair[0].is_black && !pair[1].is_black);
                assert!(close(pair[1].x, pair[0].x + 1.0));
            }
        }
    }

    #[test]
    fn black_keys_are_the_five_sharps_of_each_octave() {
        let black: Vec<PitchClass> = keys()[..12]
            .iter()
            .filter(|key| key.is_black)
            .map(|key| key.note.pitch_class())
            .collect();
        assert_eq!(black, [1, 3, 6, 8, 10].map(PitchClass::new));
    }

    #[test]
    fn every_key_lies_within_the_keyboard_width() {
        let width = Keyboard::KEYS_37.width();
        assert!(close(width, 22.0));
        for key in keys() {
            assert!(key.x >= 0.0 && key.x + key.width <= width + 1e-5);
        }
    }
}
