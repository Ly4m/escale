use crate::note::Note;

const KIND_MASK: u8 = 0xF0;

const NOTE_OFF: u8 = 0x80;

const NOTE_ON: u8 = 0x90;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteEvent {
    /// `velocity` is how hard the key was struck, in 1..=127.
    Down {
        note: Note,
        velocity: u8,
    },
    Up(Note),
}

/// Reads one MIDI message. Every channel is treated alike; anything that is
/// not a well-formed note on or note off (status, note, velocity) gives
/// `None`. A note on keeps its velocity; one with velocity 0 is a key up.
pub fn parse(message: &[u8]) -> Option<NoteEvent> {
    let [status, midi, velocity] = *message else {
        return None;
    };
    if midi > 127 || velocity > 127 {
        return None;
    }
    let note = Note::from_midi(midi);
    match status & KIND_MASK {
        // MIDI keyboards may send a note on with velocity 0 instead of a note off.
        NOTE_ON if velocity > 0 => Some(NoteEvent::Down { note, velocity }),
        NOTE_OFF | NOTE_ON => Some(NoteEvent::Up(note)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHANNEL_10: u8 = 9;

    const CHANNEL_16: u8 = 15;

    const SUSTAIN_PEDAL_DOWN: [u8; 3] = [0xB0, 64, 127];

    const PITCH_BEND: [u8; 3] = [0xE0, 0, 64];

    const POLYPHONIC_AFTERTOUCH: [u8; 3] = [0xA0, 60, 100];

    const CLOCK: [u8; 1] = [0xF8];

    const SYSEX: [u8; 6] = [0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7];

    const HIGHEST_DATA_BYTE: u8 = 127;

    #[test]
    fn note_on_is_a_key_down() {
        assert_eq!(
            parse(&[0x90, 60, 100]),
            Some(NoteEvent::Down {
                note: Note::from_midi(60),
                velocity: 100
            })
        );
    }

    #[test]
    fn note_on_keeps_its_velocity() {
        for velocity in [1, 64, 127] {
            assert_eq!(
                parse(&[0x90, 60, velocity]),
                Some(NoteEvent::Down {
                    note: Note::from_midi(60),
                    velocity
                })
            );
        }
    }

    #[test]
    fn note_off_is_a_key_up() {
        assert_eq!(
            parse(&[0x80, 60, 64]),
            Some(NoteEvent::Up(Note::from_midi(60)))
        );
    }

    #[test]
    fn note_on_with_velocity_zero_is_a_key_up() {
        assert_eq!(
            parse(&[0x90, 60, 0]),
            Some(NoteEvent::Up(Note::from_midi(60)))
        );
    }

    #[test]
    fn every_channel_is_treated_alike() {
        assert_eq!(
            parse(&[NOTE_ON | CHANNEL_10, 72, 1]),
            Some(NoteEvent::Down {
                note: Note::from_midi(72),
                velocity: 1
            })
        );
        assert_eq!(
            parse(&[NOTE_OFF | CHANNEL_16, 72, 0]),
            Some(NoteEvent::Up(Note::from_midi(72)))
        );
        assert_eq!(
            parse(&[NOTE_ON | CHANNEL_16, 72, 0]),
            Some(NoteEvent::Up(Note::from_midi(72)))
        );
    }

    #[test]
    fn other_messages_are_ignored() {
        assert_eq!(parse(&SUSTAIN_PEDAL_DOWN), None);
        assert_eq!(parse(&PITCH_BEND), None);
        assert_eq!(parse(&POLYPHONIC_AFTERTOUCH), None);
        assert_eq!(parse(&CLOCK), None);
        assert_eq!(parse(&SYSEX), None);
    }

    #[test]
    fn truncated_message_is_ignored() {
        assert_eq!(parse(&[]), None);
        assert_eq!(parse(&[0x90]), None);
        assert_eq!(parse(&[0x90, 60]), None);
        assert_eq!(parse(&[0x80, 60]), None);
    }

    #[test]
    fn data_byte_above_127_is_ignored() {
        assert_eq!(parse(&[0x90, 128, 100]), None);
        assert_eq!(parse(&[0x90, 60, 128]), None);
        assert_eq!(parse(&[0x80, 200, 0]), None);
        assert_eq!(parse(&[0x80, 60, 255]), None);
        assert_eq!(
            parse(&[NOTE_ON, HIGHEST_DATA_BYTE, HIGHEST_DATA_BYTE]),
            Some(NoteEvent::Down {
                note: Note::from_midi(HIGHEST_DATA_BYTE),
                velocity: HIGHEST_DATA_BYTE
            })
        );
    }
}
