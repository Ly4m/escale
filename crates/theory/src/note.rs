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

use std::fmt;
use std::str::FromStr;

/// Why a note name could not be read by [`PitchClass`] or [`Note`] `from_str`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseNoteError {
    /// The text does not start with a letter from `A` to `G` (upper case).
    BadLetter,
    /// What follows the letter and its accidental is not a valid octave
    /// number, or a pitch class was followed by extra text.
    BadOctave,
    /// A [`Note`] needs an octave ("C4"), and there is none.
    MissingOctave,
    /// The note is outside the MIDI range 0..=127 (C-1 to G9).
    OutOfRange,
}

impl fmt::Display for ParseNoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ParseNoteError::BadLetter => "a note name starts with a letter from A to G",
            ParseNoteError::BadOctave => {
                "after the note name, expected an octave number such as 4 or -1"
            }
            ParseNoteError::MissingOctave => "a note needs an octave, such as C4",
            ParseNoteError::OutOfRange => "the note is outside the MIDI range C-1 to G9",
        })
    }
}

impl std::error::Error for ParseNoteError {}

/// Reads a letter `A`–`G` and an optional accidental from the start of `s`.
/// Returns the semitones above Do/C of the letter, the accidental's shift
/// (+1 sharp, -1 flat, 0 none) and the rest of the text.
fn split_name(s: &str) -> Result<(u8, i8, &str), ParseNoteError> {
    let mut chars = s.chars();
    let letter = match chars.next() {
        Some('C') => 0,
        Some('D') => 2,
        Some('E') => 4,
        Some('F') => 5,
        Some('G') => 7,
        Some('A') => 9,
        Some('B') => 11,
        _ => return Err(ParseNoteError::BadLetter),
    };
    let rest = chars.as_str();
    let (shift, rest) = if let Some(after) = rest.strip_prefix(['#', '♯']) {
        (1, after)
    } else if let Some(after) = rest.strip_prefix(['b', '♭']) {
        (-1, after)
    } else {
        (0, rest)
    };
    Ok((letter, shift, rest))
}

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

impl FromStr for PitchClass {
    type Err = ParseNoteError;

    /// Reads a letter `A`–`G` and an optional `#`/`♯` or `b`/`♭`: "C", "C#",
    /// "Db". "B#" is Do and "Cb" is Si: the spelling picks the letter, not
    /// the octave, so only the pitch class is kept.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (letter, shift, rest) = split_name(s)?;
        if !rest.is_empty() {
            return Err(ParseNoteError::BadOctave);
        }
        Ok(PitchClass::new((letter as i8 + shift + 12) as u8))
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

    /// Octave number as the Arturia (KeyStep) and Yamaha documentation prints
    /// it: the scientific octave minus one, so middle C (MIDI 60, Do4 / C4 in
    /// this app) is C3 there. See the GLOSSARY, "Octave".
    pub const fn arturia_octave(self) -> i8 {
        self.octave() - 1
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

impl FromStr for Note {
    type Err = ParseNoteError;

    /// Reads a pitch class followed by a scientific octave, which may be
    /// negative: "A3" (MIDI 57), "C#4" (61), "C-1" (0), "G9" (127). A note
    /// outside MIDI 0..=127 is an error, never clamped. The octave belongs to
    /// the letter, so "B#3" is MIDI 60 and "Cb4" is MIDI 59.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (letter, shift, rest) = split_name(s)?;
        if rest.is_empty() {
            return Err(ParseNoteError::MissingOctave);
        }
        let digits = rest.strip_prefix('-').unwrap_or(rest);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ParseNoteError::BadOctave);
        }
        let octave: i32 = rest.parse().map_err(|_| ParseNoteError::OutOfRange)?;
        let midi = octave
            .checked_add(1)
            .and_then(|o| o.checked_mul(12))
            .map(|base| base + i32::from(letter) + i32::from(shift))
            .ok_or(ParseNoteError::OutOfRange)?;
        u8::try_from(midi)
            .ok()
            .filter(|&m| m <= 127)
            .map(Note)
            .ok_or(ParseNoteError::OutOfRange)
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
        for pc in PitchClass::ALL.into_iter().filter(|pc| pc.is_natural()) {
            assert_eq!(pc.name(Notation::Solfege), pc.flat_name(Notation::Solfege));
        }
    }

    #[test]
    fn midi_landmarks() {
        let middle_c = Note::from_midi(60);
        assert_eq!(middle_c.pitch_class(), PitchClass::new(0));
        assert_eq!(middle_c.octave(), 4);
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

    #[test]
    fn pitch_class_from_letter_and_accidental() {
        let pc = |s: &str| s.parse::<PitchClass>();
        assert_eq!(pc("C"), Ok(PitchClass::new(0)));
        assert_eq!(pc("C#"), Ok(PitchClass::new(1)));
        assert_eq!(pc("C♯"), Ok(PitchClass::new(1)));
        assert_eq!(pc("Db"), Ok(PitchClass::new(1)));
        assert_eq!(pc("D♭"), Ok(PitchClass::new(1)));
        assert_eq!(pc("B#"), Ok(PitchClass::new(0)));
        assert_eq!(pc("Cb"), Ok(PitchClass::new(11)));
        assert_eq!(pc("E#"), Ok(PitchClass::new(5)));
        assert_eq!(pc("A"), Ok(PitchClass::new(9)));
    }

    #[test]
    fn pitch_class_rejects_garbage() {
        for bad in ["", "H", "c", "C##", "Cx", "C4", "#", " C", "C "] {
            assert!(bad.parse::<PitchClass>().is_err(), "{bad:?} should fail");
        }
    }

    #[test]
    fn note_from_name_and_octave() {
        let midi = |s: &str| s.parse::<Note>().map(Note::midi);
        assert_eq!(midi("A3"), Ok(57));
        assert_eq!(midi("C4"), Ok(60));
        assert_eq!(midi("C#4"), Ok(61));
        assert_eq!(midi("Db4"), Ok(61));
        assert_eq!(midi("C♯4"), Ok(61));
        assert_eq!(midi("C-1"), Ok(0));
        assert_eq!(midi("G9"), Ok(127));
        assert_eq!(midi("B#3"), Ok(60));
        assert_eq!(midi("Cb4"), Ok(59));
    }

    #[test]
    fn note_out_of_midi_range_is_an_error_not_clamped() {
        assert_eq!("G#9".parse::<Note>(), Err(ParseNoteError::OutOfRange));
        assert_eq!("Cb-1".parse::<Note>(), Err(ParseNoteError::OutOfRange));
        assert_eq!("C10".parse::<Note>(), Err(ParseNoteError::OutOfRange));
        assert_eq!("C-2".parse::<Note>(), Err(ParseNoteError::OutOfRange));
        assert_eq!(
            "C2147483647".parse::<Note>(),
            Err(ParseNoteError::OutOfRange)
        );
        assert_eq!(
            "C-2147483648".parse::<Note>(),
            Err(ParseNoteError::OutOfRange)
        );
    }

    #[test]
    fn note_rejects_garbage() {
        for bad in [
            "",
            "H4",
            "c4",
            "C",
            "C#",
            "C4x",
            "C+4",
            "4",
            "C 4",
            "C#b4",
            "C99999999999",
        ] {
            assert!(bad.parse::<Note>().is_err(), "{bad:?} should fail");
        }
        assert_eq!("C".parse::<Note>(), Err(ParseNoteError::MissingOctave));
    }

    #[test]
    fn parse_errors_explain_themselves() {
        let message = "H4".parse::<Note>().unwrap_err().to_string();
        assert!(message.contains("A to G"), "{message}");
    }

    #[test]
    fn arturia_octave_is_scientific_minus_one() {
        assert_eq!(Note::from_midi(60).arturia_octave(), 3);
        assert_eq!(Note::from_midi(59).arturia_octave(), 2);
        assert_eq!(Note::from_midi(0).arturia_octave(), -2);
        assert_eq!(Note::from_midi(127).arturia_octave(), 8);
    }
}
