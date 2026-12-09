//! Pitch classes and notes.
//!
//! Western music divides the octave into 12 equal steps called semitones.
//! A *pitch class* is one of those 12 steps regardless of octave ("a Do").
//! A *note* is a pitch class at a given octave ("the Do in the middle of the
//! keyboard"), identified here by its MIDI number.

/// How note names are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notation {
    /// Do Ré Mi Fa Sol La Si — used in France, Italy, Spain…
    Solfege,
    /// C D E F G A B — used in English, and on every chord chart.
    Letters,
}

// Index = number of semitones above Do/C.
const SOLFEGE_SHARP: [&str; 12] = [
    "Do", "Do♯", "Ré", "Ré♯", "Mi", "Fa", "Fa♯", "Sol", "Sol♯", "La", "La♯", "Si",
];
const SOLFEGE_FLAT: [&str; 12] = [
    "Do", "Ré♭", "Ré", "Mi♭", "Mi", "Fa", "Sol♭", "Sol", "La♭", "La", "Si♭", "Si",
];
const LETTERS_SHARP: [&str; 12] = [
    "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B",
];
const LETTERS_FLAT: [&str; 12] = [
    "C", "D♭", "D", "E♭", "E", "F", "G♭", "G", "A♭", "A", "B♭", "B",
];

/// One of the 12 pitch classes, as semitones above Do/C (0..=11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PitchClass(u8);

impl PitchClass {
    /// All 12 pitch classes, from Do/C upward.
    pub const ALL: [PitchClass; 12] = {
        let mut all = [PitchClass(0); 12];
        let mut i = 0;
        while i < 12 {
            all[i] = PitchClass(i as u8);
            i += 1;
        }
        all
    };

    /// Builds a pitch class from any semitone count; 12 wraps back to 0,
    /// because going up 12 semitones lands on the same note one octave higher.
    pub const fn new(semitones: u8) -> Self {
        PitchClass(semitones % 12)
    }

    /// Semitones above Do/C, 0..=11.
    pub const fn semitones(self) -> u8 {
        self.0
    }

    /// A natural note is one of the 7 white keys: Do Ré Mi Fa Sol La Si.
    /// The other 5 (black keys) only exist as a sharp or a flat of a neighbour.
    pub const fn is_natural(self) -> bool {
        matches!(self.0, 0 | 2 | 4 | 5 | 7 | 9 | 11)
    }

    /// Name using a sharp (♯ = one semitone above) for black keys: "Do♯".
    pub fn name(self, notation: Notation) -> &'static str {
        let names = match notation {
            Notation::Solfege => &SOLFEGE_SHARP,
            Notation::Letters => &LETTERS_SHARP,
        };
        names[self.0 as usize]
    }

    /// Name using a flat (♭ = one semitone below) for black keys: "Ré♭".
    /// Do♯ and Ré♭ are the same key — two spellings of one sound, called
    /// *enharmonic* equivalents. Natural notes return the same as [`name`].
    ///
    /// [`name`]: PitchClass::name
    pub fn flat_name(self, notation: Notation) -> &'static str {
        let names = match notation {
            Notation::Solfege => &SOLFEGE_FLAT,
            Notation::Letters => &LETTERS_FLAT,
        };
        names[self.0 as usize]
    }
}

/// A note at a precise octave, stored as its MIDI number (0..=127).
/// MIDI 60 is middle C (Do4); MIDI 69 is the La4 that orchestras tune to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Note(u8);

impl Note {
    /// Builds a note from a MIDI number, clamped to the valid 0..=127 range.
    pub const fn from_midi(midi: u8) -> Self {
        Note(if midi > 127 { 127 } else { midi })
    }

    pub const fn midi(self) -> u8 {
        self.0
    }

    pub const fn pitch_class(self) -> PitchClass {
        PitchClass::new(self.0)
    }

    /// Octave number in scientific pitch notation: MIDI 60 is Do4 / C4.
    /// Octaves change at Do, not at La.
    pub const fn octave(self) -> i8 {
        (self.0 / 12) as i8 - 1
    }

    /// The note `semitones` higher, clamped to the MIDI range.
    pub const fn up(self, semitones: u8) -> Self {
        Note::from_midi(self.0.saturating_add(semitones))
    }

    /// Frequency in hertz, in equal temperament with La4 = 440 Hz.
    /// One octave up doubles the frequency, so each of the 12 semitones
    /// multiplies it by the twelfth root of 2.
    pub fn frequency(self) -> f32 {
        440.0 * 2f32.powf((self.0 as f32 - 69.0) / 12.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_naturals_five_accidentals() {
        let naturals = PitchClass::ALL.iter().filter(|pc| pc.is_natural()).count();
        assert_eq!(naturals, 7);
    }

    #[test]
    fn names_in_both_notations() {
        let c_sharp = PitchClass::new(1);
        assert_eq!(c_sharp.name(Notation::Solfege), "Do♯");
        assert_eq!(c_sharp.flat_name(Notation::Solfege), "Ré♭");
        assert_eq!(c_sharp.name(Notation::Letters), "C♯");
        assert_eq!(c_sharp.flat_name(Notation::Letters), "D♭");
        // Naturals have a single spelling.
        for pc in PitchClass::ALL.into_iter().filter(|pc| pc.is_natural()) {
            assert_eq!(pc.name(Notation::Solfege), pc.flat_name(Notation::Solfege));
        }
    }

    #[test]
    fn midi_landmarks() {
        let middle_c = Note::from_midi(60);
        assert_eq!(middle_c.pitch_class(), PitchClass::new(0));
        assert_eq!(middle_c.octave(), 4);
        // Si3 is one semitone below Do4: the octave number changes at Do.
        assert_eq!(Note::from_midi(59).octave(), 3);
        assert_eq!(Note::from_midi(0).octave(), -1);
        assert_eq!(Note::from_midi(200).midi(), 127);
    }

    #[test]
    fn octave_doubles_frequency() {
        let a4 = Note::from_midi(69);
        assert!((a4.frequency() - 440.0).abs() < 1e-3);
        assert!((a4.up(12).frequency() - 880.0).abs() < 1e-2);
        assert!((Note::from_midi(60).frequency() - 261.626).abs() < 1e-2);
    }
}
