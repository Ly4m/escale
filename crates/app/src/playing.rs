use std::collections::BTreeSet;

use theory::Note;

#[derive(Debug, Default)]
pub struct Playing {
    held: BTreeSet<Note>,
    last_played: Option<Note>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyLook {
    Held,
    LastPlayed,
    Attenuated,
    Resting,
}

impl Playing {
    pub fn key_down(&mut self, note: Note) {
        self.held.insert(note);
        self.last_played = Some(note);
    }

    pub fn key_up(&mut self, note: Note) {
        self.held.remove(&note);
    }

    pub fn is_held(&self, note: Note) -> bool {
        self.held.contains(&note)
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
}

#[derive(Debug, Default)]
pub struct Mouse {
    began_on_key: bool,
    note: Option<Note>,
}

impl Mouse {
    pub fn press(&mut self, note: Note, playing: &mut Playing) {
        self.began_on_key = true;
        self.hold(Some(note), playing);
    }

    pub fn drag_to(&mut self, note: Option<Note>, playing: &mut Playing) {
        if self.began_on_key {
            self.hold(note, playing);
        }
    }

    pub fn release(&mut self, playing: &mut Playing) {
        self.began_on_key = false;
        self.hold(None, playing);
    }

    pub fn is_playing(&self) -> bool {
        self.began_on_key
    }

    fn hold(&mut self, note: Option<Note>, playing: &mut Playing) {
        if self.note == note {
            return;
        }
        if let Some(previous) = self.note {
            playing.key_up(previous);
        }
        if let Some(next) = note {
            playing.key_down(next);
        }
        self.note = note;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(midi: u8) -> Note {
        Note::from_midi(midi)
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
        playing.key_down(note(69));
        assert!(playing.is_held(note(69)));
        assert_eq!(playing.last_played(), Some(note(69)));
    }

    #[test]
    fn key_up_releases_the_note_and_keeps_it_as_the_last_played() {
        let mut playing = Playing::default();
        playing.key_down(note(69));
        playing.key_up(note(69));
        assert!(!playing.is_held(note(69)));
        assert_eq!(playing.last_played(), Some(note(69)));
    }

    #[test]
    fn a_second_key_down_replaces_the_last_played() {
        let mut playing = Playing::default();
        playing.key_down(note(69));
        playing.key_down(note(61));
        assert_eq!(playing.last_played(), Some(note(61)));
        assert!(playing.is_held(note(69)));
        assert!(playing.is_held(note(61)));
    }

    #[test]
    fn a_key_looks_held_then_last_played_then_attenuated_then_resting() {
        let mut playing = Playing::default();
        playing.key_down(note(69));
        assert_eq!(playing.look(note(69)), KeyLook::Held);
        playing.key_up(note(69));
        assert_eq!(playing.look(note(69)), KeyLook::LastPlayed);
        assert_eq!(playing.look(note(81)), KeyLook::Attenuated);
        assert_eq!(playing.look(note(57)), KeyLook::Attenuated);
        assert_eq!(playing.look(note(70)), KeyLook::Resting);
    }

    #[test]
    fn a_key_still_held_looks_held_after_another_note_is_played() {
        let mut playing = Playing::default();
        playing.key_down(note(69));
        playing.key_down(note(61));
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
        playing.key_down(note(72));
        mouse.press(note(60), &mut playing);
        mouse.drag_to(Some(note(62)), &mut playing);
        mouse.release(&mut playing);
        assert!(playing.is_held(note(72)));
    }
}
