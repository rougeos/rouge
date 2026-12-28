//! A drive is not closed for a rest in the second in which one of its files is handed to an app
//! (T2325). Before a file goes, the desktop's portal is asked to hold its volume, on a socket of its
//! own (desktop/portal/README.md, "A file on its way to an app"). The hold stands while the connection
//! is open, and passes on when the portal is told that the files went out.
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
/// How long the portal has to answer. It asks no disk.
const ANSWER_WITHIN: Duration = Duration::from_secs(2);
/// The longest answer that is read.
const MAX_ANSWER: u64 = 65_536;

/// What the portal says of one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// It is on a volume that is held now. It is still to be looked at: the volume can have closed
    /// just before.
    Held,
    /// It was on a volume that has been closed since.
    Closed,
    /// It is on no drive that rests, or nothing is known of it.
    Other,
}

/// The connection that the hold stands on. Dropped, the hold ends.
pub struct DriveHold(Option<UnixStream>);

impl DriveHold {
    /// Asks for the volumes of `uris` to be held for the app `app`: one word for each, in their order.
    pub fn take(runtime_folder: Option<PathBuf>, app: &str, uris: &[String]) -> (DriveHold, Vec<Word>) {
        let asked = runtime_folder.and_then(|folder| ask(folder.join(SOCKET), app, uris).ok());
        match asked {
            Some((stream, words)) => (DriveHold(Some(stream)), words),
            None => (DriveHold(None), vec![Word::Other; uris.len()]),
        }
    }

    /// The files went out, or may have: the app is being started by `units`, where it is started by
    /// one. The portal holds until it sees the app.
    pub fn handed(self, units: &[String]) {
        if let Some(mut stream) = self.0 {
            let mut line = serde_json::json!({ "handed": units }).to_string();
            line.push('\n');
            // Not heard, the hold ends here: nothing to tell anybody.
            let _ = stream.write_all(line.as_bytes());
        }
    }
}

#[cfg(not(unix))]
fn ask(_: PathBuf, _: &str, _: &[String]) -> std::io::Result<(UnixStream, Vec<Word>)> {
    Err(std::io::ErrorKind::Unsupported.into())
}

#[cfg(unix)]
fn ask(socket: PathBuf, app: &str, uris: &[String]) -> std::io::Result<(UnixStream, Vec<Word>)> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(ANSWER_WITHIN))?;
    stream.set_write_timeout(Some(ANSWER_WITHIN))?;
    let mut line = serde_json::json!({ "app": app, "uris": uris }).to_string();
    line.push('\n');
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
    if words.len() != uris.len() {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok((stream, words))
}
