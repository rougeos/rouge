// SPDX-License-Identifier: MIT
//! /run/rouge/network/state.json: one State, replaced whole, for everyone to
//! read. No file means "not known". The folder is the base's, there from the
//! start of the computer and never replaced, so that a watch on it holds.

use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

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

    /// Says how things are now; None: not known. A state that is already there
    /// is not written again. After an error the file is gone, or still says
    /// the last thing that was true: the caller ends the process, and systemd
    /// takes the file away.
    pub fn say(&mut self, state: Option<State>) -> io::Result<()> {
        if state == self.said {
            return Ok(());
        }
        match &state {
            None => remove(&self.path)?,
            Some(state) => {
                remove(&self.new)?;
                let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&self.new)?;
                f.write_all(state.text().as_bytes())?;
                f.write_all(b"\n")?;
                f.set_permissions(Permissions::from_mode(0o644))?;
                fs::rename(&self.new, &self.path)?;
            }
        }
        self.said = state;
        Ok(())
    }
}

/// Counts the changes of the saved networks. It starts from the time since the
/// computer's start, in milliseconds, so a service that starts again begins
/// above every number it gave before: it never makes a thousand changes a
/// second for as long as it runs.
pub struct Count(u64);

/// Since the computer's start, sleep included.
pub fn since_start() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills one timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

impl Count {
    pub fn new() -> Count {
        Count(since_start().as_millis() as u64 + 1)
    }

    pub fn now(&self) -> u64 {
        self.0
    }

    pub fn next(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }
}
