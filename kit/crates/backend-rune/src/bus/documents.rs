//! Giving a Flatpak that only shows files a file with the right to read alone (D239,
//! docs/proposals/open-file.md, "An app that only shows files"): the document portal's `AddFull`.
//!
//! - **`read` alone.** Never `write`, `delete` or `grant-permissions`.
//! - **A document of its own each time** (no `reuse existing`): the portal sets an app's rights on a
//!   document, it does not add to them, so reusing one would take back what an earlier opening gave.
//! - **The file is handed over open**, so that what is given is the file that was looked at.
//! - **All the files of one start have [`GIVEN_WITHIN`]**, and one that is not given by then is not.

use std::fs::File;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::time::Instant;

use kit_core::apps::Handing;
use kit_core::launch;
use rune_dbus::{Connection, Fd, Value, VarDict};

use super::{BusAt, SETUP_WITHIN};

const DOCUMENTS: &str = "org.freedesktop.portal.Documents";
const DOCUMENTS_PATH: &str = "/org/freedesktop/portal/documents";
/// `AddFull`'s flag for a folder.
const IS_FOLDER: u32 = 1 << 3;
/// As long as a program may take to begin.
const GIVEN_WITHIN: std::time::Duration = super::BEGUN_WITHIN;

/// For each of `files` (true: a folder), the folder that has its document, or nothing.
pub(super) fn give_to_read(app: &str, files: Vec<(File, bool)>, handing: &Handing) -> Vec<Option<PathBuf>> {
    let not_given = |why: &str| eprintln!("kit: {} was not given a file to read, so is not started with it: {why}", launch::printable(app));
    let conn = match BusAt::for_request(handing).connect(SETUP_WITHIN) {
        Ok(conn) => conn,
        Err(e) => {
            not_given(&format!("no session bus ({})", launch::printable(&e.to_string())));
            return Vec::new();
        }
    };
    let until = Instant::now() + GIVEN_WITHIN;
    let give = |(file, is_folder): (File, bool)| {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() || handing.is_given_up() {
            return None;
        }
        add(&conn, app, file, is_folder, left).map_err(|why| not_given(&why)).ok()
    };
    files.into_iter().map(give).collect()
}

fn add(conn: &Connection, app: &str, file: File, is_folder: bool, within: std::time::Duration) -> Result<PathBuf, String> {
    let flags: u32 = if is_folder { IS_FOLDER } else { 0 };
    let body = (vec![Fd::from(file)], flags, app, vec!["read"]);
    let (ids, extra): (Vec<String>, VarDict) = conn
        .call(Some(DOCUMENTS), DOCUMENTS_PATH, Some(DOCUMENTS), "AddFull", &body, within)
        .map_err(|e| format!("the document portal answered {}", launch::printable(&e.to_string())))?;
    let mount = extra.get("mountpoint").cloned().and_then(|value| bytes(value.into_unwrapped()));
    match (ids.as_slice(), mount) {
        ([id], Some(mount)) => document(mount, id).ok_or_else(|| "the document portal's answer names no document".into()),
        _ => Err("the document portal's answer is not one document and where it is".into()),
    }
}

/// The bytes of an `ay`, which ends with the zero that the portal puts there.
fn bytes(mut value: Value) -> Option<Vec<u8>> {
    let mut bytes = match &mut value {
        Value::Bytes(bytes) => std::mem::take(bytes),
        Value::Array(_, items) => std::mem::take(items).into_iter().map(|item| if let Value::U8(byte) = item { Some(byte) } else { None }).collect::<Option<_>>()?,
        _ => return None,
    };
    if bytes.last() == Some(&0) {
        bytes.pop();
    }
    Some(bytes)
}

/// The folder of the document `id` under `mount`: a whole path and one plain name under it.
fn document(mount: Vec<u8>, id: &str) -> Option<PathBuf> {
    let mount = PathBuf::from(std::ffi::OsString::from_vec(mount));
    let is_name = !id.is_empty() && id != "." && id != ".." && !id.contains(['/', '\0']);
    let is_mount = mount.is_absolute() && !mount.as_os_str().as_encoded_bytes().contains(&0);
    (is_name && is_mount).then(|| mount.join(id))
}
