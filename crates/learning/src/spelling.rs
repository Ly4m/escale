use theory::{Notation, Note, PitchClass};

/// The two-line spelling of a pitch class (or note): solfège on one line,
/// letters on the other, e.g. `"Do♯ / Ré♭"` and `"C♯ / D♭"`. A natural has one
/// name per line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    pub solfege: String,
    pub letters: String,
}

fn spell(pitch_class: PitchClass, notation: Notation, octave: &str) -> String {
    let sharp = pitch_class.name(notation);
    let flat = pitch_class.flat_name(notation);
    if sharp == flat {
        format!("{sharp}{octave}")
    } else {
        format!("{sharp}{octave} / {flat}{octave}")
    }
}

fn lines(pitch_class: PitchClass, octave: &str) -> Lines {
    Lines {
        solfege: spell(pitch_class, Notation::Solfege, octave),
        letters: spell(pitch_class, Notation::Letters, octave),
    }
}

/// `Do♯ / Ré♭` over `C♯ / D♭`; `Ré` over `D`.
pub fn pitch_class_lines(pitch_class: PitchClass) -> Lines {
    lines(pitch_class, "")
}

/// Like [`pitch_class_lines`] with the scientific octave: `Do♯4 / Ré♭4`.
pub fn note_lines(note: Note) -> Lines {
    lines(note.pitch_class(), &note.octave().to_string())
}

/// The label the KeyStep documentation prints for a key: letters only, with
/// its octave number (one lower than the scientific one): `C3` for C4.
pub fn arturia_label(note: Note) -> String {
    spell(
        note.pitch_class(),
        Notation::Letters,
        &note.arturia_octave().to_string(),
    )
}

fn join(lines: Lines) -> String {
    format!("{} ({})", lines.solfege, lines.letters)
}

/// The inline form, *solfège (letters)*: `Do♯ / Ré♭ (C♯ / D♭)`.
pub fn inline(pitch_class: PitchClass) -> String {
    join(pitch_class_lines(pitch_class))
}

/// The inline form of a note: `La3 (A3)`.
pub fn note_inline(note: Note) -> String {
    join(note_lines(note))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(s: &str) -> PitchClass {
        s.parse().unwrap()
    }

    #[test]
    fn black_keys_have_two_names_per_line() {
        let lines = pitch_class_lines(pc("C#"));
        assert_eq!(lines.solfege, "Do♯ / Ré♭");
        assert_eq!(lines.letters, "C♯ / D♭");
    }

    #[test]
    fn naturals_have_one_name_per_line() {
        let lines = pitch_class_lines(pc("D"));
        assert_eq!(lines.solfege, "Ré");
        assert_eq!(lines.letters, "D");
    }

    #[test]
    fn inline_forms() {
        assert_eq!(inline(pc("C#")), "Do♯ / Ré♭ (C♯ / D♭)");
        assert_eq!(inline(pc("D")), "Ré (D)");
        assert_eq!(note_inline("A3".parse().unwrap()), "La3 (A3)");
        assert_eq!(
            note_inline("C#4".parse().unwrap()),
            "Do♯4 / Ré♭4 (C♯4 / D♭4)"
        );
    }
}
