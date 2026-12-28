// SPDX-License-Identifier: MIT
//! Those marked "ignored" need root, loop devices and the tools that make file systems:
//!
//!     sudo unshare -m --propagation private env TMPDIR=/var/tmp <this program> --ignored --test-threads=1

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::net::Shutdown;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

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
const STEPS: [Step; 5] = [Step::Looked, Step::Cloned, Step::Folder, Step::LookedAgain, Step::Put];

struct Three {
    at_screen: Cell<Option<u32>>,
    is_waiting: Cell<bool>,
}

impl People for Three {
    fn person(&self, uid: u32) -> Option<Person> {
        let name = [(ANN, "ann"), (BOB, "bob"), (EVE, "eve")].into_iter().find(|(u, _)| *u == uid)?.1;
        Some(Person { name: name.into(), uid, gid: uid })
    }

    fn at_screen(&self) -> Option<u32> {
        self.at_screen.get()
    }

    fn is_waiting(&self) -> bool {
        self.is_waiting.get()
    }
}

fn at_screen(uid: u32) -> Three {
    Three { at_screen: Cell::new(Some(uid)), is_waiting: Cell::new(true) }
}

fn ask(what: What, person: u32, number: u64) -> Ask {
    Ask { what, disk: 41, partition: 1, person, number }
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
        for folder in ["media", "lock", "udev", "sys/block", "sys/dev/block", "sys/class/block"] {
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
        Places { sys: at("sys"), udev: at("udev"), mounts: at("mounts"), media: at("media"), lock: at("lock"), boot: BOOT.into() }
    }

    fn look(&self, people: &Three, ask: &Ask) -> Result<Vec<Open>, No> {
        self.places().look(people, ask).map(|(open, person)| {
            assert_eq!(person.uid, ask.person);
            open
        })
    }
}

fn line(numbers: &str, root: &str, folder: &str, of: &str) -> String {
    format!("22 1 0:21 / / rw shared:1 - tmpfs tmpfs rw\n512 22 {numbers} {root} {folder} rw,nosuid shared:301 master:2 - {of}\n")
}

#[test]
fn what_can_be_asked() {
    assert_eq!(Ask::read(b"make 41 1 1002 7\n"), Some(ask(What::Make, BOB, 7)));
    assert_eq!(Ask::read(b"take-away 41 1 1002 7\n"), Some(ask(What::TakeAway, BOB, 7)));
    let whole = Ask::read(b"make 41 0 1002 18446744073709551615\n").unwrap();
    assert_eq!(whole.folder(BOOT), "0123abcd-41-p0-v18446744073709551615");
    for wrong in [
        "", "\n", "make", "make 41 1 1002 7", "make 41 1 1002 7\n\n", "make 41 1 1002\n", "make 41 1 1002 7 8\n", "make  41 1 1002 7\n", " make 41 1 1002 7\n",
        "Make 41 1 1002 7\n", "open 41 1 1002 7\n", "make +41 1 1002 7\n", "make 041 1 1002 7\n", "make -1 1 1002 7\n", "make 41 1 1002 ../x\n", "make 41 1 1002 0x7\n",
        "make 41 1 1002 18446744073709551616\n", "make 41 4294967296 1002 7\n", "make 41 1 1002 7\r\n", "make 41 1 1002 \u{0667}\n",
    ] {
        assert_eq!(Ask::read(wrong.as_bytes()), None, "{wrong:?}");
    }
    assert_eq!(Ask::read(b"make 41 1 1002 \xff\n"), None);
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
    let first = Open { id: 512, person: "ann".into(), folder: "0123abcd-41-p1-417".into(), owners: Owners::One { uid: ANN, gid: ANN } };
    assert_eq!(fake.look(&at_screen(BOB), &ask(What::Make, BOB, 7)), Ok(vec![first]));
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
        ("a number that cannot be read", No::Disk, |f| f.write("sys/block/sdb/diskseq", "?")),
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
        ("a list that cannot be read", No::Closed, |f| f.write("mounts", "512 22 8:17\n")),
        ("no list", No::Closed, |f| f.removes("mounts")),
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
        assert_eq!(fake.look(&at_screen(BOB), &ask(What::Make, BOB, 7)), Err(*no), "{what}");
    }
    let fake = Fake::new("who");
    assert_eq!(fake.look(&at_screen(ANN), &ask(What::Make, BOB, 7)), Err(No::Behind));
    let nobody = at_screen(BOB);
    nobody.at_screen.set(None);
    assert_eq!(fake.look(&nobody, &ask(What::Make, BOB, 7)), Err(No::Behind));
    assert_eq!(fake.look(&at_screen(7), &ask(What::Make, 7, 7)), Err(No::Person));
}

/// Its mounts have numbers of their own, and the name of the device counts.
#[test]
fn a_btrfs_volume_is_found_by_its_device() {
    let fake = Fake::new("btrfs");
    let look_at = |folder: &str, source: &str| {
        fake.write("mounts", &line("0:61", "/", &fake.folder(folder), &format!("btrfs {source} rw,subvolid=5")));
        fake.look(&at_screen(BOB), &ask(What::Make, BOB, 7)).map(|open| open[0].owners)
    };
    let look = |source| look_at(FIRST, source);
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
        let of = fake.places().mounts().unwrap().pop().unwrap();
        what(&fake);
        fake.places().is_gone(41, &of)
    };
    assert!(gone(|f| f.pulled("sdb", "sdb1", "8:17")));
    assert!(!gone(|_| {}));
    // The reader is still there, and another card can be in it.
    assert!(!gone(|f| f.disk("sdb", 42, "8:16", &[])));
    assert!(!gone(|f| f.removes("sys/dev/block/8:17")));
    assert!(!gone(|f| f.removes("sys")));
    assert!(!gone(|f| f.removes("sys/block")));
    assert!(!gone(|f| (f.pulled("sdb", "sdb1", "8:17"), f.removes("sys/dev")).1));
    assert!(!gone(|f| (f.pulled("sdb", "sdb1", "8:17"), f.disk("sdc", 7, "8:32", &[]), f.write("sys/block/sdc/diskseq", "?")).2));
}

// ---- As root, on real file systems ----

fn sh(line: &str) -> String {
    let o = Command::new("sh").args(["-ec", line]).output().unwrap();
    assert!(o.status.success(), "{line}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

/// As this person, with no group but their own. None: it was refused.
fn by(uid: u32, line: &str) -> Option<String> {
    let id = uid.to_string();
    let o = Command::new("setpriv").args(["--reuid", &id, "--regid", &id, "--clear-groups", "sh", "-ec", line]).output().unwrap();
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_owned())
}

/// A volume that Ann has open, as udisks opens it.
struct Real1 {
    fake: Fake,
    device: String,
    numbers: String,
}

impl Real1 {
    fn new(name: &str, kind: &str) -> Real1 {
        let fake = Fake::new(name);
        sh(&format!("chmod 755 {0} {0}/media; chmod 700 {0}/lock", fake.dir.display()));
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
        sh(&format!("truncate -s 200M {image}; {make} {image}; mkdir -p {first}; mount -t {kind} -o loop,nosuid,nodev,noexec{options} {image} {first}"));
        if options.is_empty() {
            sh(&format!("chmod 777 {first}"));
        }
        // As udisks does it. (The top folder of an NTFS volume is open to all, whatever `dmask` says.)
        let anns = sys::top(&fake.dir.join("media/ann")).unwrap();
        sys::let_in(anns.as_fd(), ANN).unwrap();
        let device = sh(&format!("findmnt -no SOURCE {first}"));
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
        views::make(&self.places(), &at_screen(uid), &ask(What::Make, uid, number), &mut |_| {})
    }

    fn take_away(&self, uid: u32, number: u64) -> Answer {
        views::take_away(&self.places(), &at_screen(ANN), &ask(What::TakeAway, uid, number), &mut |_| {})
    }

    fn view(&self, name: &str, number: u64) -> String {
        self.fake.folder(&format!("{name}/{BOOT}-41-p1-v{number}"))
    }

    /// The folders of people in which it is mounted.
    fn mounted(&self) -> Vec<String> {
        let media = self.fake.folder("");
        let all = self.places().mounts().unwrap();
        all.iter().filter_map(|m| m.folder.strip_prefix(&media)).map(str::to_owned).collect()
    }

    /// What a person's folder has in it, mounted or not.
    fn folders(&self, name: &str) -> Vec<String> {
        let list = fs::read_dir(self.fake.folder(name)).into_iter().flatten();
        list.map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
    }

    /// Nothing but Ann's is left, and nothing holds the volume that is on no list.
    fn is_anns_alone(&self, what: &str) {
        assert_eq!(self.mounted(), [FIRST], "{what}");
        sh(&format!("umount {}", self.fake.folder(FIRST)));
        use std::os::unix::fs::OpenOptionsExt;
        let alone = fs::OpenOptions::new().read(true).custom_flags(libc::O_EXCL).open(format!("/dev/{}", self.device));
        // (Its loop device can be free by now, and then nothing holds it.)
        assert!(alone.is_ok() || alone.as_ref().is_err_and(|e| e.raw_os_error() != Some(libc::EBUSY)), "{what}: {alone:?}");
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
        assert_eq!(by(BOB, &format!("cat {view}/a.txt")).as_deref(), Some("of ann"), "{kind}");
        assert_eq!(by(EVE, &format!("ls {view}")), None, "{kind}");
        assert_eq!(by(BOB, &format!("mkdir {}", real.fake.folder("bob/x"))), None, "{kind}");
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
            assert_eq!(by(EVE, &format!("ls {first}")), None, "{kind}");
        } else {
            // The disk says whose it is.
            assert_eq!(by(BOB, &format!("echo more >> {view}/a.txt")), None, "{kind}");
            assert_eq!((owner(format!("{view}/b.txt")), owner(format!("{first}/b.txt"))), ("1002:1002".into(), "1002:1002".into()), "{kind}");
        }
        assert_eq!(real.make(BOB, 8), Answer::Refused(No::Open), "{kind}");
        // A third person's, when the first one is closed: from Bob's, and Bob's owner is not in it.
        sh(&format!("umount {first}"));
        assert_eq!(real.make(EVE, 9), Answer::Done, "{kind}");
        let eves = real.view("eve", 9);
        assert_eq!(owner(format!("{eves}/b.txt")), if is_mapped { "1003:1003" } else { "1002:1002" }, "{kind}");
        assert_eq!((real.take_away(BOB, 7), real.folders("bob")), (Answer::Done, vec![]), "{kind}");
        // Again: it is gone already.
        assert_eq!(real.take_away(BOB, 7), Answer::Done, "{kind}");
        // Ann again, from Eve's: as it was for Ann at first.
        assert_eq!(real.make(ANN, 10), Answer::Done, "{kind}");
        if is_ntfs {
            assert_eq!(of_other(&real.view("ann", 10)), "0:0");
        }
        assert_eq!(owner(format!("{}/b.txt", real.view("ann", 10))), if is_mapped { "1001:1001" } else { "1002:1002" }, "{kind}");
        assert_eq!((real.take_away(EVE, 9), real.take_away(ANN, 10)), (Answer::Done, Answer::Done), "{kind}");
        assert_eq!(real.mounted(), [""; 0], "{kind}");
    }
}

/// What the first one allows, a view does not go beyond.
#[test]
#[ignore = "root"]
fn a_view_of_what_is_open_to_read() {
    let real = Real1::new("read", "vfat");
    sh(&format!("mount -o remount,bind,ro {}", real.fake.folder(FIRST)));
    assert_eq!(real.make(BOB, 7), Answer::Done);
    assert_eq!(by(BOB, &format!("echo x > {}/x", real.view("bob", 7))), None);
}

/// Something changes between two steps: then nothing of it is left.
#[test]
#[ignore = "root"]
fn the_world_changes_meanwhile() {
    type Change = fn(&Real1, &Three);
    let changes: &[(&str, No, Change)] = &[
        ("somebody else is in front", No::Behind, |_, p| p.at_screen.set(Some(ANN))),
        ("whoever asked has given it up", No::Left, |_, p| p.is_waiting.set(false)),
        ("the disk is another one", No::Disk, |r, _| r.fake.write("sys/block/sdb/diskseq", "42\n")),
        ("another card is in the reader, and the first one's is open still", No::Closed, |r, _| {
            let old = r.fake.folder("ann/0123abcd-40-p1-417");
            drop(sh(&format!("mkdir {old}; mount --move {} {old}", r.fake.folder(FIRST))));
        }),
        ("it is an inner one", No::Inside, |r, _| r.fake.write("udev/b8:16", "")),
        ("the first one is closed", No::Closed, |r, _| drop(sh(&format!("umount {}", r.fake.folder(FIRST))))),
        // Its number in the list can be the same as before.
        ("another volume is in its folder", No::Closed, |r, _| drop(sh(&format!("umount {0}; mount -t tmpfs none {0}", r.fake.folder(FIRST))))),
        ("the person has it open", No::Open, |r, _| {
            drop(sh(&format!("mkdir -p {1}; mount --bind {0} {1}", r.fake.folder(FIRST), r.fake.folder(BOBS))));
        }),
    ];
    for (what, no, change) in changes {
        for step in &STEPS[..3] {
            let real = Real1::new("changes", "vfat");
            let people = at_screen(BOB);
            let mut then = |now: Step| {
                if now == *step {
                    change(&real, &people);
                }
            };
            let answer = views::make(&real.places(), &people, &ask(What::Make, BOB, 7), &mut then);
            // Right after the first look, the folder itself says so.
            let is_early = *step == Step::Looked && answer == Answer::Refused(No::Changed);
            assert!(answer == Answer::Refused(*no) || is_early, "{what} at {step:?}: {answer}");
            assert!(!real.folders("bob").iter().any(|f| f.ends_with("-v7")), "{what} at {step:?}");
            assert!(!real.mounted().iter().any(|f| f.ends_with("-v7")), "{what} at {step:?}");
            match *no {
                No::Closed => {}
                No::Open => drop(sh(&format!("umount {}", real.fake.folder(BOBS)))),
                _ => real.is_anns_alone(what),
            }
        }
    }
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
        end(&mut |hook| _ = views::make(&real.places(), &at_screen(BOB), &ask(What::Make, BOB, 7), hook));
        let is_there = step == Step::Put;
        assert_eq!(real.mounted().len(), if is_there { 2 } else { 1 }, "{step:?}");
        assert_eq!(real.folders("bob").len(), usize::from(matches!(step, Step::Folder | Step::LookedAgain | Step::Put)), "{step:?}");
        if is_there {
            // It is on the list, and is taken away, by one that ends too early itself.
            assert_eq!(real.make(BOB, 8), Answer::Refused(No::Open));
            end(&mut |hook| _ = views::take_away(&real.places(), &at_screen(BOB), &ask(What::TakeAway, BOB, 7), hook));
            assert_eq!((real.mounted().len(), real.folders("bob").len()), (1, 1));
        }
        assert_eq!(real.make(BOB, 8), Answer::Done, "{step:?}");
        // The empty folder went with it.
        assert_eq!(real.folders("bob"), [format!("{BOOT}-41-p1-v8")], "{step:?}");
        assert_eq!(real.take_away(BOB, 8), Answer::Done, "{step:?}");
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
    assert_eq!((real.take_away(BOB, 7), real.mounted().len()), (Answer::Busy, 2));
    // The number alone is gone: another card is in the reader.
    real.fake.write("sys/block/sdb/diskseq", "42\n");
    assert_eq!((real.take_away(BOB, 7), real.mounted().len()), (Answer::Busy, 2));
    // The device alone.
    real.fake.write("sys/block/sdb/diskseq", "41\n");
    real.fake.removes(&format!("sys/dev/block/{}", real.numbers));
    assert_eq!((real.take_away(BOB, 7), real.mounted().len()), (Answer::Busy, 2));
    // Pulled out.
    real.fake.removes("sys/block/sdb");
    assert_eq!((real.take_away(BOB, 7), real.mounted(), real.folders("bob")), (Answer::Done, vec![FIRST.to_owned()], vec![]));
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
    assert_eq!((real.take_away(ANN, 7), real.mounted()), (Answer::Done, vec![FIRST.to_owned()]));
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
    assert_eq!((real.mounted().len(), real.folders("bob").len()), (2, 1));
}

/// rouge-disks has given a call up, and asks for the end of what it may have made: that waits for
/// the call.
#[test]
#[ignore = "root"]
fn a_view_is_taken_away_while_it_is_made() {
    for step in STEPS {
        let real = Real1::new("beside", "vfat");
        let (says, ended) = channel();
        std::thread::scope(|s| {
            let mut beside = None;
            let mut then = |now: Step| {
                if now == step {
                    beside = Some(s.spawn({
                        let (real, says) = (&real, says.clone());
                        move || says.send(real.take_away(BOB, 7)).unwrap()
                    }));
                    assert!(ended.recv_timeout(Duration::from_millis(300)).is_err(), "{step:?}: it did not wait");
                }
            };
            assert_eq!(views::make(&real.places(), &at_screen(BOB), &ask(What::Make, BOB, 7), &mut then), Answer::Done, "{step:?}");
        });
        assert_eq!(ended.recv().unwrap(), Answer::Done, "{step:?}");
        assert_eq!((real.mounted(), real.folders("bob")), (vec![FIRST.to_owned()], vec![]), "{step:?}");
        real.is_anns_alone(&format!("{step:?}"));
    }
}

/// The end of one can take long, and keeps nobody else waiting.
#[test]
#[ignore = "root"]
fn nothing_waits_for_the_end_of_a_view() {
    let real = Real1::new("apart", "vfat");
    assert_eq!(real.make(BOB, 7), Answer::Done);
    let people = at_screen(EVE);
    let mut then = |now: Step| {
        if now == Step::TakenAway {
            assert_eq!(views::make(&real.places(), &people, &ask(What::Make, EVE, 8), &mut |_| {}), Answer::Done);
        }
    };
    // (With the lock still held, this would have no end.)
    assert_eq!(views::take_away(&real.places(), &people, &ask(What::TakeAway, BOB, 7), &mut then), Answer::Done);
    assert_eq!(real.mounted().len(), 2);
}
