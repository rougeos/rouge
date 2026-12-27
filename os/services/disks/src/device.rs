// SPDX-License-Identifier: MIT
//! What the kernel says of a disk: read from its files and from the disk's
//! device, which this service may read and not write.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

use crate::base::{Count, Flushed};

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
    // of this service's view, where /run can be read-only.
    let is_read_only = of.get(2)?.split(',').any(|o| o == "ro");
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

pub fn is_still(held: &File, wanted: u64) -> bool {
    seq(held).is_ok_and(|s| s == wanted)
}

/// The disk writes out what it holds. That is allowed to whoever may read it.
/// `is_alone`: the kernel refuses it while anything uses the disk.
pub fn flush(device: &str, wanted: u64, is_alone: bool) -> Flushed {
    match open(device, if is_alone { libc::O_EXCL } else { 0 }) {
        Ok(file) if is_still(&file, wanted) && file.sync_all().is_ok() => Flushed::Done,
        Err(e) if e.raw_os_error() == Some(libc::EBUSY) => Flushed::Used,
        _ => Flushed::Failed,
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

    pub fn is_removable(&self, device: &str) -> bool {
        self.read(device, "removable").as_deref() == Some("1")
    }

    /// Whether something of the computer's own is made from it, such as a RAID.
    pub fn is_held(&self, device: &str) -> bool {
        is_name(device) && fs::read_dir(self.sys.join("class/block").join(device).join("holders")).is_ok_and(|mut all| all.next().is_some())
    }

    /// What it answered with an error, and what it did not answer in time: a
    /// write that ends so is in the second number alone.
    fn errors(&self, device: &str) -> Option<u64> {
        let number = |file| u64::from_str_radix(self.read(device, file)?.strip_prefix("0x")?, 16).ok();
        Some(number("device/ioerr_cnt")? + number("device/iotmo_cnt").unwrap_or(0))
    }

    /// None: this kind of disk does not count its errors.
    pub fn count(&self, device: &str) -> Option<Count> {
        let errors = self.errors(device)?;
        // The seventh and the ninth. The kernel reads them the other way round,
        // so no write that ends meanwhile is in neither.
        let stat = self.read(device, "stat")?;
        let mut stat = stat.split_ascii_whitespace().map(|n| n.parse::<u64>().ok());
        let (sectors, asked) = (stat.nth(6)??, stat.nth(1)??);
        Some(Count { errors, written: sectors * 512, is_asked: asked > 0, errors_after: self.errors(device)? })
    }

    pub fn written(&self, device: &str) -> u64 {
        // The seventh: sectors of 512 bytes, whatever the disk's own are.
        let stat = self.read(device, "stat").unwrap_or_default();
        stat.split_ascii_whitespace().nth(6).and_then(|n| n.parse::<u64>().ok()).unwrap_or(0).saturating_mul(512)
    }

    /// The second: the writes that the disk has been given and has not answered.
    pub fn is_writing(&self, device: &str) -> bool {
        let inflight = self.read(device, "inflight").unwrap_or_default();
        inflight.split_ascii_whitespace().nth(1).is_some_and(|n| n != "0")
    }

    pub fn last_event(&self) -> u64 {
        fs::read_to_string(self.sys.join("kernel/uevent_seqnum")).ok().and_then(|n| n.trim_ascii().parse().ok()).unwrap_or(0)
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
        assert_eq!(mounted(&line.replace(" rw,uid", " ro,uid")), Some(Mounted { is_read_only: true, ..is }));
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
        assert_eq!((device.seq("sdb"), device.written("sdb"), device.last_event()), (Some(41), 160 * 512, 4163));
        assert_eq!(device.count("sdb"), Some(Count { errors: 33, written: 160 * 512, is_asked: false, errors_after: 33 }));
        // A flush under way, and ended.
        for (stat, is_asked) in [("  10 0 80 5   20 0 160 9 1 5 5 0 0 0 0 1 0\n", true), ("  10 0 80 5   21 0 160 9 0 5 5 0 0 0 0 2 0\n", false)] {
            fs::write(sdb.join("stat"), stat).unwrap();
            assert_eq!(device.count("sdb"), Some(Count { errors: 33, written: 160 * 512, is_asked, errors_after: 33 }));
        }
        assert_eq!((device.seq("sdc"), device.count("sdc"), device.seq("../block/sdb")), (None, None, None));
        assert!(!device.is_held("sdb") && !device.is_removable("sdb"));
        fs::write(sdb.join("holders/dm-0"), "").unwrap();
        assert!(device.is_held("sdb"));
        assert_eq!(device.property("8:16", "ROUGE_LABEL").as_deref(), Some(r"MY\x20DISK"));
        assert_eq!(device.property("8:17", "ROUGE_LABEL"), None);
        fs::remove_dir_all(root).unwrap();
    }
}
