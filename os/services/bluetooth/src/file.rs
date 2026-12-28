// SPDX-License-Identifier: MIT
//! /run/rouge/bluetooth/state.json: one State, replaced whole, for everyone to
//! read. No file means "not known". The folder is the base's.

use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::messages::State;

pub struct StateFile {
    path: PathBuf,
    new: PathBuf,
    said: Option<State>,
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

impl StateFile {
    /// Takes away what an earlier process left.
    pub fn new(folder: &Path) -> io::Result<StateFile> {
        let file = StateFile { path: folder.join("state.json"), new: folder.join(".state.json.new"), said: None };
        remove(&file.path)?;
        Ok(file)
    }

    /// Says how things are now; None: not known.
    pub fn say(&mut self, state: Option<State>) -> io::Result<()> {
        if state == self.said {
            return Ok(());
        }
        match &state {
            None => remove(&self.path)?,
            Some(state) => {
                remove(&self.new)?;
                let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&self.new)?;
                f.write_all(serde_json::to_string(state).map_err(io::Error::other)?.as_bytes())?;
                f.write_all(b"\n")?;
                f.set_permissions(Permissions::from_mode(0o644))?;
                fs::rename(&self.new, &self.path)?;
            }
        }
        self.said = state;
        Ok(())
    }
}

/// Where the numbers of changes begin: the milliseconds since the computer's
/// start, sleep included, so that a service that starts again begins above
/// every number it gave before.
pub fn since_start() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills one timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    t.tv_sec as u64 * 1000 + t.tv_nsec as u64 / 1_000_000 + 1
}
