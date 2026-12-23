//! rouge-apps-rules: the one question the service cannot answer from inside
//! its sandbox, what an app gets on this computer.
//!
//! The library takes the image's rules and an app's grants only from files
//! that are root's. A unit of a person's own that is shut in (ProtectSystem=,
//! ProtectHome=) sees no file as root's: its user namespace knows the person
//! and "nobody". So this question goes to a unit of its own, outside any
//! namespace (units/rouge-apps-rules@.service). It lives for one answer, has
//! no network, starts nothing, and before it reads the question it closes
//! every file to itself but the rules (landlock.rs): the metadata is a
//! stranger's, and the person's files are not for who reads it. Both ends
//! are this program.

use crate::flatpak::permissions_here;
use crate::landlock::shut_in;
use crate::permissions::{self, METADATA_MAX};
use crate::wire::{is_app_id, Or, Permissions, ANSWER_MAX};
use rouge_peer::{read_message, write_message};
use serde::{Deserialize, Serialize};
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
}

/// What an app of this id gets here, with this metadata.
pub fn ask(socket: &Path, id: &str, metadata: Vec<u8>) -> Or<Permissions> {
    if metadata.len() > METADATA_MAX {
        return Err("too-many");
    }
    let metadata = String::from_utf8(metadata).map_err(|_| "not-readable")?;
    let said = || -> Result<Result<Permissions, String>, String> {
        let mut s = UnixStream::connect(socket).map_err(|e| e.to_string())?;
        let question = serde_json::to_vec(&Question { id: id.into(), metadata }).map_err(|e| e.to_string())?;
        write_message(&mut s, &question, TIME).map_err(|e| e.to_string())?;
        let answer = read_message(&mut s, ANSWER_MAX, WORK_TIME).map_err(|e| format!("no answer ({e:?})"))?;
        serde_json::from_slice(&answer).map_err(|e| e.to_string())
    };
    let word = match said() {
        Ok(Ok(permissions)) => return Ok(permissions),
        Ok(Err(word)) => word,
        Err(e) => {
            eprintln!("rouge-apps: rouge-apps-rules did not say what {id} gets: {e}");
            String::new()
        }
    };
    // This computer's fault, unless it says that it is the app's.
    Err(["too-many", "not-readable"].into_iter().find(|w| *w == word).unwrap_or("rules-not-readable"))
}

/// All that the library reads for this: the image's files, the system's
/// overrides, the grants, and the account's own overrides.
const RULES: [&str; 3] = ["/usr", "/var/lib/flatpak/overrides", "/var/lib/rouge/flatpak/grants"];

/// The other end: one caller, on the standard input.
pub fn work(uid: u32, account: &Path) -> Result<(), String> {
    let s = std::io::stdin().as_fd().try_clone_to_owned().map_err(|e| e.to_string())?;
    let mut s = UnixStream::from(s);
    let caller = rouge_peer::caller(s.as_fd()).map_err(|e| format!("caller refused: {}", e.reason()))?;
    if !(caller.is_user_unsandboxed() && caller.uid() == uid) {
        return Err(format!("uid {} ({}) refused", caller.uid(), caller.class()));
    }
    let overrides = account.join("overrides");
    let readable: Vec<&Path> = RULES.iter().map(Path::new).chain([overrides.as_path()]).collect();
    shut_in(&readable).map_err(|e| format!("the person's files cannot be closed: {e}"))?;
    answer(&mut s, Path::new(EVERY))
}

pub fn answer(s: &mut UnixStream, every: &Path) -> Result<(), String> {
    let question = read_message(s, QUESTION_MAX, TIME).map_err(|e| format!("no question ({e:?})"))?;
    let Question { id, metadata } = serde_json::from_slice(&question).map_err(|_| "not a question")?;
    if !is_app_id(&id) {
        return Err("not an app's id".into());
    }
    let said = std::fs::read(every).map_err(|e| {
        eprintln!("rouge-apps-rules: what the image gives every app cannot be read: {e}");
        "rules-not-readable"
    });
    let said = said.and_then(|every| permissions::of(metadata.as_bytes(), &every, &|asked| permissions_here(&id, asked)));
    let said = serde_json::to_vec(&said).map_err(|e| e.to_string())?;
    write_message(s, &said, TIME).map_err(|e| e.to_string())
}
