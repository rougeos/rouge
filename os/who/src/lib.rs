//! Which of a person's own apps holds a folder or a disk (task T113, decision D88), so that the
//! desktop can say "Photos is using it" and not "the disk is busy".
//!
//! The crate has no right of its own. It runs inside a program of the desktop, as the person, and
//! reads what `/proc` shows that person. **An app is never told who holds what** (D173): only the
//! desktop's own programs call [`look`], and nothing of its answer goes to an app. It writes no log,
//! keeps nothing between two calls and returns no file's name. See README.md.

mod documents;
mod proc;
mod unit;
mod walk;

use std::path::PathBuf;
use std::time::Duration;

pub use unit::{app_of, is_id, MAX_ID};

/// What is asked about.
#[non_exhaustive]
pub enum Target<'a> {
    /// Folders, with all that is beneath them: where a disk's volumes are open. Absolute paths, with
    /// no link and no `..` in them: they are compared as text, so that nothing on the disk is looked at.
    Folders(&'a [PathBuf]),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// Empty means that nothing of the person's was seen, never that the thing is free.
    pub holders: Vec<Holder>,
    /// There may be more holders than these, and why.
    pub not_whole: Option<Limit>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    Time,
    Processes,
    Descriptors,
    /// The document portal did not say which files the apps have through it.
    Documents,
    /// Something that the look itself needs could not be read, or a folder is none.
    Failed,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Holder {
    pub who: Who,
    /// It has something open to write, or mapped so that a change reaches the file.
    pub writes: bool,
    pub how: How,
    /// The holder's units in which something was seen.
    pub units: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Who {
    /// An app, by the id that `com.rougeos.Apps` gives it, and the dev environment it is linked to
    /// and started in.
    App { id: String, environment: Option<String> },
    /// A dev environment itself. Not answered yet: nothing says which process is which (T2353).
    Environment { id: String },
    /// A program that is no app, by the name it gives itself.
    Program { name: String },
    /// Something is seen to hold it, and neither its unit nor its name says what.
    NotKnown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum How {
    /// Seen holding it now.
    Open,
}

/// Who holds the target, found within about `within`. It blocks: call it on a thread of its own.
pub fn look(target: &Target<'_>, within: Duration) -> Answer {
    let Target::Folders(folders) = target;
    walk::look(folders, within, walk::MAX)
}
