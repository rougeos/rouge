// SPDX-License-Identifier: GPL-3.0-only
//! What the kernel says of a disk: read from its files and from the disk's
//! device, which this service may read and not write.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

use crate::base::{NotOut, Still};
use crate::records::Count;

/// `BLKGETDISKSEQ` of linux/fs.h.
const GET_SEQ: u32 = 0x8008_1280;

/// Where the kernel and udev keep their files. The tests have some of their own.
pub struct Device {
    pub sys: PathBuf,
    pub udev: PathBuf,
    pub mounts: PathBuf,
}

/// Something mounted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mounted {
    /// The device's numbers, such as 8:17, and its name, such as /dev/sdb1. One
    /// of them is enough: some file systems have numbers of their own.
    pub numbers: String,
    pub source: String,
    pub folder: String,
    pub is_read_only: bool,
}

/// The kernel's own way to write a space and such in a list: \040.
fn plain(text: &str) -> String {
    let (mut out, mut rest) = (Vec::new(), text.as_bytes());
    while let Some((&first, after)) = rest.split_first() {
        let octal = |b: &[u8]| b.iter().try_fold(0u32, |n, c| (b'0'..=b'7').contains(c).then(|| n * 8 + u32::from(c - b'0')));
        match (first, after.get(..3).and_then(octal)) {
            (b'\\', Some(byte)) if byte < 256 => {
                out.push(byte as u8);
                rest = &after[3..];
            }
            _ => {
                out.push(first);
                rest = after;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// udev's: \x20.
pub fn unescaped(text: &str) -> Vec<u8> {
    let (mut out, mut rest) = (Vec::new(), text.as_bytes());
    while let Some((&first, after)) = rest.split_first() {
        let digit = |c: &u8| (*c as char).to_digit(16);
        let hex = after.strip_prefix(b"x").and_then(|a| Some((digit(a.first()?)? * 16 + digit(a.get(1)?)?) as u8));
        match hex.filter(|_| first == b'\\') {
            Some(byte) => {
                out.push(byte);
                rest = &after[3..];
            }
            None => {
                out.push(first);
                rest = after;
            }
        }
    }
    out
}

fn mounted(line: &str) -> Option<Mounted> {
    // 36 35 8:17 / /run/media/ann/x rw,nosuid shared:1 - vfat /dev/sdb1 rw
    let (mount, of) = line.split_once(" - ")?;
    let mount: Vec<&str> = mount.split(' ').collect();
    let of: Vec<&str> = of.split(' ').collect();
    // The options at the end are the file system's own. Those of the mount are
    // of this service's view, where /run can be read-only. ext4 stays `rw` when it has
    // stopped after an error, and adds a word of its own.
    let is_read_only = of.get(2)?.split(',').any(|o| o == "ro" || o == "emergency_ro");
    Some(Mounted { numbers: mount.get(2)?.to_string(), source: plain(of.get(1)?), folder: plain(mount.get(4)?), is_read_only })
}

fn is_name(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The number that an open device has now. A card's reader gets a new one with
/// each card.
fn seq(file: &File) -> io::Result<u64> {
    let mut seq = 0u64;
    // SAFETY: the call writes one u64, and the descriptor is open.
    let end = unsafe { libc::ioctl(file.as_raw_fd(), GET_SEQ as _, &mut seq) };
    if end < 0 { Err(io::Error::last_os_error()) } else { Ok(seq) }
}

fn open(device: &str, flags: libc::c_int) -> io::Result<File> {
    if !is_name(device) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    OpenOptions::new().read(true).custom_flags(libc::O_CLOEXEC | libc::O_NONBLOCK | flags).open(format!("/dev/{device}"))
}

/// Keeps the disk's name from going to another one. None: it is not that disk.
pub fn hold(device: &str, wanted: u64) -> Option<File> {
    open(device, 0).ok().filter(|f| seq(f).is_ok_and(|s| s == wanted))
}

/// A volume, to be read.
pub fn reader(device: &str) -> io::Result<File> {
    open(device, 0)
}

pub fn is_still(held: &File, wanted: u64) -> bool {
    seq(held).is_ok_and(|s| s == wanted)
}

/// The disk writes out what it holds. That is allowed to whoever may read it.
/// The kernel refuses it while anything uses the disk, and lets nothing use it
/// while the file is open.
pub fn flush(device: &str, wanted: u64) -> Result<File, NotOut> {
    match open(device, libc::O_EXCL) {
        Ok(file) if is_still(&file, wanted) && file.sync_all().is_ok() => Ok(file),
        Err(e) if e.raw_os_error() == Some(libc::EBUSY) => Err(NotOut::Used),
        _ => Err(NotOut::Failed),
    }
}

impl Device {
    pub fn real() -> Device {
        Device { sys: "/sys".into(), udev: "/run/udev/data".into(), mounts: "/proc/self/mountinfo".into() }
    }

    fn read(&self, device: &str, file: &str) -> Option<String> {
        if !is_name(device) {
            return None;
        }
        let text = fs::read_to_string(self.sys.join("class/block").join(device).join(file)).ok()?;
        Some(text.trim_ascii().to_owned())
    }

    pub fn seq(&self, device: &str) -> Option<u64> {
        self.read(device, "diskseq")?.parse().ok()
    }

    /// Whether there is a disk with this number. None: it cannot be told.
    pub fn has(&self, seq: u64) -> Option<bool> {
        let of = |entry: io::Result<fs::DirEntry>| match fs::read_to_string(entry?.path().join("diskseq")) {
            // It has gone in between.
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            text => text?.trim_ascii().parse().map(Some).map_err(|_| io::ErrorKind::InvalidData.into()),
        };
        let all: io::Result<Vec<Option<u64>>> = fs::read_dir(self.sys.join("block")).ok()?.map(of).collect();
        all.ok().map(|all| all.contains(&Some(seq)))
    }

    pub fn is_removable(&self, device: &str) -> bool {
        self.read(device, "removable").as_deref() == Some("1")
    }

    /// Whether something of the computer's own is made from it, such as a RAID.
    pub fn is_held(&self, device: &str) -> bool {
        is_name(device) && fs::read_dir(self.sys.join("class/block").join(device).join("holders")).is_ok_and(|mut all| all.next().is_some())
    }

    /// A write that is not answered in time is in the second number alone.
    pub fn errors(&self, device: &str) -> Count {
        // The only kind that has no such files.
        if device.starts_with("mmcblk") {
            return Count::Nothing;
        }
        let number = |file| u64::from_str_radix(self.read(device, file)?.strip_prefix("0x")?, 16).ok();
        match (number("device/ioerr_cnt"), number("device/iotmo_cnt")) {
            (Some(refused), Some(late)) => Count::Errors(refused, late),
            _ => Count::Unread,
        }
    }

    /// What it has counted, if nothing was on its way to it at that moment. The kernel
    /// counts a writing as under way from before the disk hears of it until after its
    /// error is counted, and as ended then. So if two of these have the same `ended`,
    /// there was no writing between them, whatever the disk has counted meanwhile. Not of a
    /// disk with a memory of its own, in which what was written waits for a flush.
    pub fn still(&self, device: &str) -> Option<Still> {
        let ended = || {
            let stat = self.read(device, "stat")?;
            let all: Vec<u64> = stat.split_ascii_whitespace().map(|n| n.parse().ok()).collect::<Option<_>>()?;
            // The ninth: how many are under way, readings too.
            let is_still = all.len() >= 17 && all[8] == 0;
            is_still.then(|| [all[4], all[11], all[15]])
        };
        let (before, errors, after) = (ended()?, self.errors(device), ended()?);
        // A kernel that calls it anything else is not one that is known here.
        let has_no_memory = self.read(device, "queue/write_cache")? == "write through";
        let is_counted = matches!(errors, Count::Errors(..)) && self.is_counting(device);
        (is_counted && has_no_memory && before == after).then_some(Still { count: errors, ended: after })
    }

    /// Whether the kernel counts what is read and written. A partition's folder is in that
    /// of its disk, which says it for both.
    fn is_counting(&self, device: &str) -> bool {
        let is_on = self.read(device, "queue/iostats").or_else(|| self.read(device, "../queue/iostats"));
        is_on.is_some_and(|is_on| is_on == "1")
    }

    /// The names of the partitions that the kernel has found on it. It lists them
    /// before it tells anybody of the disk.
    pub fn partitions(&self, device: &str) -> Vec<String> {
        let all = is_name(device).then(|| fs::read_dir(self.sys.join("class/block").join(device)).ok()).flatten();
        let parts = all.into_iter().flatten().flatten().filter(|e| e.path().join("partition").exists());
        parts.filter_map(|e| e.file_name().into_string().ok()).collect()
    }

    fn stat(&self, device: &str, number: usize) -> Option<u64> {
        self.read(device, "stat")?.split_ascii_whitespace().nth(number)?.parse().ok()
    }

    pub fn written(&self, device: &str) -> Option<u64> {
        // The seventh: sectors of 512 bytes, whatever the disk's own are.
        Some(self.stat(device, 6)?.saturating_mul(512))
    }

    /// The third and the seventh: sectors read and written. Of a partition, its own.
    pub fn moved(&self, device: &str) -> Option<u64> {
        if !self.is_counting(device) {
            return None;
        }
        Some(self.stat(device, 2)?.wrapping_add(self.stat(device, 6)?))
    }

    /// The second: the writes that the disk has been given and has not answered.
    pub fn is_writing(&self, device: &str) -> bool {
        let inflight = self.read(device, "inflight").unwrap_or_default();
        inflight.split_ascii_whitespace().nth(1).is_some_and(|n| n != "0")
    }

    pub fn last_event(&self) -> Option<u64> {
        fs::read_to_string(self.sys.join("kernel/uevent_seqnum")).ok()?.trim_ascii().parse().ok()
    }

    /// Whether udev knows it. It forgets a disk that goes before udisks does.
    pub fn is_known(&self, numbers: &str) -> bool {
        self.udev.join(format!("b{numbers}")).exists()
    }

    /// What udev keeps of a device under one of our names.
    pub fn property(&self, numbers: &str, name: &str) -> Option<String> {
        let text = fs::read(self.udev.join(format!("b{numbers}"))).ok()?;
        let text = String::from_utf8_lossy(&text);
        text.lines().find_map(|l| l.strip_prefix("E:")?.strip_prefix(name)?.strip_prefix('=').map(str::to_owned))
    }

    pub fn mounts(&self) -> io::Result<Vec<Mounted>> {
        let text = fs::read(&self.mounts)?;
        Ok(String::from_utf8_lossy(&text).lines().filter_map(mounted).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_the_mounts() {
        let line = r"512 35 8:17 / /run/media/ann/3f9a1c2b-41-p1-417 ro,nosuid,nodev,noexec shared:301 - vfat /dev/sdb1 rw,uid=1000,errors=remount-ro";
        let is = Mounted { numbers: "8:17".into(), source: "/dev/sdb1".into(), folder: "/run/media/ann/3f9a1c2b-41-p1-417".into(), is_read_only: false };
        assert_eq!(mounted(line), Some(is.clone()), "a view that is read-only says nothing of the volume");
        assert_eq!(mounted(&line.replace(" rw,uid", " ro,uid")), Some(Mounted { is_read_only: true, ..is.clone() }));
        assert_eq!(mounted(&line.replace("vfat", "ext4").replace(",uid=1000,errors=remount-ro", ",errors=remount-ro,emergency_ro")), Some(Mounted { is_read_only: true, ..is }), "ext4 has stopped");
        assert_eq!(mounted(r"1 2 0:44 / /mnt/a\040b\134c rw - btrfs /dev/sdc1 rw").unwrap().folder, r"/mnt/a b\c");
        assert_eq!(mounted("1 2 0:44 / /mnt rw"), None);
    }

    #[test]
    fn a_label_as_udev_keeps_it() {
        assert_eq!(unescaped(r"MY\x20DISK"), b"MY DISK");
        assert_eq!(unescaped(r"a\x5cx20b"), br"a\x20b");
        assert_eq!(unescaped(r"\xe9\x"), b"\xe9\\x");
        assert_eq!(unescaped(r"\xzz\x+1é"), r"\xzz\x+1é".as_bytes());
    }

    #[test]
    fn the_kernels_files() {
        let root = std::env::temp_dir().join(format!("rouge-disks-device-{}", std::process::id()));
        let sdb = root.join("class/block/sdb");
        fs::create_dir_all(sdb.join("device")).unwrap();
        fs::create_dir_all(sdb.join("holders")).unwrap();
        fs::create_dir_all(root.join("kernel")).unwrap();
        fs::write(sdb.join("diskseq"), "41\n").unwrap();
        fs::write(sdb.join("device/ioerr_cnt"), "0x1f\n").unwrap();
        fs::write(sdb.join("device/iotmo_cnt"), "0x2\n").unwrap();
        fs::write(sdb.join("stat"), "  10 0 80 5   20 0 160 9 0 5 5 0 0 0 0 1 0\n").unwrap();
        assert!(!Device { sys: root.clone(), udev: root.clone(), mounts: root.join("none") }.is_writing("sdb"));
        for (inflight, is_writing) in [("       2        0\n", false), ("       0       12\n", true)] {
            fs::write(sdb.join("inflight"), inflight).unwrap();
            assert_eq!(Device { sys: root.clone(), udev: root.clone(), mounts: root.join("none") }.is_writing("sdb"), is_writing);
        }
        fs::write(root.join("kernel/uevent_seqnum"), "4163\n").unwrap();
        fs::write(root.join("b8:16"), "S:disk/by-id/x\nE:ROUGE_LABELS=no\nE:ROUGE_LABEL=MY\\x20DISK\nE:ROUGE_EXTERNAL=1\n").unwrap();
        let device = Device { sys: root.clone(), udev: root.clone(), mounts: root.join("none") };
        assert_eq!((device.seq("sdb"), device.written("sdb"), device.last_event()), (Some(41), Some(160 * 512), Some(4163)));
        assert_eq!((device.moved("sdb"), device.moved("sdb1"), device.written("sdb1")), (None, None, None), "what cannot be read is not nothing");
        // A partition as the kernel has it: a folder in that of its disk, and a link to it.
        fs::create_dir_all(root.join("devices/sdd/sdd1")).unwrap();
        fs::create_dir_all(root.join("devices/sdd/queue")).unwrap();
        for name in ["sdd", "sdd/sdd1"] {
            std::os::unix::fs::symlink(root.join("devices").join(name), root.join("class/block").join(name.rsplit('/').next().unwrap())).unwrap();
        }
        fs::write(root.join("devices/sdd/stat"), "  10 0 80 5   20 0 160 9 0 5 5 0 0 0 0 1 0\n").unwrap();
        fs::write(root.join("devices/sdd/sdd1/stat"), "  5 0 30 5   7 0 60 9 0 5 5 0 0 0 0 1 0\n").unwrap();
        for (iostats, whole, part) in [("1\n", Some(240), Some(90)), ("0\n", None, None)] {
            fs::write(root.join("devices/sdd/queue/iostats"), iostats).unwrap();
            assert_eq!((device.moved("sdd"), device.moved("sdd1")), (whole, part), "nothing moves where nothing is counted: {iostats}");
        }
        assert_eq!(device.errors("sdb"), Count::Errors(31, 2));
        // One that cannot be read is not one that is not counted.
        for file in ["device/ioerr_cnt", "device/iotmo_cnt"] {
            for text in [Some("31\n"), Some(""), None] {
                match text {
                    Some(text) => fs::write(sdb.join(file), text).unwrap(),
                    None => fs::remove_file(sdb.join(file)).unwrap(),
                }
                assert_eq!(device.errors("sdb"), Count::Unread, "{file}: {text:?}");
            }
            fs::write(sdb.join(file), "0x0\n").unwrap();
        }
        assert_eq!((device.errors("sdb"), device.errors("mmcblk0")), (Count::Errors(0, 0), Count::Nothing));
        // With nothing under way, in the order of the kernel: the ninth.
        let stat = |under_way| format!(" 10 0 80 5 20 3 160 9 {under_way} 5 5 7 0 56 1 4 2\n");
        let still = |stat: &str, iostats: &str, write_cache: &str| {
            fs::create_dir_all(sdb.join("queue")).unwrap();
            for (file, text) in [("stat", stat), ("queue/iostats", iostats), ("queue/write_cache", write_cache)] {
                fs::write(sdb.join(file), text).unwrap();
            }
            device.still("sdb")
        };
        assert_eq!(still(&stat(0), "1\n", "write through\n"), Some(Still { count: Count::Errors(0, 0), ended: [20, 7, 4] }));
        for memory in ["write back\n", "\n", "none\n"] {
            assert_eq!(still(&stat(0), "1\n", memory), None, "it has a memory of its own, or may have one: {memory}");
        }
        assert_eq!(still(&stat(1), "1\n", "write through\n"), None, "something is under way");
        assert_eq!(still(&stat(0), "0\n", "write through\n"), None, "the kernel does not count");
        assert_eq!(still("10 0 80 5 20 3 160 9 0 5 5\n", "1\n", "write through\n"), None, "nor the flushes");
        fs::write(sdb.join("device/ioerr_cnt"), "\n").unwrap();
        assert_eq!(still(&stat(0), "1\n", "write through\n"), None, "nor its errors");
        // A writing ends after its errors were read and before the second reading: whether
        // they have its error is not known. (A pipe is read once somebody writes to it.)
        still(&stat(0), "1\n", "write through\n");
        let pipe = sdb.join("device/ioerr_cnt");
        fs::remove_file(&pipe).unwrap();
        let name = std::ffi::CString::new(pipe.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: a name that ends with a zero, and that lives until after the call.
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        for (ended_meanwhile, is_still) in [(0, true), (1, false)] {
            let (pipe, file) = (pipe.clone(), sdb.join("stat"));
            let writer = std::thread::spawn(move || {
                let mut pipe = OpenOptions::new().write(true).open(pipe).unwrap();
                fs::write(file, format!(" 10 0 80 5 {} 3 160 9 0 5 5 7 0 56 1 4 2\n", 20 + ended_meanwhile)).unwrap();
                std::io::Write::write_all(&mut pipe, b"0x0\n").unwrap();
            });
            assert_eq!(device.still("sdb").is_some(), is_still, "{ended_meanwhile} ended meanwhile");
            writer.join().unwrap();
            fs::write(sdb.join("stat"), stat(0)).unwrap();
        }
        fs::remove_file(root.join("kernel/uevent_seqnum")).unwrap();
        assert_eq!((device.seq("sdc"), device.seq("../block/sdb"), device.last_event()), (None, None, None));
        assert!(!device.is_held("sdb") && !device.is_removable("sdb"));
        fs::write(sdb.join("holders/dm-0"), "").unwrap();
        assert!(device.is_held("sdb"));
        assert_eq!(device.partitions("sdb"), Vec::<String>::new());
        fs::create_dir_all(sdb.join("sdb1")).unwrap();
        fs::write(sdb.join("sdb1/partition"), "1\n").unwrap();
        assert_eq!((device.partitions("sdb"), device.partitions("sdc"), device.partitions("../block/sdb")), (vec!["sdb1".into()], vec![], vec![]));
        assert_eq!(device.property("8:16", "ROUGE_LABEL").as_deref(), Some(r"MY\x20DISK"));
        assert_eq!(device.property("8:17", "ROUGE_LABEL"), None);
        fs::remove_dir_all(root).unwrap();
    }
}
