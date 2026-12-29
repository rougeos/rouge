// SPDX-License-Identifier: GPL-3.0-only
//! /run/rouge/bluetooth/state.json: one State, replaced whole, for everyone to
//! read. No file means "not known". The folder is the base's.

use std::io;
use std::path::{Path, PathBuf};

use rouge_peer::state;

use crate::messages::State;

pub struct StateFile {
    path: PathBuf,
    new: PathBuf,
    said: Option<State>,
}

impl StateFile {
    /// Takes away what an earlier process left.
    pub fn new(folder: &Path) -> io::Result<StateFile> {
        let file = StateFile { path: folder.join("state.json"), new: folder.join(".state.json.new"), said: None };
        state::remove(&file.path)?;
        Ok(file)
    }

    /// Says how things are now; None: not known.
    pub fn say(&mut self, state: Option<State>) -> io::Result<()> {
        if state == self.said {
            return Ok(());
        }
        match &state {
            None => state::remove(&self.path)?,
            Some(state) => state::publish(&self.path, &self.new, serde_json::to_string(state).map_err(io::Error::other)?.as_bytes(), 0o644)?,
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
