//! The notices family: the source `notices.session`, what the account service says to a session at
//! its start, in `/run/rouge/notices/<uid>.json` (T1621; specs/26-account-service.md). Today one
//! field: whether the last changes before a power cut may be missing.
//!
//! The file is written before the session starts and not while it runs, so it is read once and
//! nothing is watched or waited for. The source is `value` where there is a file of the service's
//! that is understood, else `noService`: no file, one that is not the service's or not a JSON
//! object. A field not known here is passed over.
//!
//! `stamp` is the file's time of last change: another file at the next sign-in, the same one for a
//! program that starts again in this session, so that it is told once.
use std::fs::File;
use std::io::Read;
use std::path::Path;

use rustix::fs::{FileType, Mode, OFlags, fstat, open};
use serde_json::{Map, Value as Json, json};

use crate::lines;

const SOURCE: &str = "notices.session";
/// The service writes some thirty bytes.
const MAX_FILE: u64 = 4096;

/// Writes the source's state, once. `folder` is the service's, and `owner` the user a file there
/// must be of. The caller's input thread ends the process.
pub fn run(folder: &Path, owner: u32) -> ! {
    let file = folder.join(format!("{}.json", rustix::process::getuid().as_raw()));
    lines::send(&match read(&file, owner) {
        Some(value) => json!({ "source": SOURCE, "state": "value", "value": value }),
        None => json!({ "source": SOURCE, "state": "noService" }),
    });
    loop {
        std::thread::park();
    }
}

fn read(file: &Path, owner: u32) -> Option<Json> {
    // A link is refused, and a pipe does not make the helper wait.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let found = open(file, flags, Mode::empty()).ok()?;
    let stat = fstat(&found).ok()?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile || stat.st_uid != owner {
        return None;
    }
    let mut bytes = Vec::new();
    File::from(found).take(MAX_FILE + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_FILE {
        return None;
    }
    value(&bytes, format!("{}.{:09}", stat.st_mtime, stat.st_mtime_nsec))
}

fn value(bytes: &[u8], stamp: String) -> Option<Json> {
    let file: Map<String, Json> = serde_json::from_slice(bytes).ok()?;
    let lost = file.get("last_changes_lost").and_then(Json::as_bool) == Some(true);
    Some(json!({ "lastChangesLost": lost, "stamp": stamp }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_true_says_that_changes_may_be_lost() {
        let lost = |text: &str| value(text.as_bytes(), "1.2".into()).map(|v| v["lastChangesLost"].as_bool().unwrap());
        assert_eq!(lost(r#"{"last_changes_lost": true, "later": 1}"#), Some(true));
        assert_eq!(lost(r#"{"last_changes_lost": false}"#), Some(false));
        assert_eq!(lost(r#"{"last_changes_lost": "yes"}"#), Some(false));
        assert_eq!(lost(r#"{}"#), Some(false));
        for bad in ["", "[true]", "true", "{"] {
            assert_eq!(lost(bad), None, "{bad}");
        }
    }
}
