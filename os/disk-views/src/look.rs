// SPDX-License-Identifier: MIT
//! What the program looks at before it does anything: the kernel's files, and udev's record.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use crate::ask::{Ask, No};
use crate::people::{People, Person, is_name};

/// The tests have some of their own.
pub struct Places {
    pub sys: PathBuf,
    pub udev: PathBuf,
    pub mounts: PathBuf,
    /// A folder for each person, and in it one for each volume.
    pub media: PathBuf,
    /// Nobody but root can open it. One call at a time makes something.
    pub lock: PathBuf,
    /// Eight digits of this start of the computer, as rouge-disks has them.
    pub boot: String,
}

/// How the files of a kind of file system get their owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owners {
    /// All are one's: that of the person for whom it was opened first.
    One { uid: u32, gid: u32 },
    /// The disk says it, and that holds for everybody.
    Disk,
}

/// A mount of the volume, in some person's folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    /// The kernel's number of the mount.
    pub id: u64,
    pub person: String,
    pub folder: String,
    pub owners: Owners,
}

/// One line of the kernel's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mounted {
    pub id: u64,
    pub numbers: String,
    /// What of the file system: all of it is `/`.
    pub root: String,
    pub folder: String,
    pub kind: String,
    pub source: String,
    pub options: String,
}

fn mounted(line: &str) -> Option<Mounted> {
    // 512 35 8:17 / /run/media/ann/x rw,nosuid shared:301 - vfat /dev/sdb1 rw,uid=1000
    let (mount, of) = line.split_once(" - ")?;
    let mount: Vec<&str> = mount.split(' ').collect();
    let of: Vec<&str> = of.split(' ').collect();
    let text = |list: &[&str], n: usize| list.get(n).map(|t| t.to_string());
    Some(Mounted {
        id: mount.first()?.parse().ok()?,
        numbers: text(&mount, 2)?,
        root: text(&mount, 3)?,
        folder: text(&mount, 4)?,
        kind: text(&of, 0)?,
        source: text(&of, 1)?,
        options: text(&of, 2)?,
    })
}

/// None: no view is made of this kind. (Those of discs allow no other owner.)
fn owners(kind: &str, options: &str) -> Option<Owners> {
    let number = |name: &str| options.split(',').find_map(|o| o.strip_prefix(name)?.strip_prefix('=')?.parse().ok());
    match kind {
        "vfat" | "exfat" | "ntfs3" => Some(Owners::One { uid: number("uid")?, gid: number("gid")? }),
        "ext2" | "ext3" | "ext4" | "btrfs" => Some(Owners::Disk),
        _ => None,
    }
}

impl Places {
    pub fn real() -> io::Result<Places> {
        let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
        let boot = boot.get(..8).filter(|b| b.bytes().all(|c| c.is_ascii_hexdigit())).ok_or(ErrorKind::InvalidData)?;
        Ok(Places {
            sys: "/sys".into(),
            udev: "/run/udev/data".into(),
            mounts: "/proc/self/mountinfo".into(),
            media: "/run/media".into(),
            lock: "/run/rouge-disk-views".into(),
            boot: boot.to_owned(),
        })
    }

    pub fn mounts(&self) -> io::Result<Vec<Mounted>> {
        let list = fs::read_to_string(&self.mounts)?;
        list.lines().map(|line| mounted(line).ok_or(ErrorKind::InvalidData.into())).collect()
    }

    /// The kernel's name of the disk with this number. None: no disk has it. An error: it
    /// cannot be told.
    pub fn disk(&self, seq: u64) -> io::Result<Option<String>> {
        for entry in fs::read_dir(self.sys.join("block"))? {
            let entry = entry?;
            let has: u64 = match fs::read_to_string(entry.path().join("diskseq")) {
                Ok(text) => text.trim().parse().map_err(|_| ErrorKind::InvalidData)?,
                // It has just gone.
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            if has == seq {
                return Ok(Some(entry.file_name().into_string().map_err(|_| ErrorKind::InvalidData)?));
            }
        }
        Ok(None)
    }

    /// The numbers of a device, such as 8:17.
    fn numbers(&self, path: &str) -> Option<String> {
        Some(fs::read_to_string(self.sys.join("block").join(path).join("dev")).ok()?.trim().to_owned())
    }

    /// The name and the numbers of a partition. 0: the whole disk, which has none.
    fn part(&self, disk: &str, partition: u32) -> Option<(String, String)> {
        if partition == 0 {
            return Some((disk.to_owned(), self.numbers(disk)?));
        }
        let of = self.sys.join("block").join(disk);
        let is_it = |name: &String| fs::read_to_string(of.join(name).join("partition")).is_ok_and(|n| n.trim() == partition.to_string());
        let name = fs::read_dir(&of).ok()?.filter_map(|e| e.ok()?.file_name().into_string().ok()).find(is_it)?;
        let numbers = self.numbers(&format!("{disk}/{name}"))?;
        Some((name, numbers))
    }

    /// udev's record, which root alone writes. Its rule gives this mark to every external disk
    /// but the one that the system runs from (os/elements/rouge/disks-rights.bst).
    fn is_external(&self, disk: &str) -> bool {
        let record = self.numbers(disk).and_then(|n| fs::read_to_string(self.udev.join(format!("b{n}"))).ok());
        record.is_some_and(|text| text.lines().any(|line| line == "E:ROUGE_EXTERNAL=1"))
    }

    /// Every mount of the volume that is some person's. A card's reader keeps its name and its
    /// numbers, and what was open of the card before can be there still: the folder says of
    /// which disk it is.
    fn open(&self, name: &str, numbers: &str, start: &str) -> Result<Vec<Open>, No> {
        let media = format!("{}/", self.media.display());
        let is_it = |m: &Mounted| match m.kind.as_str() {
            // Its mounts have numbers of their own.
            "btrfs" => m.source.strip_prefix("/dev/") == Some(name),
            _ => m.numbers == numbers && m.root == "/",
        };
        let mut open = Vec::new();
        for m in self.mounts().map_err(|_| No::Closed)?.into_iter().filter(is_it) {
            let Some((person, volume)) = m.folder.strip_prefix(&media).and_then(|f| f.split_once('/')) else { continue };
            if is_name(person) && is_name(volume) && volume.starts_with(start) {
                let owners = owners(&m.kind, &m.options).ok_or(No::Kind)?;
                open.push(Open { id: m.id, person: person.to_owned(), folder: volume.to_owned(), owners });
            }
        }
        Ok(open)
    }

    /// Everything that has to be so before a view is made: who has it open, and for whom it is.
    pub fn look(&self, people: &impl People, ask: &Ask) -> Result<(Vec<Open>, Person), No> {
        // (Then it asks for the end of this one, and that waits for the lock: `take_away`.)
        if !people.is_waiting() {
            return Err(No::Left);
        }
        let person = people.person(ask.person).ok_or(No::Person)?;
        if people.at_screen() != Some(person.uid) {
            return Err(No::Behind);
        }
        let disk = self.disk(ask.disk).ok().flatten().ok_or(No::Disk)?;
        if !self.is_external(&disk) {
            return Err(No::Inside);
        }
        let (name, numbers) = self.part(&disk, ask.partition).ok_or(No::Disk)?;
        let open = self.open(&name, &numbers, &ask.volume(&self.boot))?;
        if open.iter().any(|o| o.person == person.name) {
            return Err(No::Open);
        }
        if open.is_empty() { Err(No::Closed) } else { Ok((open, person)) }
    }

    /// Whether the disk with this number and the device of this mount are in the system no
    /// more, both. So nothing can be written to it any more, by nobody. False also where it
    /// cannot be told: a card's reader stays, and the next card may be the same one.
    pub fn is_gone(&self, seq: u64, of: &Mounted) -> bool {
        let is_not = |path: PathBuf| fs::symlink_metadata(path).is_err_and(|e| e.kind() == ErrorKind::NotFound);
        let device = match of.kind.as_str() {
            "btrfs" => of.source.strip_prefix("/dev/").filter(|n| is_name(n)).map(|n| self.sys.join("class/block").join(n)),
            _ => Some(self.sys.join("dev/block").join(&of.numbers)),
        };
        // (The folder is there, or nothing below it would say anything.)
        let can_be_told = self.sys.join("dev/block").is_dir() && self.sys.join("class/block").is_dir();
        can_be_told && self.disk(seq).is_ok_and(|disk| disk.is_none()) && device.is_some_and(is_not)
    }
}
