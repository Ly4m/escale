use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use theory::Note;

const RISE: Duration = Duration::from_millis(60);

const FADE: Duration = Duration::from_millis(600);

const FULL: f32 = 1.;

#[derive(Clone, Copy, Debug)]
enum Glow {
    Held { from: f32, since: Instant },
    Fading { from: f32, since: Instant },
}

impl Glow {
    fn strength(self, now: Instant) -> f32 {
        let share_of = |whole: Duration, since: Instant| {
            now.saturating_duration_since(since).as_secs_f32() / whole.as_secs_f32()
        };
        match self {
            Glow::Held { from, since } => (from + share_of(RISE, since)).min(FULL),
            Glow::Fading { from, since } => (from - share_of(FADE, since)).max(0.),
        }
    }

    fn is_moving(self, now: Instant) -> bool {
        match self {
            Glow::Held { .. } => self.strength(now) < FULL,
            Glow::Fading { .. } => self.strength(now) > 0.,
        }
    }

    fn has_ended(self, now: Instant) -> bool {
        matches!(self, Glow::Fading { .. }) && !self.is_moving(now)
    }
}

#[derive(Debug, Default)]
pub struct Glows {
    by_note: BTreeMap<Note, Glow>,
}

impl Glows {
    fn key_down(&mut self, note: Note, now: Instant) {
        let from = match self.by_note.get(&note) {
            Some(Glow::Held { .. }) => return,
            Some(Glow::Fading { .. }) => FULL,
            None => 0.,
        };
        self.by_note.insert(note, Glow::Held { from, since: now });
    }

    fn key_up(&mut self, note: Note, now: Instant) {
        if let Some(glow @ Glow::Held { .. }) = self.by_note.get_mut(&note) {
            *glow = Glow::Fading {
                from: glow.strength(now),
                since: now,
            };
        }
    }

    pub fn follow(&mut self, held: impl IntoIterator<Item = Note>, now: Instant) {
        let held: BTreeSet<Note> = held.into_iter().collect();
        let released: Vec<Note> = self
            .by_note
            .keys()
            .copied()
            .filter(|note| !held.contains(note))
            .collect();
        for note in released {
            self.key_up(note, now);
        }
        for note in held {
            self.key_down(note, now);
        }
        self.by_note.retain(|_, glow| !glow.has_ended(now));
    }

    pub fn strength(&self, note: Note, now: Instant) -> f32 {
        self.by_note
            .get(&note)
            .map_or(0., |glow| glow.strength(now))
    }

    pub fn is_moving(&self, now: Instant) -> bool {
        self.by_note.values().any(|glow| glow.is_moving(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DO4: u8 = 60;

    fn note(midi: u8) -> Note {
        Note::from_midi(midi)
    }

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    fn assert_strength(glows: &Glows, at: Instant, expected: f32) {
        let strength = glows.strength(note(DO4), at);
        assert!(
            (strength - expected).abs() < 1e-4,
            "expected {expected}, got {strength}"
        );
    }

    #[test]
    fn a_key_down_raises_the_glow_to_full_in_60_ms() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.key_down(note(DO4), start);
        assert_strength(&glows, start, 0.);
        assert_strength(&glows, start + ms(30), 0.5);
        assert_strength(&glows, start + ms(60), 1.);
    }

    #[test]
    fn the_glow_stays_full_while_the_key_is_held() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.key_down(note(DO4), start);
        assert_strength(&glows, start + ms(61), 1.);
        assert_strength(&glows, start + ms(5_000), 1.);
    }

    #[test]
    fn a_key_up_fades_the_glow_to_nothing_in_600_ms() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.key_down(note(DO4), start);
        let release = start + ms(1_000);
        glows.key_up(note(DO4), release);
        assert_strength(&glows, release, 1.);
        assert_strength(&glows, release + ms(300), 0.5);
        assert_strength(&glows, release + ms(600), 0.);
        assert_strength(&glows, release + ms(5_000), 0.);
    }

    #[test]
    fn a_note_played_again_during_its_fade_is_back_to_full_at_once() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.key_down(note(DO4), start);
        glows.key_up(note(DO4), start + ms(1_000));
        let replay = start + ms(1_300);
        glows.key_down(note(DO4), replay);
        assert_strength(&glows, replay, 1.);
        assert_strength(&glows, replay + ms(2_000), 1.);
    }

    #[test]
    fn a_key_released_during_the_rise_fades_from_the_strength_reached() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.key_down(note(DO4), start);
        let release = start + ms(30);
        glows.key_up(note(DO4), release);
        assert_strength(&glows, release, 0.5);
        assert_strength(&glows, release + ms(150), 0.25);
        assert_strength(&glows, release + ms(300), 0.);
    }

    #[test]
    fn a_second_key_down_on_a_held_note_does_not_restart_the_rise() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.key_down(note(DO4), start);
        glows.key_down(note(DO4), start + ms(30));
        assert_strength(&glows, start + ms(45), 0.75);
    }

    #[test]
    fn a_note_never_played_does_not_glow() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.key_down(note(DO4), start);
        assert_eq!(glows.strength(note(62), start + ms(60)), 0.);
    }

    #[test]
    fn glows_move_only_while_one_is_rising_or_fading() {
        let start = Instant::now();
        let mut glows = Glows::default();
        assert!(!glows.is_moving(start));
        glows.key_down(note(DO4), start);
        assert!(glows.is_moving(start));
        assert!(glows.is_moving(start + ms(59)));
        assert!(!glows.is_moving(start + ms(60)));
        glows.key_up(note(DO4), start + ms(1_000));
        assert!(glows.is_moving(start + ms(1_000)));
        assert!(glows.is_moving(start + ms(1_599)));
        assert!(!glows.is_moving(start + ms(1_600)));
    }

    #[test]
    fn following_the_held_notes_raises_the_new_ones_and_fades_the_released_ones() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.follow([note(DO4), note(64)], start);
        let release = start + ms(1_000);
        glows.follow([note(64)], release);
        assert_strength(&glows, release + ms(300), 0.5);
        assert_eq!(glows.strength(note(64), release + ms(300)), 1.);
    }

    #[test]
    fn following_the_same_held_notes_again_changes_nothing() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.follow([note(DO4)], start);
        glows.follow([note(DO4)], start + ms(30));
        assert_strength(&glows, start + ms(45), 0.75);
        glows.follow([], start + ms(1_000));
        glows.follow([], start + ms(1_300));
        assert_strength(&glows, start + ms(1_450), 0.25);
    }

    #[test]
    fn a_glow_whose_fade_has_ended_is_forgotten_and_rises_anew() {
        let start = Instant::now();
        let mut glows = Glows::default();
        glows.follow([note(DO4)], start);
        glows.follow([], start + ms(1_000));
        glows.follow([], start + ms(1_600));
        let replay = start + ms(2_000);
        glows.follow([note(DO4)], replay);
        assert_strength(&glows, replay, 0.);
        assert_strength(&glows, replay + ms(30), 0.5);
    }
}
