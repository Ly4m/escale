use crate::dice::Dice;
use theory::{Note, PitchClass};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuizState {
    Off,
    Asking { target: PitchClass },
    Found { target: PitchClass },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The quiz was not asking.
    Ignored,
    Right,
    /// Wrong; carries the pitch class that was actually played.
    Wrong(PitchClass),
}

#[derive(Clone, Debug)]
pub struct Quiz {
    state: QuizState,
    right: u32,
    attempts: u32,
    streak: u32,
    best: u32,
    best_changed: bool,
    previous: Option<PitchClass>,
}

impl Quiz {
    pub fn new(best: u32) -> Self {
        Quiz {
            state: QuizState::Off,
            right: 0,
            attempts: 0,
            streak: 0,
            best,
            best_changed: false,
            previous: None,
        }
    }

    /// Resets the counts (not the record) and draws a question.
    pub fn start(&mut self, dice: &mut Dice) {
        self.right = 0;
        self.attempts = 0;
        self.streak = 0;
        self.best_changed = false;
        self.draw(dice);
    }

    /// Stops asking. The counts stay.
    pub fn stop(&mut self) {
        self.state = QuizState::Off;
    }

    /// Checks a note the learner played, by pitch class.
    pub fn answer(&mut self, note: Note) -> Outcome {
        let QuizState::Asking { target } = self.state else {
            return Outcome::Ignored;
        };
        self.attempts += 1;
        let played = note.pitch_class();
        if played == target {
            self.right += 1;
            self.streak += 1;
            self.best_changed = self.streak > self.best;
            self.best = self.best.max(self.streak);
            self.state = QuizState::Found { target };
            Outcome::Right
        } else {
            self.streak = 0;
            self.best_changed = false;
            Outcome::Wrong(played)
        }
    }

    /// Draws the next question; only acts after a right answer.
    pub fn next(&mut self, dice: &mut Dice) {
        if matches!(self.state, QuizState::Found { .. }) {
            self.draw(dice);
        }
    }

    fn draw(&mut self, dice: &mut Dice) {
        let roll = dice.roll();
        let target = match self.previous {
            None => PitchClass::new((roll % 12) as u8),
            Some(previous) => {
                let pick = (roll % 11) as u8;
                let semitones = if pick >= previous.semitones() {
                    pick + 1
                } else {
                    pick
                };
                PitchClass::new(semitones)
            }
        };
        self.previous = Some(target);
        self.state = QuizState::Asking { target };
    }

    pub fn state(&self) -> QuizState {
        self.state
    }

    /// The pitch class being asked, or just found; `None` when stopped.
    pub fn target(&self) -> Option<PitchClass> {
        match self.state {
            QuizState::Off => None,
            QuizState::Asking { target } | QuizState::Found { target } => Some(target),
        }
    }

    pub fn right(&self) -> u32 {
        self.right
    }

    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    pub fn streak(&self) -> u32 {
        self.streak
    }

    pub fn best(&self) -> u32 {
        self.best
    }

    /// Whether the last answer raised the record.
    pub fn best_changed(&self) -> bool {
        self.best_changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn note(s: &str) -> Note {
        s.parse().unwrap()
    }

    fn pc(s: &str) -> PitchClass {
        s.parse().unwrap()
    }

    fn asking(target: &str) -> (Quiz, Dice) {
        for seed in 1.. {
            let mut dice = Dice::new(seed);
            let mut quiz = Quiz::new(0);
            quiz.start(&mut dice);
            if quiz.target() == Some(pc(target)) {
                return (quiz, dice);
            }
        }
        unreachable!()
    }

    #[test]
    fn new_quiz_is_off() {
        let quiz = Quiz::new(5);
        assert_eq!(quiz.state(), QuizState::Off);
        assert_eq!(quiz.target(), None);
        assert_eq!(quiz.best(), 5);
        assert_eq!((quiz.right(), quiz.attempts(), quiz.streak()), (0, 0, 0));
    }

    #[test]
    fn first_draw_is_roll_mod_12() {
        let mut probe = Dice::new(7);
        let expected = PitchClass::new((probe.roll() % 12) as u8);
        let mut quiz = Quiz::new(0);
        quiz.start(&mut Dice::new(7));
        assert_eq!(quiz.state(), QuizState::Asking { target: expected });
    }

    #[test]
    fn later_draws_pick_among_the_eleven_others() {
        let (mut quiz, mut dice) = asking("D");
        let mut probe = dice.clone();
        let pick = (probe.roll() % 11) as u8;
        let expected = if pick >= 2 { pick + 1 } else { pick };
        quiz.answer(note("D4"));
        quiz.next(&mut dice);
        assert_eq!(quiz.target(), Some(PitchClass::new(expected)));
    }

    #[test]
    fn never_repeats_and_draws_everything() {
        for seed in [1, 2, 3, 99, 12345, u64::MAX] {
            let mut dice = Dice::new(seed);
            let mut quiz = Quiz::new(0);
            quiz.start(&mut dice);
            let mut seen = HashSet::new();
            let mut last = quiz.target().unwrap();
            seen.insert(last);
            for _ in 0..500 {
                quiz.answer(Note::from_midi(60 + last.semitones()));
                quiz.next(&mut dice);
                let target = quiz.target().unwrap();
                assert_ne!(target, last, "seed {seed}");
                seen.insert(target);
                last = target;
            }
            assert_eq!(seen.len(), 12, "seed {seed}");
        }
    }

    #[test]
    fn never_repeats_across_stop_and_start() {
        for seed in 1..200 {
            let mut dice = Dice::new(seed);
            let mut quiz = Quiz::new(0);
            quiz.start(&mut dice);
            let before = quiz.target().unwrap();
            quiz.stop();
            quiz.start(&mut dice);
            assert_ne!(quiz.target().unwrap(), before, "seed {seed}");
        }
    }

    #[test]
    fn right_answer_counts_and_pauses() {
        let (mut quiz, _) = asking("E");
        assert_eq!(quiz.answer(note("E2")), Outcome::Right);
        assert_eq!(
            (quiz.right(), quiz.attempts(), quiz.streak(), quiz.best()),
            (1, 1, 1, 1)
        );
        assert!(quiz.best_changed());
        assert_eq!(quiz.state(), QuizState::Found { target: pc("E") });
    }

    #[test]
    fn wrong_answer_resets_streak_and_keeps_target() {
        let (mut quiz, mut dice) = asking("E");
        quiz.answer(note("E4"));
        quiz.next(&mut dice);
        let target = quiz.target().unwrap();
        let other = Note::from_midi(60 + (target.semitones() + 1) % 12);
        assert_eq!(
            quiz.answer(other),
            Outcome::Wrong(PitchClass::new((target.semitones() + 1) % 12))
        );
        assert_eq!(
            (quiz.right(), quiz.attempts(), quiz.streak(), quiz.best()),
            (1, 2, 0, 1)
        );
        assert!(!quiz.best_changed());
        assert_eq!(quiz.state(), QuizState::Asking { target });
    }

    #[test]
    fn best_only_changes_when_beaten() {
        let mut dice = Dice::new(5);
        let mut quiz = Quiz::new(2);
        quiz.start(&mut dice);
        for expected_change in [false, false, true] {
            let target = quiz.target().unwrap();
            quiz.answer(Note::from_midi(60 + target.semitones()));
            assert_eq!(quiz.best_changed(), expected_change);
            quiz.next(&mut dice);
        }
        assert_eq!(quiz.best(), 3);
    }

    #[test]
    fn answers_are_ignored_unless_asking() {
        let mut quiz = Quiz::new(0);
        assert_eq!(quiz.answer(note("C4")), Outcome::Ignored);
        let (mut quiz, _) = asking("C");
        quiz.answer(note("C4"));
        assert_eq!(quiz.answer(note("C4")), Outcome::Ignored);
        assert_eq!(quiz.answer(note("D4")), Outcome::Ignored);
        assert_eq!((quiz.right(), quiz.attempts()), (1, 1));
        quiz.stop();
        assert_eq!(quiz.answer(note("C4")), Outcome::Ignored);
        assert_eq!(quiz.attempts(), 1);
    }

    #[test]
    fn next_only_acts_after_a_right_answer() {
        let (mut quiz, mut dice) = asking("G");
        let asking_state = quiz.state();
        quiz.next(&mut dice);
        assert_eq!(quiz.state(), asking_state);

        quiz.stop();
        quiz.next(&mut dice);
        assert_eq!(quiz.state(), QuizState::Off);

        let (mut quiz, mut dice) = asking("G");
        quiz.answer(note("G4"));
        quiz.next(&mut dice);
        assert!(matches!(quiz.state(), QuizState::Asking { target } if target != pc("G")));
    }

    #[test]
    fn stop_keeps_counts_and_start_resets_but_keeps_best() {
        let mut dice = Dice::new(3);
        let mut quiz = Quiz::new(1);
        quiz.start(&mut dice);
        for _ in 0..3 {
            let target = quiz.target().unwrap();
            quiz.answer(Note::from_midi(60 + target.semitones()));
            quiz.next(&mut dice);
        }
        quiz.stop();
        assert_eq!(quiz.state(), QuizState::Off);
        assert_eq!(
            (quiz.right(), quiz.attempts(), quiz.streak(), quiz.best()),
            (3, 3, 3, 3)
        );
        quiz.start(&mut dice);
        assert_eq!(
            (quiz.right(), quiz.attempts(), quiz.streak(), quiz.best()),
            (0, 0, 0, 3)
        );
        assert!(!quiz.best_changed());
        assert!(matches!(quiz.state(), QuizState::Asking { .. }));
    }

    #[test]
    fn stopping_during_the_pause_goes_off() {
        let (mut quiz, mut dice) = asking("A");
        quiz.answer(note("A4"));
        quiz.stop();
        quiz.next(&mut dice);
        assert_eq!(quiz.state(), QuizState::Off);
    }
}
