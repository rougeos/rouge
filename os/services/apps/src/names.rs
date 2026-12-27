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
pub struct Said {
    bundle: String,
    name: Option<String>,
    developer: Option<String>,
    version: Option<String>,
}

/// What a catalogue says of an app, or why it does not.
#[derive(Debug, PartialEq, Eq)]
pub struct Names {
    pub name: Or<String>,
    pub developer: Or<String>,
    pub version: Or<String>,
}

impl Names {
    pub fn none(why: &'static str) -> Names {
        Names { name: Err(why), developer: Err(why), version: Err(why) }
    }
}

/// A stranger's text as one short line, or None when there is nothing to see
/// in it. What turns the text around it, or is not seen at all, is taken out;
/// what Persian, emoji and mixed directions need stays.
pub fn clean(text: &str) -> Option<String> {
    let is_out = |c: &char| matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200b}' | '\u{2060}' | '\u{feff}');
    let text: String = text.chars().filter(|c| !is_out(c)).collect();
    let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect();
    let line: String = words.join(" ").chars().take(NAME_MAX).collect();
    line.contains(|c| !matches!(c, ' ' | '\u{200c}'..='\u{200f}')).then_some(line)
}

/// What a catalogue says of an app: each build it lists, or why nothing.
pub struct Listed(Or<Vec<Said>>);

impl Listed {
    pub fn none(why: &'static str) -> Listed {
        Listed(Err(why))
    }

    /// Of this build, `app/ID/ARCH/BRANCH`.
    pub fn of(self, build: &str) -> Names {
        let mut listed = match self.0 {
            Ok(listed) => listed,
            Err(why) => return Names::none(why),
        };
        let Some(at) = listed.iter().position(|s| s.bundle == build) else { return Names::none("not-listed") };
        let said = listed.swap_remove(at);
        let given = |text: Option<String>, why| text.as_deref().and_then(clean).ok_or(why);
        Names { name: given(said.name, "not-listed"), developer: given(said.developer, "not-listed"), version: given(said.version, "not-given") }
    }
}

/// An app's names, developers and versions from a catalogue's folder.
pub fn ask(helper: &Path, catalogue: &Path, id: &str) -> Listed {
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(catalogue.join("appstream.xml.gz"));
    let Ok(file) = file else { return Listed::none("no-catalogue") };
    Listed(said(helper, file, id).map_err(|e| {
        rouge_peer::log!("rouge-apps: the catalogue could not be read for {id}: {e}");
        "not-listed"
    }))
}

fn said(helper: &Path, catalogue: std::fs::File, id: &str) -> Result<Vec<Said>, String> {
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
    fn the_listing_is_the_builds_own() {
        let said = |bundle: &str, name: &str| Said { bundle: bundle.into(), name: Some(name.into()), developer: None, version: None };
        let two = || Listed(Ok(vec![said("app/a.b.C/x/beta", "Next"), said("app/a.b.C/y/stable", "Other machine"), said("app/a.b.C/x/stable", "Now")]));
        assert_eq!((two().of("app/a.b.C/x/stable").name, two().of("app/a.b.C/x/beta").name), (Ok("Now".into()), Ok("Next".into())));
        assert_eq!(two().of("app/a.b.C/x/old"), Names::none("not-listed"));
        assert_eq!(two().of("app/a.b.C/x/stable"), Names { name: Ok("Now".into()), developer: Err("not-listed"), version: Err("not-given") });
        assert_eq!((Listed(Ok(vec![])).of("app/a.b.C/x/stable"), Listed::none("no-catalogue").of("app/a.b.C/x/stable")), (Names::none("not-listed"), Names::none("no-catalogue")));
    }

    #[test]
    fn a_strangers_text_is_one_short_line() {
        assert_eq!(clean("  Maps \n\t of\u{1b}[31m  X\u{0}").as_deref(), Some("Maps of [31m X"));
        assert_eq!(clean(" \n "), None);
        assert_eq!(clean(&"é".repeat(500)).unwrap().chars().count(), NAME_MAX);
        // Nothing turns the text around, and nothing hides in it.
        assert_eq!(clean("a\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}b\u{2066}\u{2067}\u{2068}\u{2069}c\u{200b}\u{2060}\u{feff}d").as_deref(), Some("abcd"));
        for kept in ["می\u{200c}خواهم", "👩\u{200d}🚀", "\u{200f}א\u{200e} b"] {
            assert_eq!(clean(kept).as_deref(), Some(kept));
        }
        assert_eq!(clean("\u{200c}\u{200d} \u{200e}\u{200f}\u{202e}"), None);
        assert_eq!(clean(&("\u{200d}".repeat(NAME_MAX) + "x")), None);
    }
}
