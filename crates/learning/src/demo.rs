use theory::Note;

use crate::content::Step;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moves {
    /// The note started by the previous step, to let go of.
    pub release: Option<Note>,
    pub press: Option<Note>,
}

/// The moves at step `n`, or `None` once the demo is over.
///
/// Steps `0..demo.len()` each release the previous note, then press their own
/// note (a rest presses nothing). Step `demo.len()` comes one pace after the
/// last one started and only releases it.
pub fn moves(demo: &[Step], n: usize) -> Option<Moves> {
    if n > demo.len() {
        return None;
    }
    let release = match n.checked_sub(1).map(|previous| demo[previous]) {
        Some(Step::Note(note)) => Some(note),
        Some(Step::Rest) | None => None,
    };
    let press = match demo.get(n) {
        Some(&Step::Note(note)) => Some(note),
        Some(Step::Rest) | None => None,
    };
    Some(Moves { release, press })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(midi: u8) -> Note {
        Note::from_midi(midi)
    }

    fn demo() -> Vec<Step> {
        vec![Step::Note(note(64)), Step::Note(note(65)), Step::Rest]
    }

    #[test]
    fn the_first_step_only_presses() {
        assert_eq!(
            moves(&demo(), 0),
            Some(Moves {
                release: None,
                press: Some(note(64))
            })
        );
    }

    #[test]
    fn a_note_step_releases_the_previous_note_then_presses_its_own() {
        assert_eq!(
            moves(&demo(), 1),
            Some(Moves {
                release: Some(note(64)),
                press: Some(note(65))
            })
        );
    }

    #[test]
    fn a_rest_only_releases() {
        assert_eq!(
            moves(&demo(), 2),
            Some(Moves {
                release: Some(note(65)),
                press: None
            })
        );
    }

    #[test]
    fn after_a_rest_there_is_nothing_to_release() {
        let demo = [Step::Rest, Step::Note(note(60))];
        assert_eq!(moves(&demo, 1).unwrap().release, None);
    }

    #[test]
    fn the_last_note_is_released_one_pace_after_it_starts() {
        let demo = [Step::Note(note(60)), Step::Note(note(62))];
        assert_eq!(
            moves(&demo, 2),
            Some(Moves {
                release: Some(note(62)),
                press: None
            })
        );
    }

    #[test]
    fn the_demo_is_over_after_that() {
        assert_eq!(moves(&demo(), 4), None);
        assert_eq!(moves(&[], 1), None);
    }

    #[test]
    fn every_pressed_note_is_released_by_the_end_of_every_lesson() {
        let module = crate::notes().unwrap();
        for lesson in &module.lessons {
            let mut held = Vec::new();
            let mut n = 0;
            while let Some(step) = moves(&lesson.demo, n) {
                if let Some(note) = step.release {
                    let at = held.iter().position(|&h| h == note).unwrap();
                    held.remove(at);
                }
                held.extend(step.press);
                n += 1;
            }
            assert!(held.is_empty(), "{} leaves {held:?} held", lesson.title);
        }
    }
}
