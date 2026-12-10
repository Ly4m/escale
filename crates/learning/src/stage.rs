use serde::{Deserialize, Serialize};
use theory::Tuning;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Instrument {
    Keyboard,
    Guitar,
    Ukulele,
}

impl Instrument {
    pub const ALL: [Instrument; 3] = [
        Instrument::Keyboard,
        Instrument::Guitar,
        Instrument::Ukulele,
    ];

    /// The tuning of a neck; `None` for the keyboard.
    pub fn tuning(self) -> Option<Tuning> {
        match self {
            Instrument::Keyboard => None,
            Instrument::Guitar => Some(Tuning::GUITAR),
            Instrument::Ukulele => Some(Tuning::UKULELE),
        }
    }

    pub fn is_neck(self) -> bool {
        self != Instrument::Keyboard
    }

    pub fn label(self) -> &'static str {
        match self {
            Instrument::Keyboard => "Clavier",
            Instrument::Guitar => "Guitare",
            Instrument::Ukulele => "Ukulélé",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerMethod {
    MidiKeyboard,
    Keyboard,
    Neck,
}

impl AnswerMethod {
    pub const ALL: [AnswerMethod; 3] = [
        AnswerMethod::MidiKeyboard,
        AnswerMethod::Keyboard,
        AnswerMethod::Neck,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AnswerMethod::MidiKeyboard => "Clavier MIDI",
            AnswerMethod::Keyboard => "Clavier",
            AnswerMethod::Neck => "Manche",
        }
    }
}

/// The instrument shown, the last neck shown, and the answer method, kept
/// consistent: `Keyboard` and `Neck` follow the instrument, and the instrument
/// follows them; `MidiKeyboard` leaves the instrument free.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    instrument: Instrument,
    last_neck: Instrument,
    method: AnswerMethod,
}

fn method_for(instrument: Instrument) -> AnswerMethod {
    if instrument.is_neck() {
        AnswerMethod::Neck
    } else {
        AnswerMethod::Keyboard
    }
}

impl Stage {
    /// At launch the method matches the instrument. Until a neck has been
    /// shown, "the last neck" is the guitar.
    pub fn new(instrument: Instrument) -> Self {
        Stage {
            instrument,
            last_neck: if instrument.is_neck() {
                instrument
            } else {
                Instrument::Guitar
            },
            method: method_for(instrument),
        }
    }

    pub fn instrument(&self) -> Instrument {
        self.instrument
    }

    pub fn last_neck(&self) -> Instrument {
        self.last_neck
    }

    pub fn method(&self) -> AnswerMethod {
        self.method
    }

    pub fn show(&mut self, instrument: Instrument) {
        if instrument.is_neck() {
            self.last_neck = instrument;
        }
        self.instrument = instrument;
        if self.method != AnswerMethod::MidiKeyboard {
            self.method = method_for(instrument);
        }
    }

    pub fn answer_on(&mut self, method: AnswerMethod) {
        self.method = method;
        match method {
            AnswerMethod::Keyboard => self.instrument = Instrument::Keyboard,
            AnswerMethod::Neck => self.instrument = self.last_neck,
            AnswerMethod::MidiKeyboard => {}
        }
    }

    /// Whether a press made with `press` counts as a quiz answer.
    pub fn accepts(&self, press: AnswerMethod) -> bool {
        self.method == press
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Instrument::*;

    #[test]
    fn new_matches_the_method_to_the_instrument() {
        let stage = Stage::new(Keyboard);
        assert_eq!(stage.method(), AnswerMethod::Keyboard);
        assert_eq!(stage.last_neck(), Guitar);
        let stage = Stage::new(Ukulele);
        assert_eq!(stage.method(), AnswerMethod::Neck);
        assert_eq!(stage.last_neck(), Ukulele);
        assert_eq!(stage.instrument(), Ukulele);
    }

    #[test]
    fn showing_follows_the_method() {
        let mut stage = Stage::new(Keyboard);
        stage.show(Ukulele);
        assert_eq!(stage.method(), AnswerMethod::Neck);
        assert_eq!(stage.last_neck(), Ukulele);
        stage.show(Keyboard);
        assert_eq!(stage.method(), AnswerMethod::Keyboard);
        assert_eq!(stage.last_neck(), Ukulele);
        stage.show(Guitar);
        assert_eq!(stage.method(), AnswerMethod::Neck);
        assert_eq!(stage.last_neck(), Guitar);
    }

    #[test]
    fn answering_follows_the_instrument() {
        let mut stage = Stage::new(Keyboard);
        stage.answer_on(AnswerMethod::Neck);
        assert_eq!(stage.instrument(), Guitar);
        stage.show(Ukulele);
        stage.answer_on(AnswerMethod::Keyboard);
        assert_eq!(stage.instrument(), Keyboard);
        assert_eq!(stage.method(), AnswerMethod::Keyboard);
        stage.answer_on(AnswerMethod::Neck);
        assert_eq!(stage.instrument(), Ukulele);
    }

    #[test]
    fn midi_leaves_the_instrument_free() {
        let mut stage = Stage::new(Ukulele);
        stage.answer_on(AnswerMethod::MidiKeyboard);
        assert_eq!(stage.instrument(), Ukulele);
        assert_eq!(stage.method(), AnswerMethod::MidiKeyboard);
        stage.show(Keyboard);
        assert_eq!(stage.method(), AnswerMethod::MidiKeyboard);
        stage.show(Guitar);
        assert_eq!(stage.method(), AnswerMethod::MidiKeyboard);
        assert_eq!(stage.last_neck(), Guitar);
    }

    #[test]
    fn accepts_only_the_chosen_method() {
        let mut stage = Stage::new(Keyboard);
        assert!(stage.accepts(AnswerMethod::Keyboard));
        assert!(!stage.accepts(AnswerMethod::Neck));
        assert!(!stage.accepts(AnswerMethod::MidiKeyboard));
        stage.answer_on(AnswerMethod::MidiKeyboard);
        assert!(stage.accepts(AnswerMethod::MidiKeyboard));
        assert!(!stage.accepts(AnswerMethod::Keyboard));
    }

    #[test]
    fn tunings_and_labels() {
        assert_eq!(Keyboard.tuning(), None);
        assert_eq!(Guitar.tuning(), Some(Tuning::GUITAR));
        assert_eq!(Ukulele.tuning(), Some(Tuning::UKULELE));
        assert_eq!(
            Instrument::ALL.map(Instrument::label),
            ["Clavier", "Guitare", "Ukulélé"]
        );
        assert_eq!(
            AnswerMethod::ALL.map(AnswerMethod::label),
            ["Clavier MIDI", "Clavier", "Manche"]
        );
    }
}
