use crate::spelling::inline;
use crate::stage::AnswerMethod;
use theory::PitchClass;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuizPrompt {
    Idle,
    MidiKeyboard,
    MidiKeyboardNoPort,
    Keyboard,
    Neck,
    Paused,
}

impl QuizPrompt {
    /// The prompt while a question is asked with `method`. `midi_port_open`
    /// matters for `MidiKeyboard` only.
    pub fn asking(method: AnswerMethod, midi_port_open: bool) -> Self {
        match method {
            AnswerMethod::MidiKeyboard if midi_port_open => QuizPrompt::MidiKeyboard,
            AnswerMethod::MidiKeyboard => QuizPrompt::MidiKeyboardNoPort,
            AnswerMethod::Keyboard => QuizPrompt::Keyboard,
            AnswerMethod::Neck => QuizPrompt::Neck,
        }
    }
}

pub fn prompt(prompt: QuizPrompt) -> &'static str {
    match prompt {
        QuizPrompt::Idle => "Appuie sur Commencer, puis joue la note demandée.",
        QuizPrompt::MidiKeyboard => {
            "Joue cette note sur ton clavier MIDI (n'importe quelle octave)."
        }
        QuizPrompt::MidiKeyboardNoPort => {
            "Branche ton clavier MIDI avec le sélecteur en haut à droite."
        }
        QuizPrompt::Keyboard => "Clique cette note sur le clavier (n'importe quelle octave).",
        QuizPrompt::Neck => "Clique cette note sur le manche (n'importe quelle case).",
        QuizPrompt::Paused => "Pause. Ton record est gardé.",
    }
}

pub const RIGHT_FEEDBACK: &str = "Juste !";

/// Feedback after a wrong answer: names the note actually played.
pub fn wrong_feedback(played: PitchClass) -> String {
    format!("Non, ça c'est {}. Réessaie.", inline(played))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompts() {
        assert_eq!(
            prompt(QuizPrompt::Idle),
            "Appuie sur Commencer, puis joue la note demandée."
        );
        assert_eq!(
            prompt(QuizPrompt::MidiKeyboard),
            "Joue cette note sur ton clavier MIDI (n'importe quelle octave)."
        );
        assert_eq!(
            prompt(QuizPrompt::MidiKeyboardNoPort),
            "Branche ton clavier MIDI avec le sélecteur en haut à droite."
        );
        assert_eq!(
            prompt(QuizPrompt::Keyboard),
            "Clique cette note sur le clavier (n'importe quelle octave)."
        );
        assert_eq!(
            prompt(QuizPrompt::Neck),
            "Clique cette note sur le manche (n'importe quelle case)."
        );
        assert_eq!(prompt(QuizPrompt::Paused), "Pause. Ton record est gardé.");
    }

    #[test]
    fn asking_prompt_follows_method_and_port() {
        assert_eq!(
            QuizPrompt::asking(AnswerMethod::MidiKeyboard, true),
            QuizPrompt::MidiKeyboard
        );
        assert_eq!(
            QuizPrompt::asking(AnswerMethod::MidiKeyboard, false),
            QuizPrompt::MidiKeyboardNoPort
        );
        assert_eq!(
            QuizPrompt::asking(AnswerMethod::Keyboard, false),
            QuizPrompt::Keyboard
        );
        assert_eq!(
            QuizPrompt::asking(AnswerMethod::Neck, true),
            QuizPrompt::Neck
        );
    }

    #[test]
    fn feedback() {
        assert_eq!(RIGHT_FEEDBACK, "Juste !");
        assert_eq!(
            wrong_feedback("D".parse().unwrap()),
            "Non, ça c'est Ré (D). Réessaie."
        );
        assert_eq!(
            wrong_feedback("C#".parse().unwrap()),
            "Non, ça c'est Do♯ / Ré♭ (C♯ / D♭). Réessaie."
        );
    }
}
