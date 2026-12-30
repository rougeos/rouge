//! That the screen reader was on, for the sign-in screen after a restart (T2709). The account service keeps
//! it, one yes or no of the computer's with nobody's name (T2712).
//!
//! - **Read** by the sign-in screen alone, once, before its first picture: `FILE`. On exactly when it holds
//!   `on` and a line end. No file, anything else in it, a link, or what is no plain file: off. Nothing waits
//!   for it.
//! - **Told** at each press of the two keys, at that moment: the last press counts. Nothing else tells it, so
//!   that no app can: not a session that starts, not the person's kept choice, not the switch of our own
//!   shell, not a reader that ends. It goes **on a connection to a socket of its own purpose or the sign-in's,
//!   never on the one that checks passwords**, from a thread of its own, so that a press is said wherever the
//!   screen has gone since. Of presses that wait for one before them the last alone is said.
//!   The lines: os/accounts/reader-examples.jsonl.
//!   - **Where nobody is signed in** (sign-in, first setup) a connection a word: after `ready`,
//!     `{"op":"reader","on":true}`. A word has no number there, so the next goes out only once the one before
//!     is answered or its connection closed, however long that takes.
//!   - **In a person's session** (`SESSION`) one connection that is kept, each word with a number that rises:
//!     `{"op":"reader","on":true,"number":3}`. Where the service closes it before the answer, the word is said
//!     once more on a new one, unless a newer press waits by then.
//! - A word that is answered, with whatever answer, is not said again, and no number is used twice. One press
//!   has `LIMIT` in all, from the connecting to the answer. Nothing waits for it; a failure is one line in the log.

use std::{
    io::{self, Read, Write},
    os::{
        fd::AsRawFd,
        unix::{fs::OpenOptionsExt, net::UnixStream},
    },
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use crate::{
    state::Comp,
    test_hooks::{self, Hook},
    voice,
};

/// What the base says the kept word in (os/docs/computer-answers.md).
const FILE: &str = "/run/rouge-computer/screen-reader";
const ON: &[u8] = b"on\n";
/// Where a person's session says it.
pub const SESSION: &str = "/run/rouge/accounts-reader";
/// Where first setup says it (os/accounts/src/first.rs).
pub const SETUP: &str = "/run/rouge/first-account";
/// How long one exchange may take, from the connecting to the answer.
const LIMIT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Kept {
    /// The service's socket, and the way to the thread that says it there.
    socket: Option<(PathBuf, bool)>,
    thread: Option<mpsc::Sender<bool>>,
}

impl Kept {
    /// None: there is nobody to say it to.
    /// The second: each word has a number (a person's session).
    pub fn says_to(&mut self, socket: Option<(PathBuf, bool)>) {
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

fn not_kept(is_on: bool, why: &str) {
    tracing::warn!("that the screen reader is {} is not kept: {why}", if is_on { "on" } else { "off" });
}

/// A line of the service's, of which these fields count here: its first says `say` or `answer`.
#[derive(serde::Deserialize)]
struct Reply {
    #[serde(alias = "say")]
    answer: String,
    reason: Option<String>,
    number: Option<u64>,
}

/// The limit ran out with no whole answer.
const LATE: &str = "no answer";
/// What came is no answer of this service's: nothing more is waited for on its connection.
const UNREADABLE: &str = "an answer that cannot be read";
/// The service closed the connection before it answered.
const CLOSED: &str = "the service closed";

/// The most that is read of the lines of one press.
const REPLIES_MOST: usize = 512;

/// A connection that is up: the service has said `ready`.
struct Line {
    stream: UnixStream,
    heard: Vec<u8>,
}

impl Line {
    fn up(socket: &Path, until: Instant) -> Result<Self, &'static str> {
        // (This connecting never waits: a service that takes no more callers is one that is not there.)
        let stream = voice::connect(socket).map_err(|_| "no service")?;
        stream.set_nonblocking(false).map_err(|_| "no limit to its time")?;
        let mut line = Self { stream, heard: Vec::new() };
        if line.reply(Some(until))?.answer != "ready" {
            return Err(UNREADABLE);
        }
        Ok(line)
    }

    /// The next line of the service's, within what is left of the press's time.
    /// `until` None: however long it takes.
    fn reply(&mut self, until: Option<Instant>) -> Result<Reply, &'static str> {
        loop {
            if let Some(end) = self.heard.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.heard.drain(..=end).collect();
                return serde_json::from_slice(&line).map_err(|_| UNREADABLE);
            }
            let left = until.map(|until| until.saturating_duration_since(Instant::now()));
            if self.heard.len() >= REPLIES_MOST {
                return Err(UNREADABLE);
            }
            if left.is_some_and(|left| left.is_zero()) {
                return Err(LATE);
            }
            self.stream.set_read_timeout(left).map_err(|_| "no limit to its time")?;
            let mut chunk = [0; 128];
            match self.stream.read(&mut chunk) {
                Ok(0) => return Err(CLOSED),
                Ok(n) => self.heard.extend_from_slice(&chunk[..n]),
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => return Err(LATE),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => return Err(CLOSED),
            }
        }
    }

    /// Whether it is as it was left: not closed, and nothing said unasked.
    fn is_quiet(&self) -> bool {
        let mut byte = 0u8;
        // SAFETY: a byte of ours, looked at and left there.
        let n = unsafe { libc::recv(self.stream.as_raw_fd(), (&raw mut byte).cast(), 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) };
        self.heard.is_empty() && n < 0 && io::Error::last_os_error().kind() == io::ErrorKind::WouldBlock
    }

    /// One word and its answer. The second: the connection takes another.
    fn says(&mut self, is_on: bool, number: Option<u64>, until: Instant) -> Result<bool, &'static str> {
        let left = until.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        self.stream.set_write_timeout(Some(left)).map_err(|_| "no limit to its time")?;
        let numbered = number.map_or_else(String::new, |n| format!(",\"number\":{n}"));
        let line = format!("{{\"op\":\"reader\",\"on\":{is_on}{numbered}}}\n");
        self.stream.write_all(line.as_bytes()).map_err(|_| CLOSED)?;
        let reply = match self.reply(Some(until)) {
            // With no number the service could take this one after the next: the next waits.
            Err(LATE) if number.is_none() => {
                tracing::warn!("the service has not answered the screen reader's word: the next one waits");
                self.reply(None)?
            }
            reply => reply?,
        };
        // (`request` has no number.)
        if reply.number.is_some() && reply.number != number {
            return Err(UNREADABLE);
        }
        if reply.answer != "done" {
            let why = reply.reason.as_deref().unwrap_or("no reason");
            tracing::warn!("the screen reader's word is not kept: the service says `{}` ({})", reply.answer.escape_debug(), why.escape_debug());
        }
        Ok(number.is_some() && reply.reason.as_deref() != Some("request"))
    }
}

/// The thread's side.
struct Says {
    socket: PathBuf,
    /// Each word has a number, and the connection is kept.
    is_numbered: bool,
    line: Option<Line>,
    /// The number of the last word.
    number: u64,
    /// What one press has in all (`LIMIT`).
    limit: Duration,
}

impl Says {
    fn new(socket: PathBuf, is_numbered: bool) -> Self {
        Self { socket, is_numbered, line: None, number: 0, limit: LIMIT }
    }

    /// By `until`. After a failure the next word has a new connection.
    fn says(&mut self, is_on: bool, until: Instant) -> Result<(), &'static str> {
        // (One that is not as it was left is closed before there is another.)
        let mut line = match self.line.take().filter(Line::is_quiet) {
            Some(line) => line,
            None => Line::up(&self.socket, until)?,
        };
        let number = self.is_numbered.then(|| {
            self.number += 1;
            self.number
        });
        if line.says(is_on, number, until)? {
            self.line = Some(line);
        }
        Ok(())
    }

    /// The thread: of several words that wait, the last counts.
    fn serves(mut self, words: &mpsc::Receiver<bool>) {
        while let Ok(mut is_on) = words.recv() {
            let (mut until, mut may_again) = (Instant::now() + self.limit, self.is_numbered);
            loop {
                while let Ok(newer) = words.try_recv() {
                    (is_on, until, may_again) = (newer, Instant::now() + self.limit, self.is_numbered);
                }
                match self.says(is_on, until) {
                    // (It is still the last press, or the line above takes the newer one.)
                    Err(CLOSED) if may_again => may_again = false,
                    Err(why) => break not_kept(is_on, why),
                    Ok(()) => break,
                }
            }
        }
    }
}

impl Comp {
    /// The keys have turned it on or off.
    pub fn reader_kept_tells(&mut self, is_on: bool) {
        let Some((socket, is_numbered)) = self.reader_kept.socket.clone() else { return not_kept(is_on, "no service") };
        if self.reader_kept.thread.is_none() {
            let (sender, words) = mpsc::channel::<bool>();
            let says = Says::new(socket, is_numbered);
            self.reader_kept.thread = thread::Builder::new().name("reader-kept".into()).spawn(move || says.serves(&words)).ok().map(|_| sender);
        }
        if self.reader_kept.thread.as_ref().is_none_or(|thread| thread.send(is_on).is_err()) {
            not_kept(is_on, "no thread");
        }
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
    #[test]
    fn an_exchange_has_one_limit_and_connecting_never_waits() {
        use std::os::unix::net::UnixListener;
        let folder = std::env::temp_dir().join(format!("rouge-reader-says-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        // (A person's session, whose words have numbers: with none, an answer is waited for however long.)
        let took = |path: &Path| {
            let (path, (tell, told)) = (path.to_owned(), mpsc::channel());
            thread::spawn(move || tell.send(Says::new(path, true).says(true, Instant::now() + Duration::from_millis(500))));
            told.recv_timeout(Duration::from_secs(5)).expect("it does not end")
        };
        // One that says `ready` and then a byte at a time: each is in time, the whole is not.
        let path = folder.join("drips");
        let listener = UnixListener::bind(&path).unwrap();
        thread::spawn(move || {
            let (mut to, _) = listener.accept().unwrap();
            to.write_all(b"{\"answer\":\"ready\"}\n").unwrap();
            for byte in b"{\"answer\":\"done\"}\n" {
                thread::sleep(Duration::from_millis(200));
                if to.write_all(&[*byte]).is_err() {
                    return;
                }
            }
        });
        assert_eq!(took(&path), Err("no answer"));
        // One that takes nobody, with no room left to wait in.
        let path = folder.join("full");
        let _listener = UnixListener::bind(&path).unwrap();
        let waiting: Vec<_> = std::iter::from_fn(|| voice::connect(&path).ok()).take(5000).collect();
        assert!(waiting.len() < 5000);
        assert_eq!(took(&path), Err("no service"));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// The words are those of the service's own examples (os/accounts/reader-examples.jsonl).
    #[test]
    fn what_is_said_and_heard_is_as_the_services_examples_have_it() {
        use std::{io::BufRead, os::unix::net::UnixListener};
        let folder = std::env::temp_dir().join(format!("rouge-reader-words-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("service");
        let examples: Vec<serde_json::Value> = include_str!("../../../os/accounts/reader-examples.jsonl").lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let listener = UnixListener::bind(&path).unwrap();
        let ready = examples[0]["answer"].clone();
        let answered: Vec<_> = examples.iter().filter(|e| e["request"]["number"].is_u64()).cloned().collect();
        assert!(answered.len() >= 5);
        let service = thread::spawn(move || {
            let (mut to, _) = listener.accept().unwrap();
            writeln!(to, "{ready}").unwrap();
            let mut lines = io::BufReader::new(to.try_clone().unwrap()).lines();
            let heard: Vec<serde_json::Value> = answered
                .iter()
                .map(|example| {
                    let line = lines.next().unwrap().unwrap();
                    // (The example's number is the one it stands for.)
                    let mut answer = example["answer"].clone();
                    let said: serde_json::Value = serde_json::from_str(&line).unwrap();
                    answer["number"] = said["number"].clone();
                    writeln!(to, "{answer}").unwrap();
                    said
                })
                .collect();
            (heard, answered)
        });
        let mut says = Says::new(path, true);
        let count = examples.iter().filter(|e| e["request"]["number"].is_u64()).count();
        for example in examples.iter().filter(|e| e["request"]["number"].is_u64()) {
            let is_on = example["request"]["on"].as_bool().unwrap();
            // Every answer of the examples is one: nothing of it is said again, and the connection stays.
            assert_eq!(says.says(is_on, Instant::now() + LIMIT), Ok(()), "{example}");
        }
        let (heard, answered) = service.join().unwrap();
        for (n, (said, example)) in heard.iter().zip(&answered).enumerate() {
            let mut want = example["request"].clone();
            want["number"] = (n as u64 + 1).into();
            assert_eq!(*said, want);
        }
        assert_eq!(heard.len(), count);
        // (A refused one is said once: the numbers above have no gap and none twice, and nothing came after.)
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_word_is_said_again_only_where_the_connection_closed_under_it_and_it_is_still_the_last() {
        use std::{io::BufRead, os::unix::net::UnixListener};
        let folder = std::env::temp_dir().join(format!("rouge-reader-again-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        for (newer, want) in [(None, [true, true]), (Some(false), [true, false])] {
            let path = folder.join(format!("{newer:?}"));
            let listener = UnixListener::bind(&path).unwrap();
            let (words, heard) = mpsc::channel::<bool>();
            let thread = thread::spawn(move || Says::new(path, true).serves(&heard));
            words.send(true).unwrap();
            let said: Vec<bool> = (0..2)
                .map(|i| {
                    let (mut to, _) = listener.accept().unwrap();
                    to.write_all(b"{\"say\":\"ready\"}\n").unwrap();
                    let mut line = String::new();
                    io::BufReader::new(&to).read_line(&mut line).unwrap();
                    let said: serde_json::Value = serde_json::from_str(&line).unwrap();
                    if i == 0 {
                        // Another press while the first has no answer; then the connection goes.
                        if let Some(newer) = newer {
                            words.send(newer).unwrap();
                        }
                    } else {
                        assert_eq!(said["number"], 2, "said again with a new, higher number");
                        writeln!(to, "{{\"answer\":\"done\",\"number\":{}}}", said["number"]).unwrap();
                    }
                    said["on"].as_bool().unwrap()
                })
                .collect();
            assert_eq!(said, want);
            drop(words);
            thread.join().unwrap();
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// An answer that has come and says nothing ends its connection: the next press is said on a new one.
    #[test]
    fn with_no_numbers_an_answer_that_cannot_be_read_holds_nothing_back() {
        use std::{io::BufRead, os::unix::net::UnixListener};
        let folder = std::env::temp_dir().join(format!("rouge-reader-unread-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("service");
        let listener = UnixListener::bind(&path).unwrap();
        let (words, heard) = mpsc::channel::<bool>();
        let thread = thread::spawn(move || Says::new(path, false).serves(&heard));
        let (tell, told) = mpsc::channel();
        let service = thread::spawn(move || {
            let mut open = Vec::new();
            for answer in [&b"nonsense\n"[..], &[b'x'; REPLIES_MOST], b"{\"answer\":\"done\"}\n"] {
                let (mut to, _) = listener.accept().unwrap();
                to.write_all(b"{\"answer\":\"ready\"}\n").unwrap();
                let mut line = String::new();
                io::BufReader::new(&to).read_line(&mut line).unwrap();
                to.write_all(answer).unwrap();
                tell.send(line).unwrap();
                // (Kept open: the end of a connection would end the wait too.)
                open.push(to);
            }
        });
        for is_on in [true, false, true] {
            words.send(is_on).unwrap();
            let line = told.recv_timeout(Duration::from_secs(5)).expect("the next word waits for an answer that has come");
            assert_eq!(line, format!("{{\"op\":\"reader\",\"on\":{is_on}}}\n"));
        }
        drop(words);
        thread.join().unwrap();
        service.join().unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Sign-in and first setup, whose words have no number.
    #[test]
    fn with_no_numbers_the_next_word_goes_out_only_after_the_answer_to_the_last() {
        use std::{io::BufRead, os::unix::net::UnixListener};
        let folder = std::env::temp_dir().join(format!("rouge-reader-turns-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("service");
        let listener = UnixListener::bind(&path).unwrap();
        let (words, heard) = mpsc::channel::<bool>();
        let thread = thread::spawn(move || {
            let mut says = Says::new(path, false);
            says.limit = Duration::from_millis(200);
            says.serves(&heard);
        });
        let takes = |to: &UnixStream| {
            (&*to).write_all(b"{\"answer\":\"ready\"}\n").unwrap();
            let mut line = String::new();
            io::BufReader::new(to).read_line(&mut line).unwrap();
            line
        };
        words.send(true).unwrap();
        let (first, _) = listener.accept().unwrap();
        assert_eq!(takes(&first), "{\"op\":\"reader\",\"on\":true}\n");
        for is_on in [false, true, false] {
            words.send(is_on).unwrap();
        }
        // Well past the press's time: nothing else is said while the first has no answer.
        thread::sleep(Duration::from_millis(700));
        listener.set_nonblocking(true).unwrap();
        assert!(listener.accept().is_err(), "a word before the answer to the last");
        listener.set_nonblocking(false).unwrap();
        (&first).write_all(b"{\"answer\":\"done\"}\n").unwrap();
        let (next, _) = listener.accept().unwrap();
        assert_eq!(takes(&next), "{\"op\":\"reader\",\"on\":false}\n", "the newest alone");
        (&next).write_all(b"{\"answer\":\"done\"}\n").unwrap();
        drop(words);
        thread.join().unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
