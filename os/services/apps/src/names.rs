//! Asks rouge-apps-names, and takes its answer for what it is: a stranger's
//! text.

use crate::wire::Or;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const TIME: Duration = Duration::from_secs(20);
const ANSWER_MAX: u64 = 64 << 10;
/// The longest name given on, in characters.
const NAME_MAX: usize = 200;

#[derive(serde::Deserialize)]
struct Said {
    name: Option<String>,
    developer: Option<String>,
}

/// A stranger's text as one short line, or None when nothing is left of it.
pub fn clean(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect();
    let line: String = words.join(" ").chars().take(NAME_MAX).collect();
    (!line.is_empty()).then_some(line)
}

/// An app's name and developer from a catalogue's folder.
pub fn ask(helper: &Path, catalogue: &Path, id: &str) -> (Or<String>, Or<String>) {
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(catalogue.join("appstream.xml.gz"));
    let Ok(file) = file else { return (Err("no-catalogue"), Err("no-catalogue")) };
    let said = match said(helper, file, id) {
        Ok(said) => said,
        Err(e) => {
            eprintln!("rouge-apps: the catalogue could not be read for {id}: {e}");
            Said { name: None, developer: None }
        }
    };
    let given = |text: Option<String>| text.as_deref().and_then(clean).ok_or("not-listed");
    (given(said.name), given(said.developer))
}

fn said(helper: &Path, catalogue: std::fs::File, id: &str) -> Result<Said, String> {
    let text = |e: std::io::Error| e.to_string();
    let mut child = Command::new(helper).env_clear().env("ID", id).stdin(catalogue).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(text)?;
    let out = child.stdout.take();
    let (read, over) = mpsc::channel::<()>();
    let mut answer = Vec::new();
    let result = std::thread::scope(|s| {
        s.spawn(move || {
            // Ended by the end of its answer or by the time; either way it
            // has nothing more to do.
            let _ = over.recv_timeout(TIME);
            let _ = child.kill();
            let _ = child.wait();
        });
        let result = out.ok_or("no output".to_string()).and_then(|o| o.take(ANSWER_MAX).read_to_end(&mut answer).map_err(text));
        drop(read);
        result
    });
    result?;
    serde_json::from_slice(&answer).map_err(|_| "no answer".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strangers_text_is_one_short_line() {
        assert_eq!(clean("  Maps \n\t of\u{1b}[31m  X\u{0}").as_deref(), Some("Maps of [31m X"));
        assert_eq!(clean(" \n "), None);
        assert_eq!(clean(&"é".repeat(500)).unwrap().chars().count(), NAME_MAX);
    }
}
