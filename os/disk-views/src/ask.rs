// SPDX-License-Identifier: GPL-3.0-only
//! What can be asked, and what is answered: one line each way.

use std::fmt;

/// Longer than any line that can be asked.
pub const MOST: u64 = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// For the person with this number.
    Make { person: u32 },
    /// Whoever's it is: the account can be gone by then.
    TakeAway,
    /// What is written to the volume, every few seconds, for as long as the caller is there.
    WriteOut,
}

/// `make 41 1 1001 812300417`, `take-away 41 1 812300417`, `write-out 41 1`: the disk's number (the kernel's
/// `diskseq`), the partition's (0: the disk has none), the person's, and a new one, which no other
/// view has: the folder's name ends with it. (0 where no folder is named.)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub what: What,
    pub disk: u64,
    pub partition: u32,
    pub number: u64,
}

/// Digits alone, as they are written: no sign, and no zero before them.
fn number<T: std::str::FromStr + ToString>(word: &str) -> Option<T> {
    word.parse::<T>().ok().filter(|n| n.to_string() == word)
}

impl Ask {
    pub fn read(line: &[u8]) -> Option<Ask> {
        let words: Vec<&str> = std::str::from_utf8(line).ok()?.strip_suffix('\n')?.split(' ').collect();
        let (what, [disk, partition, last]) = match words[..] {
            ["make", disk, partition, person, last] => (What::Make { person: number(person)? }, [disk, partition, last]),
            ["take-away", disk, partition, last] => (What::TakeAway, [disk, partition, last]),
            ["write-out", disk, partition] => (What::WriteOut, [disk, partition, "0"]),
            _ => return None,
        };
        Some(Ask { what, disk: number(disk)?, partition: number(partition)?, number: number(last)? })
    }

    /// How the name of each folder of this volume begins, whoever made it (disks-rights.bst has
    /// udisks do it so). `boot`: of this start of the computer, in which the disk's number is
    /// one disk's.
    pub fn volume(&self, boot: &str) -> String {
        format!("{boot}-{}-p{}-", self.disk, self.partition)
    }

    /// The folder's name. Only a view's ends so: what udisks makes ends with a number alone.
    pub fn folder(&self, boot: &str) -> String {
        format!("{}v{}", self.volume(boot), self.number)
    }
}

impl fmt::Display for Ask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.what {
            What::Make { person } => write!(f, "make {} {} {person} {}", self.disk, self.partition, self.number),
            What::TakeAway => write!(f, "take-away {} {} {}", self.disk, self.partition, self.number),
            What::WriteOut => write!(f, "write-out {} {}", self.disk, self.partition),
        }
    }
}

/// Why nothing was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum No {
    /// No disk has that number, or it has no such partition.
    Disk,
    /// It is not an external one.
    Inside,
    /// Nobody has it open.
    Closed,
    /// No view is made of this kind of file system.
    Kind,
    /// That is no person's account.
    Person,
    /// Somebody else is at the screen.
    Behind,
    /// That person has it open already.
    Open,
    /// There is such a folder.
    Folder,
    /// It was so, and is not any more.
    Changed,
    /// Whoever asked has given it up.
    Left,
    /// The kernel's lists cannot be read.
    NotKnown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Done,
    /// Something holds it. It stays as it is.
    Busy,
    Refused(No),
    /// Something else went wrong. A view that was to be made is not there.
    Failed,
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Answer::Done => "done",
            Answer::Busy => "busy",
            Answer::Failed => "failed",
            Answer::Refused(No::Disk) => "refused disk",
            Answer::Refused(No::Inside) => "refused inside",
            Answer::Refused(No::Closed) => "refused closed",
            Answer::Refused(No::Kind) => "refused kind",
            Answer::Refused(No::Person) => "refused person",
            Answer::Refused(No::Behind) => "refused behind",
            Answer::Refused(No::Open) => "refused open",
            Answer::Refused(No::Folder) => "refused folder",
            Answer::Refused(No::Changed) => "refused changed",
            Answer::Refused(No::Left) => "refused left",
            Answer::Refused(No::NotKnown) => "refused not-known",
        })
    }
}
