//! That the screen reader was on, for the sign-in screen after a restart (T2709). The account service keeps
//! it, one yes or no of the computer's with nobody's name (T2712).
//!
//! - **Read** by the sign-in screen alone, once, before its first picture: `FILE`. On exactly when it holds
//!   `on` and a line end. No file, anything else in it, a link, or what is no plain file: off. Nothing waits
//!   for it.
//! - **Told** at each press of the two keys, at that moment: the last press counts. Nothing else tells it, so
//!   that no app can: not a session that starts, not the person's kept choice, not the switch of our own
//!   shell. It is one line, `{"op":"reader","on":true}`, answered by one line, and never said again.
//!   - **Where nobody is signed in** (sign-in, first setup) on a connection of its own, on a thread of its
//!     own.
//!   - **In a person's session** on the lock's connection, and only where nothing else is asked there: the
//!     service answers in the order that it was asked, and its "no" reads as one to a password would.
//! - Nothing waits for an answer; a failure is one line in the log.

use std::{
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{fs::OpenOptionsExt, net::UnixStream},
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::Duration,
};

use crate::{
    check,
    state::Comp,
    test_hooks::{self, Hook},
};

/// What the base says the kept word in (os/docs/computer-answers.md).
const FILE: &str = "/run/rouge-computer/screen-reader";
const ON: &[u8] = b"on\n";
/// Where first setup says it (os/accounts/src/first.rs).
pub const SETUP: &str = "/run/rouge/first-account";
/// How long the thread waits for each of the two lines.
const LIMIT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Kept {
    /// Where nobody is signed in: the service's socket, and the way to the thread that says it there.
    socket: Option<PathBuf>,
    thread: Option<mpsc::Sender<bool>>,
    /// In a person's session: the word that waits for the lock's connection.
    waits: Option<bool>,
    /// The number of the connection that words were said on, and how many have no answer yet.
    owed: (u64, u32),
}

impl Kept {
    /// Where nobody is signed in. None: there is nobody to say it to.
    pub fn says_to(&mut self, socket: Option<PathBuf>) {
        self.socket = socket;
    }
}

/// Whether the file says that it was on.
pub fn was_on() -> bool {
    says_on(&test_hooks::var_os(Hook::ReaderKept).map_or_else(|| FILE.into(), PathBuf::from))
}

fn says_on(path: &Path) -> bool {
    let read = || -> io::Result<Vec<u8>> {
        // (A link is not followed, and nothing waits for what another has put there.)
        let file = std::fs::File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path)?;
        let mut text = Vec::new();
        if file.metadata()?.is_file() {
            // (One more than the word, so that a longer one is seen.)
            file.take(ON.len() as u64 + 1).read_to_end(&mut text)?;
        }
        Ok(text)
    };
    read().is_ok_and(|text| text == ON)
}

fn line(is_on: bool) -> String {
    format!("{{\"op\":\"reader\",\"on\":{is_on}}}\n")
}

fn not_kept(is_on: bool, why: &str) {
    tracing::warn!("that the screen reader is {} is not kept: {why}", if is_on { "on" } else { "off" });
}

/// A line of the service's, of which these fields count here.
#[derive(serde::Deserialize)]
struct Reply {
    answer: String,
    reason: Option<String>,
    question: Option<u64>,
    change: Option<u64>,
}

/// One word on a connection of its own: the service says `ready`, takes the line and answers it.
fn says(socket: &Path, is_on: bool) -> Result<(), &'static str> {
    let stream = UnixStream::connect(socket).map_err(|_| "no service")?;
    stream.set_read_timeout(Some(LIMIT)).and_then(|()| stream.set_write_timeout(Some(LIMIT))).map_err(|_| "no limit to its time")?;
    let mut heard = BufReader::new((&stream).take(512));
    let mut reply = || {
        let mut said = String::new();
        heard.read_line(&mut said).ok().and_then(|_| serde_json::from_str::<Reply>(&said).ok()).map(|r| r.answer).ok_or("no answer")
    };
    if reply()? != "ready" {
        return Err("no answer");
    }
    (&stream).write_all(line(is_on).as_bytes()).map_err(|_| "it was not taken")?;
    if reply()? == "done" { Ok(()) } else { Err("the service says no") }
}

impl Comp {
    /// The keys have turned it on or off.
    pub fn reader_kept_tells(&mut self, is_on: bool) {
        if !self.reader_switch.is_nobodys() {
            self.reader_kept.waits = Some(is_on);
            return self.reader_kept_turn();
        }
        let Some(socket) = self.reader_kept.socket.clone() else { return not_kept(is_on, "no service") };
        if self.reader_kept.thread.is_none() {
            let (sender, words) = mpsc::channel::<bool>();
            let serves = move || {
                while let Ok(mut is_on) = words.recv() {
                    // (Of several that wait, the last counts.)
                    while let Ok(newer) = words.try_recv() {
                        is_on = newer;
                    }
                    if let Err(why) = says(&socket, is_on) {
                        not_kept(is_on, why);
                    }
                }
            };
            self.reader_kept.thread = thread::Builder::new().name("reader-kept".into()).spawn(serves).ok().map(|_| sender);
        }
        if self.reader_kept.thread.as_ref().is_none_or(|thread| thread.send(is_on).is_err()) {
            not_kept(is_on, "no thread");
        }
    }

    /// In a person's session, at the end of each turn of the loop too: the word that waits is said, once, as
    /// soon as nothing else is asked on the lock's connection. It is let go where that connection is lost,
    /// or another session is in front: a press made elsewhere since then would be undone.
    pub fn reader_kept_turn(&mut self) {
        let Some(is_on) = self.reader_kept.waits else { return };
        let line_of = self.check.line();
        if !self.lock.is_in_front() || line_of.is_lost() || !line_of.has_service() {
            self.reader_kept.waits = None;
            return not_kept(is_on, "no service, or not in front");
        }
        if !line_of.is_ready() || line_of.runs().is_some() || self.between.changes() {
            return;
        }
        self.reader_kept.waits = None;
        let number = line_of.number();
        match line_of.say(&line(is_on)) {
            Ok(()) => {
                if self.reader_kept.owed.0 != number {
                    self.reader_kept.owed = (number, 0);
                }
                self.reader_kept.owed.1 += 1;
            }
            Err(why) => {
                not_kept(is_on, why);
                (check::HOLDER.lost)(self, &why);
            }
        }
    }

    /// Whether this line on the lock's connection is the answer to a word of ours.
    pub fn reader_kept_answers(&mut self, said: &[u8]) -> bool {
        let (number, left) = self.reader_kept.owed;
        if left == 0 || number != self.check.line().number() {
            return false;
        }
        let Ok(reply) = serde_json::from_slice::<Reply>(said) else { return false };
        if reply.question.is_some() || reply.change.is_some() {
            return false;
        }
        match (reply.answer.as_str(), reply.reason.as_deref()) {
            ("done", _) => {}
            // (`request`: a service that does not know the word, which then closes.)
            ("unavailable", Some("screen" | "error" | "request")) => tracing::warn!("that the screen reader was turned on or off is not kept"),
            _ => return false,
        }
        self.reader_kept.owed.1 -= 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_one_line_in_a_plain_file_is_on() {
        let folder = std::env::temp_dir().join(format!("rouge-reader-was-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join("kept");
        assert!(!says_on(&file), "no file");
        for (text, is_on) in [("on\n", true), ("on", false), ("off\n", false), ("", false), ("on\n\n", false), (" on\n", false), ("ON\n", false), ("yes\n", false), ("on\nmore than there is room for", false)] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(says_on(&file), is_on, "{text:?}");
        }
        std::fs::write(&file, "on\n").unwrap();
        let link = folder.join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(!says_on(&link), "through a link");
        assert!(!says_on(&folder), "a folder");
        let pipe = folder.join("pipe");
        let name = std::ffi::CString::new(pipe.to_str().unwrap()).unwrap();
        // SAFETY: a name of ours.
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        assert!(!says_on(&pipe), "a pipe, which is not waited for");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
