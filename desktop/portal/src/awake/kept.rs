//! The open requests, in a file of the unit's own runtime folder, for this program when it is started again:
//! no app is told that it went, so none would ask again. The folder outlasts a restart and not the session.
use std::path::PathBuf;

use rouge_portal::bus::BUS;
use rouge_portal::files;
use zbus::{Connection, Message};

use crate::dialogs::FRONT_END;
use crate::say;

/// As many requests as there may be, each with the longest path and the longest id, come to less.
const MOST: u64 = 1024 * 1024;

/// A request's path, and the app's id.
pub type Open = (String, String);

pub struct Kept {
    /// None: there is no such folder, or nothing can be written there.
    file: Option<PathBuf>,
    /// Which bus this is and who the front end is, as the file has them.
    of: (String, String),
}

impl Kept {
    /// And what an earlier run of this program left, if it was on this bus and with this front end. The
    /// apps are looked up after that, as with any request.
    pub async fn read(file: Option<PathBuf>, bus: &Connection) -> (Self, Vec<Open>) {
        let kept = Self { file, of: Self::now(bus).await };
        let Some(text) = kept.file.as_ref().and_then(|file| files::text(file, MOST).ok()) else { return (kept, Vec::new()) };
        let (of, open) = serde_json::from_str::<((String, String), Vec<Open>)>(&text).unwrap_or_default();
        let is_of_now = of == kept.of && !of.0.is_empty() && !of.1.is_empty();
        (kept, if is_of_now { open } else { Vec::new() })
    }

    /// Another front end has the name, or none ("").
    pub fn follow(&mut self, front_end: String) {
        self.of.1 = front_end;
    }

    pub fn write(&mut self, open: &[(&str, &str)]) {
        let Some(file) = &self.file else { return };
        let text = serde_json::to_string(&(&self.of, open)).unwrap_or_default();
        if let Err(error) = files::replace(file, &text) {
            say(format_args!("the requests to keep the screen on are not kept for a restart: {error}"));
            // What it says is not so any more.
            let _ = std::fs::remove_file(file);
            self.file = None;
        }
    }

    /// Empty where the bus has no answer, or nobody the front end's name.
    async fn now(bus: &Connection) -> (String, String) {
        let path = "/org/freedesktop/DBus";
        let text = |answer: zbus::Result<Message>| answer.ok().and_then(|answer| answer.body().deserialize::<String>().ok()).unwrap_or_default();
        let id = bus.call_method(Some(BUS), path, Some(BUS), "GetId", &()).await;
        let front_end = bus.call_method(Some(BUS), path, Some(BUS), "GetNameOwner", &FRONT_END).await;
        (text(id), text(front_end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_kept_is_of_the_front_end_that_was_told_last() {
        let file = std::env::temp_dir().join(format!("rouge-portal-kept-{}", std::process::id()));
        let mut kept = Kept { file: Some(file.clone()), of: ("a bus".into(), ":1.3".into()) };
        kept.follow(":1.9".into());
        kept.write(&[("/a", "org.a.A")]);
        let text = std::fs::read_to_string(&file).expect("the file");
        let _ = std::fs::remove_file(file);
        assert_eq!(text, r#"[["a bus",":1.9"],[["/a","org.a.A"]]]"#);
    }
}
