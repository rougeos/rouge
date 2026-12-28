//! Each person's own keyboard, told to their desktop (task T1776; spec 26
//! section 6.9): `<uid>.json`, `{"layout":"ch","variant":"fr"}`, for every
//! account that has one, signed in or not, so that it is there before the
//! session is. No file: the computer's holds. Anyone may read them.
//!
//! The desktop watches the folder (desktop/compositor/src/layout.rs): a file
//! whose text is right is not touched, and the folder stays when the service
//! ends.
//!
//! What could not be written or removed is tried again at the space manager's
//! next pass (`due`).

use crate::record::{Record, Res};
use crate::store;
use serde_json::json;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;
use std::sync::Mutex;

const DIR: &str = "/run/rouge/keyboard";

/// The fault of the last writing; empty: none.
static FAULT: Mutex<String> = Mutex::new(String::new());

/// The files of `records`, in their place.
pub fn publish(records: &[Record]) {
    note(&FAULT, write(Path::new(DIR), records));
}

/// Whether the last `publish` left something undone.
pub fn due() -> bool {
    !FAULT.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

/// A fault that lasts is said once, not at every pass.
fn note(last: &Mutex<String>, done: Res<()>) {
    let fault = done.err().unwrap_or_default();
    let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
    if !fault.is_empty() && fault != *last {
        rouge_peer::log!("the persons' keyboards: {fault}");
    }
    *last = fault;
}

/// The files of `records`, and no other. What fails with one does not keep the
/// others from being written; the first fault is the answer.
fn write(dir: &Path, records: &[Record]) -> Res<()> {
    let at = |e: std::io::Error| format!("{}: {e}", dir.display());
    match std::fs::DirBuilder::new().mode(0o755).create(dir) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(at(e)),
        _ => std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).map_err(at)?,
    }
    let files: BTreeMap<String, String> = records
        .iter()
        .filter_map(|r| {
            let layout = r.layout.as_deref().filter(|l| !l.is_empty())?;
            Some((format!("{}.json", r.uid), json!({"layout": layout, "variant": r.variant.as_deref().unwrap_or("")}).to_string()))
        })
        .collect();
    let mut faults = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(at)? {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                faults.push(at(e));
                continue;
            }
        };
        if entry.file_name().to_str().is_some_and(|n| files.contains_key(n)) {
            continue;
        }
        if let Err(e) = std::fs::remove_file(entry.path()) {
            faults.push(format!("{}: {e}", entry.path().display()));
        }
    }
    for (name, text) in &files {
        let path = dir.join(name);
        if std::fs::read(&path).is_ok_and(|b| b == text.as_bytes()) {
            continue;
        }
        faults.extend(store::write_atomic(&path, text.as_bytes(), 0o644).err());
    }
    faults.into_iter().next().map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::sample;
    use std::os::unix::fs::MetadataExt;

    fn person(uid: u32, layout: Option<&str>, variant: Option<&str>) -> Record {
        Record { uid, layout: layout.map(String::from), variant: variant.map(String::from), ..sample(&format!("u{uid}")) }
    }

    fn says(dir: &Path) -> Vec<(String, String)> {
        let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| {
            let e = e.unwrap();
            (e.file_name().into_string().unwrap(), std::fs::read_to_string(e.path()).unwrap())
        }).collect();
        all.sort();
        all
    }

    fn file(uid: u32, text: &str) -> (String, String) {
        (format!("{uid}.json"), text.into())
    }

    #[test]
    fn one_file_for_each_account_with_a_keyboard_of_its_own() {
        let d = store::temp_dir("keyboard");
        let dir = d.join("keyboard");
        let two = [person(1000, Some("ch"), Some("fr")), person(1001, None, None), person(1002, Some("us,ch"), None), person(1003, Some(""), None)];
        write(&dir, &two).unwrap();
        let both = [file(1000, r#"{"layout":"ch","variant":"fr"}"#), file(1002, r#"{"layout":"us,ch","variant":""}"#)];
        assert_eq!(says(&dir), both);
        let mode = |p: &Path| std::fs::metadata(p).unwrap().mode() & 0o7777;
        assert_eq!((mode(&dir), mode(&dir.join("1000.json"))), (0o755, 0o644));

        // As at the service's next start, with what a killed one left half
        // written: the files that are right are the same ones.
        let inode = |uid: u32| std::fs::metadata(dir.join(format!("{uid}.json"))).unwrap().ino();
        let before = (inode(1000), inode(1002));
        std::fs::write(dir.join(".1000.json.tmp"), "{").unwrap();
        write(&dir, &two).unwrap();
        assert_eq!((says(&dir), (inode(1000), inode(1002))), (both.to_vec(), before));

        // Another keyboard, by a file put in the old one's place.
        let old = std::fs::File::open(dir.join("1000.json")).unwrap();
        write(&dir, &[person(1000, Some("de"), Some("")), person(1002, None, None)]).unwrap();
        assert_eq!(says(&dir), [file(1000, r#"{"layout":"de","variant":""}"#)]);
        assert_eq!(std::io::read_to_string(old).unwrap(), both[0].1);
        // The last account wiped.
        write(&dir, &[]).unwrap();
        assert_eq!(says(&dir), []);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_file_that_cannot_be_written_leaves_the_others() {
        let d = store::temp_dir("keyboard-fault");
        std::fs::create_dir(d.join("1000.json")).unwrap();
        assert!(write(&d, &[person(1000, Some("ch"), None), person(1001, Some("de"), None)]).unwrap_err().contains("1000.json"));
        assert_eq!(std::fs::read_to_string(d.join("1001.json")).unwrap(), r#"{"layout":"de","variant":""}"#);
        // Nor does one that cannot be removed.
        std::fs::create_dir(d.join("1002.json")).unwrap();
        std::fs::remove_dir(d.join("1000.json")).unwrap();
        assert!(write(&d, &[person(1000, Some("ch"), None)]).unwrap_err().contains("1002.json"));
        assert_eq!(std::fs::read_to_string(d.join("1000.json")).unwrap(), r#"{"layout":"ch","variant":""}"#);
        assert!(!d.join("1001.json").exists());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_fault_is_kept_until_a_writing_without_one() {
        let last = Mutex::new(String::new());
        for (done, kept) in [(Err("a".to_string()), "a"), (Err("a".to_string()), "a"), (Err("b".to_string()), "b"), (Ok(()), "")] {
            note(&last, done);
            assert_eq!(*last.lock().unwrap(), kept);
        }
    }
}
