use crate::expand::expand;
use serde::Deserialize;
use std::fmt;
use std::time::Duration;
use theory::Note;

const LESSON_FILES: [(&str, &str); 4] = [
    (
        "notes/lesson-1.toml",
        include_str!("../content/notes/lesson-1.toml"),
    ),
    (
        "notes/lesson-2.toml",
        include_str!("../content/notes/lesson-2.toml"),
    ),
    (
        "notes/lesson-3.toml",
        include_str!("../content/notes/lesson-3.toml"),
    ),
    (
        "notes/lesson-4.toml",
        include_str!("../content/notes/lesson-4.toml"),
    ),
];
const GEAR_FILE: (&str, &str) = (
    "notes/gear.toml",
    include_str!("../content/notes/gear.toml"),
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentError {
    pub file: String,
    pub message: String,
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.message)
    }
}

impl std::error::Error for ContentError {}

/// One step of a demo: a note held for one pace, or a rest of one pace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Note(Note),
    Rest,
}

/// A lesson, with every placeholder already expanded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lesson {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub button: String,
    pub pace: Duration,
    pub demo: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GearTask {
    /// Stable id, used by the progress file.
    pub id: String,
    pub gear: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    /// Stable id, used by the progress file.
    pub id: &'static str,
    pub lessons: Vec<Lesson>,
    pub gear: Vec<GearTask>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLesson {
    title: String,
    paragraphs: Vec<String>,
    button: String,
    pace_ms: u64,
    demo: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGear {
    task: Vec<RawTask>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTask {
    id: String,
    gear: String,
    text: String,
}

/// Loads the Notes module. The content is embedded, so an error here is a bug
/// in the content files; a unit test loads it, so the app can `expect` it.
pub fn notes() -> Result<Module, ContentError> {
    load(&LESSON_FILES, GEAR_FILE)
}

fn load(lessons: &[(&str, &str)], gear: (&str, &str)) -> Result<Module, ContentError> {
    Ok(Module {
        id: "notes",
        lessons: lessons
            .iter()
            .map(|&(file, text)| lesson(file, text))
            .collect::<Result<_, _>>()?,
        gear: gear_tasks(gear.0, gear.1)?,
    })
}

fn error(file: &str, message: impl fmt::Display) -> ContentError {
    ContentError {
        file: file.to_owned(),
        message: message.to_string(),
    }
}

fn expanded(file: &str, field: &str, text: &str) -> Result<String, ContentError> {
    expand(text).map_err(|e| error(file, format!("{field}: {e}")))
}

fn lesson(file: &str, text: &str) -> Result<Lesson, ContentError> {
    let raw: RawLesson = toml::from_str(text).map_err(|e| error(file, e))?;
    let demo = raw
        .demo
        .iter()
        .map(|step| match step.as_str() {
            "-" => Ok(Step::Rest),
            name => name
                .parse()
                .map(Step::Note)
                .map_err(|e| error(file, format!("demo: bad note {name:?}: {e}"))),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if demo.is_empty() {
        return Err(error(file, "demo: no steps"));
    }
    Ok(Lesson {
        title: expanded(file, "title", &raw.title)?,
        paragraphs: raw
            .paragraphs
            .iter()
            .map(|p| expanded(file, "paragraphs", p))
            .collect::<Result<_, _>>()?,
        button: expanded(file, "button", &raw.button)?,
        pace: Duration::from_millis(raw.pace_ms),
        demo,
    })
}

fn gear_tasks(file: &str, text: &str) -> Result<Vec<GearTask>, ContentError> {
    let raw: RawGear = toml::from_str(text).map_err(|e| error(file, e))?;
    let mut tasks: Vec<GearTask> = Vec::new();
    for task in raw.task {
        if tasks.iter().any(|t| t.id == task.id) {
            return Err(error(file, format!("duplicate task id {:?}", task.id)));
        }
        tasks.push(GearTask {
            text: expanded(file, &format!("task {}: text", task.id), &task.text)?,
            id: task.id,
            gear: task.gear,
        });
    }
    Ok(tasks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(s: &str) -> Step {
        Step::Note(s.parse().unwrap())
    }

    fn module() -> Module {
        notes().expect("the embedded content must load")
    }

    #[test]
    fn the_notes_module_has_the_id_notes() {
        assert_eq!(module().id, "notes");
    }

    #[test]
    fn loads_four_lessons_in_order() {
        let titles: Vec<_> = module().lessons.into_iter().map(|l| l.title).collect();
        assert_eq!(
            titles,
            [
                "Les 7 notes naturelles",
                "Dièses et bémols",
                "Demi-ton et ton",
                "L'octave"
            ]
        );
    }

    #[test]
    fn loads_seven_gear_tasks_with_unique_ids() {
        let gear = module().gear;
        let ids: Vec<_> = gear.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["u1", "g1", "g2", "k1", "k2", "c1", "c2"]);
        assert_eq!(gear[0].gear, "Ukulélé");
    }

    #[test]
    fn no_placeholder_is_left_in_the_text() {
        let module = module();
        let texts = module.lessons.iter().flat_map(|l| {
            [l.title.clone(), l.button.clone()]
                .into_iter()
                .chain(l.paragraphs.clone())
        });
        let gear = module.gear.iter().map(|t| t.text.clone());
        for text in texts.chain(gear) {
            assert!(!text.contains(['{', '}']), "{text}");
        }
    }

    #[test]
    fn demos_and_paces() {
        let lessons = module().lessons;
        assert_eq!(
            lessons[0].demo,
            ["C4", "D4", "E4", "F4", "G4", "A4", "B4", "C5"].map(note)
        );
        assert_eq!(lessons[0].pace, Duration::from_millis(420));
        assert_eq!(lessons[1].demo, ["C4", "C#4"].map(note));
        assert_eq!(lessons[1].pace, Duration::from_millis(700));
        assert_eq!(
            lessons[2].demo,
            [note("E4"), note("F4"), Step::Rest, note("C4"), note("D4")]
        );
        assert_eq!(lessons[2].pace, Duration::from_millis(550));
        assert_eq!(lessons[3].demo, ["A3", "A4"].map(note));
        assert_eq!(lessons[3].pace, Duration::from_millis(800));
    }

    #[test]
    fn spot_checks_of_the_expanded_text() {
        let lessons = module().lessons;
        assert!(
            lessons[0].paragraphs[0].contains("Do Ré Mi Fa Sol La Si (C D E F G A B)"),
            "{:?}",
            lessons[0].paragraphs
        );
        assert_eq!(lessons[0].button, "Écouter");
        assert_eq!(lessons[1].button, "Écouter Do (C) puis Do♯ (C♯)");
        assert!(lessons[1].paragraphs[0].contains("Do♯ (C♯) (dièse"));
        assert!(lessons[1].paragraphs[0].contains("Ré♭ (D♭) (bémol"));
        assert!(lessons[3].paragraphs[0].contains("La3 (A3) sonne à 220 Hz"));
        assert!(lessons[3].paragraphs[0].contains("La4 (A4) à 440 Hz"));
        assert!(lessons[3].paragraphs[1].contains("appelle C3."));
        assert_eq!(lessons[3].button, "Écouter La3 (A3) puis La4 (A4)");
        let gear = module().gear;
        assert!(gear[0].text.contains("Sol Do Mi La (G C E A)"));
        assert!(gear[1].text.contains("Mi La Ré Sol Si Mi (E A D G B E)"));
    }

    const GOOD_LESSON: &str = r#"
        title = "t"
        paragraphs = ["p"]
        button = "b"
        pace_ms = 100
        demo = ["C4"]
    "#;

    #[test]
    fn errors_name_the_file_and_the_problem() {
        let err = lesson("x.toml", &GOOD_LESSON.replace("\"p\"", "\"{pc:H}\"")).unwrap_err();
        assert_eq!(err.file, "x.toml");
        assert!(err.message.contains("paragraphs"), "{err}");
        assert!(err.message.contains("bad pitch class"), "{err}");

        let err = lesson("x.toml", &GOOD_LESSON.replace("\"C4\"", "\"C\"")).unwrap_err();
        assert!(err.message.contains("demo"), "{err}");

        let err = lesson("x.toml", &GOOD_LESSON.replace("pace_ms = 100", "")).unwrap_err();
        assert!(err.message.contains("pace_ms"), "{err}");

        let err = lesson("x.toml", &GOOD_LESSON.replace("[\"C4\"]", "[]")).unwrap_err();
        assert!(err.message.contains("no steps"), "{err}");
    }

    #[test]
    fn duplicate_gear_ids_are_rejected() {
        let text = "[[task]]\nid=\"a\"\ngear=\"g\"\ntext=\"t\"\n[[task]]\nid=\"a\"\ngear=\"g\"\ntext=\"t\"\n";
        let err = gear_tasks("gear.toml", text).unwrap_err();
        assert!(err.message.contains("duplicate"), "{err}");
    }

    #[test]
    fn load_reports_the_broken_file() {
        let err = load(
            &[("a.toml", GOOD_LESSON), ("b.toml", "title = 3")],
            ("gear.toml", ""),
        )
        .unwrap_err();
        assert_eq!(err.file, "b.toml");
        assert!(err.to_string().starts_with("b.toml: "));
    }
}
