//! rouge-apps-rules: the one question the service cannot answer from inside
//! its sandbox, what an app gets on this computer. With it comes what the app
//! declares, from the same reading of its metadata.
//!
//! The library takes the image's rules and an app's grants only from files
//! that are root's. A unit of a person's own that is shut in (ProtectSystem=,
//! ProtectHome=) sees no file as root's: its user namespace knows the person
//! and "nobody". So this question goes to a unit of its own, outside any
//! namespace (units/rouge-apps-rules@.service). It lives for one answer, has
//! no network, starts nothing, and before it reads the question it closes
//! every file to itself but the rules (landlock.rs): the metadata is a
//! stranger's, and the person's files are not for who reads it. It can still
//! tell whether a folder of a name is there, which is all that `missing` of
//! Access says. Both ends are this program.

use crate::flatpak::{folders_declared, permissions_here, words_declared, KeyFile};
use crate::landlock::{shut_in, Access};
use crate::permissions::{self, METADATA_MAX};
use crate::wire::{is_app_id, Folder, Or, Permissions, ANSWER_MAX};
use rouge_peer::{read_message, write_message};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// What the image gives every app: a Flatpak override.
const EVERY: &str = "/usr/share/rouge/flatpak/overrides/global";
const TIME: Duration = Duration::from_secs(5);
/// The library reads files, some of them once for each thing refused.
const WORK_TIME: Duration = Duration::from_secs(10);
/// The metadata as JSON: six letters for one, at the worst.
const QUESTION_MAX: usize = 6 * METADATA_MAX + 1024;

#[derive(Serialize, Deserialize)]
struct Question {
    id: String,
    metadata: String,
    /// The words that the person said yes to. The metadata says which of them
    /// the app asks for: another one gives nothing.
    allowed: Vec<String>,
    /// Whether to look which of the folders the person has.
    is_looked: bool,
}

#[derive(Serialize, Deserialize)]
struct Answer {
    /// None: the metadata cannot be read.
    declares: Option<Vec<String>>,
    /// Which folders the word `files` of `declares` is about.
    folders: Option<Vec<Folder>>,
    gets: Result<Permissions, String>,
}

/// Which of the words that a person is asked about an app with this metadata
/// declares, whatever the person said and whatever this computer's rules are;
/// which folders that is about, where it is not all of them, with which of
/// those the person does not have if `is_looked`; and what it gets here under
/// this id when the person said yes to these words.
pub fn ask_both(socket: &Path, id: &str, metadata: Vec<u8>, allowed: Vec<String>, is_looked: bool) -> Both {
    const NOT_READ: Or<Vec<String>> = Err("not-readable");
    if metadata.len() > METADATA_MAX {
        return (NOT_READ, None, Err("too-many"));
    }
    let Ok(metadata) = String::from_utf8(metadata) else { return (NOT_READ, None, Err("not-readable")) };
    let said = || -> Result<Answer, String> {
        let mut s = UnixStream::connect(socket).map_err(|e| e.to_string())?;
        let question = serde_json::to_vec(&Question { id: id.into(), metadata, allowed, is_looked }).map_err(|e| e.to_string())?;
        write_message(&mut s, &question, TIME).map_err(|e| e.to_string())?;
        let answer = read_message(&mut s, ANSWER_MAX, WORK_TIME).map_err(|e| format!("no answer ({e:?})"))?;
        serde_json::from_slice(&answer).map_err(|e| e.to_string())
    };
    let Answer { declares, folders, gets } = said().unwrap_or_else(|e| {
        rouge_peer::log!("rouge-apps: rouge-apps-rules did not say what {id} gets: {e}");
        Answer { declares: None, folders: None, gets: Err(String::new()) }
    });
    // This computer's fault, unless it says that it is the app's.
    let gets = gets.map_err(|word| ["too-many", "not-readable"].into_iter().find(|w| *w == word).unwrap_or("rules-not-readable"));
    let folders = folders.filter(|_| declares.as_ref().is_some_and(|words| words.iter().any(|w| w == "files")));
    (declares.ok_or("not-readable"), folders, gets)
}

/// The words that the app declares, the folders, and what it gets.
pub type Both = (Or<Vec<String>>, Option<Vec<Folder>>, Or<Permissions>);

/// With the account's own overrides, all that the library reads for this: the
/// image's files, the grants, and the system's overrides.
const RULES: [&str; 2] = ["/usr", "/var/lib/rouge/flatpak/grants"];
const SYSTEM_OVERRIDES: &str = "/var/lib/flatpak/overrides";

/// Who asks a unit of the service's, on the standard input: a program of the
/// person's own, or it is refused before anything it sent is read.
pub fn caller(uid: u32) -> Result<UnixStream, String> {
    let s = std::io::stdin().as_fd().try_clone_to_owned().map_err(|e| e.to_string())?;
    let caller = rouge_peer::caller(s.as_fd()).map_err(|e| format!("caller refused: {}", e.reason()))?;
    if !(caller.is_user_unsandboxed() && caller.uid() == uid) {
        return Err(format!("uid {} ({}) refused", caller.uid(), caller.class()));
    }
    Ok(UnixStream::from(s))
}

/// The other end: one question.
pub fn work(uid: u32, account: &Path) -> Result<(), String> {
    let mut s = caller(uid)?;
    let own = account.join("overrides");
    let overrides = [Path::new(SYSTEM_OVERRIDES), &own];
    let readable: Vec<(&Path, Access)> = RULES.iter().map(Path::new).chain(overrides).map(|p| (p, Access::Look)).collect();
    shut_in(&readable, false).map_err(|e| format!("the person's files cannot be closed: {e}"))?;
    answer(&mut s, Path::new(EVERY), &overrides)
}

/// The library takes an override that it cannot open for one that is not
/// there. An app's start may well open it, a link out of its folder say, so
/// the answer would be wrong and nobody told.
fn no_override_is_closed(folders: &[&Path], id: &str) -> Result<(), String> {
    for file in folders.iter().flat_map(|f| [f.join("global"), f.join(id)]) {
        match std::fs::File::open(&file) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(format!("{}: {e}", file.display())),
            _ => {}
        }
    }
    Ok(())
}

pub fn answer(s: &mut UnixStream, every: &Path, overrides: &[&Path]) -> Result<(), String> {
    let question = read_message(s, QUESTION_MAX, TIME).map_err(|e| format!("no question ({e:?})"))?;
    let Question { id, metadata, allowed, is_looked } = serde_json::from_slice(&question).map_err(|_| "not a question")?;
    if !is_app_id(&id) {
        return Err("not an app's id".into());
    }
    let every = std::fs::read(every).map_err(|e| format!("{}: {e}", every.display()));
    let said = no_override_is_closed(overrides, &id).and(every).map_err(|e| {
        rouge_peer::log!("rouge-apps: this computer's rules for apps cannot be read: {e}");
        "rules-not-readable"
    });
    let gets = said.and_then(|every| permissions::of(metadata.as_bytes(), &every, &|asked| permissions_here(&id, asked, &allowed)));
    let own = KeyFile::read(metadata.as_bytes());
    let mut declares = own.as_ref().ok().and_then(|m| words_declared(m).ok());
    let mut folders = own.as_ref().ok().and_then(|m| folders_declared(m, is_looked).ok().flatten());
    // An empty list: the start asks nothing of the person's folders, whatever
    // else of theirs the app names (a disk, say), so `files` is no word of it.
    // Where the list is not known, the word stays.
    if folders.as_ref().is_some_and(Vec::is_empty) {
        folders = None;
        if let Some(words) = &mut declares {
            words.retain(|word| word != "files");
        }
    }
    let said = serde_json::to_vec(&Answer { declares, folders, gets: gets.map_err(Into::into) }).map_err(|e| e.to_string())?;
    write_message(s, &said, TIME).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_override_that_cannot_be_opened_is_not_a_missing_one() {
        let dir = std::env::temp_dir().join(format!("rouge-apps-overrides-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let check = || no_override_is_closed(&[&dir.join("not-there"), &dir], "a.b.C").is_ok();
        assert!(check(), "there is none");
        std::fs::write(dir.join("a.b.C"), "").unwrap();
        assert!(check());
        for name in ["global", "a.b.C"] {
            let _ = std::fs::remove_file(dir.join(name));
            // Round in a circle: there, and not to be opened by anyone.
            std::os::unix::fs::symlink(name, dir.join(name)).unwrap();
            assert!(!check(), "{name}");
            std::fs::remove_file(dir.join(name)).unwrap();
        }
        std::fs::remove_dir(&dir).unwrap();
    }
}
