//! Whether the screen reader was last said to be on (task T2712): one yes or no
//! of the computer's own, so that the sign-in screen speaks by itself after a
//! restart. Nothing of who said it, or when, is kept or written to the log.
//!
//! Three say it, each on the socket it has already, as `{"op":"reader","on":B}`:
//! the sign-in screen (greet.rs), the setup of a new computer (first.rs), and the
//! compositor of the session that is in front (check.rs). The answer is
//! `{"answer":"done"}`, or `unavailable` with its reason: `screen`, a session
//! that is not in front; `error`, it is not kept.
//!
//! It is kept in the machine area as a file that is there for yes, beside the
//! computer's other answers, and written by this service alone. rouge-computer
//! says it again in /run, where the sign-in screen reads it: that one has run
//! before the screen starts, which this service is not known to have done.

use crate::record::Res;
use crate::store;
use serde_json::{json, Value};
use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::sync::Mutex;

const FILE: &str = "/var/lib/rouge/area/shared/computer/screen-reader";
const ON: &[u8] = b"on\n";

/// Keep the word, and the answer to whoever said it.
pub fn said(on: bool) -> Value {
    answer(keep(Path::new(FILE), on))
}

/// The same from the compositor of the person's session `session`, where `front`
/// is the session in front of the screen.
pub fn said_in(front: Option<&str>, session: &str, on: bool) -> Value {
    if front != Some(session) {
        return json!({"answer": "unavailable", "reason": "screen"});
    }
    said(on)
}

fn answer(kept: Res<()>) -> Value {
    static FAULT: Mutex<String> = Mutex::new(String::new());
    let Err(e) = kept else {
        return json!({"answer": "done"});
    };
    // Once for each new fault: a caller cannot fill the log with one.
    let mut last = FAULT.lock().unwrap_or_else(|e| e.into_inner());
    if e != *last {
        rouge_peer::log!("the screen reader's word is not kept: {e}");
        *last = e;
    }
    json!({"answer": "unavailable", "reason": "error"})
}

/// `on` in the file at `path`. The same word again writes nothing.
fn keep(path: &Path, on: bool) -> Res<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if !on {
        return store::remove_durable(path).map(drop);
    }
    if std::fs::read(path).is_ok_and(|now| now == ON) {
        return Ok(());
    }
    // The folder of the computer's answers, which rouge-computer makes too.
    // Not what is above it: without the area there is nowhere to keep this.
    let folder = path.parent().ok_or("no parent")?;
    match std::fs::DirBuilder::new().mode(0o700).create(folder) {
        Ok(()) => store::fsync_dir(folder.parent().ok_or("no parent")?)?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(e) => return Err(format!("mkdir {}: {e}", folder.display())),
    }
    store::write_atomic(path, ON, 0o600)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    /// An area with no folder of answers yet.
    fn area(tag: &str) -> std::path::PathBuf {
        let shared = store::temp_dir(tag).join("shared");
        std::fs::create_dir(&shared).unwrap();
        shared.join("computer/screen-reader")
    }

    fn is(path: &Path) -> (u64, i64, i64) {
        let m = std::fs::metadata(path).unwrap();
        (m.ino(), m.mtime(), m.mtime_nsec())
    }

    #[test]
    fn the_last_word_is_kept_and_the_same_one_again_writes_nothing() {
        let file = area("reader-twice");
        let folder = file.parent().unwrap();
        keep(&file, false).unwrap();
        assert!(!folder.exists(), "off on a new computer writes nothing");
        keep(&file, true).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), ON);
        assert_eq!(std::fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
        let (first, of_folder) = (is(&file), is(folder));
        std::thread::sleep(std::time::Duration::from_millis(20));
        keep(&file, true).unwrap();
        assert_eq!((is(&file), is(folder)), (first, of_folder));
        keep(&file, false).unwrap();
        assert!(!file.exists());
        let of_folder = is(folder);
        std::thread::sleep(std::time::Duration::from_millis(20));
        keep(&file, false).unwrap();
        assert_eq!(is(folder), of_folder);
    }

    #[test]
    fn a_damaged_file_is_written_anew_and_without_the_area_nothing_is_made() {
        let file = area("reader-damaged");
        keep(&file, true).unwrap();
        for damage in [&b""[..], b"on", b"off\n", &[0xff; 9000]] {
            std::fs::write(&file, damage).unwrap();
            keep(&file, true).unwrap();
            assert_eq!(std::fs::read(&file).unwrap(), ON);
            std::fs::write(&file, damage).unwrap();
            keep(&file, false).unwrap();
            assert!(!file.exists());
        }
        let nowhere = store::temp_dir("reader-no-area").join("area/shared/computer/screen-reader");
        assert!(keep(&nowhere, true).is_err());
        assert!(!nowhere.parent().unwrap().parent().unwrap().exists());
        assert_eq!(answer(keep(&nowhere, true)), json!({"answer": "unavailable", "reason": "error"}));
        keep(&nowhere, false).unwrap();
    }

    #[test]
    fn a_session_that_is_not_in_front_is_not_heard() {
        let refused = json!({"answer": "unavailable", "reason": "screen"});
        for front in [None, Some("4"), Some("")] {
            assert_eq!(said_in(front, "3", true), refused, "{front:?}");
            assert_eq!(said_in(front, "3", false), refused, "{front:?}");
        }
    }
}
