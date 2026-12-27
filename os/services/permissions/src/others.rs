//! What the service asks two others: `rouge-answers` for what the person
//! said, and `rouge-apps` for who an app is from.

use crate::messages::{Asked, Maker, NameFrom, Said};
use rouge_peer::{read_message, write_message, ReadError};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// `rouge-answers` answers at once, or something is wrong with it.
const ANSWERS_TIME: Duration = Duration::from_secs(5);
/// `rouge-apps` reads a source's whole catalogue: 20 seconds at the most, and
/// 28 for the call.
const APPS_TIME: Duration = Duration::from_secs(30);
/// The longest reply of either, as their interfaces promise it.
const REPLY_MAX: usize = 1 << 20;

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
    /// The install that the last dialog at a start was about.
    pub installation: Option<String>,
}

/// Who an app is from.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct About {
    pub name: Option<String>,
    pub name_from: Option<NameFrom>,
    pub source: String,
    /// The source's, if the image has it.
    pub title: Option<String>,
    pub maker: Maker,
    pub publisher: Option<String>,
    pub running: bool,
}

impl Others {
    pub fn kept(&self, app: &str, go_on: While) -> Result<Kept, String> {
        let said = call(&self.answers, "com.rougeos.Answers.Read", &json!({"app": app}), ANSWERS_TIME, go_on)?;
        let app = &said["apps"][0];
        let words = app["words"].as_array().ok_or("rouge-answers: no words")?;
        let answered = words.iter().filter(|w| w["state"] != "unanswered").filter_map(|w| w["word"].as_str().map(String::from));
        Ok(Kept { answered: answered.collect(), installation: app["asked"]["installation"].as_str().map(String::from) })
    }

    /// Keeps what the person said, and what the question was about.
    pub fn save(&self, app: &str, said: &[Said], asked: &Asked) -> Result<(), String> {
        let parameters = json!({"app": app, "origin": "first", "answers": said, "asked": asked});
        call(&self.answers, "com.rougeos.Answers.Save", &parameters, ANSWERS_TIME, &mut || true).map(drop)
    }

    pub fn about(&self, app: &str, go_on: While) -> Result<About, String> {
        let said = call(&self.apps, "com.rougeos.Apps.About", &json!({"id": app}), APPS_TIME, go_on)?;
        About::deserialize(said).map_err(|e| format!("rouge-apps: {e}"))
    }
}

fn call(socket: &Path, method: &str, parameters: &Value, time: Duration, go_on: While) -> Result<Value, String> {
    let call = json!({"method": method, "parameters": parameters}).to_string();
    let end = Instant::now() + time;
    loop {
        let mut s = UnixStream::connect(socket).map_err(|e| format!("{method}: {e}"))?;
        let said = match write_message(&mut s, call.as_bytes(), ANSWERS_TIME) {
            Ok(()) => {
                while !has_come(&s) {
                    if Instant::now() >= end {
                        return Err(format!("{method}: no answer in time"));
                    }
                    if !go_on() {
                        return Err(format!("{method}: nobody waits for it"));
                    }
                }
                read_message(&mut s, REPLY_MAX, ANSWERS_TIME)
            }
            Err(e) => Err(ReadError::Io(e.kind())),
        };
        match said {
            Ok(b) => {
                let mut v: Value = serde_json::from_slice(&b).map_err(|e| format!("{method}: {e}"))?;
                return if v["error"].is_null() { Ok(v["parameters"].take()) } else { Err(format!("{method}: {}", v["error"])) };
            }
            // It closes a connection when the person has too many: then again.
            Err(ReadError::Closed | ReadError::Io(ErrorKind::ConnectionReset | ErrorKind::BrokenPipe)) if Instant::now() < end => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(format!("{method}: {e:?}")),
        }
    }
}

/// Waits up to a second for something to read, the end included.
fn has_come(s: &UnixStream) -> bool {
    let mut p = libc::pollfd { fd: s.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd, for a descriptor that is open.
    unsafe { libc::poll(&mut p, 1, 1000) > 0 }
}
