use crate::content::GearTask;
use crate::stage::Instrument;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub instrument: Instrument,
    pub best_streak: u32,
    pub gear_done: BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub midi_port: Option<String>,
    pub completed_modules: BTreeSet<String>,
}

impl Default for Progress {
    fn default() -> Self {
        Progress {
            instrument: Instrument::Keyboard,
            best_streak: 0,
            gear_done: BTreeSet::new(),
            midi_port: None,
            completed_modules: BTreeSet::new(),
        }
    }
}

impl Progress {
    pub fn from_toml(text: &str) -> Result<Progress, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("progress has only plain fields, it always serialises")
    }

    pub fn toggle_gear(&mut self, id: &str) {
        if !self.gear_done.remove(id) {
            self.gear_done.insert(id.to_string());
        }
    }

    pub fn toggle_completed(&mut self, id: &str) {
        if !self.completed_modules.remove(id) {
            self.completed_modules.insert(id.to_string());
        }
    }

    pub fn is_completed(&self, id: &str) -> bool {
        self.completed_modules.contains(id)
    }

    pub fn retain_known_gear(&mut self, tasks: &[GearTask]) {
        self.gear_done
            .retain(|id| tasks.iter().any(|task| &task.id == id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(id: &str) -> GearTask {
        GearTask {
            id: id.to_string(),
            gear: String::new(),
            text: String::new(),
        }
    }

    #[test]
    fn defaults() {
        let progress = Progress::default();
        assert_eq!(progress.instrument, Instrument::Keyboard);
        assert_eq!(progress.best_streak, 0);
        assert!(progress.gear_done.is_empty());
        assert_eq!(progress.midi_port, None);
        assert!(progress.completed_modules.is_empty());
    }

    #[test]
    fn round_trip() {
        for midi_port in [Some("-1234567".to_string()), None] {
            let progress = Progress {
                instrument: Instrument::Ukulele,
                best_streak: 7,
                gear_done: ["u1", "k2"].map(String::from).into(),
                midi_port,
                completed_modules: ["notes", "later"].map(String::from).into(),
            };
            let text = progress.to_toml();
            assert_eq!(Progress::from_toml(&text), Ok(progress));
        }
    }

    #[test]
    fn a_file_without_a_midi_port_loads_with_none_and_keeps_the_rest() {
        let progress = Progress::from_toml(
            "instrument = \"guitar\"\nbest_streak = 7\ngear_done = [\"u1\", \"k2\"]\n",
        )
        .unwrap();
        assert_eq!(progress.midi_port, None);
        assert_eq!(progress.instrument, Instrument::Guitar);
        assert_eq!(progress.best_streak, 7);
        assert_eq!(progress.gear_done.len(), 2);
    }

    #[test]
    fn no_port_is_left_out_of_the_file() {
        assert!(!Progress::default().to_toml().contains("midi_port"));
    }

    #[test]
    fn file_format() {
        let progress = Progress::from_toml(
            "instrument = \"guitar\"\nbest_streak = 7\ngear_done = [\"u1\", \"k2\"]\n",
        )
        .unwrap();
        assert_eq!(progress.instrument, Instrument::Guitar);
        assert_eq!(progress.best_streak, 7);
        assert_eq!(progress.gear_done.len(), 2);
        assert!(progress.to_toml().contains("instrument = \"guitar\""));
        let progress = Progress::from_toml("midi_port = \"-1234567\"\n").unwrap();
        assert_eq!(progress.midi_port.as_deref(), Some("-1234567"));
        let progress = Progress::from_toml("completed_modules = [\"notes\"]\n").unwrap();
        assert!(progress.is_completed("notes"));
        assert!(
            progress
                .to_toml()
                .contains("completed_modules = [\"notes\"]")
        );
    }

    #[test]
    fn a_file_without_completed_modules_loads_with_nothing_completed_and_keeps_the_rest() {
        let progress = Progress::from_toml(
            "instrument = \"guitar\"\nbest_streak = 7\ngear_done = [\"u1\"]\nmidi_port = \"-1\"\n",
        )
        .unwrap();
        assert!(progress.completed_modules.is_empty());
        assert!(!progress.is_completed("notes"));
        assert_eq!(progress.instrument, Instrument::Guitar);
        assert_eq!(progress.best_streak, 7);
        assert_eq!(progress.gear_done.len(), 1);
        assert_eq!(progress.midi_port.as_deref(), Some("-1"));
    }

    #[test]
    fn toggling_a_module_marks_it_then_unmarks_it() {
        let mut progress = Progress::default();
        progress.toggle_completed("notes");
        assert!(progress.is_completed("notes"));
        progress.toggle_completed("notes");
        assert!(!progress.is_completed("notes"));
        assert!(progress.completed_modules.is_empty());
    }

    #[test]
    fn an_unknown_module_id_survives_a_load() {
        let progress =
            Progress::from_toml("completed_modules = [\"notes\", \"scales\"]\n").unwrap();
        assert!(progress.is_completed("scales"));
        assert_eq!(Progress::from_toml(&progress.to_toml()), Ok(progress));
    }

    #[test]
    fn missing_fields_take_defaults() {
        assert_eq!(Progress::from_toml(""), Ok(Progress::default()));
        let progress = Progress::from_toml("best_streak = 3").unwrap();
        assert_eq!(progress.best_streak, 3);
        assert_eq!(progress.instrument, Instrument::Keyboard);
        assert!(progress.gear_done.is_empty());
    }

    #[test]
    fn malformed_files_are_errors() {
        assert!(Progress::from_toml("instrument = \"piano\"").is_err());
        assert!(Progress::from_toml("best_streak = [").is_err());
    }

    #[test]
    fn toggling_a_task_ticks_then_unticks_it() {
        let mut progress = Progress::default();
        progress.toggle_gear("u1");
        progress.toggle_gear("k2");
        assert_eq!(
            progress.gear_done,
            ["u1", "k2"].map(String::from).into_iter().collect()
        );
        progress.toggle_gear("u1");
        assert_eq!(
            progress.gear_done,
            ["k2"].map(String::from).into_iter().collect()
        );
    }

    #[test]
    fn unknown_gear_ids_are_dropped() {
        let mut progress = Progress {
            gear_done: ["u1", "gone", "k2"].map(String::from).into(),
            ..Progress::default()
        };
        progress.retain_known_gear(&[task("u1"), task("k2"), task("c1")]);
        assert_eq!(
            progress.gear_done,
            ["u1", "k2"].map(String::from).into_iter().collect()
        );
    }
}
