// SPDX-License-Identifier: GPL-3.0-only
//! What the program looks at before it does anything: the kernel's files, and udev's record.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, ErrorKind, Read};
use std::path::PathBuf;

use crate::ask::{Ask, No};
use crate::people::{People, Person, is_name};

/// More than any line of a volume's mount: its longest part is what a Btrfs shows of itself, a path
/// of 4 KB at most, with four letters for one.
const LONGEST: u64 = 64 * 1024;

/// The tests have some of their own.
pub struct Places {
    pub sys: PathBuf,
    pub udev: PathBuf,
    pub mounts: PathBuf,
    /// A folder for each person, and in it one for each volume.
    pub media: PathBuf,
    /// Nobody but root can open it. A file for each volume that a call was about: one call at a time
    /// does something with that.
    pub locks: PathBuf,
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
    /// The kind of file system.
    pub kind: String,
    /// What holds in this mount, such as `ro`. A view of it takes that over.
    pub how: String,
}

/// One line of the kernel's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mounted {
    pub id: u64,
    pub numbers: String,
    /// What of the file system: all of it is `/`.
    pub root: String,
    pub folder: String,
    pub how: String,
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
        how: text(&mount, 5)?,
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
            locks: "/run/rouge-disk-views".into(),
            boot: boot.to_owned(),
        })
    }

    /// Whoever has this has the volume to itself.
    pub fn lock(&self, ask: &Ask) -> PathBuf {
        self.locks.join(format!("{}-p{}", ask.disk, ask.partition))
    }

    /// The mounts below the folder for media, the oldest first, each as it is read. A person's own
    /// programs can have any number of lines in the list (FUSE), below that folder too, of any
    /// length, and in a line anything but text. So no more than one is held at a time, and one that
    /// is too long for a volume's is passed over.
    ///
    /// (The list can change meanwhile. The kernel goes on behind the last mount that it told of, by
    /// its number, and leaves out none that is there all the time.)
    pub fn mounts(&self) -> io::Result<impl Iterator<Item = io::Result<Mounted>>> {
        let media = format!("{}/", self.media.display());
        let (mut list, mut line) = (BufReader::new(File::open(&self.mounts)?), Vec::new());
        let mut next = move || {
            loop {
                line.clear();
                if list.by_ref().take(LONGEST).read_until(b'\n', &mut line)? == 0 {
                    return Ok(None);
                }
                if line.len() as u64 == LONGEST && !line.ends_with(b"\n") {
                    list.skip_until(b'\n')?;
                    continue;
                }
                let folder = line.split(|b| *b == b' ').nth(4).ok_or(ErrorKind::InvalidData)?;
                if folder.starts_with(media.as_bytes()) {
                    return Ok(Some(mounted(String::from_utf8_lossy(&line).trim_end()).ok_or(ErrorKind::InvalidData)?));
                }
            }
        };
        Ok(std::iter::from_fn(move || next().transpose()))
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
        let mut open = Vec::new();
        for m in self.mounts().map_err(|_| No::NotKnown)? {
            let m = m.map_err(|_| No::NotKnown)?;
            let is_it = match m.kind.as_str() {
                // Its mounts have numbers of their own. And what of it a mount shows can be a part: the
                // disk can say that (another Linux keeps its files in `/@`). Then a view shows the same.
                "btrfs" => m.source.strip_prefix("/dev/") == Some(name),
                _ => m.numbers == numbers && m.root == "/",
            };
            let Some((person, volume)) = m.folder.strip_prefix(&media).and_then(|f| f.split_once('/')) else { continue };
            if is_it && is_name(person) && is_name(volume) && volume.starts_with(start) {
                let owners = owners(&m.kind, &m.options).ok_or(No::Kind)?;
                open.push(Open { id: m.id, person: person.to_owned(), folder: volume.to_owned(), owners, kind: m.kind, how: m.how });
            }
        }
        Ok(open)
    }

    /// Who has the volume open for writing, if it is one whose writing is kept short: an external
    /// one, FAT or exFAT. (Read-only everywhere: `Closed`, nobody has it open to write.) Nothing of anybody's is asked for, so who is at the screen does not matter.
    pub fn kept_written(&self, ask: &Ask) -> Result<Vec<Open>, No> {
        let disk = self.disk(ask.disk).map_err(|_| No::NotKnown)?.ok_or(No::Disk)?;
        if !self.is_external(&disk) {
            return Err(No::Inside);
        }
        let (name, numbers) = self.part(&disk, ask.partition).ok_or(No::Disk)?;
        let open = self.open(&name, &numbers, &ask.volume(&self.boot))?;
        if open.iter().any(|o| !matches!(o.kind.as_str(), "vfat" | "exfat")) {
            return Err(No::Kind);
        }
        let is_written_to = |o: &Open| o.how.split(',').any(|h| h == "rw");
        let open: Vec<Open> = open.into_iter().filter(is_written_to).collect();
        if open.is_empty() { Err(No::Closed) } else { Ok(open) }
    }

    /// Everything that has to be so before a view is made: who has it open, and for whom it is.
    pub fn look(&self, people: &impl People, (ask, person): (&Ask, u32)) -> Result<(Vec<Open>, Person), No> {
        // (Then it asks for the end of this one, and either of the two waits for the other.)
        if !people.is_waiting() {
            return Err(No::Left);
        }
        let person = people.person(person).ok_or(No::Person)?;
        if people.at_screen() != Some(person.uid) {
            return Err(No::Behind);
        }
        let disk = self.disk(ask.disk).map_err(|_| No::NotKnown)?.ok_or(No::Disk)?;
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
    /// cannot be told, and for a card that was taken out of a reader that stays: the disk has a new
    /// number then, but the kernel keeps the device of a volume for as long as it is mounted.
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
