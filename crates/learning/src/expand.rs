use crate::spelling::{arturia_label, inline, note_inline};
use theory::{Notation, Note, PitchClass, Tuning};

/// Replaces every placeholder in `text`. The error says what is wrong, not
/// where: the caller adds the file name.
pub fn expand(text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(['{', '}']) {
        out.push_str(&rest[..open]);
        let after = &rest[open..];
        if after.starts_with('}') {
            return Err("unmatched `}`".to_owned());
        }
        let close = after
            .find('}')
            .ok_or_else(|| format!("unclosed `{{` in {after:?}"))?;
        out.push_str(&placeholder(&after[1..close])?);
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

fn placeholder(body: &str) -> Result<String, String> {
    let (kind, arg) = match body.split_once(':') {
        Some((kind, arg)) => (kind, Some(arg)),
        None => (body, None),
    };
    match (kind, arg) {
        ("naturals", None) => Ok(naturals()),
        ("naturals", Some(_)) => Err("`{naturals}` takes no argument".to_owned()),
        (_, None) => Err(format!("`{{{kind}}}` needs an argument: `{{{kind}:…}}`")),
        ("pc", Some(arg)) => Ok(inline(pitch_class(arg)?)),
        ("sharp", Some(arg)) => spelling_only(pitch_class(arg)?, true),
        ("flat", Some(arg)) => spelling_only(pitch_class(arg)?, false),
        ("note", Some(arg)) => Ok(note_inline(note(arg)?)),
        ("hz", Some(arg)) => Ok(format!("{} Hz", note(arg)?.frequency().round())),
        ("tuning", Some(arg)) => tuning(arg),
        ("arturia", Some(arg)) => Ok(arturia_label(note(arg)?)),
        (kind, Some(_)) => Err(format!("unknown placeholder kind `{kind}`")),
    }
}

fn pitch_class(arg: &str) -> Result<PitchClass, String> {
    arg.parse()
        .map_err(|e| format!("bad pitch class {arg:?}: {e}"))
}

fn note(arg: &str) -> Result<Note, String> {
    arg.parse().map_err(|e| format!("bad note {arg:?}: {e}"))
}

fn naturals() -> String {
    let naturals: Vec<_> = PitchClass::ALL
        .into_iter()
        .filter(|pc| pc.is_natural())
        .collect();
    let join = |notation| {
        naturals
            .iter()
            .map(|pc| pc.name(notation))
            .collect::<Vec<_>>()
            .join(" ")
    };
    format!("{} ({})", join(Notation::Solfege), join(Notation::Letters))
}

fn spelling_only(pitch_class: PitchClass, sharp: bool) -> Result<String, String> {
    if pitch_class.is_natural() {
        return Err(format!(
            "{} is a natural note: it has no sharp or flat spelling",
            inline(pitch_class)
        ));
    }
    let name = |notation| {
        if sharp {
            pitch_class.name(notation)
        } else {
            pitch_class.flat_name(notation)
        }
    };
    Ok(format!(
        "{} ({})",
        name(Notation::Solfege),
        name(Notation::Letters)
    ))
}

fn tuning(arg: &str) -> Result<String, String> {
    let tuning = match arg {
        "guitar" => Tuning::GUITAR,
        "ukulele" => Tuning::UKULELE,
        _ => {
            return Err(format!(
                "unknown tuning {arg:?}: expected guitar or ukulele"
            ));
        }
    };
    let low_to_high = tuning.open_strings.iter().rev();
    let names = |notation| {
        low_to_high
            .clone()
            .map(|note| note.pitch_class().name(notation))
            .collect::<Vec<_>>()
            .join(" ")
    };
    Ok(format!(
        "{} ({})",
        names(Notation::Solfege),
        names(Notation::Letters)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(text: &str) -> String {
        expand(text).unwrap()
    }

    #[test]
    fn pitch_class() {
        assert_eq!(ok("{pc:D}"), "Ré (D)");
        assert_eq!(ok("{pc:C#}"), "Do♯ / Ré♭ (C♯ / D♭)");
        assert_eq!(ok("{pc:Db}"), "Do♯ / Ré♭ (C♯ / D♭)");
    }

    #[test]
    fn sharp_and_flat_spellings() {
        assert_eq!(ok("{sharp:C#}"), "Do♯ (C♯)");
        assert_eq!(ok("{flat:C#}"), "Ré♭ (D♭)");
    }

    #[test]
    fn spelling_of_a_natural_is_an_error() {
        assert!(expand("{sharp:D}").unwrap_err().contains("natural"));
        assert!(expand("{flat:D}").unwrap_err().contains("natural"));
    }

    #[test]
    fn note() {
        assert_eq!(ok("{note:A3}"), "La3 (A3)");
        assert_eq!(ok("{note:C#4}"), "Do♯4 / Ré♭4 (C♯4 / D♭4)");
    }

    #[test]
    fn naturals() {
        assert_eq!(ok("{naturals}"), "Do Ré Mi Fa Sol La Si (C D E F G A B)");
    }

    #[test]
    fn hertz_are_rounded() {
        assert_eq!(ok("{hz:A3}"), "220 Hz");
        assert_eq!(ok("{hz:A4}"), "440 Hz");
        assert_eq!(ok("{hz:C4}"), "262 Hz");
    }

    #[test]
    fn tunings_run_from_the_lowest_string_up() {
        assert_eq!(ok("{tuning:guitar}"), "Mi La Ré Sol Si Mi (E A D G B E)");
        assert_eq!(ok("{tuning:ukulele}"), "Sol Do Mi La (G C E A)");
    }

    #[test]
    fn arturia_octave_is_one_lower_and_letters_only() {
        assert_eq!(ok("{arturia:C4}"), "C3");
        assert_eq!(ok("{arturia:C#4}"), "C♯3 / D♭3");
        assert_eq!(ok("{arturia:C-1}"), "C-2");
    }

    #[test]
    fn text_around_placeholders_is_kept() {
        assert_eq!(ok("a {pc:D}, b {pc:E} c"), "a Ré (D), b Mi (E) c");
        assert_eq!(ok("rien à faire"), "rien à faire");
    }

    #[test]
    fn errors() {
        assert!(expand("{wat:C}").unwrap_err().contains("unknown"));
        assert!(expand("{pc:H}").unwrap_err().contains("bad pitch class"));
        assert!(expand("{note:C}").unwrap_err().contains("bad note"));
        assert!(expand("{hz:A99}").unwrap_err().contains("bad note"));
        assert!(expand("{tuning:banjo}").unwrap_err().contains("banjo"));
        assert!(expand("{pc}").unwrap_err().contains("argument"));
        assert!(expand("{naturals:x}").unwrap_err().contains("no argument"));
        assert!(expand("{pc:C").unwrap_err().contains("unclosed"));
        assert!(expand("x }").unwrap_err().contains("unmatched"));
    }
}
