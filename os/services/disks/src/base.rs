// SPDX-License-Identifier: MIT
//! What the service asks of the computer, and what it gets back. The rules
//! (disks.rs) know only this; real.rs is the computer, and the tests have one
//! of their own.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use tokio::time::Instant;

use crate::messages::{Kind, Name, ReadOnly, State};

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
    /// What is on it is known: it was looked at since it was put in, and every
    /// partition that the kernel has found is there, with its name. That comes a moment
    /// after the disk; until then it looks like one with nothing to read. And it ends a
    /// moment before the disk goes.
    pub is_whole: bool,
    /// What is said here is of the disk that was in its place before. An event is
    /// still to come that ends this.
    pub is_of_last: bool,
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
    /// Everybody's who has it open, in the order in which they were made. None is of the
    /// same person as another.
    pub mounts: Vec<Mount>,
}

impl Volume {
    /// Why it is only for reading, if it was from the first.
    pub fn read_only(&self) -> Option<ReadOnly> {
        match self.file_system.as_deref() {
            _ if self.is_locked => Some(ReadOnly::Switch),
            Some("iso9660" | "udf" | "squashfs" | "erofs") => Some(ReadOnly::FileSystem),
            // Opened so because it did not open for writing.
            Some("ntfs") => Some(ReadOnly::NotClean),
            _ => None,
        }
    }

    /// Whether it can be opened for writing at all.
    pub fn can_be_written(&self) -> bool {
        !matches!(self.read_only(), Some(ReadOnly::Switch | ReadOnly::FileSystem))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    Files,
    Encrypted,
    /// Or not here: see `bus::disks`.
    Unreadable,
}

/// Where a person has it open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    /// The short name of their account.
    pub person: String,
    pub folder: String,
    pub is_read_only: bool,
    /// Made from another person's, which was there already. udisks did not make it.
    pub is_view: bool,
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

/// What a disk has counted that it could not do. It counts more than lost
/// writing: an optical drive also each question that it does not know, and it is
/// asked some at every opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Errors {
    /// Nothing was opened that can be written to since the last closing that ended
    /// well, so nothing can be lost.
    NotWritten,
    /// Something was lost, and somebody was told. Since then only what cannot be written
    /// to was opened, so no more can be lost.
    OnlyRead,
    /// What it answered with an error, and what it did not answer in time.
    Counted(u64, u64),
    /// This kind of disk does not count.
    NotCounted,
    NotKnown,
}

impl Errors {
    /// Of what is kept of a disk: whether nothing is missing on it.
    pub fn is_written(kept: Option<Errors>) -> bool {
        matches!(kept, None | Some(Errors::NotWritten))
    }

    /// Whether nothing can be lost on it now.
    pub fn is_only_read(kept: Option<Errors>) -> bool {
        matches!(kept, None | Some(Errors::NotWritten | Errors::OnlyRead))
    }

    /// Whether it is certain that there were none since, with this count now. One
    /// that went down is no count of the same thing.
    pub fn are_all(self, now: Errors) -> bool {
        Errors::is_only_read(Some(self)) || (self != Errors::NotKnown && self == now)
    }

    /// Whether it has counted more since, and nothing less.
    pub fn are_fewer(self, now: Errors) -> bool {
        matches!((self, now), (Errors::Counted(a, b), Errors::Counted(c, d)) if a <= c && b <= d && self != now)
    }
}

/// What a disk had counted at a moment when nothing was on its way to it. Only of one
/// without a memory of its own: one that has it can tell of a lost writing much later, with
/// an error to whatever it is asked then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Still {
    pub errors: Errors,
    /// How many writings, givings back of blocks and flushes have ended. One that
    /// failed has ended too. What a program asks the disk is none of them.
    pub ended: [u64; 3],
}

/// What each disk had counted when its account began, by its `seq`, until the computer
/// starts again: also of a disk that is not on the list for a while. An account begins with
/// the first volume that is opened and can be written to. None: nothing was opened on it.
///
/// And two marks. Each is set before udisks or the disk is asked anything, so that a process
/// after this one finds it, and only what it was set for takes it away.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Records {
    of: BTreeMap<u64, Errors>,
    /// Something of it is being opened. Until that has ended, nobody knows what was
    /// written to it.
    opening: BTreeSet<u64>,
    /// A closing of it has begun, or something was lost on it. Either a closing takes it
    /// away that ends well, or somebody was told. Until then the next opening begins no new
    /// account: nobody would ever hear of what the last one has lost.
    unsettled: BTreeSet<u64>,
    /// Below this number, a disk that is not in here may have been.
    lost_below: u64,
}

impl Records {
    const MOST: usize = 256;

    /// Of no disk, of those that are still to come neither.
    pub fn not_known() -> Records {
        Records { lost_below: u64::MAX, ..Records::default() }
    }

    /// As the next process takes them over. It does not know how far a closing has come:
    /// the kernel says once that it could not write something, and not again.
    pub fn taken_over(mut self) -> Records {
        let Records { of, unsettled, .. } = &mut self;
        of.iter_mut().filter(|(seq, e)| unsettled.contains(seq) && !Errors::is_only_read(Some(**e))).for_each(|(_, e)| *e = Errors::NotKnown);
        self
    }

    pub fn get(&self, seq: u64) -> Option<Errors> {
        let is_known = !self.opening.contains(&seq) && (seq >= self.lost_below || self.of.contains_key(&seq));
        if is_known { self.of.get(&seq).copied() } else { Some(Errors::NotKnown) }
    }

    /// Also of one that is not in here any more: that can have been so.
    pub fn is_unsettled(&self, seq: u64) -> bool {
        self.unsettled.contains(&seq) || (seq < self.lost_below && !self.of.contains_key(&seq))
    }

    /// Whether everything is on it, and nothing uses it.
    pub fn is_safe(&self, seq: u64) -> bool {
        Errors::is_written(self.get(seq)) && !self.is_unsettled(seq)
    }

    pub fn set(&mut self, seq: u64, errors: Errors) {
        if self.is_unsettled(seq) {
            // One that had to go, and is here again.
            self.unsettled.insert(seq);
        }
        self.of.insert(seq, errors);
        while self.of.len() > Records::MOST {
            // Not the one that is wanted now, however old it is.
            let Some(oldest) = self.of.keys().copied().find(|s| *s != seq) else { break };
            self.of.remove(&oldest);
            self.opening.remove(&oldest);
            self.unsettled.remove(&oldest);
            self.lost_below = self.lost_below.max(oldest + 1);
        }
    }

    /// An opening begins that begins a new account if it succeeds.
    pub fn opens(&mut self, seq: u64) {
        // (Not known, if nobody saw how the last one ended.)
        self.set(seq, self.get(seq).unwrap_or(Errors::NotWritten));
        self.opening.insert(seq);
    }

    /// It has ended. `errors`: None: nothing was opened, and all is as before.
    pub fn opened(&mut self, seq: u64, errors: Option<Errors>) {
        self.opening.remove(&seq);
        errors.into_iter().for_each(|errors| self.set(seq, errors));
    }

    /// A closing begins. Whether it is the first that has not ended well.
    pub fn unsettle(&mut self, seq: u64) -> bool {
        // (An opening under way has a mark of its own.)
        let errors = self.of.get(&seq).copied().or_else(|| self.get(seq));
        self.set(seq, errors.unwrap_or(Errors::NotWritten));
        self.unsettled.insert(seq)
    }

    pub fn settle(&mut self, seq: u64) {
        self.unsettled.remove(&seq);
    }

    /// Something was lost on it, or may have been.
    pub fn fail(&mut self, seq: u64) {
        self.set(seq, Errors::NotKnown);
        self.unsettled.insert(seq);
    }

    /// Somebody can read that a closing has failed. Where nothing can be lost, something
    /// uses the disk: that stays until a closing ends well.
    pub fn told(&mut self, seq: u64) {
        if !Errors::is_only_read(self.get(seq)) {
            self.settle(seq);
        }
    }
}

/// Why it is not known that a disk has everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotOut {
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
    /// The number of the disk that has this name now.
    fn seq(&self, device: &str) -> Option<u64>;

    /// Has a volume looked at again, which gives its next folder a new name.
    async fn look_again(&self, volume: &Volume) -> Result<(), Fault>;
    /// The folder. Only of a volume that nobody has open.
    async fn open(&self, volume: &Volume, person: &str, is_read_only: bool) -> Result<String, Fault>;
    /// One more person opens what somebody has open. The folder: its name ends with
    /// `number`, which is never given again.
    async fn view(&self, disk: &Disk, volume: &Volume, person: &str, number: u64) -> Result<String, Fault>;
    /// `view`: the folder, if it is not the one that udisks made. With the last of a
    /// volume's, it writes out first, for as long as that takes.
    async fn close(&self, volume: &Volume, view: Option<&str>) -> Result<(), Fault>;
    /// Has the disk write out what it holds. While what comes back is kept,
    /// nobody else can use the disk.
    async fn flush(&self, disk: &Disk) -> Result<Self::Held, NotOut>;
    async fn switch_off(&self, switch: &str) -> Result<(), Fault>;
    async fn open_tray(&self, tray: &str) -> Result<(), Fault>;

    /// What it has counted since it was plugged in. Never `NotWritten` or `OnlyRead`.
    fn errors(&self, disk: &Disk) -> Errors;
    /// None: something is on its way to it, or it has a memory of its own, or neither can
    /// be told.
    fn still(&self, disk: &Disk) -> Option<Still>;
    /// Bytes written to it since it was plugged in. None: not known.
    fn written(&self, disk: &Disk) -> Option<u64>;
    /// A number that changes with everything that is read from a volume or written to it.
    /// None: it cannot be read.
    fn moved(&self, volume: &Volume) -> Option<u64>;
    /// Whether something is being written to it at this moment.
    fn is_writing(&self, disk: &Disk) -> bool;
    /// Whether the volume at this folder can only be read now. None: there is
    /// none.
    fn is_read_only(&self, folder: &str) -> Option<bool>;
    /// The number of the kernel's last event about any device. None: it cannot be
    /// read.
    fn last_event(&self) -> Option<u64>;
    /// When the login service said last that the computer goes to sleep, or that
    /// it has woken.
    fn slept(&self) -> Option<Instant>;
    /// A number above every one that an earlier process gave.
    fn first_number(&self) -> u64;

    /// Keeps them for a process after this one.
    fn remember(&self, records: &Records);
    /// Empty: no process before this one has opened anything. None: they cannot be
    /// read.
    fn remembered(&self) -> Option<Records>;

    /// One person's file, replaced whole. None: not known.
    fn say(&self, uid: u32, state: Option<&State>);
}
