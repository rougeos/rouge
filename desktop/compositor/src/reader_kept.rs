//! That the screen reader was on, for the sign-in screen after a restart (T2709). The account service keeps
//! it, one yes or no of the computer's with nobody's name (T2712).
//!
//! - **Read** by the sign-in screen alone, once, before its first picture: `FILE`. On exactly when it holds
//!   `on` and a line end. No file, anything else in it, a link, or what is no plain file: off. Nothing waits
//!   for it.
//! - **Told** at each press of the two keys, at that moment: the last press counts. Nothing else tells it, so
//!   that no app can: not a session that starts, not the person's kept choice, not the switch of our own
//!   shell. A press is never said again. It goes **on a connection to a socket of its own purpose or the
//!   sign-in's, never on the one that checks passwords**, from a thread of its own, so that a press is said
//!   wherever the screen has gone since. Of presses that wait for one before them the last alone is said.
//!   - **One way to say it**: `{"op":"reader","on":true,"number":3}` after the service's `ready`, the numbers
//!     rising, so that it can leave out one that is not above the last it took. A connection is kept where
//!     the answer has the word's number; a service that answers without one takes one word a connection
//!     (sign-in, first setup). Before a new connection the old one is closed. In a person's session the
//!     socket is `SESSION`.
//! - One press has `LIMIT` in all, from the connecting to the answer. Nothing waits for it; a failure is one
//!   line in the log.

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
    socket: Option<PathBuf>,
    thread: Option<mpsc::Sender<bool>>,
}

impl Kept {
    /// None: there is nobody to say it to.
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

fn not_kept(is_on: bool, why: &str) {
    tracing::warn!("that the screen reader is {} is not kept: {why}", if is_on { "on" } else { "off" });
}

/// A line of the service's, of which these fields count here: it says what it is as `answer` or as `say`.
#[derive(serde::Deserialize)]
struct Reply {
    #[serde(alias = "say")]
    answer: String,
    number: Option<u64>,
}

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
        if line.reply(until).is_none_or(|r| r.answer != "ready") {
            return Err("no answer");
        }
        Ok(line)
    }

    /// The next line of the service's, within what is left of the press's time.
    fn reply(&mut self, until: Instant) -> Option<Reply> {
        loop {
            if let Some(end) = self.heard.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.heard.drain(..=end).collect();
                return serde_json::from_slice(&line).ok();
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() || self.heard.len() >= REPLIES_MOST {
                return None;
            }
            self.stream.set_read_timeout(Some(left)).ok()?;
            let mut chunk = [0; 128];
            match self.stream.read(&mut chunk) {
                Ok(n) if n > 0 => self.heard.extend_from_slice(&chunk[..n]),
                _ => return None,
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
    fn says(&mut self, is_on: bool, number: u64, until: Instant) -> Result<bool, &'static str> {
        let left = until.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        self.stream.set_write_timeout(Some(left)).map_err(|_| "no limit to its time")?;
        let line = format!("{{\"op\":\"reader\",\"on\":{is_on},\"number\":{number}}}\n");
        self.stream.write_all(line.as_bytes()).map_err(|_| "it was not taken")?;
        let reply = self.reply(until).filter(|r| r.number.is_none_or(|n| n == number)).ok_or("no answer")?;
        if reply.answer != "done" {
            tracing::warn!("the service says `{}` to the screen reader's word", reply.answer.escape_debug());
        }
        Ok(reply.number.is_some())
    }
}

/// The thread's side.
struct Says {
    socket: PathBuf,
    /// The connection that is kept, and the number of the last word.
    line: Option<Line>,
    number: u64,
}

impl Says {
    fn new(socket: PathBuf) -> Self {
        Self { socket, line: None, number: 0 }
    }

    /// Within `limit`. After a failure the next press has a new connection.
    fn says(&mut self, is_on: bool, limit: Duration) -> Result<(), &'static str> {
        let until = Instant::now() + limit;
        // (One that is not as it was left is closed before there is another.)
        let mut line = match self.line.take().filter(Line::is_quiet) {
            Some(line) => line,
            None => Line::up(&self.socket, until)?,
        };
        self.number += 1;
        if line.says(is_on, self.number, until)? {
            self.line = Some(line);
        }
        Ok(())
    }
}

impl Comp {
    /// The keys have turned it on or off.
    pub fn reader_kept_tells(&mut self, is_on: bool) {
        let Some(socket) = self.reader_kept.socket.clone() else { return not_kept(is_on, "no service") };
        if self.reader_kept.thread.is_none() {
            let (sender, words) = mpsc::channel::<bool>();
            let mut says = Says::new(socket);
            let serves = move || {
                while let Ok(mut is_on) = words.recv() {
                    // (Of several that wait, the last counts.)
                    while let Ok(newer) = words.try_recv() {
                        is_on = newer;
                    }
                    if let Err(why) = says.says(is_on, LIMIT) {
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
        let took = |path: &Path| {
            let (path, (tell, told)) = (path.to_owned(), mpsc::channel());
            thread::spawn(move || tell.send(Says::new(path).says(true, Duration::from_millis(500))));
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
}
