//! Fretted instruments.
//!
//! On a guitar or ukulele neck, each fret raises the string by one semitone.
//! So the note at (string, fret) is simply the open string plus `fret`
//! semitones, and fret 12 is the open string one octave higher.

use crate::note::{Note, PitchClass};

/// The open-string notes of an instrument, listed from the top line of a
/// tablature to the bottom one (the string nearest the floor first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuning {
    pub open_strings: &'static [Note],
}

/// A place on the neck. `string` indexes [`Tuning::open_strings`];
/// fret 0 is the open string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub string: usize,
    pub fret: u8,
}

impl Tuning {
    /// Standard guitar: Mi4 Si3 Sol3 Ré3 La2 Mi2 (E B G D A E).
    pub const GUITAR: Tuning = Tuning {
        open_strings: &[
            Note::from_midi(64),
            Note::from_midi(59),
            Note::from_midi(55),
            Note::from_midi(50),
            Note::from_midi(45),
            Note::from_midi(40),
        ],
    };

    /// Standard ukulele: La4 Mi4 Do4 Sol4 (A E C G). The tuning is
    /// *re-entrant*: the last string (Sol4) is higher than the one before it.
    pub const UKULELE: Tuning = Tuning {
        open_strings: &[
            Note::from_midi(69),
            Note::from_midi(64),
            Note::from_midi(60),
            Note::from_midi(67),
        ],
    };

    /// The note sounding at a position: open string + one semitone per fret.
    ///
    /// # Panics
    /// If `position.string` is not a string of this tuning.
    pub fn note_at(&self, position: Position) -> Note {
        self.open_strings[position.string].up(position.fret)
    }

    /// Every place where `pitch_class` can be played, from fret 0 to
    /// `last_fret` included, on every string.
    pub fn positions(
        &self,
        pitch_class: PitchClass,
        last_fret: u8,
    ) -> impl Iterator<Item = Position> + '_ {
        (0..self.open_strings.len())
            .flat_map(move |string| (0..=last_fret).map(move |fret| Position { string, fret }))
            .filter(move |&position| self.note_at(position).pitch_class() == pitch_class)
    }
}

/// Where fret `fret` sits along the fretted length, as a fraction of the
/// distance from the nut (0) to fret 12 (1).
///
/// A string of length `L` fretted at `f` sounds `f` semitones higher, so its
/// vibrating length is `L / 2^(f/12)`. The fret is `L × (1 − 2^(−f/12))` from
/// the nut; dividing by the same quantity at fret 12 (`L / 2`) normalises it.
pub fn fret_line(fret: u8) -> f32 {
    let from_nut = |fret: u8| 1. - 2f32.powf(-f32::from(fret) / 12.);
    from_nut(fret) / from_nut(12)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::Notation;

    #[test]
    fn open_strings_are_named_correctly() {
        let names = |tuning: Tuning| -> Vec<&str> {
            tuning
                .open_strings
                .iter()
                .map(|note| note.pitch_class().name(Notation::Letters))
                .collect()
        };
        assert_eq!(names(Tuning::GUITAR), ["E", "B", "G", "D", "A", "E"]);
        assert_eq!(names(Tuning::UKULELE), ["A", "E", "C", "G"]);
    }

    #[test]
    fn fret_twelve_is_the_octave() {
        for string in 0..Tuning::GUITAR.open_strings.len() {
            let open = Tuning::GUITAR.note_at(Position { string, fret: 0 });
            let twelfth = Tuning::GUITAR.note_at(Position { string, fret: 12 });
            assert_eq!(twelfth.midi(), open.midi() + 12);
            assert_eq!(twelfth.pitch_class(), open.pitch_class());
        }
    }

    #[test]
    fn finds_every_do_on_the_ukulele() {
        let found: Vec<(usize, u8)> = Tuning::UKULELE
            .positions(PitchClass::new(0), 12)
            .map(|position| (position.string, position.fret))
            .collect();
        // La string fret 3, Mi string fret 8, Do string open and fret 12, Sol string fret 5.
        assert_eq!(found, [(0, 3), (1, 8), (2, 0), (2, 12), (3, 5)]);
    }

    #[test]
    fn the_nut_is_at_zero_and_the_octave_fret_at_one() {
        assert_eq!(fret_line(0), 0.);
        assert!((fret_line(12) - 1.).abs() < 1e-6);
    }

    #[test]
    fn every_fret_cell_is_narrower_than_the_one_before() {
        let widths: Vec<f32> = (1..=12).map(|f| fret_line(f) - fret_line(f - 1)).collect();
        for pair in widths.windows(2) {
            assert!(pair[1] < pair[0], "{pair:?}");
        }
    }
}
