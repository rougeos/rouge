// SPDX-License-Identifier: MIT
//! What the service asks of the computer, and what it gets back. The rules
//! (disks.rs) know only this; real.rs is the computer, and the tests have one
//! of their own.

use std::any::Any;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::messages::{Kind, Name, State};

/// Why something that was asked of udisks was not done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Something still holds the volume.
    Busy,
    NotOpen,
    /// It said no. The error's name; never its text, which can have a label or
    /// a folder in it.
    Refused(String),
    /// No answer: whether it was done is not known.
    Lost(String),
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Fault::Busy => write!(f, "busy"),
            Fault::NotOpen => write!(f, "not open"),
            Fault::Refused(why) => write!(f, "refused: {why}"),
            Fault::Lost(why) => write!(f, "no answer: {why}"),
        }
    }
}

/// An external disk as it is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk {
    /// The kernel's number for this plugging in, or this card. None is given
    /// twice until the computer starts again.
    pub seq: u64,
    /// The kernel's name for it, such as sdb: another disk can have it later.
    pub device: String,
    pub name: Option<Name>,
    pub kind: Kind,
    pub size: u64,
    /// Where udisks switches it off. None: it cannot, or other disks would go
    /// with it.
    pub switch: Option<String>,
    /// Where udisks opens the tray of an optical drive.
    pub tray: Option<String>,
    /// Part of something of the computer's own, such as a RAID, or opened by
    /// somebody who is no person.
    pub is_machines: bool,
    /// In the order of their places. Never empty.
    pub volumes: Vec<Volume>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Volume {
    /// The partition's number; 0: the disk itself.
    pub place: u32,
    /// udisks' name for it.
    pub path: String,
    pub name: Option<Name>,
    pub file_system: Option<String>,
    pub size: u64,
    pub content: Content,
    /// A switch on the card or the stick, or the disk as a whole.
    pub is_locked: bool,
    pub mount: Option<Mount>,
}

impl Volume {
    /// Whether the kernel can write to it at all.
    pub fn can_be_written(&self) -> bool {
        !self.is_locked && !matches!(self.file_system.as_deref(), Some("iso9660" | "squashfs" | "erofs"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    Files,
    Encrypted,
    Unreadable,
}

/// Where a person has it open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    /// The short name of their account.
    pub person: String,
    pub folder: String,
    pub is_read_only: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub uid: u32,
    /// The short name of the account.
    pub name: String,
}

/// Who is there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct People {
    /// Those with a session that has not ended.
    pub signed_in: Vec<Person>,
    pub at_screen: Option<u32>,
    pub is_locked: bool,
    /// The computer is being switched off or started again.
    pub is_shutting_down: bool,
    /// From shortly before the computer sleeps until shortly after it woke.
    pub is_sleeping: bool,
}

/// What a disk had counted that it could not do, before its first volume that
/// can be written to was opened. It counts more than lost writing: an optical
/// drive also each question that it does not know, and it is asked some at
/// every opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Errors {
    /// Nothing was opened that can be written to, so nothing can be lost.
    NotWritten,
    Counted(u64),
    /// This kind of disk does not count.
    NotCounted,
    NotKnown,
}

impl Errors {
    pub fn of(count: Option<u64>) -> Errors {
        count.map_or(Errors::NotCounted, Errors::Counted)
    }

    /// Whether it is certain that there were no more since, with this count now.
    pub fn is_all(self, now: Option<u64>) -> bool {
        match (self, now) {
            (Errors::Counted(before), Some(now)) => now <= before,
            (Errors::NotWritten, _) | (Errors::NotCounted, None) => true,
            _ => false,
        }
    }
}

/// What a disk has counted at one moment, since it was plugged in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    /// What it could not do, or did not answer.
    pub errors: u64,
    /// The bytes of the writes that have ended, well or not. (Not the number of
    /// writes: the kernel counts a flush as one.) An error is counted before the
    /// end of its write.
    pub written: u64,
    /// Something was asked of it that has not ended, a write or not.
    pub is_asked: bool,
    /// `errors` once more, read last: a stretch from here on begins with it, so
    /// that an error in between is not in it.
    pub errors_after: u64,
}

/// How the last of a disk went out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flushed {
    /// Nothing uses the disk, and it has said that it wrote everything.
    Done,
    /// Something still uses it, though no volume is open.
    Used,
    Failed,
}

/// `Held` keeps the disk's name from going to another disk, for as long as it
/// is there.
#[allow(async_fn_in_trait)]
pub trait Base: 'static {
    type Held;

    /// Until something may be different.
    async fn changed(&self);
    /// Every external disk, but the one that the system runs from.
    async fn disks(&self) -> Result<Vec<Disk>, Fault>;
    async fn people(&self) -> Result<People, Fault>;

    /// None: that disk is not there any more.
    async fn hold(&self, disk: &Disk) -> Option<Self::Held>;
    /// Whether it is that disk still, and not only its name.
    fn is_there(&self, disk: &Disk, held: &Self::Held) -> bool;

    /// Has a volume looked at again, which gives its next folder a new name.
    async fn look_again(&self, volume: &Volume) -> Result<(), Fault>;
    /// The folder.
    async fn open(&self, volume: &Volume, person: &str, is_read_only: bool) -> Result<String, Fault>;
    /// It writes out first, for as long as that takes.
    async fn close(&self, volume: &Volume) -> Result<(), Fault>;
    /// Has the disk write out what it holds. `is_alone`: with nobody else using
    /// it.
    async fn flush(&self, disk: &Disk, is_alone: bool) -> Flushed;
    /// Has the kernel write out what it holds for every disk.
    async fn write_out(&self);
    /// The computer waits with a sleep while this is kept, a few seconds at most.
    async fn hold_sleep(&self) -> Option<Box<dyn Any>>;
    async fn switch_off(&self, switch: &str) -> Result<(), Fault>;
    async fn open_tray(&self, tray: &str) -> Result<(), Fault>;

    /// None: this kind does not count its errors.
    fn count(&self, disk: &Disk) -> Option<Count>;
    /// Bytes written to it since it was plugged in.
    fn written(&self, disk: &Disk) -> u64;
    /// Whether something is being written to it at this moment.
    fn is_writing(&self, disk: &Disk) -> bool;
    /// Whether the volume at this folder can only be read now. None: there is
    /// none.
    fn is_read_only(&self, folder: &str) -> Option<bool>;
    /// The number of the kernel's last event about any device.
    fn last_event(&self) -> u64;
    /// A number above every one that an earlier process gave.
    fn first_number(&self) -> u64;

    /// Keeps the errors of each disk, by its `seq`, for a process after this one.
    fn remember(&self, errors: &BTreeMap<u64, Errors>);
    /// Empty: no process before this one has opened anything. None: that is not
    /// known.
    fn remembered(&self) -> Option<BTreeMap<u64, Errors>>;

    /// One person's file, replaced whole. None: not known.
    fn say(&self, uid: u32, state: Option<&State>);
}
