//! What the service asks two others: `rouge-answers` for what the person
//! said, and `rouge-apps` for who an app is from.

use crate::messages::{Asked, Maker, NameFrom, Said};
use rouge_peer::{read_message, write_message, ReadError};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::ErrorKind;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// `rouge-answers` answers at once, or something is wrong with it.
const ANSWERS_TIME: Duration = Duration::from_secs(5);
/// How long one that lets nobody in is tried again.
const CONNECT_TIME: Duration = Duration::from_secs(5);
/// A message once it has begun, whole: the start that waits is not looked at
/// meanwhile, and is to hear something every ten seconds.
const MESSAGE_TIME: Duration = Duration::from_secs(2);
const AGAIN: Duration = Duration::from_millis(100);
/// `rouge-apps` reads a source's whole catalogue: 20 seconds at the most, and
/// 28 for the call.
const APPS_TIME: Duration = Duration::from_secs(30);
/// The longest reply: either is about one app.
const REPLY_MAX: usize = 1 << 16;

/// Called about once a second while a reply is waited for. False: nobody waits
/// for it any more.
pub type While<'a> = &'a mut dyn FnMut() -> bool;

pub struct Others {
    pub answers: PathBuf,
    pub apps: PathBuf,
}

/// What the person said about an app.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Kept {
    /// The words that they were asked about, whatever they said.
    pub answered: Vec<String>,
    /// The words that have no yes, and may be asked about alone.
    pub open: Vec<String>,
    /// The install that the last dialog at a start was about.
    pub installation: Option<String>,
}

/// Who an app is from.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct About {
    pub name: Option<String>,
    pub name_from: Option<NameFrom>,
    /// The source's name, if the image has it.
    pub title: Option<String>,
    pub maker: Maker,
    pub publisher: Option<String>,
    pub running: bool,
    /// Why the app wants something, in its own words.
    #[serde(skip)]
    pub reasons: Vec<Reason>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Reason {
    pub word: String,
    pub text: String,
}

impl Others {
    pub fn kept(&self, app: &str, go_on: While) -> Result<Kept, String> {
        let said = call(&self.answers, "com.rougeos.Answers.Read", &json!({"app": app}), ANSWERS_TIME, go_on)?;
        let app = &said["apps"][0];
        let words = app["words"].as_array().ok_or("rouge-answers: no words")?;
        let those = |is: fn(&Value) -> bool| words.iter().filter(|w| is(w)).filter_map(|w| w["word"].as_str().map(String::from)).collect();
        Ok(Kept {
            answered: those(|w| w["state"] != "unanswered"),
            open: those(|w| w["state"] != "yes" && w["may_ask"] == true),
            installation: app["asked"]["installation"].as_str().map(String::from),
        })
    }

    /// Keeps what the person said, and what the question was about.
    pub fn save(&self, app: &str, said: &[Said], asked: &Asked, go_on: While) -> Result<(), String> {
        let parameters = json!({"app": app, "origin": "first", "answers": said, "asked": asked});
        call(&self.answers, "com.rougeos.Answers.Save", &parameters, ANSWERS_TIME, go_on).map(drop)
    }

    /// Keeps what the person said to the question alone. One that was answered
    /// elsewhere meanwhile has its answer: that one counts.
    pub fn save_alone(&self, app: &str, said: &Said) -> Result<(), String> {
        let parameters = json!({"app": app, "origin": "alone", "answers": [said]});
        match call(&self.answers, "com.rougeos.Answers.Save", &parameters, ANSWERS_TIME, &mut || true) {
            Err(e) if e.contains("com.rougeos.Answers.AlreadyAsked") => Ok(()),
            other => other.map(drop),
        }
    }

    /// Who an app is from, and why it wants what it wants: without the second
    /// a question has no reason.
    pub fn about(&self, app: &str, go_on: While) -> Result<About, String> {
        let said = call(&self.apps, "com.rougeos.Apps.About", &json!({"id": app}), APPS_TIME, go_on)?;
        let mut about = About::deserialize(said).map_err(|e| format!("rouge-apps: {e}"))?;
        match call(&self.apps, "com.rougeos.Apps.Reasons", &json!({"id": app}), ANSWERS_TIME, go_on) {
            Ok(mut said) => about.reasons = Deserialize::deserialize(said["reasons"].take()).unwrap_or_default(),
            Err(e) => rouge_peer::log!("rouge-permissions: {app}: its reasons are not known: {e}"),
        }
        Ok(about)
    }
}

fn call(socket: &Path, method: &str, parameters: &Value, time: Duration, go_on: While) -> Result<Value, String> {
    let call = json!({"method": method, "parameters": parameters}).to_string();
    let begun = Instant::now();
    let left = || time.saturating_sub(begun.elapsed()).min(MESSAGE_TIME);
    loop {
        let connected = connect(socket);
        let is_in = connected.is_ok();
        let said = connected.map_err(|e| ReadError::Io(e.kind())).and_then(|mut s| {
            write_message(&mut s, call.as_bytes(), left()).map_err(|e| ReadError::Io(e.kind()))?;
            while !has_come(&s) {
                if left().is_zero() {
                    return Err(ReadError::Io(ErrorKind::TimedOut));
                }
                if !go_on() {
                    return Err(ReadError::Io(ErrorKind::Interrupted));
                }
            }
            read_message(&mut s, REPLY_MAX, left())
        });
        let again = match said {
            Ok(b) => {
                let mut v: Value = serde_json::from_slice(&b).map_err(|e| format!("{method}: {e}"))?;
                return if v["error"].is_null() { Ok(v["parameters"].take()) } else { Err(format!("{method}: {}", v["error"])) };
            }
            Err(e) => e,
        };
        // It has as many callers as it takes, or begins anew: then again.
        let is_full = match again {
            ReadError::Closed | ReadError::Io(ErrorKind::ConnectionReset | ErrorKind::BrokenPipe) => is_in,
            ReadError::Io(ErrorKind::WouldBlock | ErrorKind::ConnectionRefused) => !is_in && begun.elapsed() < CONNECT_TIME,
            _ => false,
        };
        if !is_full || left() <= AGAIN {
            return Err(format!("{method}: {again:?}"));
        }
        std::thread::sleep(AGAIN);
        if !go_on() {
            return Err(format!("{method}: nobody waits for it"));
        }
    }
}

/// Connects without waiting: std's own waits for as long as the other lets
/// nobody in.
fn connect(socket: &Path) -> std::io::Result<UnixStream> {
    // SAFETY: a sockaddr_un is numbers alone, for which zero is a value.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let path = socket.as_os_str().as_bytes();
    if path.len() >= address.sun_path.len() {
        return Err(ErrorKind::InvalidInput.into());
    }
    address.sun_path.iter_mut().zip(path).for_each(|(to, from)| *to = *from as libc::c_char);
    // SAFETY: no pointers; the descriptor it gives is nobody else's.
    let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK, 0) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: as above, and it is open.
    let s = UnixStream::from(unsafe { OwnedFd::from_raw_fd(fd) });
    // SAFETY: an address of that length, which outlives the call.
    if unsafe { libc::connect(fd, (&raw const address).cast(), size_of_val(&address) as libc::socklen_t) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    s.set_nonblocking(false)?;
    Ok(s)
}

/// Waits up to a second for something to read, the end included.
fn has_come(s: &UnixStream) -> bool {
    let mut p = libc::pollfd { fd: s.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open.
    unsafe { libc::poll(&mut p, 1, 1000) > 0 }
}
