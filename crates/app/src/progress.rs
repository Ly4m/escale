use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use learning::Progress;

const FOLDER: [&str; 3] = ["Library", "Application Support", "eScale"];

const FILE_NAME: &str = "progress.toml";

const TEMPORARY_FILE_NAME: &str = "progress.toml.tmp";

fn path_in(home: &Path) -> PathBuf {
    let mut path = home.to_path_buf();
    path.extend(FOLDER);
    path.push(FILE_NAME);
    path
}

fn path() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(|home| path_in(Path::new(&home)))
}

pub fn load() -> Progress {
    match path() {
        Some(path) => load_from(&path),
        None => {
            eprintln!("progress not loaded: $HOME is not set");
            Progress::default()
        }
    }
}

fn load_from(path: &Path) -> Progress {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Progress::default(),
        Err(error) => {
            eprintln!("could not read {}: {error}", path.display());
            return Progress::default();
        }
    };
    Progress::from_toml(&text).unwrap_or_else(|error| {
        eprintln!("could not use {}: {error}", path.display());
        Progress::default()
    })
}

pub fn save(progress: &Progress) {
    let Some(path) = path() else {
        eprintln!("progress not saved: $HOME is not set");
        return;
    };
    if let Err(error) = save_to(&path, progress) {
        eprintln!("could not save {}: {error}", path.display());
    }
}

fn save_to(path: &Path, progress: &Progress) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::other("the progress path has no folder"))?;
    fs::create_dir_all(folder)?;
    let temporary = folder.join(TEMPORARY_FILE_NAME);
    fs::write(&temporary, progress.to_toml())?;
    fs::rename(&temporary, path).inspect_err(|_| {
        let _ = fs::remove_file(&temporary);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use learning::Instrument;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("escale-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(&folder).unwrap();
            Scratch(folder)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn sample() -> Progress {
        Progress {
            instrument: Instrument::Ukulele,
            best_streak: 7,
            gear_done: ["u1", "k2"].map(String::from).into(),
            midi_port: Some("-1234567".to_string()),
            completed_modules: ["notes"].map(String::from).into(),
        }
    }

    #[test]
    fn the_path_is_in_application_support_under_the_home_folder() {
        assert_eq!(
            path_in(Path::new("/Users/lea")),
            PathBuf::from("/Users/lea/Library/Application Support/eScale/progress.toml")
        );
    }

    #[test]
    fn a_missing_file_gives_the_defaults() {
        let scratch = Scratch::new("missing");
        assert_eq!(
            load_from(&scratch.0.join("progress.toml")),
            Progress::default()
        );
    }

    #[test]
    fn a_malformed_file_gives_the_defaults() {
        let scratch = Scratch::new("malformed");
        let file = scratch.0.join("progress.toml");
        fs::write(&file, "instrument = \"piano\"").unwrap();
        assert_eq!(load_from(&file), Progress::default());
    }

    #[test]
    fn an_unreadable_file_gives_the_defaults() {
        let scratch = Scratch::new("unreadable");
        let file = scratch.0.join("progress.toml");
        fs::create_dir(&file).unwrap();
        assert_eq!(load_from(&file), Progress::default());
    }

    #[test]
    fn saving_creates_the_folders_and_the_file_reads_back() {
        let scratch = Scratch::new("save");
        let file = path_in(&scratch.0);
        save_to(&file, &sample()).unwrap();
        assert_eq!(load_from(&file), sample());
    }

    #[test]
    fn saving_replaces_the_old_file_and_leaves_no_temporary_file() {
        let scratch = Scratch::new("replace");
        let file = path_in(&scratch.0);
        save_to(&file, &Progress::default()).unwrap();
        save_to(&file, &sample()).unwrap();
        assert_eq!(load_from(&file), sample());
        let names: Vec<_> = fs::read_dir(file.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, [FILE_NAME]);
    }

    #[test]
    fn a_failed_save_is_an_error_not_a_panic() {
        let scratch = Scratch::new("failed");
        let blocker = scratch.0.join("Library");
        fs::write(&blocker, "").unwrap();
        assert!(save_to(&path_in(&scratch.0), &sample()).is_err());
    }
}
