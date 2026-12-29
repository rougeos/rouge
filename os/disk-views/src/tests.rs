// SPDX-License-Identifier: GPL-3.0-only
//! Those marked "ignored" need root, loop devices and the tools that make file systems:
//!
//!     sudo unshare -m --propagation private env TMPDIR=/var/tmp <this program> --ignored --test-threads=1

use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::CString;
use std::fs;
use std::io::{BufWriter, ErrorKind, Write};
use std::net::Shutdown;
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use crate::ask::{Answer, Ask, No, What};
use crate::look::{Open, Owners, Places};
use crate::people::{People, Person, Real, is_name};
use crate::sys;
use crate::views::{self, Step};

const ANN: u32 = 1001;
const BOB: u32 = 1002;
const EVE: u32 = 1003;
const BOOT: &str = "0123abcd";
/// The folders of a first person, below the one for all, as udisks names them.
const FIRST: &str = "ann/0123abcd-41-p1-417";
const BOBS: &str = "bob/0123abcd-41-p1-418";
const STEPS: [Step; 6] = [Step::Looked, Step::Locked, Step::Cloned, Step::Folder, Step::LookedAgain, Step::Put];

struct Three {
    at_screen: Cell<Option<u32>>,
    is_waiting: Cell<bool>,
    /// Bob's account is there.
    has_bob: Cell<bool>,
}

impl People for Three {
    fn person(&self, uid: u32) -> Option<Person> {
        let name = [(ANN, "ann"), (BOB, "bob"), (EVE, "eve")].into_iter().find(|(u, _)| *u == uid && (uid != BOB || self.has_bob.get()))?.1;
        Some(Person { name: name.into(), uid, gid: uid })
    }

    fn number(&self, name: &str) -> Option<u32> {
        [(ANN, "ann"), (BOB, "bob"), (EVE, "eve")].into_iter().find(|(_, n)| *n == name).map(|(uid, _)| uid)
    }

    fn at_screen(&self) -> Option<u32> {
        self.at_screen.get()
    }

    fn is_waiting(&self) -> bool {
        self.is_waiting.get()
    }
}

fn at_screen(uid: u32) -> Three {
    Three { at_screen: Cell::new(Some(uid)), is_waiting: Cell::new(true), has_bob: Cell::new(true) }
}

/// (For whom a view is made is said beside it.)
fn ask(number: u64) -> Ask {
    Ask { what: What::TakeAway, disk: 41, partition: 1, number }
}

/// A computer of files: one external disk with one partition, 8:17, as number 41.
struct Fake {
    dir: PathBuf,
}

impl Drop for Fake {
    fn drop(&mut self) {
        // What the tests of root have mounted below it.
        let list = fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
        let own: Vec<&str> = list.lines().filter_map(|l| l.split(' ').nth(4)).filter(|f| f.starts_with(self.dir.to_str().unwrap())).collect();
        for folder in own.iter().rev() {
            let _ = Command::new("umount").args(["-l", folder]).status();
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}

impl Fake {
    fn new(name: &str) -> Fake {
        let dir = std::env::temp_dir().join(format!("disk-views-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let fake = Fake { dir };
        for folder in ["media", "locks", "udev", "sys/block", "sys/dev/block", "sys/class/block"] {
            fs::create_dir_all(fake.dir.join(folder)).unwrap();
        }
        fake.disk("sdb", 41, "8:16", &[("sdb1", 1, "8:17")]);
        fake.write("udev/b8:16", "I:123\nE:ID_BUS=usb\nE:ROUGE_EXTERNAL=1\nG:systemd\n");
        fake.write("mounts", &line("8:17", "/", &fake.folder(FIRST), "vfat /dev/sdb1 rw,uid=1001,gid=1001,fmask=0177"));
        fake
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.dir.join(file), text).unwrap();
    }

    fn disk(&self, name: &str, seq: u64, numbers: &str, parts: &[(&str, u32, &str)]) {
        let of = format!("sys/block/{name}");
        fs::create_dir_all(self.dir.join(&of)).unwrap();
        self.write(&format!("{of}/diskseq"), &format!("{seq}\n"));
        self.write(&format!("{of}/dev"), &format!("{numbers}\n"));
        self.device(name, numbers);
        for (part, number, numbers) in parts {
            fs::create_dir_all(self.dir.join(format!("{of}/{part}"))).unwrap();
            self.write(&format!("{of}/{part}/partition"), &format!("{number}\n"));
            self.write(&format!("{of}/{part}/dev"), &format!("{numbers}\n"));
            self.device(part, numbers);
        }
    }

    fn device(&self, name: &str, numbers: &str) {
        for link in [format!("sys/dev/block/{numbers}"), format!("sys/class/block/{name}")] {
            let link = self.dir.join(link);
            let _ = fs::remove_file(&link);
            std::os::unix::fs::symlink("../../nowhere", link).unwrap();
        }
    }

    fn removes(&self, path: &str) {
        let path = self.dir.join(path);
        if path.is_dir() && !path.is_symlink() { fs::remove_dir_all(path).unwrap() } else { fs::remove_file(path).unwrap() }
    }

    /// The disk is pulled out: its number goes, and the device.
    fn pulled(&self, disk: &str, part: &str, numbers: &str) {
        for path in [format!("sys/block/{disk}"), format!("sys/dev/block/{numbers}"), format!("sys/class/block/{part}")] {
            self.removes(&path);
        }
    }

    fn folder(&self, of: &str) -> String {
        format!("{}/media/{of}", self.dir.display())
    }

    fn places(&self) -> Places {
        let at = |p: &str| self.dir.join(p);
        Places { sys: at("sys"), udev: at("udev"), mounts: at("mounts"), media: at("media"), locks: at("locks"), boot: BOOT.into() }
    }

    /// Before a view for this person.
    fn look(&self, people: &Three, uid: u32) -> Result<Vec<Open>, No> {
        self.places().look(people, (&ask(7), uid)).map(|(open, person)| {
            assert_eq!(person.uid, uid);
            open
        })
    }
}

fn line(numbers: &str, root: &str, folder: &str, of: &str) -> String {
    format!("22 1 0:21 / / rw shared:1 - tmpfs tmpfs rw\n512 22 {numbers} {root} {folder} rw,nosuid shared:301 master:2 - {of}\n")
}

#[test]
fn what_can_be_asked() {
    let make = Ask { what: What::Make { person: BOB }, ..ask(7) };
    for (line, is) in [("make 41 1 1002 7", make), ("take-away 41 1 7", ask(7))] {
        assert_eq!((Ask::read(format!("{line}\n").as_bytes()), is.to_string().as_str()), (Some(is), line));
    }
    let whole = Ask::read(b"make 41 0 1002 18446744073709551615\n").unwrap();
    assert_eq!(whole.folder(BOOT), "0123abcd-41-p0-v18446744073709551615");
    for wrong in [
        "", "\n", "make", "make 41 1 1002 7", "make 41 1 1002 7\n\n", "make 41 1 1002\n", "make 41 1 1002 7 8\n", "make  41 1 1002 7\n", " make 41 1 1002 7\n",
        "Make 41 1 1002 7\n", "open 41 1 1002 7\n", "make +41 1 1002 7\n", "make 041 1 1002 7\n", "make -1 1 1002 7\n", "make 41 1 1002 ../x\n", "make 41 1 1002 0x7\n",
        "make 41 1 1002 18446744073709551616\n", "make 41 4294967296 1002 7\n", "make 41 1 1002 7\r\n", "make 41 1 7\n", "take-away 41 1 1002 7\n", "take-away 41 1\n", "make 41 1 1002 \u{0667}\n",
    ] {
        assert_eq!(Ask::read(wrong.as_bytes()), None, "{wrong:?}");
    }
    assert_eq!(Ask::read(b"make 41 1 1002 \xff\n"), None);
    let written = Ask { what: What::WriteOut, number: 0, ..ask(7) };
    assert_eq!((Ask::read(b"write-out 41 1\n"), written.to_string().as_str()), (Some(written), "write-out 41 1"));
    for wrong in ["write-out 41\n", "write-out 41 1 7\n", "write-out 41 01\n", "write-out 41 1"] {
        assert_eq!(Ask::read(wrong.as_bytes()), None, "{wrong:?}");
    }
}

#[test]
fn who_is_a_person() {
    let input = std::io::stdin();
    let real = Real { call: input.as_fd() };
    for uid in [0, 1, 999, 60001, 65534, u32::MAX] {
        assert_eq!(real.person(uid), None, "{uid}");
    }
    for name in ["", ".", "..", ".x", "-x", "a/b", "a b", "a\\040b", "é", "a\n", &"a".repeat(65)] {
        assert!(!is_name(name), "{name:?}");
    }
    assert!(["ann", "ann.lee", "a_b-c", "0123abcd-41-p1-9"].into_iter().all(is_name));
}

/// It has said all that it has to say long before the answer.
#[test]
fn whoever_asked_is_there() {
    let (call, asks) = UnixStream::pair().unwrap();
    assert!(sys::is_there(call.as_fd()));
    asks.shutdown(Shutdown::Write).unwrap();
    assert!(sys::is_there(call.as_fd()));
    drop(asks);
    assert!(!sys::is_there(call.as_fd()));
}

#[test]
fn everything_is_as_it_has_to_be() {
    let fake = Fake::new("look");
    let first = Open { id: 512, person: "ann".into(), folder: "0123abcd-41-p1-417".into(), kind: "vfat".into(), owners: Owners::One { uid: ANN, gid: ANN }, how: "rw,nosuid".into() };
    assert_eq!(fake.look(&at_screen(BOB), BOB), Ok(vec![first]));
}

/// Each thing that the program looks at, once with that one thing wrong.
#[test]
fn one_thing_is_not_as_it_has_to_be() {
    type Wrong = fn(&Fake);
    fn is_mounted(f: &Fake, numbers: &str, root: &str, folder: &str, of: &str) {
        f.write("mounts", &line(numbers, root, &f.folder(folder), of));
    }
    const FAT: &str = "vfat /dev/sdb1 rw,uid=1001,gid=1001";
    let cases: &[(&str, No, Wrong)] = &[
        ("no disk has the number", No::Disk, |f| f.disk("sdb", 42, "8:16", &[])),
        ("a number that begins the same", No::Disk, |f| f.disk("sdb", 410, "8:16", &[])),
        ("a number that cannot be read", No::NotKnown, |f| f.write("sys/block/sdb/diskseq", "?")),
        ("no such partition", No::Disk, |f| f.write("sys/block/sdb/sdb1/partition", "11\n")),
        ("no record of it", No::Inside, |f| f.removes("udev/b8:16")),
        ("a record without the mark", No::Inside, |f| f.write("udev/b8:16", "E:ID_BUS=usb\n")),
        ("a mark that says no", No::Inside, |f| f.write("udev/b8:16", "E:ROUGE_EXTERNAL=0\n")),
        ("a mark that only begins so", No::Inside, |f| f.write("udev/b8:16", "E:ROUGE_EXTERNAL=10\n")),
        ("a mark in a label", No::Inside, |f| f.write("udev/b8:16", "E:ID_FS_LABEL=E:ROUGE_EXTERNAL=1\n")),
        ("the partition's record alone", No::Inside, |f| {
            f.removes("udev/b8:16");
            f.write("udev/b8:17", "E:ROUGE_EXTERNAL=1\n");
        }),
        ("nothing is mounted", No::Closed, |f| f.write("mounts", "")),
        ("another volume is", No::Closed, |f| is_mounted(f, "8:18", "/", FIRST, FAT)),
        ("elsewhere", No::Closed, |f| f.write("mounts", &line("8:17", "/", &format!("/mnt/{FIRST}"), FAT))),
        ("not in a person's folder", No::Closed, |f| is_mounted(f, "8:17", "/", "first", FAT)),
        ("deeper in it", No::Closed, |f| is_mounted(f, "8:17", "/", &format!("{FIRST}/more"), FAT)),
        ("a folder of it only", No::Closed, |f| is_mounted(f, "8:17", "/photos", FIRST, FAT)),
        ("a name with a blank", No::Closed, |f| is_mounted(f, "8:17", "/", "ann/0123abcd-41-p1-my\\040disk", FAT)),
        // The reader keeps its numbers.
        ("the card before", No::Closed, |f| is_mounted(f, "8:17", "/", "ann/0123abcd-40-p1-417", FAT)),
        ("a card whose number begins the same", No::Closed, |f| is_mounted(f, "8:17", "/", "ann/0123abcd-410-p1-417", FAT)),
        ("another partition by its name", No::Closed, |f| is_mounted(f, "8:17", "/", "ann/0123abcd-41-p11-417", FAT)),
        ("another start of the computer", No::Closed, |f| is_mounted(f, "8:17", "/", "ann/0123abce-41-p1-417", FAT)),
        ("a name that says nothing", No::Closed, |f| is_mounted(f, "8:17", "/", "ann/HOLIDAY", FAT)),
        ("a list that cannot be read", No::NotKnown, |f| f.write("mounts", "512 22 8:17\n")),
        ("no list", No::NotKnown, |f| f.removes("mounts")),
        ("a disc", No::Kind, |f| is_mounted(f, "8:17", "/", FIRST, "iso9660 /dev/sdb1 ro,uid=1001,gid=1001")),
        ("a kind that was not tried", No::Kind, |f| is_mounted(f, "8:17", "/", FIRST, "xfs /dev/sdb1 rw")),
        ("a program's own file system", No::Kind, |f| is_mounted(f, "8:17", "/", FIRST, "fuseblk /dev/sdb1 rw,user_id=0")),
        ("no owner is said", No::Kind, |f| is_mounted(f, "8:17", "/", FIRST, "vfat /dev/sdb1 rw,gid=1001")),
        ("no group is said", No::Kind, |f| is_mounted(f, "8:17", "/", FIRST, "vfat /dev/sdb1 rw,uid=1001,fsgid=1")),
        ("that person has it open", No::Open, |f| is_mounted(f, "8:17", "/", BOBS, FAT)),
    ];
    for (what, no, wrong) in cases {
        let fake = Fake::new("wrong");
        wrong(&fake);
        assert_eq!(fake.look(&at_screen(BOB), BOB), Err(*no), "{what}");
    }
    let fake = Fake::new("who");
    assert_eq!(fake.look(&at_screen(ANN), BOB), Err(No::Behind));
    let nobody = at_screen(BOB);
    nobody.at_screen.set(None);
    assert_eq!(fake.look(&nobody, BOB), Err(No::Behind));
    assert_eq!(fake.look(&at_screen(7), 7), Err(No::Person));
}

/// Without partitions, the volume is the whole disk.
#[test]
fn a_disk_without_partitions() {
    let fake = Fake::new("whole");
    fake.write("mounts", &line("8:16", "/", &fake.folder("ann/0123abcd-41-p0-417"), "exfat /dev/sdb rw,uid=1001,gid=1001"));
    let look = |partition| fake.places().look(&at_screen(BOB), (&Ask { partition, ..ask(7) }, BOB)).map(|(open, _)| open.len());
    assert_eq!((look(0), look(1)), (Ok(1), Err(No::Closed)));
}

/// What others have in the list does not matter, whatever it is.
#[test]
fn a_list_with_more_in_it() {
    let fake = Fake::new("list");
    let first = line("8:17", "/", &fake.folder(FIRST), "vfat /dev/sdb1 rw,uid=1001,gid=1001").into_bytes();
    let of = |folder: &str| [format!("600 512 0:70 / {folder} rw - fuse.x ").as_bytes(), b"\xff\xfe rw,user_id=1001\n"].concat();
    // Elsewhere, over the volume, and in it.
    let others = [of("/home/ann/\\303"), of(&fake.folder(FIRST)), of(&"/x".repeat(40_000)), of(&fake.folder(&format!("{FIRST}/dir")))].concat();
    for list in [[&first[..], &others].concat(), [&others[..], &first].concat()] {
        fs::write(fake.dir.join("mounts"), list).unwrap();
        assert_eq!(fake.look(&at_screen(BOB), BOB).map(|open| open.iter().map(|o| o.id).collect::<Vec<_>>()), Ok(vec![512]));
    }
}

/// By how much more memory this process had at a time than before, in KiB.
fn memory(what: impl FnOnce()) -> u64 {
    // From here on, the most is what it is now.
    fs::write("/proc/self/clear_refs", "5").unwrap();
    let most = || fs::read_to_string("/proc/self/status").unwrap().lines().find_map(|l| l.strip_prefix("VmHWM:")?.strip_suffix("kB")?.trim().parse::<u64>().ok()).unwrap();
    let before = most();
    what();
    most() - before
}

/// A thousand lines of 16 KB for the view's own folder, which is what one person can have there, and
/// one line of 20 MB.
#[test]
#[ignore = "alone in its process"]
fn no_more_than_a_line_is_held() {
    let fake = Fake::new("long");
    let bobs = fake.folder(&format!("bob/{BOOT}-41-p1-v7"));
    let ours = [FIRST, &format!("bob/{BOOT}-41-p1-v7")].map(|f| line("8:17", "/", &fake.folder(f), "vfat /dev/sdb1 rw,uid=1001,gid=1001"));
    // Written in small pieces: this process keeps what it has let go, and would use that again.
    let mut list = BufWriter::new(fs::File::create(fake.dir.join("mounts")).unwrap());
    let its = |list: &mut BufWriter<fs::File>, folder: &str, bytes: usize| {
        write!(list, "600 512 0:70 / {folder} rw - fuse.x ").unwrap();
        (0..bytes / 4).for_each(|_| list.write_all(br"\040").unwrap());
        list.write_all(b" rw\n").unwrap();
    };
    its(&mut list, "/home/ann/x", 20 << 20);
    list.write_all(ours.concat().as_bytes()).unwrap();
    (0..1000).for_each(|_| its(&mut list, &bobs, 16384));
    list.into_inner().unwrap();
    let used = memory(|| {
        // (It is on the list, and not in its folder.)
        assert_eq!(views::take_away(&fake.places(), &ask(7), &mut |_| {}), Answer::Busy);
        assert_eq!(fake.look(&at_screen(EVE), EVE).map(|open| open.len()), Ok(2));
    });
    assert!(used < 1024, "{used} KiB");
    // And a thousand of them would be seen.
    let all = memory(|| drop((0..1000).map(|_| vec![1u8; 16384]).collect::<Vec<_>>()));
    assert!(all > 8192, "{all} KiB");
}

/// By the system's own list of accounts, here with three more in it.
#[test]
#[ignore = "root"]
fn an_account_of_this_computer() {
    let fake = Fake::new("accounts");
    let more = "ann.lee:x:4321:4322::/:/bin/sh\n.x:x:4323:4323::/:/bin/sh\nlow:x:999:999::/:/bin/sh\n";
    fake.write("passwd", &(fs::read_to_string("/etc/passwd").unwrap() + more));
    sh(&format!("mount --bind {}/passwd /etc/passwd", fake.dir.display()));
    let input = std::io::stdin();
    let people = [4321, 4323, 999, 4999].map(|uid| Real { call: input.as_fd() }.person(uid));
    sh("umount /etc/passwd");
    assert_eq!(people, [Some(Person { name: "ann.lee".into(), uid: 4321, gid: 4322 }), None, None, None]);
}

/// Its mounts have numbers of their own, and the name of the device counts.
#[test]
fn a_btrfs_volume_is_found_by_its_device() {
    let fake = Fake::new("btrfs");
    let look_in = |root: &str, folder: &str, source: &str| {
        fake.write("mounts", &line("0:61", root, &fake.folder(folder), &format!("btrfs {source} rw,subvolid=5")));
        fake.look(&at_screen(BOB), BOB).map(|open| open[0].owners)
    };
    let look_at = |folder: &str, source: &str| look_in("/", folder, source);
    let look = |source| look_at(FIRST, source);
    // The disk says itself which part of it is shown.
    assert_eq!(look_in("/@", FIRST, "/dev/sdb1"), Ok(Owners::Disk));
    assert_eq!(look("/dev/sdb1"), Ok(Owners::Disk));
    assert_eq!(look_at("ann/0123abcd-40-p1-417", "/dev/sdb1"), Err(No::Closed));
    assert_eq!(look("/dev/sdb11"), Err(No::Closed));
    assert_eq!(look("/dev/sdb"), Err(No::Closed));
    assert_eq!(look("sdb1"), Err(No::Closed));
}

/// Both have to be gone, and it has to be possible to tell.
#[test]
fn a_disk_is_gone() {
    let gone = |what: fn(&Fake)| {
        let fake = Fake::new("gone");
        let of = fake.places().mounts().unwrap().last().unwrap().unwrap();
        what(&fake);
        fake.places().is_gone(41, &of)
    };
    assert!(gone(|f| f.pulled("sdb", "sdb1", "8:17")));
    assert!(!gone(|_| {}));
    // A card is out, or another one is in the reader: as the kernel has it for as long as the first
    // one is mounted (seen on 7.4).
    assert!(!gone(|f| f.disk("sdb", 42, "8:16", &[])));
    assert!(!gone(|f| f.removes("sys/dev/block/8:17")));
    assert!(!gone(|f| f.removes("sys")));
    assert!(!gone(|f| f.removes("sys/block")));
    assert!(!gone(|f| (f.pulled("sdb", "sdb1", "8:17"), f.removes("sys/dev")).1));
    assert!(!gone(|f| (f.pulled("sdb", "sdb1", "8:17"), f.disk("sdc", 7, "8:32", &[]), f.write("sys/block/sdc/diskseq", "?")).2));
    // The numbers of a Btrfs mount are no device's: its name counts.
    let gone = |source: &str, what: fn(&Fake)| {
        let fake = Fake::new("gone");
        fake.write("mounts", &line("0:61", "/", &fake.folder(FIRST), &format!("btrfs {source} rw")));
        let of = fake.places().mounts().unwrap().last().unwrap().unwrap();
        what(&fake);
        fake.places().is_gone(41, &of)
    };
    assert!(gone("/dev/sdb1", |f| f.pulled("sdb", "sdb1", "8:17")));
    assert!(!gone("/dev/sdb1", |f| (f.pulled("sdb", "sdb1", "8:17"), f.device("sdb1", "8:33")).1));
    assert!(!gone("/dev/../sdb1", |f| f.pulled("sdb", "sdb1", "8:17")));
}

// ---- As root, on real file systems ----

fn sh(line: &str) -> String {
    let o = Command::new("sh").args(["-ec", line]).output().unwrap();
    assert!(o.status.success(), "{line}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

const DENIED: &str = "Permission denied";
const READ_ONLY: &str = "Read-only file system";

/// As this person, with no group but their own. An error is the kernel's word for why not, which
/// is what the last line that was said ends with.
fn by(uid: u32, line: &str) -> Result<String, String> {
    let id = uid.to_string();
    let o = Command::new("setpriv").args(["--reuid", &id, "--regid", &id, "--clear-groups", "sh", "-ec", line]).env("LC_ALL", "C").output().unwrap();
    let text = |of: &[u8]| String::from_utf8_lossy(of).trim().to_owned();
    let why = |said: String| said.rsplit(": ").next().unwrap_or_default().to_owned();
    if o.status.success() { Ok(text(&o.stdout)) } else { Err(why(text(&o.stderr))) }
}

/// A volume that Ann has open, as udisks opens it.
struct Real1 {
    fake: Fake,
    device: String,
    numbers: String,
}

impl Drop for Real1 {
    fn drop(&mut self) {
        // It goes with its last mount.
        let _ = Command::new("losetup").args(["-d", &format!("/dev/{}", self.device)]).status();
    }
}

impl Real1 {
    fn new(name: &str, kind: &str) -> Real1 {
        let fake = Fake::new(name);
        sh(&format!("chmod 755 {0} {0}/media; chmod 700 {0}/locks", fake.dir.display()));
        let (image, first) = (fake.dir.join("img"), fake.folder(FIRST));
        let image = image.display();
        let (make, options) = match kind {
            "vfat" => ("mkfs.vfat", ",uid=1001,gid=1001,fmask=0177,dmask=0077,utf8"),
            "exfat" => ("mkfs.exfat", ",uid=1001,gid=1001,fmask=0177,dmask=0077"),
            "ntfs3" => ("mkntfs -q -F -Q", ",uid=1001,gid=1001,fmask=0177,dmask=0077,iocharset=utf8"),
            "ext4" => ("mkfs.ext4 -q", ""),
            "btrfs" => ("mkfs.btrfs -q", ""),
            _ => panic!(),
        };
        let device = sh(&format!("truncate -s 200M {image}; {make} {image} >&2; mkdir -p {first}; losetup -f --show {image}"));
        // As another Linux has it: only a part of the disk is shown, because the disk says so.
        if kind == "btrfs" {
            sh(&format!("mount {device} {first}; btrfs -q subvolume create {first}/@; btrfs subvolume set-default {first}/@; umount {first}"));
        }
        // (Without `nosuid` and the like, which a view has all the same.)
        sh(&format!("mount -t {kind} -o rw{options} {device} {first}"));
        if options.is_empty() {
            sh(&format!("chmod 777 {first}"));
        }
        // As udisks does it. (The top folder of an NTFS volume is open to all, whatever `dmask` says.)
        let anns = sys::top(&fake.dir.join("media/ann")).unwrap();
        sys::let_in(anns.as_fd(), ANN).unwrap();
        let name = device.strip_prefix("/dev/").unwrap().to_owned();
        let numbers = sh(&format!("cat /sys/block/{name}/dev"));
        fake.removes("sys/block/sdb");
        fake.disk("sdb", 41, "8:16", &[(&name, 1, &numbers)]);
        Real1 { fake, device: name, numbers }
    }

    fn places(&self) -> Places {
        Places { mounts: "/proc/self/mountinfo".into(), ..self.fake.places() }
    }

    fn make(&self, uid: u32, number: u64) -> Answer {
        views::make(&self.places(), &at_screen(uid), (&ask(number), uid), &mut |_| {})
    }

    fn take_away(&self, number: u64) -> Answer {
        views::take_away(&self.places(), &ask(number), &mut |_| {})
    }

    fn view(&self, name: &str, number: u64) -> String {
        self.fake.folder(&format!("{name}/{BOOT}-41-p1-v{number}"))
    }

    /// The folders of people in which it is mounted.
    fn mounted(&self) -> Vec<String> {
        let media = self.fake.folder("");
        self.places().mounts().unwrap().filter_map(|m| m.unwrap().folder.strip_prefix(&media).map(str::to_owned)).collect()
    }

    /// What a person's folder has in it, mounted or not. None: that person has no folder.
    fn folders(&self, name: &str) -> Option<Vec<String>> {
        match fs::read_dir(self.fake.folder(name)) {
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            list => Some(list.unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()),
        }
    }

    /// Goes on once another thread waits for the volume, by the kernel's list of locks, and has not
    /// come to its end.
    fn waits(&self, ended: &Receiver<Answer>, what: &str) {
        let file = format!(":{}", fs::metadata(self.places().lock(&ask(7))).unwrap().ino());
        let (process, began) = (std::process::id().to_string(), Instant::now());
        // `3: -> FLOCK  ADVISORY  WRITE 4711 00:25:3153 0 EOF`: the arrow is for one that waits.
        let is_it = |line: &str| matches!(line.split_whitespace().collect::<Vec<_>>()[..], [_, "->", "FLOCK", _, _, of, at, ..] if of == process && at.ends_with(&file));
        while !fs::read_to_string("/proc/locks").unwrap().lines().any(is_it) {
            assert!(ended.try_recv().is_err(), "{what}: it did not wait");
            assert!(began.elapsed() < Duration::from_secs(10), "{what}: nobody waits");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(ended.try_recv().is_err(), "{what}: it did not wait");
    }

    /// Nothing but Ann's is left, and nothing holds the volume that is on no list.
    fn is_anns_alone(&self, what: &str) {
        assert_eq!(self.mounted(), [FIRST], "{what}");
        sh(&format!("umount {}", self.fake.folder(FIRST)));
        use std::os::unix::fs::OpenOptionsExt;
        let alone = fs::OpenOptions::new().read(true).custom_flags(libc::O_EXCL).open(format!("/dev/{}", self.device));
        assert!(alone.is_ok(), "{what}: {alone:?}");
    }
}

#[test]
#[ignore = "root"]
fn a_view_and_its_end() {
    for kind in ["vfat", "exfat", "ntfs3", "ext4", "btrfs"] {
        let real = Real1::new("view", kind);
        let (first, view) = (real.fake.folder(FIRST), real.view("bob", 7));
        by(ANN, &format!("echo of ann > {first}/a.txt; chmod 644 {first}/a.txt || true")).unwrap();
        assert_eq!(real.make(BOB, 7), Answer::Done, "{kind}");
        assert_eq!(real.mounted(), [FIRST.to_owned(), format!("bob/{BOOT}-41-p1-v7")], "{kind}");
        for option in ["nosuid", "nodev", "noexec"] {
            assert!(sh(&format!("findmnt -no VFS-OPTIONS {view}")).split(',').any(|o| o == option), "{kind}: {option}");
        }
        // Each in their own folder alone.
        assert_eq!(by(BOB, &format!("cat {view}/a.txt")), Ok("of ann".into()), "{kind}");
        assert_eq!(by(EVE, &format!("ls {view}")), Err(DENIED.into()), "{kind}");
        assert_eq!(by(BOB, &format!("mkdir {}", real.fake.folder("bob/x"))), Err(DENIED.into()), "{kind}");
        by(BOB, &format!("echo of bob > {view}/b.txt; mkdir {view}/dir")).unwrap();
        let owner = |file: String| sh(&format!("stat -c %u:%g {file}"));
        let is_mapped = !["ext4", "btrfs"].contains(&kind);
        // On NTFS a file can have an owner's number on the disk, which holds for everybody. In a
        // view it is nobody's.
        let (of_other, is_ntfs) = (|folder: &str| owner(format!("{folder}/other")), kind == "ntfs3");
        if is_ntfs {
            sh(&format!("touch {first}/other"));
            assert_eq!((of_other(&first), of_other(&view)), ("0:0".into(), "65534:65534".into()));
        }
        if is_mapped {
            // Everything is Bob's own here, and Ann's own there.
            by(BOB, &format!("echo more >> {view}/a.txt")).unwrap();
            by(ANN, &format!("echo more >> {first}/b.txt; touch {first}/dir/c")).unwrap();
            assert_eq!((owner(format!("{view}/b.txt")), owner(format!("{first}/b.txt"))), ("1002:1002".into(), "1001:1001".into()), "{kind}");
            assert_eq!(by(EVE, &format!("ls {first}")), Err(DENIED.into()), "{kind}");
        } else {
            // The disk says whose it is.
            assert_eq!(by(BOB, &format!("echo more >> {view}/a.txt")), Err(DENIED.into()), "{kind}");
            assert_eq!((owner(format!("{view}/b.txt")), owner(format!("{first}/b.txt"))), ("1002:1002".into(), "1002:1002".into()), "{kind}");
        }
        assert_eq!(real.make(BOB, 8), Answer::Refused(No::Open), "{kind}");
        // A third person's, when the first one is closed: from Bob's, and Bob's owner is not in it.
        sh(&format!("umount {first}"));
        assert_eq!(real.make(EVE, 9), Answer::Done, "{kind}");
        let eves = real.view("eve", 9);
        assert_eq!(owner(format!("{eves}/b.txt")), if is_mapped { "1003:1003" } else { "1002:1002" }, "{kind}");
        assert_eq!((real.take_away(7), real.folders("bob")), (Answer::Done, Some(vec![])), "{kind}");
        // Again: it is gone already.
        assert_eq!(real.take_away(7), Answer::Done, "{kind}");
        // Ann again, from Eve's: as it was for Ann at first.
        assert_eq!(real.make(ANN, 10), Answer::Done, "{kind}");
        if is_ntfs {
            assert_eq!(of_other(&real.view("ann", 10)), "0:0");
        }
        assert_eq!(owner(format!("{}/b.txt", real.view("ann", 10))), if is_mapped { "1001:1001" } else { "1002:1002" }, "{kind}");
        assert_eq!((real.take_away(9), real.take_away(10)), (Answer::Done, Answer::Done), "{kind}");
        assert_eq!(real.mounted(), [""; 0], "{kind}");
    }
}

/// What the first one allows, a view does not go beyond.
#[test]
#[ignore = "root"]
fn a_view_of_what_is_open_to_read() {
    let real = Real1::new("read", "vfat");
    let write = |number| by(BOB, &format!("echo x > {}/x", real.view("bob", number)));
    assert_eq!((real.make(BOB, 7), write(7), real.take_away(7)), (Answer::Done, Ok(String::new()), Answer::Done));
    sh(&format!("mount -o remount,bind,ro {}", real.fake.folder(FIRST)));
    assert_eq!((real.make(BOB, 8), write(8)), (Answer::Done, Err(READ_ONLY.into())));
}

/// Something changes between two steps: then nothing of it is left.
#[test]
#[ignore = "root"]
fn the_world_changes_meanwhile() {
    type Change = fn(&Real1, &Three);
    let changes: &[(&str, No, Change)] = &[
        ("somebody else is in front", No::Behind, |_, p| p.at_screen.set(Some(ANN))),
        ("whoever asked has given it up", No::Left, |_, p| p.is_waiting.set(false)),
        ("the account is gone", No::Person, |_, p| p.has_bob.set(false)),
        ("the disk is another one", No::Disk, |r, _| r.fake.write("sys/block/sdb/diskseq", "42\n")),
        ("another card is in the reader, and the first one's is open still", No::Closed, |r, _| {
            let old = r.fake.folder("ann/0123abcd-40-p1-417");
            drop(sh(&format!("mkdir {old}; mount --move {} {old}", r.fake.folder(FIRST))));
        }),
        ("it is an inner one", No::Inside, |r, _| r.fake.write("udev/b8:16", "")),
        ("the first one is closed", No::Closed, |r, _| drop(sh(&format!("umount {}", r.fake.folder(FIRST))))),
        // Its number in the list can be the same as before.
        ("another volume is in its folder", No::Closed, |r, _| drop(sh(&format!("umount {0}; mount -t tmpfs none {0}", r.fake.folder(FIRST))))),
        // What holds in it, so that a view would allow more.
        ("it is open to read alone by now", No::Changed, |r, _| drop(sh(&format!("mount -o remount,bind,ro {}", r.fake.folder(FIRST))))),
        ("the person has it open", No::Open, |r, _| {
            drop(sh(&format!("mkdir -p {1}; mount --bind {0} {1}", r.fake.folder(FIRST), r.fake.folder(BOBS))));
        }),
    ];
    for (what, no, change) in changes {
        for step in &STEPS[..4] {
            let real = Real1::new("changes", "vfat");
            let people = at_screen(BOB);
            let mut then = |now: Step| {
                if now == *step {
                    change(&real, &people);
                }
            };
            let answer = views::make(&real.places(), &people, (&ask(7), BOB), &mut then);
            if (*no, *step) == (No::Changed, Step::Looked) {
                // It goes by how things are once it has the volume to itself: open to read, as that one.
                let write = by(BOB, &format!("echo x > {}/x", real.view("bob", 7)));
                assert_eq!((answer, write), (Answer::Done, Err(READ_ONLY.into())));
                continue;
            }
            // Right after a look, the folder itself says so.
            let is_early = *step == Step::Locked && answer == Answer::Refused(No::Changed);
            assert!(answer == Answer::Refused(*no) || is_early, "{what} at {step:?}: {answer}");
            assert!(!real.folders("bob").iter().flatten().any(|f| f.ends_with("-v7")), "{what} at {step:?}");
            assert!(!real.mounted().iter().any(|f| f.ends_with("-v7")), "{what} at {step:?}");
            match *no {
                No::Closed => {}
                No::Open => drop(sh(&format!("umount {}", real.fake.folder(BOBS)))),
                _ => real.is_anns_alone(what),
            }
        }
    }
}

/// While a call waits for another one, Bob's account goes, and another person gets the folder.
#[test]
#[ignore = "root"]
fn the_folder_is_another_persons_by_then() {
    let (real, people) = (Real1::new("account", "vfat"), at_screen(BOB));
    let bobs = real.fake.folder("bob");
    let mut then = |now: Step| {
        if now == Step::Looked {
            people.has_bob.set(false);
            sh(&format!("mkdir -m 700 {bobs}"));
            sys::let_in(fs::File::open(&bobs).unwrap().as_fd(), EVE).unwrap();
        }
    };
    assert_eq!(views::make(&real.places(), &people, (&ask(7), BOB), &mut then), Answer::Refused(No::Person));
    let ls = format!("ls {bobs}");
    assert_eq!((by(EVE, &ls), by(BOB, &ls)), (Ok(String::new()), Err(DENIED.into())));
}

/// A call that is given what to do after each step.
type Call<'a> = dyn FnMut(&mut dyn FnMut(Step)) + 'a;

/// The process ends after a step: the next call finds nothing that is in its way.
#[test]
#[ignore = "root"]
fn it_ends_in_the_middle() {
    for step in STEPS {
        let real = Real1::new("ends", "vfat");
        let end = |what: &mut Call<'_>| {
            // SAFETY: one test runs at a time, and the child ends below.
            let child = unsafe { libc::fork() };
            if child == 0 {
                what(&mut |now| {
                    if now == step || now == Step::TakenAway {
                        // SAFETY: the end of the child, with nothing tidied up.
                        unsafe { libc::_exit(9) }
                    }
                });
                // SAFETY: as above.
                unsafe { libc::_exit(0) };
            }
            let mut end = 0;
            // SAFETY: a child of this process.
            unsafe { libc::waitpid(child, &mut end, 0) };
            assert_eq!(libc::WEXITSTATUS(end), 9, "{step:?}");
        };
        end(&mut |hook| _ = views::make(&real.places(), &at_screen(BOB), (&ask(7), BOB), hook));
        let is_there = step == Step::Put;
        assert_eq!(real.mounted().len(), if is_there { 2 } else { 1 }, "{step:?}");
        let left = [Step::Folder, Step::LookedAgain, Step::Put].contains(&step).then(|| vec![format!("{BOOT}-41-p1-v7")]);
        assert_eq!(real.folders("bob"), left, "{step:?}");
        if is_there {
            // It is on the list, and is taken away, by one that ends too early itself.
            assert_eq!(real.make(BOB, 8), Answer::Refused(No::Open));
            end(&mut |hook| _ = views::take_away(&real.places(), &ask(7), hook));
            assert_eq!((real.mounted().len(), real.folders("bob")), (1, left));
        }
        assert_eq!(real.make(BOB, 8), Answer::Done, "{step:?}");
        // The empty folder went with it.
        assert_eq!(real.folders("bob"), Some(vec![format!("{BOOT}-41-p1-v8")]), "{step:?}");
        assert_eq!(real.take_away(8), Answer::Done, "{step:?}");
        real.is_anns_alone(&format!("{step:?}"));
    }
}

#[test]
#[ignore = "root"]
fn something_holds_a_view() {
    let real = Real1::new("held", "vfat");
    assert_eq!(real.make(BOB, 7), Answer::Done);
    let view = real.view("bob", 7);
    let mut holder = Command::new("sleep").arg("600").current_dir(&view).stdout(Stdio::null()).spawn().unwrap();
    assert_eq!((real.take_away(7), real.mounted().len()), (Answer::Busy, 2));
    // The number alone is gone: the card is out of its reader.
    real.fake.write("sys/block/sdb/diskseq", "42\n");
    assert_eq!((real.take_away(7), real.mounted().len()), (Answer::Busy, 2));
    // The device alone.
    real.fake.write("sys/block/sdb/diskseq", "41\n");
    real.fake.removes(&format!("sys/dev/block/{}", real.numbers));
    assert_eq!((real.take_away(7), real.mounted().len()), (Answer::Busy, 2));
    // Pulled out.
    real.fake.removes("sys/block/sdb");
    assert_eq!((real.take_away(7), real.mounted(), real.folders("bob")), (Answer::Done, vec![FIRST.to_owned()], Some(vec![])));
    holder.kill().unwrap();
    holder.wait().unwrap();
}

#[test]
#[ignore = "root"]
fn a_folder_that_is_not_as_it_should_be() {
    let real = Real1::new("folders", "vfat");
    // One with that name, with something in it.
    sh(&format!("mkdir -p {0}; touch {0}/x", real.view("bob", 7)));
    assert_eq!(real.make(BOB, 7), Answer::Refused(No::Folder));
    // Links instead of folders: the person's own, and the volume's.
    let (out, bobs) = (real.fake.dir.join("out"), real.fake.folder("bob"));
    sh(&format!("rm -r {bobs}; mkdir {0}; ln -s {0} {bobs}", out.display()));
    assert_eq!(real.make(BOB, 7), Answer::Failed);
    assert_eq!(fs::read_dir(&out).unwrap().count(), 0);
    sh(&format!("rm {bobs}; mkdir {bobs}; ln -s {} {}", out.display(), real.view("bob", 7)));
    assert_eq!(real.make(BOB, 7), Answer::Refused(No::Folder));
    assert_eq!(real.mounted(), [FIRST]);
    // Only a view can be named. What udisks made stays, whoever's it is.
    assert_eq!((real.take_away(417), real.mounted()), (Answer::Done, vec![FIRST.to_owned()]));
}

/// Two calls for one person: one view.
#[test]
#[ignore = "root"]
fn two_calls_at_once() {
    let real = Real1::new("two", "vfat");
    let mut ends: BTreeMap<String, u32> = BTreeMap::new();
    std::thread::scope(|s| {
        let calls: Vec<_> = (0..6).map(|n| s.spawn({ let real = &real; move || real.make(BOB, 7 + n) })).collect();
        calls.into_iter().for_each(|c| *ends.entry(c.join().unwrap().to_string()).or_default() += 1);
    });
    assert_eq!(ends, BTreeMap::from([("done".into(), 1), ("refused open".into(), 5)]));
    assert_eq!((real.mounted().len(), real.folders("bob").map(|f| f.len())), (2, Some(1)));
}

/// rouge-disks has given a call up, and asks for the end of what it may have made: that waits for
/// the call.
#[test]
#[ignore = "root"]
fn a_view_is_taken_away_while_it_is_made() {
    // Before it has the volume to itself, nobody has to wait for it: whoever asked has given it up
    // by then, and it finds that out.
    let (real, people) = (Real1::new("beside", "vfat"), at_screen(BOB));
    let mut then = |now: Step| {
        if now == Step::Looked {
            people.is_waiting.set(false);
            assert_eq!(real.take_away(7), Answer::Done);
        }
    };
    assert_eq!(views::make(&real.places(), &people, (&ask(7), BOB), &mut then), Answer::Refused(No::Left));
    real.is_anns_alone("given up at once");
    drop(real);
    for step in &STEPS[1..] {
        let real = Real1::new("beside", "vfat");
        let (says, ended) = channel();
        std::thread::scope(|s| {
            let mut beside = None;
            let mut then = |now: Step| {
                if now == *step {
                    beside = Some(s.spawn({
                        let (real, says) = (&real, says.clone());
                        move || says.send(real.take_away(7)).unwrap()
                    }));
                    real.waits(&ended, &format!("{step:?}"));
                }
            };
            assert_eq!(views::make(&real.places(), &at_screen(BOB), (&ask(7), BOB), &mut then), Answer::Done, "{step:?}");
        });
        assert_eq!(ended.recv().unwrap(), Answer::Done, "{step:?}");
        assert_eq!((real.mounted(), real.folders("bob")), (vec![FIRST.to_owned()], Some(vec![])), "{step:?}");
        real.is_anns_alone(&format!("{step:?}"));
    }
}

/// The end of one can take long: whoever asks for it again waits for it. Nobody else does.
#[test]
#[ignore = "root"]
fn who_waits_for_the_end_of_a_view() {
    let real = Real1::new("apart", "vfat");
    // The first call of all for a volume is one for an end: the first making waits for it.
    let (says, ended) = channel();
    std::thread::scope(|s| {
        let mut then = |now: Step| {
            if now == Step::Locked {
                let (real, says) = (&real, says.clone());
                s.spawn(move || says.send(real.make(BOB, 7)).unwrap());
                real.waits(&ended, "the first one");
            }
        };
        assert_eq!(views::take_away(&real.places(), &ask(6), &mut then), Answer::Done);
    });
    assert_eq!((ended.recv().unwrap(), real.mounted().len()), (Answer::Done, 2));
    let other = Ask { partition: 2, ..ask(9) };
    std::thread::scope(|s| {
        let mut then = |now: Step| {
            if now == Step::Locked {
                let again = says.clone();
                let of = &real;
                s.spawn(move || again.send(of.take_away(7)).unwrap());
                real.waits(&ended, "the end of one");
                // (With the lock held for these too, they would have no end.)
                assert_eq!(views::take_away(&real.places(), &other, &mut |_| {}), Answer::Done);
                assert_eq!(views::make(&real.places(), &at_screen(ANN), (&ask(8), EVE), &mut |_| {}), Answer::Refused(No::Behind));
            }
        };
        assert_eq!(views::take_away(&real.places(), &ask(7), &mut then), Answer::Done);
    });
    assert_eq!((ended.recv().unwrap(), real.mounted()), (Answer::Done, vec![FIRST.to_owned()]));
}

/// A file system whose program never answers, not even to say that it is there. (`allow_other`:
/// without it the kernel refuses root at once, and nothing would wait.)
fn mute(folder: &str) -> fs::File {
    let program = fs::File::options().read(true).write(true).open("/dev/fuse").unwrap();
    let text = |s: String| CString::new(s).unwrap();
    let (folder, options) = (text(folder.into()), text(format!("fd={},rootmode=40000,user_id={BOB},group_id={BOB},allow_other", program.as_raw_fd())));
    // SAFETY: each text ends with its zero.
    let end = unsafe { libc::mount(c"mute".as_ptr(), folder.as_ptr(), c"fuse".as_ptr(), 0, options.as_ptr().cast()) };
    assert_eq!(end, 0, "{}", std::io::Error::last_os_error());
    program
}

/// A person's own program has put something over a folder.
#[test]
#[ignore = "root"]
fn something_is_over_a_folder() {
    let real = Real1::new("over", "vfat");
    assert_eq!(real.make(BOB, 7), Answer::Done);
    let (first, view) = (real.fake.folder(FIRST), real.view("bob", 7));
    let over = |folder: &str| sh(&format!("mount -t tmpfs over {folder}; touch {folder}/its"));
    // That is not what is taken away: idle, held, and with the disk gone.
    over(&view);
    let mut holder = Command::new("sleep").arg("600").current_dir(&view).stdout(Stdio::null()).spawn().unwrap();
    let is_there = |what: &str| {
        assert_eq!((real.take_away(7), real.mounted().len()), (Answer::Busy, 3), "{what}");
        assert!(fs::exists(format!("{view}/its")).unwrap(), "{what}");
    };
    is_there("held");
    holder.kill().unwrap();
    holder.wait().unwrap();
    is_there("idle");
    let name = &real.device;
    real.fake.pulled("sdb", name, &real.numbers);
    is_there("the disk is gone");
    real.fake.disk("sdb", 41, "8:16", &[(name, 1, &real.numbers)]);
    sh(&format!("umount {view}"));
    // Put there in the last moment, it goes in the place of the view.
    let mut then = |now: Step| {
        if now == Step::OnTop {
            over(&view);
        }
    };
    assert_eq!(views::take_away(&real.places(), &ask(7), &mut then), Answer::Busy);
    assert_eq!((real.mounted().len(), fs::exists(format!("{view}/its")).unwrap()), (2, false));
    // One that does not answer holds nobody up.
    let began = Instant::now();
    let programs = [mute(&view), mute(&first)];
    assert_eq!(real.take_away(7), Answer::Busy);
    assert_eq!(real.make(EVE, 8), Answer::Refused(No::Changed));
    assert!(began.elapsed() < Duration::from_secs(5));
    drop(programs);
    sh(&format!("umount -l {view}; umount -l {first}"));
    // Ann's cannot be reached, and Bob's can: a third one is made from that.
    over(&first);
    assert_eq!(real.make(EVE, 8), Answer::Done);
    assert_eq!((real.take_away(8), real.take_away(7)), (Answer::Done, Answer::Done));
    assert_eq!(real.make(EVE, 8), Answer::Refused(No::Changed));
    assert_eq!(real.mounted(), [FIRST, FIRST]);
}

/// What an earlier call has left of this volume goes. What is of another one can be in use.
#[test]
#[ignore = "root"]
fn what_was_left_of_another_volume() {
    let real = Real1::new("left", "vfat");
    let folders = ["0123abcd-41-p1-v3", "0123abcd-41-p1-4", "0123abcd-41-p11-v3", "0123abcd-40-p1-v3"];
    sh(&folders.map(|f| format!("mkdir -p {}", real.fake.folder(&format!("bob/{f}")))).join("; "));
    assert_eq!(real.make(BOB, 7), Answer::Done);
    let mut left = real.folders("bob").unwrap();
    left.sort();
    assert_eq!(left, ["0123abcd-40-p1-v3", "0123abcd-41-p1-4", "0123abcd-41-p1-v7", "0123abcd-41-p11-v3"]);
}

/// As a stick that is pulled out now: what is on the disk itself, mounted apart.
fn is_on_the_disk(real: &Real1, file: &str) -> bool {
    let (dir, kind) = (real.fake.dir.display().to_string(), "pulled");
    sh(&format!("cp {dir}/img {dir}/{kind}; mkdir -p {dir}/at; mount -o loop,ro {dir}/{kind} {dir}/at"));
    let is_there = fs::read(format!("{dir}/at/{file}")).is_ok_and(|text| text == b"saved\n");
    sh(&format!("umount {dir}/at; rm {dir}/{kind}"));
    is_there
}

/// A caller of a writing out: it says of each round whether it has taken note of it, and after
/// each whether it has had enough. With what it was told so far.
struct Caller<B, E>(B, E, u32);

impl<B: FnMut() -> bool, E: FnMut(u32) -> bool> views::Rounds for Caller<B, E> {
    fn begin(&mut self) -> bool {
        (self.0)()
    }

    fn ended(&mut self) -> bool {
        self.2 += 1;
        (self.1)(self.2)
    }
}

const WRITE_OUT: Ask = Ask { what: What::WriteOut, disk: 41, partition: 1, number: 0 };

#[test]
#[ignore = "root"]
fn what_is_written_is_on_the_disk_after_a_round() {
    for kind in ["vfat", "exfat"] {
        let real = Real1::new("written", kind);
        let first = real.fake.folder(FIRST);
        by(ANN, &format!("echo saved > {first}/a")).unwrap();
        assert!(!is_on_the_disk(&real, "a"), "{kind}: the kernel has not written it yet");
        let ended = |rounds| {
            // Nothing of the round before holds the volume.
            assert_eq!(rounds, 1, "{kind}");
            assert!(is_on_the_disk(&real, "a"), "{kind}");
            real.is_anns_alone(kind);
            false
        };
        let end = views::write_out(&real.places(), &at_screen(BOB), &WRITE_OUT, &mut Caller(|| true, ended, 0));
        // It was closed in between: nothing is left to write out.
        assert_eq!(end, Answer::Refused(No::Closed), "{kind}");
    }
    let real = Real1::new("written-on", "vfat");
    let end = views::write_out(&real.places(), &at_screen(BOB), &WRITE_OUT, &mut Caller(|| true, |rounds| rounds == 3, 0));
    assert_eq!(end, Answer::Done, "it goes on until the caller has had enough");
    // A round that the caller has not taken note of writes nothing.
    by(ANN, &format!("echo saved > {}/a", real.fake.folder(FIRST))).unwrap();
    let end = views::write_out(&real.places(), &at_screen(BOB), &WRITE_OUT, &mut Caller(|| false, |_| panic!("no round"), 0));
    assert_eq!((end, is_on_the_disk(&real, "a")), (Answer::Done, false));
    real.is_anns_alone("vfat");
    let real = Real1::new("written-kind", "ext4");
    assert_eq!(views::write_out(&real.places(), &at_screen(BOB), &WRITE_OUT, &mut Caller(|| true, |_| false, 0)), Answer::Refused(No::Kind));
}

#[test]
#[ignore = "root"]
fn what_is_only_read_is_not_written_out() {
    let real = Real1::new("written-ro", "vfat");
    sh(&format!("mount -o remount,bind,ro {}", real.fake.folder(FIRST)));
    let end = views::write_out(&real.places(), &at_screen(BOB), &WRITE_OUT, &mut Caller(|| panic!("a round of a volume that is only read"), |_| true, 0));
    assert_eq!(end, Answer::Refused(No::Closed));
}

/// The first person's account is gone while a second still has the volume open.
#[test]
#[ignore = "root"]
fn another_view_is_written_through() {
    let real = Real1::new("written-view", "vfat");
    assert_eq!(real.make(BOB, 7), Answer::Done);
    let people = NoAnn(at_screen(BOB));
    by(BOB, &format!("echo saved > {}/a", real.view("bob", 7))).unwrap();
    let end = views::write_out(&real.places(), &people, &WRITE_OUT, &mut Caller(|| true, |_| true, 0));
    assert_eq!((end, is_on_the_disk(&real, "a")), (Answer::Done, true));
}

struct NoAnn(Three);

impl People for NoAnn {
    fn person(&self, uid: u32) -> Option<Person> {
        self.0.person(uid)
    }

    fn number(&self, name: &str) -> Option<u32> {
        self.0.number(name).filter(|_| name != "ann")
    }

    fn at_screen(&self) -> Option<u32> {
        self.0.at_screen()
    }

    fn is_waiting(&self) -> bool {
        self.0.is_waiting()
    }
}
