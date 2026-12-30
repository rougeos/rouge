//! What the desktop is told of a dialog that Files failed, for it to say so on the screen
//! (docs/file-dialogs.md, section 13): the app, and which of three sentences fits. Never a word of
//! the request's.
//!
//! One file in the unit's runtime folder, replaced whole, with the last failure alone. The desktop
//! tells one from the next by `run` and `number`, and holds back a second one of an app.
use std::fs;
use std::path::PathBuf;

/// Which sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// The app asked to open, and there was no dialog, or it went before a choice.
    Open,
    /// The same of a save.
    Save,
    /// The person had chosen, and the app was not given it.
    Choice,
}

impl Case {
    pub fn of(is_save: bool, has_chosen: bool) -> Self {
        match (has_chosen, is_save) {
            (true, _) => Self::Choice,
            (false, true) => Self::Save,
            (false, false) => Self::Open,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Save => "save",
            Self::Choice => "choice",
        }
    }
}

#[derive(Debug)]
pub struct Told {
    /// None: there is no runtime folder.
    file: Option<PathBuf>,
    run: String,
    number: u64,
}

impl Told {
    pub fn new(file: Option<PathBuf>, run: u64) -> Self {
        Self { file, run: format!("{run:016x}"), number: 0 }
    }

    /// Nothing is said of an app with no id: there is no name to say it of.
    pub fn say(&mut self, app: &str, case: Case) -> std::io::Result<()> {
        let Some(file) = self.file.as_ref().filter(|_| !app.is_empty()) else { return Ok(()) };
        self.number = self.number.wrapping_add(1);
        let said = serde_json::json!({ "version": 1, "run": self.run, "number": self.number, "app": app, "case": case.word() });
        let new = file.with_extension("new");
        fs::write(&new, said.to_string())?;
        fs::rename(new, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_sentence_fits() {
        assert_eq!(Case::of(false, false), Case::Open);
        assert_eq!(Case::of(true, false), Case::Save);
        assert_eq!(Case::of(false, true), Case::Choice);
        assert_eq!(Case::of(true, true), Case::Choice);
    }

    #[test]
    fn the_file_has_the_last_one_alone_and_none_of_an_app_with_no_id() {
        let folder = std::env::temp_dir().join(format!("rouge-portal-failed-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("a folder");
        let file = folder.join("failed-dialog.json");
        let mut told = Told::new(Some(file.clone()), 7);
        told.say("", Case::Open).expect("nothing to write");
        assert!(!file.exists());
        told.say("org.example.Mail", Case::Open).expect("written");
        told.say("org.example.Chat", Case::Choice).expect("written");
        let read: serde_json::Value = serde_json::from_slice(&fs::read(&file).expect("the file")).expect("JSON");
        assert_eq!(read, serde_json::json!({ "version": 1, "run": "0000000000000007", "number": 2, "app": "org.example.Chat", "case": "choice" }));
        fs::remove_dir_all(folder).expect("removed");
    }
}
