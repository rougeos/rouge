//! A drive is not closed for a rest in the second in which one of its files is handed to an app
//! (T2325). Before a file goes, the desktop's portal is asked to hold its volume, on a socket of its
//! own (desktop/portal/README.md, "A file on its way to an app"). The hold stands while the connection
//! is open. Then the portal is told what became of the files; told nothing, it takes it that they may
//! have gone.
//!
//! Where there is no portal, or it does not answer at once, the files go as they would without it.

use std::io::{BufRead, BufReader, Read, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

/// Without Unix sockets there is no portal, and nothing is ever connected.
#[cfg(not(unix))]
type UnixStream = std::net::TcpStream;

/// Under the person's runtime folder.
pub const SOCKET: &str = "rouge-portal/hold";
/// How long the portal has to be reached and to answer, all of it together. It asks no disk.
const ANSWER_WITHIN: Duration = Duration::from_secs(2);
/// The longest answer that is read.
const MAX_ANSWER: u64 = 65_536;

/// What the portal says of one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// It is on a volume that is held now.
    Held,
    /// It was on a volume that has been closed since.
    Closed,
    /// It is on no drive that rests, or nothing is known of it.
    Other,
}

/// The connection that the hold stands on.
pub struct DriveHold(Option<UnixStream>);

impl DriveHold {
    /// Asks for the volumes of `uris` to be held for the app `app`: one word for each, in their order.
    /// No `app`: only what is closed is asked, and nothing is held.
    pub fn take(runtime_folder: Option<PathBuf>, app: Option<&str>, uris: &[String]) -> (DriveHold, Vec<Word>) {
        let mut line = match app {
            Some(app) => serde_json::json!({ "app": app, "uris": uris }),
            None => serde_json::json!({ "uris": uris }),
        }
        .to_string();
        line.push('\n');
        let asked = runtime_folder.and_then(|folder| ask_within(folder.join(SOCKET), line, uris.len()));
        match asked {
            Some((stream, words)) => (DriveHold(Some(stream)), words),
            None => (DriveHold(None), vec![Word::Other; uris.len()]),
        }
    }

    /// The files went out, or may have: the app is being started by `units`, where it is started by
    /// one. The portal holds until it sees the app.
    pub fn handed(self, units: &[String]) {
        self.say(serde_json::json!({ "handed": units }));
    }

    /// Nothing went out: the hold ends.
    pub fn left(self) {
        self.say(serde_json::json!({ "left": true }));
    }

    fn say(self, what: serde_json::Value) {
        if let Some(mut stream) = self.0 {
            let mut line = what.to_string();
            line.push('\n');
            // Not heard, the portal takes it that the files may have gone: nothing to tell anybody.
            let _ = stream.write_all(line.as_bytes());
        }
    }
}

/// `ask` on a thread of its own, given up after [`ANSWER_WITHIN`]: neither a connection that is not
/// taken nor an answer that comes a byte at a time holds the files up for longer.
fn ask_within(socket: PathBuf, line: String, count: usize) -> Option<(UnixStream, Vec<Word>)> {
    let (tell, answered) = std::sync::mpsc::channel();
    let asking = move || drop(tell.send(ask(socket, &line, count)));
    std::thread::Builder::new().name("kit-drive-hold".into()).spawn(asking).ok()?;
    answered.recv_timeout(ANSWER_WITHIN).ok()?.ok()
}

#[cfg(not(unix))]
fn ask(_: PathBuf, _: &str, _: usize) -> std::io::Result<(UnixStream, Vec<Word>)> {
    Err(std::io::ErrorKind::Unsupported.into())
}

#[cfg(unix)]
fn ask(socket: PathBuf, line: &str, count: usize) -> std::io::Result<(UnixStream, Vec<Word>)> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(ANSWER_WITHIN))?;
    stream.set_write_timeout(Some(ANSWER_WITHIN))?;
    stream.write_all(line.as_bytes())?;
    let mut answer = String::new();
    BufReader::new(&stream).take(MAX_ANSWER).read_line(&mut answer)?;
    let answer: serde_json::Value = serde_json::from_str(&answer)?;
    let words: Vec<Word> = answer["paths"]
        .as_array()
        .map(|words| {
            words
                .iter()
                .map(|word| match word.as_str() {
                    Some("held") => Word::Held,
                    Some("closed") => Word::Closed,
                    _ => Word::Other,
                })
                .collect()
        })
        .unwrap_or_default();
    if words.len() != count {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok((stream, words))
}
