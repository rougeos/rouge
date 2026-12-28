// SPDX-License-Identifier: MIT
//! /run/rouge/disks/<user ID>/state.json: one State, replaced whole, for that
//! person alone. No file means "not known". The folder above is the base's,
//! there from the start of the computer; those in it are made once and stay, so
//! that a watch holds.
//!
//! /run/rouge/disks/errors.json: for the next process of this service alone.

use std::ffi::CString;
use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::messages::State;
use crate::records::Records;

const FILE: &str = "state.json";
const ERRORS: &str = "errors.json";

pub struct Files {
    folder: PathBuf,
}

/// Replaces a file whole. `mode`: its rights, there before its name.
fn put(path: &Path, text: &[u8], mode: u32) -> io::Result<()> {
    let new = path.with_extension("new");
    remove(&new)?;
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
    file.write_all(text)?;
    file.write_all(b"\n")?;
    file.set_permissions(Permissions::from_mode(mode))?;
    fs::rename(&new, path)
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// An access list as the kernel takes it (linux/posix_acl_xattr.h): everything
/// for the owner, reading and entering for one account, nothing for others.
fn list(uid: u32) -> Vec<u8> {
    const NOBODY: u32 = u32::MAX;
    let mut list = 2u32.to_le_bytes().to_vec();
    // The owner, an account, the group, the most for both of these, others.
    for (tag, may, id) in [(0x01u16, 7u16, NOBODY), (0x02, 5, uid), (0x04, 0, NOBODY), (0x10, 5, NOBODY), (0x20, 0, NOBODY)] {
        list.extend(tag.to_le_bytes());
        list.extend(may.to_le_bytes());
        list.extend(id.to_le_bytes());
    }
    list
}

fn allow(folder: &Path, uid: u32) -> io::Result<()> {
    let path = CString::new(folder.as_os_str().as_bytes()).map_err(|_| ErrorKind::InvalidInput)?;
    let list = list(uid);
    // SAFETY: two strings that end, and a block of the length that is given.
    let end = unsafe { libc::setxattr(path.as_ptr(), c"system.posix_acl_access".as_ptr(), list.as_ptr().cast(), list.len(), 0) };
    if end < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

impl Files {
    /// Takes away what an earlier process left.
    pub fn new(folder: &Path) -> io::Result<Files> {
        for person in fs::read_dir(folder)? {
            let person = person?;
            if person.file_type()?.is_dir() {
                remove(&person.path().join(FILE))?;
            }
        }
        Ok(Files { folder: folder.to_owned() })
    }

    /// The person's folder, there with its rights from the first moment.
    fn folder(&self, uid: u32) -> io::Result<PathBuf> {
        let folder = self.folder.join(uid.to_string());
        if folder.is_dir() {
            return Ok(folder);
        }
        let new = self.folder.join(format!(".{uid}.new"));
        match fs::remove_dir_all(&new) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        DirBuilder::new().mode(0o700).create(&new)?;
        allow(&new, uid)?;
        fs::rename(&new, &folder)?;
        Ok(folder)
    }

    /// None: not known. After an error the file is gone, or still says the last
    /// thing that was true: the caller ends the process, and systemd takes the
    /// file away.
    pub fn say(&self, uid: u32, state: Option<&State>) -> io::Result<()> {
        let Some(state) = state else { return remove(&self.folder.join(uid.to_string()).join(FILE)) };
        // Only that person gets as far as the file.
        put(&self.folder(uid)?.join(FILE), &serde_json::to_vec(state)?, 0o644)
    }

    pub fn remember(&self, records: &Records) -> io::Result<()> {
        put(&self.folder.join(ERRORS), &serde_json::to_vec(records)?, 0o600)
    }

    /// Nothing, if there is no file: it is written before anything is opened, and
    /// only the next start of the computer takes it away.
    pub fn remembered(&self) -> io::Result<Records> {
        match fs::read(self.folder.join(ERRORS)) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Records::default()),
            text => Ok(serde_json::from_slice(&text?)?),
        }
    }
}

/// Since the computer's start in microseconds, with its sleep.
pub fn since_start() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills one timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    t.tv_sec as u64 * 1_000_000 + t.tv_nsec as u64 / 1000
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::{Account, Count};

    #[test]
    fn one_file_a_person() {
        let root = std::env::temp_dir().join(format!("rouge-disks-file-{}", std::process::id()));
        fs::create_dir_all(root.join("1001")).unwrap();
        fs::write(root.join("1001/state.json"), "old").unwrap();
        let files = Files::new(&root).unwrap();
        assert!(!root.join("1001/state.json").exists(), "what an earlier process left");
        // Whoever runs the tests: where the image is built the kernel knows nobody else, and
        // takes no list that names somebody it does not know.
        // SAFETY: it only gives a number.
        let me = unsafe { libc::geteuid() };
        let state = State { version: 1, written: 7, can: None, disks: vec![], ejected: vec![], vanished: vec![] };
        match files.say(me, Some(&state)) {
            // Where the tests run, the file system may have no such lists.
            Err(e) if e.raw_os_error() == Some(libc::EOPNOTSUPP) => fs::create_dir(root.join(me.to_string())).unwrap(),
            end => end.unwrap(),
        }
        files.say(me, Some(&state)).unwrap();
        assert_eq!(fs::read_to_string(root.join(format!("{me}/state.json"))).unwrap(), "{\"version\":1,\"written\":7,\"disks\":[],\"ejected\":[],\"vanished\":[]}\n");
        files.say(me, None).unwrap();
        files.say(me, None).unwrap();
        files.say(1002, None).unwrap();
        assert_eq!(fs::read_dir(root.join(me.to_string())).unwrap().count(), 0, "nothing is left beside it");
        // For the next process: what this one kept, and nothing from a file that is not whole.
        assert_eq!(files.remembered().unwrap(), Records::default());
        for mut records in [Records::default(), Records::not_known()] {
            // One of each.
            records.opens(41, true, Count::Errors(3, 1));
            records.is_open_to_write(41, Account::Clean);
            records.opens(42, true, Count::Nothing);
            records.closes(43);
            records.opens(44, false, Count::Unread);
            (45..=47).for_each(|seq| records.is_lost(seq));
            (46..=47).for_each(|seq| records.is_told(seq));
            records.is_open_to_read(47, Account::Told);
            files.remember(&records).unwrap();
            assert_eq!(Files::new(&root).unwrap().remembered().unwrap(), records);
        }
        assert_eq!(fs::metadata(root.join(ERRORS)).unwrap().permissions().mode() & 0o777, 0o600);
        for text in ["", "{}", "{\"of\":{\"41\":", "{\"of\":{\"41\":3},\"lost_below\":0}"] {
            fs::write(root.join(ERRORS), text).unwrap();
            assert!(files.remembered().is_err(), "{text}");
        }
        fs::remove_file(root.join(ERRORS)).unwrap();
        fs::create_dir(root.join(ERRORS)).unwrap();
        assert!(files.remembered().is_err());
        fs::remove_dir_all(root).unwrap();
    }

    /// As setfacl writes it for `u::rwx,u:1000:r-x,g::---,m::r-x,o::---`.
    #[test]
    fn the_access_list() {
        let hex: String = list(1000).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "0200000001000700ffffffff02000500e803000004000000ffffffff10000500ffffffff20000000ffffffff");
    }
}
