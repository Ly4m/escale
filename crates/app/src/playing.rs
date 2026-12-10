use std::collections::BTreeSet;

use theory::Note;

pub use synth::Source;

#[derive(Debug, Default)]
pub struct Playing {
    held_by_mouse: BTreeSet<Note>,
    held_over_midi: BTreeSet<Note>,
    held_by_demo: BTreeSet<Note>,
    last_played: Option<Note>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyLook {
    Held,
    LastPlayed,
    Attenuated,
    Resting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeckLook {
    Resting,
    PitchClass,
    Exact,
    ExactHeld,
}

impl Playing {
    pub fn key_down(&mut self, source: Source, note: Note) {
        self.held_by(source).insert(note);
        self.last_played = Some(note);
    }

    pub fn key_up(&mut self, source: Source, note: Note) {
        self.held_by(source).remove(&note);
    }

    pub fn release_all(&mut self, source: Source) {
        self.held_by(source).clear();
    }

    pub fn is_held(&self, note: Note) -> bool {
        self.held_by_mouse.contains(&note)
            || self.held_over_midi.contains(&note)
            || self.held_by_demo.contains(&note)
    }

    pub fn held_notes(&self) -> impl Iterator<Item = Note> {
        self.held_by_mouse
            .union(&self.held_over_midi)
            .chain(&self.held_by_demo)
            .copied()
    }

    pub fn last_played(&self) -> Option<Note> {
        self.last_played
    }

    pub fn look(&self, note: Note) -> KeyLook {
        if self.is_held(note) {
            KeyLook::Held
        } else if self.last_played == Some(note) {
            KeyLook::LastPlayed
        } else if self.last_played.map(Note::pitch_class) == Some(note.pitch_class()) {
            KeyLook::Attenuated
        } else {
            KeyLook::Resting
        }
    }

    pub fn neck_look(&self, note: Note) -> NeckLook {
        match self.last_played {
            Some(last) if last == note && self.is_held(note) => NeckLook::ExactHeld,
            Some(last) if last == note => NeckLook::Exact,
            Some(last) if last.pitch_class() == note.pitch_class() => NeckLook::PitchClass,
            _ => NeckLook::Resting,
        }
    }

    fn held_by(&mut self, source: Source) -> &mut BTreeSet<Note> {
        match source {
            Source::Mouse => &mut self.held_by_mouse,
            Source::Midi => &mut self.held_over_midi,
            Source::Demo => &mut self.held_by_demo,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyChanges {
    pub released: Option<Note>,
    pub pressed: Option<Note>,
}

#[derive(Debug, Default)]
pub struct Mouse {
    began_on_key: bool,
    note: Option<Note>,
}

impl Mouse {
    pub fn press(&mut self, note: Note, playing: &mut Playing) -> KeyChanges {
        self.began_on_key = true;
        self.hold(Some(note), playing)
    }

    pub fn drag_to(&mut self, note: Option<Note>, playing: &mut Playing) -> KeyChanges {
        if self.began_on_key {
            self.hold(note, playing)
        } else {
            KeyChanges::default()
        }
    }

    pub fn release(&mut self, playing: &mut Playing) -> KeyChanges {
        self.began_on_key = false;
        self.hold(None, playing)
    }

    pub fn is_playing(&self) -> bool {
        self.began_on_key
    }

    fn hold(&mut self, note: Option<Note>, playing: &mut Playing) -> KeyChanges {
        if self.note == note {
            return KeyChanges::default();
        }
        let released = self.note;
        if let Some(previous) = released {
            playing.key_up(Source::Mouse, previous);
        }
        if let Some(next) = note {
            playing.key_down(Source::Mouse, next);
        }
        self.note = note;
        KeyChanges {
            released,
            pressed: note,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(midi: u8) -> Note {
        Note::from_midi(midi)
    }

    fn down(midi: u8) -> KeyChanges {
        KeyChanges {
            released: None,
            pressed: Some(note(midi)),
        }
    }

    fn up(midi: u8) -> KeyChanges {
        KeyChanges {
            released: Some(note(midi)),
            pressed: None,
        }
    }

    #[test]
    fn pressing_a_key_reports_a_key_down() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        assert_eq!(mouse.press(note(60), &mut playing), down(60));
    }

    #[test]
    fn dragging_to_another_key_reports_the_key_up_then_the_key_down() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        assert_eq!(
            mouse.drag_to(Some(note(62)), &mut playing),
            KeyChanges {
                released: Some(note(60)),
                pressed: Some(note(62)),
            }
        );
    }

    #[test]
    fn dragging_within_a_key_reports_nothing() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        assert_eq!(
            mouse.drag_to(Some(note(60)), &mut playing),
            KeyChanges::default()
        );
    }

    #[test]
    fn dragging_off_the_keys_reports_a_key_up() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        assert_eq!(mouse.drag_to(None, &mut playing), up(60));
    }

    #[test]
    fn releasing_the_button_reports_a_key_up() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        assert_eq!(mouse.release(&mut playing), up(60));
    }

    #[test]
    fn dragging_after_the_release_or_from_outside_the_keys_reports_nothing() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        assert_eq!(
            mouse.drag_to(Some(note(60)), &mut playing),
            KeyChanges::default()
        );
        mouse.press(note(60), &mut playing);
        mouse.release(&mut playing);
        assert_eq!(
            mouse.drag_to(Some(note(62)), &mut playing),
            KeyChanges::default()
        );
        assert_eq!(mouse.release(&mut playing), KeyChanges::default());
    }

    #[test]
    fn at_launch_nothing_is_held_and_no_note_was_played() {
        let playing = Playing::default();
        assert_eq!(playing.last_played(), None);
        assert!(!playing.is_held(note(60)));
        assert_eq!(playing.look(note(60)), KeyLook::Resting);
    }

    #[test]
    fn key_down_holds_the_note_and_makes_it_the_last_played() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(69));
        assert!(playing.is_held(note(69)));
        assert_eq!(playing.last_played(), Some(note(69)));
    }

    #[test]
    fn key_up_releases_the_note_and_keeps_it_as_the_last_played() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(69));
        playing.key_up(Source::Mouse, note(69));
        assert!(!playing.is_held(note(69)));
        assert_eq!(playing.last_played(), Some(note(69)));
    }

    #[test]
    fn a_second_key_down_replaces_the_last_played() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(69));
        playing.key_down(Source::Mouse, note(61));
        assert_eq!(playing.last_played(), Some(note(61)));
        assert!(playing.is_held(note(69)));
        assert!(playing.is_held(note(61)));
    }

    #[test]
    fn a_demo_note_is_held_apart_from_the_mouse_and_midi() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(60));
        playing.key_down(Source::Demo, note(60));
        playing.key_up(Source::Demo, note(60));
        assert!(playing.is_held(note(60)));
        playing.key_down(Source::Demo, note(62));
        assert!(playing.held_notes().any(|held| held == note(62)));
        assert_eq!(playing.last_played(), Some(note(62)));
    }

    #[test]
    fn releasing_all_of_a_source_spares_the_others_and_keeps_the_last_played() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(60));
        playing.key_down(Source::Midi, note(64));
        playing.key_down(Source::Demo, note(67));
        playing.key_down(Source::Demo, note(69));
        playing.release_all(Source::Demo);
        assert!(!playing.is_held(note(67)));
        assert!(!playing.is_held(note(69)));
        assert!(playing.is_held(note(60)));
        assert!(playing.is_held(note(64)));
        assert_eq!(playing.last_played(), Some(note(69)));
        playing.release_all(Source::Midi);
        assert!(!playing.is_held(note(64)));
        assert!(playing.is_held(note(60)));
    }

    #[test]
    fn a_key_looks_held_then_last_played_then_attenuated_then_resting() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(69));
        assert_eq!(playing.look(note(69)), KeyLook::Held);
        playing.key_up(Source::Mouse, note(69));
        assert_eq!(playing.look(note(69)), KeyLook::LastPlayed);
        assert_eq!(playing.look(note(81)), KeyLook::Attenuated);
        assert_eq!(playing.look(note(57)), KeyLook::Attenuated);
        assert_eq!(playing.look(note(70)), KeyLook::Resting);
    }

    #[test]
    fn a_key_still_held_looks_held_after_another_note_is_played() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(69));
        playing.key_down(Source::Mouse, note(61));
        assert_eq!(playing.look(note(69)), KeyLook::Held);
        assert_eq!(playing.look(note(61)), KeyLook::Held);
    }

    #[test]
    fn pressing_a_key_with_the_mouse_holds_it_until_the_button_is_released() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        assert!(playing.is_held(note(60)));
        mouse.release(&mut playing);
        assert!(!playing.is_held(note(60)));
        assert_eq!(playing.last_played(), Some(note(60)));
    }

    #[test]
    fn dragging_onto_another_key_releases_the_one_left_and_presses_the_one_entered() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        mouse.drag_to(Some(note(62)), &mut playing);
        assert!(!playing.is_held(note(60)));
        assert!(playing.is_held(note(62)));
        assert_eq!(playing.last_played(), Some(note(62)));
    }

    #[test]
    fn dragging_within_one_key_does_not_play_it_again() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        mouse.drag_to(Some(note(62)), &mut playing);
        mouse.drag_to(Some(note(62)), &mut playing);
        assert!(playing.is_held(note(62)));
        assert_eq!(playing.last_played(), Some(note(62)));
    }

    #[test]
    fn dragging_off_the_keys_releases_the_held_key_and_coming_back_presses_again() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        mouse.drag_to(None, &mut playing);
        assert!(!playing.is_held(note(60)));
        assert_eq!(playing.last_played(), Some(note(60)));
        mouse.drag_to(Some(note(64)), &mut playing);
        assert!(playing.is_held(note(64)));
        assert_eq!(playing.last_played(), Some(note(64)));
    }

    #[test]
    fn a_press_begun_outside_the_keys_plays_nothing() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.drag_to(Some(note(60)), &mut playing);
        assert!(!playing.is_held(note(60)));
        assert_eq!(playing.last_played(), None);
    }

    #[test]
    fn after_the_release_moving_over_the_keys_plays_nothing() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        mouse.press(note(60), &mut playing);
        mouse.release(&mut playing);
        mouse.drag_to(Some(note(62)), &mut playing);
        assert!(!playing.is_held(note(62)));
        assert_eq!(playing.last_played(), Some(note(60)));
    }

    #[test]
    fn the_mouse_only_releases_its_own_note() {
        let (mut mouse, mut playing) = (Mouse::default(), Playing::default());
        playing.key_down(Source::Midi, note(72));
        mouse.press(note(60), &mut playing);
        mouse.drag_to(Some(note(62)), &mut playing);
        mouse.release(&mut playing);
        assert!(playing.is_held(note(72)));
    }

    #[test]
    fn a_note_held_by_the_mouse_and_midi_stays_held_until_both_release_it() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(60));
        playing.key_down(Source::Midi, note(60));
        playing.key_up(Source::Mouse, note(60));
        assert!(playing.is_held(note(60)));
        assert_eq!(playing.look(note(60)), KeyLook::Held);
        playing.key_up(Source::Midi, note(60));
        assert!(!playing.is_held(note(60)));
        assert_eq!(playing.look(note(60)), KeyLook::LastPlayed);
    }

    #[test]
    fn the_held_notes_are_those_of_both_sources_each_listed_once() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(60));
        playing.key_down(Source::Midi, note(60));
        playing.key_down(Source::Midi, note(64));
        playing.key_down(Source::Midi, note(36));
        playing.key_up(Source::Midi, note(36));
        let held: Vec<Note> = playing.held_notes().collect();
        assert_eq!(held, [note(60), note(64)]);
    }

    #[test]
    fn a_key_down_on_a_note_held_by_the_other_source_makes_it_the_last_played() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(60));
        playing.key_down(Source::Midi, note(64));
        playing.key_down(Source::Midi, note(60));
        assert_eq!(playing.last_played(), Some(note(60)));
    }

    #[test]
    fn within_midi_a_note_played_twice_is_released_by_the_first_key_up() {
        let mut playing = Playing::default();
        playing.key_down(Source::Midi, note(60));
        playing.key_down(Source::Midi, note(60));
        playing.key_up(Source::Midi, note(60));
        assert!(!playing.is_held(note(60)));
    }

    #[test]
    fn releasing_every_midi_note_spares_the_note_held_by_the_mouse() {
        let mut playing = Playing::default();
        playing.key_down(Source::Midi, note(60));
        playing.key_down(Source::Midi, note(64));
        playing.key_down(Source::Mouse, note(67));
        playing.key_down(Source::Mouse, note(64));
        playing.release_all(Source::Midi);
        assert!(!playing.is_held(note(60)));
        assert!(playing.is_held(note(64)));
        assert!(playing.is_held(note(67)));
        assert_eq!(playing.last_played(), Some(note(64)));
    }

    #[test]
    fn a_midi_note_below_the_keyboard_holds_no_key_and_attenuates_its_pitch_class() {
        let mut playing = Playing::default();
        playing.key_down(Source::Midi, note(36));
        for midi in 48..=84 {
            assert!(!playing.is_held(note(midi)));
        }
        for do_on_screen in [48, 60, 72, 84] {
            assert_eq!(playing.look(note(do_on_screen)), KeyLook::Attenuated);
        }
        assert_eq!(playing.look(note(50)), KeyLook::Resting);
        assert_eq!(playing.last_played(), Some(note(36)));
    }

    #[test]
    fn the_neck_rests_until_a_note_is_played() {
        let playing = Playing::default();
        assert_eq!(playing.neck_look(note(60)), NeckLook::Resting);
    }

    #[test]
    fn a_note_of_another_pitch_class_rests_on_the_neck() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(60));
        assert_eq!(playing.neck_look(note(62)), NeckLook::Resting);
    }

    #[test]
    fn the_same_pitch_class_in_another_octave_lights_the_pitch_class() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(60));
        assert_eq!(playing.neck_look(note(48)), NeckLook::PitchClass);
        assert_eq!(playing.neck_look(note(72)), NeckLook::PitchClass);
    }

    #[test]
    fn the_last_note_is_exact_held_while_held_by_the_mouse_or_midi() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(60));
        assert_eq!(playing.neck_look(note(60)), NeckLook::ExactHeld);
        playing.key_up(Source::Mouse, note(60));
        playing.key_down(Source::Midi, note(60));
        assert_eq!(playing.neck_look(note(60)), NeckLook::ExactHeld);
    }

    #[test]
    fn the_last_note_is_exact_after_its_release() {
        let mut playing = Playing::default();
        playing.key_down(Source::Midi, note(60));
        playing.key_up(Source::Midi, note(60));
        assert_eq!(playing.neck_look(note(60)), NeckLook::Exact);
    }

    #[test]
    fn a_held_note_that_is_not_the_last_one_rests_on_the_neck() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(62));
        playing.key_down(Source::Mouse, note(60));
        assert_eq!(playing.neck_look(note(62)), NeckLook::Resting);
    }

    #[test]
    fn a_held_note_sharing_the_last_pitch_class_only_lights_the_pitch_class() {
        let mut playing = Playing::default();
        playing.key_down(Source::Mouse, note(48));
        playing.key_down(Source::Mouse, note(60));
        assert_eq!(playing.neck_look(note(48)), NeckLook::PitchClass);
    }
}
