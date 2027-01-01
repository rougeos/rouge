//! Opening and closing a folder in the kernel (spec 26 sections 2, 6.5 and
//! 6.6), and the folder images (the `Images` of steps.rs).
//!
//! The images live on the users' partition, which is neither encrypted nor
//! verified: anyone with the disk in hand controls its names, links and
//! files. So nothing there is used by name twice: the images directory is
//! opened once, an image is opened without following a link and checked to
//! be a regular file, and that open file is what libcryptsetup sees (a loop
//! device made from it). The mount points are on /home, which the OS mounts
//! in memory; nothing on the partition is a mount point. The inside of a
//! folder is the owner's to change offline, so it is reached only through
//! descriptors, beneath the folder, with no link followed.
//!
//! Inside the image, btrfs's top level holds `home` (mounted at
//! /home/<user>, the one mount the person is given: home.rs) and
//! `rouge/record.json`, the in-folder copy of the record. The top level is
//! mounted only for a moment, at a root-only path, by the service.

use crate::home;
use crate::luks::{self, Device};
use crate::mounts;
use crate::record::Record;
use crate::slow::timed;
use crate::steps::{Images, Keys, Res};
use crate::sys::{self, Beneath};
use std::ffi::CString;
use std::io::{Read, Seek, SeekFrom};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::{FileExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::MutexGuard;
use std::time::{Duration, Instant};

pub const STAGE: &str = "/run/rouge/accounts/mnt";
/// The users' partition (subvolume @homes), mounted by the OS.
pub const IMAGES: &str = "/var/lib/rouge/homes";
/// The mount points: an in-memory file system the OS mounts at /home.
pub const HOMES: &str = "/home";
use crate::steps::NOT_AN_IMAGE;
/// No discard while open (D155): a discard would punch the image under the
/// file system and break the rule that every block it can use is allocated
/// (measured, spec 31 E2). btrfs turns asynchronous discard on by itself on
/// a device that supports it, so it is turned off by name. Space freed while
/// open goes back only at a shrink (no trim: spec 26 section 10, "The cut").
const OPTIONS: &str = "compress=zstd:1,nodiscard";
/// How long `btrfs rescue zero-log` may take, the folder's lock held.
const ZERO_LOG_WAIT: Duration = Duration::from_secs(30);
/// Where btrfs keeps its first superblock.
const SUPERBLOCK: u64 = 64 << 10;
/// The LUKS2 header and key-slot area: allocated before formatting, so that
/// header writes never need new space on the partition.
const HEADER_BYTES: i64 = 16 << 20;
const FS_IOC_GETFLAGS: libc::c_ulong = 0x8008_6601;
const FS_IOC_SETFLAGS: libc::c_ulong = 0x4008_6602;
const FS_NOCOW_FL: libc::c_long = 0x0080_0000;

/// The name of the user's live mapping: `home-<user>`, or `home-<user>.<n>`
/// when it was opened while an earlier one, retired, still held the UUID
/// that name gives (section 6.6). `home-<user>` when there is none. An
/// error asking the kernel is an error, never taken for "none" (review L-c).
pub fn dm_name(user: &str) -> Res<String> {
    Ok(live_mapping(user)?.unwrap_or_else(|| format!("home-{user}")))
}

/// The user's live mapping, if there is one (whatever its table: a
/// retirement cut short before its rename is still the live name).
pub fn live_mapping(user: &str) -> Res<Option<String>> {
    let base = format!("home-{user}");
    Ok(crate::dm::names()?.into_iter().find(|n| is_live_name(&base, n)))
}

fn is_live_name(base: &str, n: &str) -> bool {
    n == base || n.strip_prefix(base).and_then(|r| r.strip_prefix('.')).is_some_and(|r| !r.is_empty() && r.bytes().all(|c| c.is_ascii_digit()))
}

/// The name a new mapping of the user's is opened under: `home-<user>`,
/// unless a mapping has that name or the UUID libcryptsetup derives from it
/// (a retired mapping still held keeps its UUID: the kernel refuses a
/// second); then `home-<user>.2`, `.3`, and so on. (User names have no dot.)
pub fn new_dm_name(user: &str) -> Res<String> {
    let base = format!("home-{user}");
    let mut taken = Vec::new();
    for n in crate::dm::names()? {
        if let Some(st) = crate::dm::state(&n)? {
            taken.push(st.uuid);
        }
        taken.push(n);
    }
    let free = |c: &str| !taken.iter().any(|t| t == c || t.ends_with(&format!("-{c}")));
    if free(&base) {
        return Ok(base);
    }
    (2..1000).map(|i| format!("{base}.{i}")).find(|c| free(c)).ok_or_else(|| format!("{user}: no free mapping name"))
}

pub fn home_of(user: &str) -> String {
    format!("{HOMES}/{user}")
}

pub(crate) fn stage_of(user: &str) -> String {
    format!("{STAGE}/{user}")
}

fn c(s: &str) -> Res<CString> {
    CString::new(s).map_err(|_| format!("{s:?}: NUL in path"))
}

fn mount(src: Option<&str>, target: &str, fstype: Option<&str>, flags: libc::c_ulong, data: Option<&str>) -> Res<()> {
    mount_errno(src, target, fstype, flags, data).map_err(|e| e.1)
}

/// `mount`, a refusal of mount(2) with its error number.
fn mount_errno(src: Option<&str>, target: &str, fstype: Option<&str>, flags: libc::c_ulong, data: Option<&str>) -> Result<(), (Option<i32>, String)> {
    let text = |s: &str| c(s).map_err(|e| (None, e));
    let (s, t, f, d) = (src.map(text).transpose()?, text(target)?, fstype.map(text).transpose()?, data.map(text).transpose()?);
    let p = |x: &Option<CString>| x.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null());
    // SAFETY: valid C strings or NULL, as mount(2) accepts.
    let r = unsafe { libc::mount(p(&s), t.as_ptr(), p(&f), flags, p(&d).cast()) };
    if r != 0 {
        let e = std::io::Error::last_os_error();
        // The call, the file system, the device by name and number: a
        // refusal the kernel gives no reason for must be traceable.
        use std::os::unix::fs::MetadataExt;
        let dev = src.and_then(|s| std::fs::metadata(s).ok()).map(|m| format!(" (device {}:{})", libc::major(m.rdev()), libc::minor(m.rdev())));
        let said = format!(
            "mount(2) of {} {}{} on {target}, flags {flags:#x}: {e}",
            fstype.unwrap_or("-"),
            src.unwrap_or("-"),
            dev.unwrap_or_default()
        );
        return Err((e.raw_os_error(), said));
    }
    Ok(())
}

fn umount_once(target: &str) -> std::io::Result<()> {
    let t = CString::new(target).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: a valid path; a link as its last part is not followed.
    if unsafe { libc::umount2(t.as_ptr(), libc::UMOUNT_NOFOLLOW) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Unmount everything at `target`, retrying while it is busy, up to `limit`.
/// EINVAL or ENOENT from umount2 (gone between the check and the call)
/// count as unmounted (review 5, F8) if the mount is gone; one that stays
/// is an error at `limit`, never a loop without end (review 6, item 8).
fn umount_all(target: &str, limit: Duration) -> Res<Busy> {
    let t0 = Instant::now();
    while mounts::is_mounted(target) {
        match umount_once(target).map_err(|e| e.raw_os_error()) {
            Ok(()) => {}
            Err(Some(e @ (libc::EINVAL | libc::ENOENT))) => {
                if t0.elapsed() >= limit && mounts::is_mounted(target) {
                    return Err(format!("unmount {target}: {}", std::io::Error::from_raw_os_error(e)));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(Some(libc::EBUSY)) if t0.elapsed() < limit => std::thread::sleep(Duration::from_millis(50)),
            Err(Some(libc::EBUSY)) => return Ok(Busy(true)),
            Err(e) => return Err(format!("unmount {target}: {}", std::io::Error::from_raw_os_error(e.unwrap_or(libc::EIO)))),
        }
    }
    Ok(Busy(false))
}

/// Still busy at the end of `umount_all`'s limit.
struct Busy(bool);

/// The same; still busy after `limit`, detached (MNT_DETACH): gone from
/// this namespace at once, the file system kept until its last user lets go.
/// Returns whether it had to be detached.
fn umount_or_detach(target: &str, limit: Duration) -> Res<bool> {
    if !umount_all(target, limit)?.0 {
        return Ok(false);
    }
    let t = CString::new(target).map_err(|_| format!("{target:?}: NUL in path"))?;
    let t0 = Instant::now();
    while mounts::is_mounted(target) {
        // SAFETY: a valid path; a link as its last part is not followed.
        if unsafe { libc::umount2(t.as_ptr(), libc::MNT_DETACH | libc::UMOUNT_NOFOLLOW) } != 0 {
            let e = std::io::Error::last_os_error();
            if !matches!(e.raw_os_error(), Some(libc::EINVAL | libc::ENOENT)) || (t0.elapsed() >= limit && mounts::is_mounted(target)) {
                return Err(format!("detach {target}: {e}"));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    Ok(true)
}

fn io(what: &str, e: std::io::Error) -> String {
    format!("{what}: {e}")
}

/// Mount the top level of the open device at the staging path.
pub fn mount_top(user: &str) -> Res<PathBuf> {
    mount_top_errno(user, &mapping_node(user)?).map_err(|e| e.1)
}

/// The kernel's node for this mapping, not the udev link: a link not yet
/// moved off a retired mapping of the same name never gets mounted (section
/// 6.6).
fn mapping_node(user: &str) -> Res<String> {
    crate::dm::node(&dm_name(user)?)
}

fn mount_top_errno(user: &str, dev: &str) -> Result<PathBuf, (Option<i32>, String)> {
    let other = |e: String| (None, e);
    // Refused rather than mounted where it would reach every namespace made
    // as a slave of /run (review L-5).
    private_stage().map_err(|e| other(format!("{user}: the stage is not private, so the folder is not opened: {e}")))?;
    let st = stage_of(user);
    std::fs::create_dir_all(&st).map_err(|e| other(format!("mkdir {st}: {e}")))?;
    if !mounts::is_mounted(&st) {
        mount_errno(Some(dev), &st, Some("btrfs"), libc::MS_NODEV | libc::MS_NOSUID, Some(OPTIONS))?;
    }
    // Private: /run is a shared mount, so without this /home/<user> (bound
    // from here) would join this mount's peer group.
    mount(None, &st, None, libc::MS_PRIVATE, None).map_err(other)?;
    Ok(PathBuf::from(st))
}

/// `mount_top` for a sign-in (task T1621). Where the kernel says that the
/// folder's log is what keeps it from mounting, the log is set aside, once,
/// and the folder opens as at its last commit: changes made after it may be
/// missing. `mark(true)` is called before that, to keep that the person is to
/// be told, and `mark(false)` where the log is still there afterwards.
/// Returns where it is mounted and whether the log was set aside.
pub fn mount_top_at_sign_in(user: &str, mut mark: impl FnMut(bool)) -> Res<(PathBuf, bool)> {
    mount_top_checked(user, &mapping_node(user)?, &mut mark)
}

fn mount_top_checked(user: &str, dev: &str, mark: &mut dyn FnMut(bool)) -> Res<(PathBuf, bool)> {
    let mut kernel = KernelLog::open();
    let first = match mount_top_errno(user, dev) {
        Ok(top) => return Ok((top, false)),
        Err(e) => e,
    };
    // Without a log there is nothing that a second try could show.
    if !matches!(log_of(dev), Ok(Some(_))) {
        return Err(first.1);
    }
    let during_first = kernel.as_mut().and_then(KernelLog::read);
    let second = match mount_top_errno(user, dev) {
        Ok(top) => return Ok((top, false)),
        Err(e) => e,
    };
    let during_second = kernel.as_mut().and_then(KernelLog::read);
    let told = first.0 == second.0
        && second.0.is_some_and(|e| [libc::EIO, libc::EUCLEAN, libc::ENOENT].contains(&e))
        && during_first.zip(during_second).is_some_and(|(a, b)| names_the_log(&kernel_name(dev), &a, &b));
    if !told || !set_log_aside(user, dev, &second.1, mark)? {
        return Err(second.1);
    }
    mount_top_errno(user, dev).map(|top| (top, true)).map_err(|e| e.1)
}

/// The log of the folder on `dev` set aside, where it mounts without playing
/// it back. False, with nothing written, otherwise.
fn set_log_aside(user: &str, dev: &str, failed: &str, mark: &mut dyn FnMut(bool)) -> Res<bool> {
    let Some((log_root, generation)) = log_of(dev)? else { return Ok(false) };
    let flags = libc::MS_RDONLY | libc::MS_NODEV | libc::MS_NOSUID;
    let options = format!("{OPTIONS},rescue=nologreplay");
    if mount(Some(dev), &stage_of(user), Some("btrfs"), flags, Some(&options)).is_err() {
        return Ok(false);
    }
    unmount_top(user)?;
    // Opened before the command: what fails to reach the disk from here on is
    // then this descriptor's to hear of.
    let device = std::fs::File::open(dev).map_err(|e| io(dev, e))?;
    mark(true);
    let what = format!("(log_root {log_root}, generation {generation})");
    rouge_peer::log!("{user:?}: the folder's log cannot be played back and is being set aside {what}: {failed}");
    // btrfs-progs 7.3 flushes the device before and after it writes the first
    // superblock; an error after that is a warning only.
    let done = crate::util::run("btrfs", &["rescue", "zero-log", dev], &[], ZERO_LOG_WAIT)
        .and_then(|o| if o.code == 0 { Ok(()) } else { Err(format!("btrfs rescue zero-log: exit {}: {}", o.code, o.text())) });
    if let Err(e) = done {
        if matches!(log_of(dev), Ok(Some(_))) {
            mark(false);
        }
        return Err(e);
    }
    device.sync_all().map_err(|e| io(dev, e))?;
    rouge_peer::log!("{user:?}: the folder's log was set aside {what}: changes made in the last seconds may be missing");
    Ok(true)
}

/// Where the log of the btrfs on `dev` is and the generation of its
/// superblock; None without a log, or where this is no btrfs.
fn log_of(dev: &str) -> Res<Option<(u64, u64)>> {
    let mut sb = [0u8; 104];
    std::fs::File::open(dev).and_then(|f| f.read_exact_at(&mut sb, SUPERBLOCK)).map_err(|e| format!("{dev}: the superblock: {e}"))?;
    let at = |i: usize| u64::from_le_bytes(std::array::from_fn(|n| sb[i + n]));
    Ok((&sb[64..72] == b"_BHRfS_M" && at(96) != 0).then(|| (at(96), at(72))))
}

/// The name the kernel's messages give the device at `dev`.
fn kernel_name(dev: &str) -> String {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(dev).map(|m| format!("dm-{}", libc::minor(m.rdev()))).unwrap_or_default()
}

/// The kernel's messages from where this was opened.
struct KernelLog(std::fs::File);

impl KernelLog {
    fn open() -> Option<KernelLog> {
        let mut f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open("/dev/kmsg")
            .map_err(|e| rouge_peer::log!("/dev/kmsg: {e}")).ok()?;
        f.seek(SeekFrom::End(0)).ok()?;
        Some(KernelLog(f))
    }

    /// The kernel's own messages since the last call. None where one was lost
    /// or could not be read.
    fn read(&mut self) -> Option<Vec<String>> {
        let mut lines = Vec::new();
        let mut record = [0u8; 8192];
        loop {
            // One record a call.
            match self.0.read(&mut record) {
                Ok(0) => return Some(lines),
                Ok(n) => {
                    let record = String::from_utf8_lossy(&record[..n]);
                    let (head, text) = record.split_once(';')?;
                    // Facility 0: what a program writes there has another.
                    if head.split(',').next()?.parse::<u32>().ok()? < 8 {
                        lines.push(text.lines().next().unwrap_or_default().to_string());
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Some(lines),
                Err(_) => return None,
            }
        }
    }
}

/// Whether the kernel's messages of the two tries to mount the btrfs on `dev`
/// (its name there) put the fault on its log: in the second it says that the
/// log could not be read or played back, and in neither that a read of the
/// device failed. Messages held back by a rate limit leave that unknown.
fn names_the_log(dev: &str, first: &[String], second: &[String]) -> bool {
    let (alone, with_state) = (format!("(device {dev})"), format!("(device {dev} "));
    let ours = |l: &str| l.contains(&alone) || l.contains(&with_state);
    let unsure = |l: &str| {
        let low = l.to_ascii_lowercase();
        let read_errors = || l.split_once(" rd ").is_none_or(|(_, n)| !n.starts_with("0,"));
        low.contains("btrfs") && low.contains("suppressed") || ours(l) && l.contains(" errs: ") && read_errors()
    };
    let said = |l: &String| {
        l.starts_with("BTRFS error (device ") && ours(l)
            && (l.contains(": failed to read log tree with error: ") || l.contains(": failed to recover log trees with error: "))
    };
    second.iter().any(said) && !first.iter().chain(second).any(|l| unsure(l))
}

pub fn unmount_top(user: &str) -> Res<()> {
    let st = stage_of(user);
    if umount_all(&st, Duration::from_secs(5))?.0 {
        return Err(format!("unmount {st}: {}", std::io::Error::from_raw_os_error(libc::EBUSY)));
    }
    let _ = std::fs::remove_dir(&st);
    Ok(())
}

/// The stage of `user` unmounted if a sign-in cut short left it mounted
/// over an open folder (`reconcile`). Whether it was.
pub fn unmount_stage_left(user: &str) -> Res<bool> {
    if !mounts::is_mounted(&stage_of(user)) {
        return Ok(false);
    }
    unmount_top(user)?;
    Ok(true)
}

/// With the top level mounted: `home` checked and made whole (home.rs), then
/// mounted onto /home/<user>, once, read-write. Everything is done on
/// descriptors: the mount point is made here, on /home (memory), and `home` is
/// reached beneath the top level without following a link. A folder that is
/// refused is not mounted. One that is mounted already is checked where it is.
pub fn attach(user: &str, person: Option<(u32, u32)>) -> Res<()> {
    let home = home_of(user);
    if mounts::is_mounted(&home) {
        return home::ensure_mounted(&home, person);
    }
    let top = sys::open_dir(&stage_of(user))?;
    let src = sys::open_beneath(top.as_raw_fd(), "home", libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NONBLOCK, Beneath::SameMount)
        .map_err(|e| io("the folder's root", e))?;
    home::ensure(&src, &home, person)?;
    let homes = sys::open_dir(HOMES)?;
    let n = c(user)?;
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::mkdirat(homes.as_raw_fd(), n.as_ptr(), 0o700) } != 0 {
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() != Some(libc::EEXIST) {
            return Err(io(&format!("mkdir {home}"), e));
        }
    }
    let mp = sys::open_beneath(homes.as_raw_fd(), user, libc::O_PATH | libc::O_DIRECTORY, Beneath::SameMount)
        .map_err(|e| io(&format!("open {home}"), e))?;
    let tree = sys::clone_tree(src.as_raw_fd())?;
    sys::set_attr(tree.as_raw_fd(), sys::MOUNT_ATTR_NOSUID | sys::MOUNT_ATTR_NODEV)?;
    sys::attach_onto(tree.as_raw_fd(), mp.as_raw_fd())
}

/// What closing a folder did (spec 26 section 6.6).
#[derive(Debug, Default)]
pub struct Closed {
    /// The file system was shut down (only ever when the mapping was still
    /// held after the unmounts here).
    pub shut_down: bool,
    /// None: the held path never ran and the flush before the unmount
    /// succeeded (the last unmount wrote and committed everything). Some:
    /// whether a flush completed (false when the flush before the unmount
    /// failed, or the held path ran without completing one).
    pub flushed: Option<bool>,
    /// The flush was given up (at the ceiling, or no thread for it by then)
    /// or could not run: what was written in the folder
    /// since its last commit may be lost. A distinct, loud outcome (review
    /// N1): the reply says `data_may_be_lost` and a warning, the client exits 3.
    pub data_may_be_lost: bool,
    /// The flush before the unmount failed, or left the file system
    /// read-only (a write it could not make: a full partition, an I/O
    /// error): what was written since the last commit is lost.
    pub flush_error: Option<String>,
    /// Why it was not shut down, if it was held and could not be.
    pub not_shut_down: Option<String>,
    /// Mounts still busy after 5 s, detached instead.
    pub detached: Vec<String>,
    /// The mapping was still held after its mounts were gone here (another
    /// namespace's copy of them, or a program with a file open in them):
    /// retired under this name instead of removed.
    pub retired: Option<String>,
    /// Who held it, as far as /proc shows.
    pub holders: Option<String>,
    /// A shutdown point left mounted because the service's own flush was
    /// still on it after the mapping was retired.
    pub left_mounted: Option<String>,
    pub device_seconds: f64,
    /// How long the flush before the unmount took (0 when it did not run).
    pub flush_seconds: f64,
}

/// Close the folder (spec 26 sections 6.6 and 10, "The cut"), its lock
/// not held by the caller: `close_with`, the ceiling counted from now.
pub fn close(user: &str) -> Res<Closed> {
    close_with(user, None, Instant::now() + flush_ceiling(), |_, _| Ok(()))
}

/// The start of the error of a close that did not begin, or stopped before
/// anything was unmounted, because a step of the service's own on the
/// folder had not ended by the ceiling: the folder stays open and
/// consistent, and the request can be made again.
pub const OWN_STEP: &str = "Busy: the service's own step on this folder did not end by the ceiling (its storage may not be answering); \
                            the folder stays open, nothing was forced, and the request can be made again";

/// The one close protocol (spec 26 section 10, "The cut", rule 4), for
/// every caller (a sign-out, a failed sign-in, the start-up or a sign-in
/// finishing a close cut short, a wipe):
/// 1. the folder is forgotten by the space manager: its leaving mark is
///    set, so a step of it on the folder returns within one sub-step;
/// 2. the folder's lock (`held`, if the caller has it already, else waited
///    for until `deadline`), and no `btrfs` program of the service left on
///    the folder (waited for until `deadline`). Not had by then: `OWN_STEP`,
///    with nothing unmounted (rule 2: never under our own step, never a
///    guess that it stalled);
/// 3. the closing mark, then the flush (`syncfs`, and whether the file
///    system turned read-only), bounded by `deadline`. Not ended by then:
///    if another mount namespace holds the folder, on to the held path:
///    the key may be taken away under our own flush, a mount never is
///    (shut down, retired, the flush's thread waited for, then the
///    unmounts); if none does, `OWN_STEP`, the mark taken back, nothing
///    unmounted. A flush thread of an earlier close still counted for the
///    folder is waited for before the mark, else `OWN_STEP`;
/// 4. `between` (the sign-out's shrink, told whether the flush completed
///    and when the ceiling ends); if it fails, the close stops there and
///    its mark is taken back;
/// 5. the unmounts (with nothing of ours on the mount, the plain last
///    unmount commits everything when no one else holds it), then the
///    mapping removed, or, still held after 3 s, its file system shut down
///    and the mapping retired.
/// The folder's lock is held to the end. Every step is repeatable, so a
/// close cut short is finished by the next one.
pub fn close_with(user: &str, held: Option<MutexGuard<'_, ()>>, deadline: Instant, between: impl FnOnce(bool, Instant) -> Res<()>) -> Res<Closed> {
    drop(crate::space::forget(user));
    let fl = crate::space::folder_lock(user);
    let _held = match held {
        Some(g) => g,
        None => crate::space::try_lock_for(&fl, deadline.saturating_duration_since(Instant::now()))
            .ok_or_else(|| format!("{OWN_STEP} (the folder's lock)"))?,
    };
    while crate::space::strays(user) > 0 {
        if Instant::now() >= deadline {
            return Err(format!("{OWN_STEP} (a resize of the service's, told to stop and not ended)"));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // A flush thread of an earlier close of this folder still in `syncfs`,
    // on its mount (review 6, item 2): waited for; never unmounted under.
    if !wait_flushes(user, deadline) {
        return Err(format!("{OWN_STEP} (a flush of an earlier close, still running)"));
    }
    let home = home_of(user);
    let mut out = Closed::default();
    let mut flushed = false;
    // The service's own flush thread, left on the mount past the ceiling
    // while another namespace holds the folder.
    let mut own: Option<String> = None;
    std::fs::create_dir_all(CLOSING).map_err(|e| io(CLOSING, e))?;
    // A close cut short after its flush failed: its warning is kept (review
    // 6, item 8, Astra 18).
    if std::fs::read(closing_mark(user)).is_ok_and(|m| m == LOST) {
        out.flushed = Some(false);
        out.data_may_be_lost = true;
    } else {
        std::fs::write(closing_mark(user), b"").map_err(|e| io(&closing_mark(user), e))?;
        crate::changed::ring();
    }
    // First, through a mount of it here, flush it and ask whether its
    // writes reached the disk: a write the image's partition has no room
    // for fails, the commit is aborted and the file system turns read-only,
    // and the unmount below still succeeds, having lost everything since
    // the last commit. Measured (kernel 7.2, a full host file system): the
    // write and the unmount return 0, `syncfs` returns ENOSPC or EIO, and
    // the file is gone at the next mount. So that is reported, not hidden.
    // A flush that did not run, failed or was given up is never a clean
    // close (review 5, F3).
    let flush_at = [home.clone(), stage_of(user)].into_iter().find(|p| mounts::is_mounted(p));
    if let Some(at) = &flush_at {
        let tf = Instant::now();
        let r = timed("flushing the folder", || flush_check(user, at, deadline));
        out.flush_seconds = tf.elapsed().as_secs_f64();
        match r {
            Ok(Flush::Done) => flushed = true,
            Ok(Flush::NotRun(why)) => {
                rouge_peer::log!("{user}: the flush before the unmount did not run: {why}");
                out.flushed = Some(false);
                out.data_may_be_lost = true;
            }
            Ok(Flush::GivenUp(why)) => {
                let Some(h) = held_elsewhere(user) else {
                    // The warning of an earlier close stays.
                    if !out.data_may_be_lost {
                        let _ = std::fs::remove_file(closing_mark(user));
                        crate::changed::ring();
                    }
                    return Err(format!("{OWN_STEP} (its flush: {why})"));
                };
                rouge_peer::log!("{user}: the flush is still running at the ceiling ({why}), and the folder is held by {h}: the held path");
                own = Some(format!("the service's own flush of this folder, still running at the ceiling ({why})"));
                out.flushed = Some(false);
                out.data_may_be_lost = true;
            }
            Err(e) => {
                rouge_peer::log!("{user}: the folder's last writes did not reach the disk: {e}");
                out.flushed = Some(false);
                out.data_may_be_lost = true;
                out.flush_error = Some(e);
            }
        }
    }
    // Known now: kept also by a close that stops before the unmounts.
    if out.data_may_be_lost {
        mark_lost(user)?;
    }
    if let Err(e) = between(flushed, deadline) {
        if !out.data_may_be_lost {
            let _ = std::fs::remove_file(closing_mark(user));
            crate::changed::ring();
        }
        return Err(e);
    }
    // Held elsewhere with our own flush still in `syncfs` on the mount: the
    // key leaves without any unmount under that flush (review 6, item 2):
    // (a) the file system shut down through a descriptor of ours, (b) the
    // mapping retired (its table swap drops the key, and the flush returns
    // with an error), (c) the flush's thread waited for, bounded, and (d)
    // only then the unmounts below. A thread still there after the bound:
    // the mounts are left, the closing mark kept, and the next start-up or
    // sign-in finishes the close.
    if let (Some(o), Some(at)) = (&own, &flush_at) {
        match sys::open_dir_read(at).and_then(|fd| sys::btrfs_shutdown(fd.as_raw_fd()).map_err(|e| io(&format!("shut down {at}"), e))) {
            Ok(()) => out.shut_down = true,
            Err(e) => {
                rouge_peer::log!("{user}: the held file system was not shut down: {e}");
                out.not_shut_down = Some(e);
            }
        }
        out.holders = Some(match holders(user) {
            h if h == "none found" => o.clone(),
            h => format!("{o}; {h}"),
        });
        out.retired = Some(retire(user)?);
        if !wait_flushes(user, Instant::now() + FLUSH_GONE) {
            lost(user, &out);
            return Err(format!(
                "the key has left (the mapping is retired as {}), but the service's own flush is still on the folder: its mounts are left, \
                 and the next start-up or sign-in takes them away",
                out.retired.as_deref().unwrap_or("-")
            ));
        }
    }
    // (and any shutdown point a close cut short left mounted)
    let mut points = vec![home.clone(), stage_of(user)];
    let leftovers = shut_points(user);
    points.extend(leftovers.iter().cloned());
    for p in points {
        if timed("unmounting the folder", || umount_or_detach(&p, Duration::from_secs(5)))? {
            out.detached.push(p);
        }
    }
    for p in leftovers {
        let _ = std::fs::remove_dir(p);
    }
    let _ = std::fs::remove_dir(stage_of(user));
    // 2.
    let t0 = Instant::now();
    let dm = dm_name(user)?;
    loop {
        let Some(st) = crate::dm::state(&dm)? else { break };
        // Left by a retirement cut short (its table replaced, or suspended):
        // finished, never handed to libcryptsetup, never mounted (a
        // suspended device would hold the mount).
        if !st.only("crypt") || st.suspended {
            // Suspended with its key still loaded: whether its file system
            // was flushed is known only if this process shut it down.
            if st.only("crypt") && shut_result(&st) != Some(true) {
                out.flushed = Some(false);
                out.data_may_be_lost = true;
            }
            out.retired = Some(retire(user)?);
            forget_shut(&st);
            break;
        }
        match luks::deactivate(&dm) {
            Ok(()) => {
                forget_shut(&st);
                break;
            }
            Err(e) if t0.elapsed() < Duration::from_secs(3) => {
                rouge_peer::log!("{user}: {e}; retrying");
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                let h = match (&own, holders(user)) {
                    (Some(o), h) if h == "none found" => o.clone(),
                    (Some(o), h) => format!("{o}; {h}"),
                    (None, h) => h,
                };
                rouge_peer::log!("{user}: {e}: still held after 3 s (holders: {h}); shutting its file system down and retiring the mapping");
                out.holders = Some(h);
                // Results only get worse (review 5, F3): a flush that failed
                // earlier in this close is not made good by a later one.
                let mut point = None;
                match shut_down_held(user, &dm, &st) {
                    Ok((f, at)) => {
                        out.shut_down = true;
                        out.flushed = Some(f && out.flushed != Some(false));
                        out.data_may_be_lost |= !f;
                        point = at;
                    }
                    Err(e) => {
                        rouge_peer::log!("{user}: the held file system was not shut down: {e}");
                        out.not_shut_down = Some(e);
                        out.flushed = Some(false);
                        out.data_may_be_lost = true;
                    }
                }
                if out.data_may_be_lost {
                    mark_lost(user)?;
                }
                out.retired = Some(retire(user)?);
                forget_shut(&st);
                // The shutdown point unmounted only once our flush on it is
                // gone (review 6, item 2); else left, found again at start-up.
                if let Some(at) = point {
                    if wait_flushes(user, Instant::now() + FLUSH_GONE) {
                        umount_or_detach(&at, Duration::from_secs(5))?;
                        let _ = std::fs::remove_dir(&at);
                    } else {
                        rouge_peer::log!("{user}: the service's own flush is still on {at}: left mounted");
                        out.left_mounted = Some(at);
                    }
                }
                break;
            }
        }
    }
    out.device_seconds = t0.elapsed().as_secs_f64();
    lost(user, &out);
    if out.left_mounted.is_none() {
        let _ = std::fs::remove_file(closing_mark(user));
        crate::changed::ring();
    }
    Ok(out)
}

/// What the closing mark holds once a close knows its folder's last writes
/// may be lost: a close that finishes it later reports the same.
const LOST: &[u8] = b"data_may_be_lost";

fn mark_lost(user: &str) -> Res<()> {
    std::fs::write(closing_mark(user), LOST).map_err(|e| io(&closing_mark(user), e))
}

/// Whoever asked for the close (a sign-out, a sign-in or the start-up
/// clearing one cut short, a wipe): logged here, so it is never lost with a
/// reply nobody received (review L-2).
fn lost(user: &str, out: &Closed) {
    if out.data_may_be_lost {
        rouge_peer::log!("{user}: DATA MAY BE LOST: the folder was closed without its last writes being committed ({out:?})");
        crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "data_may_be_lost",
            "user": user, "holders": out.holders, "not_shut_down": out.not_shut_down, "retired": out.retired}).to_string());
    }
}

/// Flush threads of the service still in `syncfs` on a mount of the
/// folder, by user: counted from the thread's start until its descriptor
/// is closed (review 6, item 2).
static FLUSHING: std::sync::Mutex<std::collections::BTreeMap<String, usize>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// One flush thread's count, given back when it is dropped, in the thread,
/// after the thread's descriptor on the mount.
struct Flushing(String);

impl Flushing {
    fn new(user: &str) -> Flushing {
        *FLUSHING.lock().unwrap_or_else(|e| e.into_inner()).entry(user.to_string()).or_default() += 1;
        Flushing(user.to_string())
    }
}

impl Drop for Flushing {
    fn drop(&mut self) {
        let mut m = FLUSHING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = m.get_mut(&self.0) {
            *n -= 1;
            if *n == 0 {
                m.remove(&self.0);
            }
        }
    }
}

/// Whether no flush thread of the service is left on the folder of `user`,
/// waited for until `until`.
fn wait_flushes(user: &str, until: Instant) -> bool {
    loop {
        if !FLUSHING.lock().unwrap_or_else(|e| e.into_inner()).contains_key(user) {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// How long a close waits for its own flush's thread to end once the
/// mapping under it is retired (which fails what it still waits for).
const FLUSH_GONE: Duration = Duration::from_secs(10);

/// A flush of the mount at `at` in a thread of its own, counted for `user`
/// until its descriptor is closed; a slot waited for until `deadline`.
fn flush_job(user: &str, at: &str, deadline: Instant) -> Res<Option<Job<std::io::Result<()>>>> {
    let fd = sys::open_dir_read(at)?;
    let count = Flushing::new(user);
    Ok(worker(
        deadline,
        move || {
            let r = sys::syncfs(fd.as_raw_fd());
            drop(fd);
            drop(count);
            r
        },
        |_| (),
    ))
}

/// The names a mount of the folder's mapping shows as its source in
/// mountinfo (btrfs shows the device's path, not its number: review 6,
/// item 3).
fn sources(user: &str) -> Option<Vec<String>> {
    let dm = dm_name(user).ok()?;
    let st = crate::dm::state(&dm).ok().flatten()?;
    Some(vec![format!("/dev/mapper/{dm}"), format!("/dev/dm-{}", st.minor)])
}

/// Whether a mountinfo text has a mount whose source (the second field
/// after the " - " separator) is one of `srcs`: parsed, never a substring.
fn has_source(mountinfo: &str, srcs: &[String]) -> bool {
    mountinfo.lines().any(|l| {
        l.split_once(" - ").and_then(|(_, r)| r.split(' ').nth(1)).is_some_and(|src| srcs.iter().any(|s| s == src))
    })
}

/// Processes of another mount namespace than the service's with a mount
/// of the folder's mapping, as far as their mountinfo shows (files read,
/// nothing of theirs opened or stat'ed: review 5, Gemini 3). None: none.
fn held_elsewhere(user: &str) -> Option<String> {
    let srcs = sources(user)?;
    let mine = std::fs::read_link("/proc/self/ns/mnt").ok()?;
    let mut out = Vec::new();
    for e in std::fs::read_dir("/proc").ok()?.flatten() {
        let pid = e.file_name().to_string_lossy().into_owned();
        if !pid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        match std::fs::read_link(format!("/proc/{pid}/ns/mnt")) {
            Ok(ns) if ns != mine => {}
            _ => continue,
        }
        if let Ok(mi) = std::fs::read_to_string(format!("/proc/{pid}/mountinfo")) {
            if has_source(&mi, &srcs) {
                let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
                out.push(format!("{pid}:{}", comm.trim()));
                if out.len() >= 10 {
                    break;
                }
            }
        }
    }
    if out.is_empty() { None } else { Some(out.join(" ")) }
}

/// Where a held file system is mounted for its shutdown: under the stage,
/// whose own mount is private (`private_stage`), so this never propagates
/// into another namespace.
fn shut_point(user: &str) -> String {
    format!("{STAGE}/.shut-{user}-{}", crate::util::now_ns())
}

/// Shutdown points of the user's left by a close cut short.
fn shut_points(user: &str) -> Vec<String> {
    shut_points_in(STAGE, user).0
}

/// Those that could be listed in `stage`, and what kept the rest from it.
fn shut_points_in(stage: &str, user: &str) -> (Vec<String>, Option<std::io::Error>) {
    let pre = format!(".shut-{user}-");
    let (mut v, mut failed) = (Vec::new(), None);
    match std::fs::read_dir(stage) {
        Ok(entries) => {
            for e in entries {
                match e.map(|e| e.file_name().to_string_lossy().into_owned()) {
                    Ok(n) if n.strip_prefix(&pre).is_some_and(|r| !r.is_empty() && r.bytes().all(|c| c.is_ascii_digit())) => v.push(format!("{stage}/{n}")),
                    Ok(_) => {}
                    Err(e) => failed = Some(e),
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => failed = Some(e),
    }
    v.sort();
    (v, failed)
}

/// The stage directory is a mount of its own, private: a mount made under
/// it never propagates to another namespace (a namespace made as a slave of
/// /run would otherwise get a copy of every top level mounted there, and
/// hold it after the unmount here: section 6.6). And root's alone: refused
/// otherwise, since `layout` writes below it by path.
pub fn private_stage() -> Res<()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(STAGE).map_err(|e| format!("mkdir {STAGE}: {e}"))?;
    closed_to_others(STAGE, 0)?;
    if !mounts::is_mounted(STAGE) {
        if mounts::has_under(STAGE) {
            // A bind now would hide them (left by a start-up still under
            // way): made private at the next call, once they are gone.
            return Err(format!("{STAGE} has mounts below it and is not yet a mount of its own"));
        }
        mount(Some(STAGE), STAGE, None, libc::MS_BIND, None)?;
    }
    mount(None, STAGE, None, libc::MS_PRIVATE, None)
}

/// `path` made mode 0700, and then checked, on one open descriptor: a
/// directory (a link is not followed), `owner`'s, exactly 0700.
fn closed_to_others(path: &str, owner: u32) -> Res<()> {
    let dir = std::fs::File::from(sys::open_dir_read(path)?);
    dir.set_permissions(std::fs::Permissions::from_mode(0o700)).map_err(|e| format!("chmod {path}: {e}"))?;
    let st = sys::fstat(dir.as_raw_fd()).map_err(|e| io(path, e))?;
    if st.st_uid != owner || st.st_mode & 0o7777 != 0o700 {
        return Err(format!("{path} is user {}'s, mode {:o}, not user {owner}'s, 700", st.st_uid, st.st_mode & 0o7777));
    }
    Ok(())
}

/// The one bound of a close's waits for its own steps (its lock, its
/// programs, its flush) and, separately, of the held path's mount and
/// flush (review 5, C2).
pub const FLUSH_CEILING: Duration = Duration::from_secs(120);

static CEILING_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FLUSH_CEILING.as_millis() as u64);

/// The ceiling of a close's flush before the unmount (`FLUSH_CEILING`; the
/// root tests set a shorter one).
pub fn flush_ceiling() -> Duration {
    Duration::from_millis(CEILING_MS.load(std::sync::atomic::Ordering::SeqCst))
}

#[cfg(test)]
pub fn set_flush_ceiling(d: Duration) {
    CEILING_MS.store(d.as_millis() as u64, std::sync::atomic::Ordering::SeqCst);
}
/// Threads whose caller gave up on them (a flush or a mount still blocked),
/// at most (review N5, L-1): past this, a held close skips its flush.
const LEFT_MAX: usize = 8;
static LEFT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Mappings (by device number and UUID) whose file system this process has
/// shut down and that are still live (a retirement that failed after the
/// shutdown), with whether that shutdown's flush completed: never mounted
/// again for it (review N3); a later close reports the same result. Forgotten
/// once the mapping is removed or retired, so a later mapping given the same
/// number is not taken for it.
static SHUT: std::sync::Mutex<Vec<((u32, String), bool)>> = std::sync::Mutex::new(Vec::new());

fn shut_result(st: &crate::dm::State) -> Option<bool> {
    let k = (st.minor, st.uuid.clone());
    SHUT.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(x, _)| *x == k).map(|(_, f)| *f)
}

fn forget_shut(st: &crate::dm::State) {
    let k = (st.minor, st.uuid.clone());
    SHUT.lock().unwrap_or_else(|e| e.into_inner()).retain(|(x, _)| *x != k);
}

/// A blocking step (a flush, a mount) run in a thread of its own, so that
/// its caller can give up on it.
struct Job<T> {
    rx: std::sync::mpsc::Receiver<T>,
    /// (the thread has its result, the caller has given up)
    st: std::sync::Arc<std::sync::Mutex<(bool, bool)>>,
}

/// Run `f` in a thread of its own, one of at most `LEFT_MAX` alive at once,
/// a slot waited for until `deadline`
/// (a slot is reserved atomically before the thread is made, and let go
/// when it ends: review 5, F8). If its caller gives up on it, the thread
/// hands its result to `cleanup` when it ends (an abandoned mount unmounts
/// what it made). The two decide under one lock, so a result is either
/// taken by the caller or cleaned up, never neither (review L-7). None: no
/// slot, or no thread could be made.
fn worker<T: Send + 'static>(deadline: Instant, f: impl FnOnce() -> T + Send + 'static, cleanup: impl FnOnce(T) + Send + 'static) -> Option<Job<T>> {
    use std::sync::atomic::Ordering;
    // A slot waited for until `deadline` (review 6, item 2): busy threads
    // of other folders never make a healthy close skip its flush.
    while LEFT.try_update(Ordering::SeqCst, Ordering::SeqCst, |n| (n < LEFT_MAX).then_some(n + 1)).is_err() {
        if Instant::now() >= deadline {
            rouge_peer::log!("{LEFT_MAX} flush or mount threads are still blocked: no new one before the ceiling");
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let st = std::sync::Arc::new(std::sync::Mutex::new((false, false)));
    let st2 = st.clone();
    let r = std::thread::Builder::new().name("close-worker".into()).spawn(move || {
        let v = f();
        LEFT.fetch_sub(1, Ordering::SeqCst);
        let mut g = st2.lock().unwrap_or_else(|e| e.into_inner());
        g.0 = true;
        if g.1 {
            drop(g);
            cleanup(v);
        } else {
            let _ = tx.send(v);
        }
    });
    match r {
        Ok(_) => Some(Job { rx, st }),
        Err(e) => {
            LEFT.fetch_sub(1, Ordering::SeqCst);
            rouge_peer::log!("no thread for the close: {e}");
            None
        }
    }
}

impl<T> Job<T> {
    /// The result, or given up at `deadline` (review 5, C2: one bound, no
    /// guess from the devices' activity).
    fn wait(self, deadline: Instant) -> Res<T> {
        use std::sync::mpsc::RecvTimeoutError;
        match self.rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(v) => return Ok(v),
            Err(RecvTimeoutError::Disconnected) => return Err("the thread ended without a result".into()),
            Err(RecvTimeoutError::Timeout) => {}
        }
        let mut g = self.st.lock().unwrap_or_else(|e| e.into_inner());
        if g.0 {
            // It ended meanwhile: its result is taken, not left.
            drop(g);
            return self.rx.recv().map_err(|_| "the thread ended without a result".into());
        }
        g.1 = true;
        Err("not ended at the ceiling; given up".into())
    }
}

/// The held path for a mapping still held: mounted at a point of its own
/// under the private stage (refused if the stage is not private: review 5,
/// F5), flushed, shut down without a freeze (a freeze waits for every
/// write in progress, which another namespace's process can hold for ever:
/// review M1), unmounted there. The mount (which waits for the superblock's
/// lock) and the flush are given up together at `FLUSH_CEILING`. Returns
/// whether the flush completed, and the point, which the caller unmounts
/// after the retirement. Holders that keep writing after it lose what they
/// write after it (spec 26 section 6.6).
fn shut_down_held(user: &str, dm: &str, st: &crate::dm::State) -> Res<(bool, Option<String>)> {
    if let Some(f) = shut_result(st) {
        rouge_peer::log!("{user}: already shut down by an earlier close of this process (flushed: {f})");
        return Ok((f, None));
    }
    private_stage().map_err(|e| format!("the stage is not private, so the held file system is not mounted there: {e}"))?;
    let deadline = Instant::now() + flush_ceiling();
    let at = shut_point(user);
    std::fs::create_dir(&at).map_err(|e| format!("mkdir {at}: {e}"))?;
    let dev = crate::dm::node(dm)?;
    let (at2, at3) = (at.clone(), at.clone());
    let Some(job) = worker(
        deadline,
        move || mount(Some(&dev), &at2, Some("btrfs"), libc::MS_NODEV | libc::MS_NOSUID, Some(OPTIONS)),
        move |r: Res<()>| {
            if r.is_ok() {
                let _ = umount_or_detach(&at3, Duration::from_secs(1));
            }
            let _ = std::fs::remove_dir(&at3);
        },
    ) else {
        let _ = std::fs::remove_dir(&at);
        return Err("no thread to mount the held file system".into());
    };
    job.wait(deadline).map_err(|e| format!("the mount of the held file system: {e}"))??;
    match flush_and_shut(user, &at, deadline) {
        Ok(f) => {
            SHUT.lock().unwrap_or_else(|e| e.into_inner()).push(((st.minor, st.uuid.clone()), f));
            // Unmounted by the caller, after the retirement and once no
            // flush of ours is on it (review 6, item 2).
            Ok((f, Some(at)))
        }
        Err(e) => {
            // Not shut down: unmounted once our flush (if one began) is
            // gone; else left, found again at start-up.
            if wait_flushes(user, Instant::now() + FLUSH_GONE) {
                let _ = umount_or_detach(&at, Duration::from_secs(5));
                let _ = std::fs::remove_dir(&at);
            }
            Err(e)
        }
    }
}

/// What a close's flush did.
enum Flush {
    Done,
    /// Not run (no mapping, no thread to be had, no time left): not a clean
    /// close.
    NotRun(String),
    /// Still running at the ceiling: its thread is in `syncfs`, on the mount.
    GivenUp(String),
}

/// The close's flush: `syncfs` on the mount at `at`, then whether its file
/// system has turned read-only (a commit aborted earlier, by the kernel's
/// own writeback, makes `syncfs` fail too, measured). Given up at
/// `deadline`; not begun once it has passed, so that no thread is left on
/// the mount for nothing.
fn flush_check(user: &str, at: &str, deadline: Instant) -> Res<Flush> {
    if Instant::now() >= deadline {
        return Ok(Flush::GivenUp("no time was left before the ceiling".into()));
    }
    if crate::dm::state(&dm_name(user)?)?.is_none() {
        return Ok(Flush::NotRun("no mapping".into()));
    }
    let fd = sys::open_dir_read(at)?;
    // No thread before the ceiling is a flush that did not end: never a
    // fall-through to the unmount (review 6, item 2).
    let Some(job) = flush_job(user, at, deadline)? else { return Ok(Flush::GivenUp("no thread for it before the ceiling".into())) };
    match job.wait(deadline) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return Err(format!("syncfs {at}: {e}")),
        Err(e) => return Ok(Flush::GivenUp(e)),
    }
    // SAFETY: a valid descriptor and a zeroed struct for the kernel to fill.
    let mut v: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatvfs(fd.as_raw_fd(), &mut v) } != 0 {
        return Err(format!("statvfs {at}: {}", std::io::Error::last_os_error()));
    }
    if v.f_flag & libc::ST_RDONLY != 0 {
        return Err(format!("{at}: the file system has turned read-only (a commit failed)"));
    }
    Ok(Flush::Done)
}

/// Flush the file system mounted at `at`, given up at `deadline`, then
/// shut it down. Returns whether the flush completed.
fn flush_and_shut(user: &str, at: &str, deadline: Instant) -> Res<bool> {
    let fd = sys::open_dir_read(at)?;
    if !sys::is_btrfs(fd.as_raw_fd()).map_err(|e| io(at, e))? {
        return Err(format!("{at}: not a btrfs file system"));
    }
    let flushed = match flush_job(user, at, deadline)? {
        None => false,
        Some(job) => match job.wait(deadline) {
            Ok(Ok(())) => true,
            Ok(Err(e)) => {
                rouge_peer::log!("syncfs {at}: {e}");
                false
            }
            Err(e) => {
                rouge_peer::log!("syncfs {at}: {e}");
                false
            }
        },
    };
    sys::btrfs_shutdown(fd.as_raw_fd()).map_err(|e| io(&format!("shut down {at}"), e))?;
    Ok(flushed)
}

/// Step 3's second half: the mapping retired under a new name. Returns it.
fn retire(user: &str) -> Res<String> {
    let dm = dm_name(user)?;
    let to = crate::dm::retired_name(&dm);
    crate::dm::retire(&dm, &to)?;
    Ok(to)
}

/// Mappings retired earlier whose retirement was cut short (renamed, but
/// with their table not yet replaced or their removal not yet asked for):
/// finished. At every start.
pub fn sweep_retired() -> Res<Vec<String>> {
    let mut done = Vec::new();
    for n in crate::dm::names()?.into_iter().filter(|n| crate::dm::is_retired(n)) {
        match crate::dm::retire(&n, &n) {
            Ok(Some(st)) if !st.only("error") || st.suspended => done.push(format!("{n}: retirement finished")),
            Ok(_) => {}
            Err(e) => done.push(format!("{n}: could not finish its retirement: {e}")),
        }
    }
    Ok(done)
}

/// Processes whose mount namespace still has the folder mounted (to say
/// why a device does not close).
fn holders(user: &str) -> String {
    let srcs = sources(user).unwrap_or_default();
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for e in rd.flatten() {
            let pid = e.file_name().to_string_lossy().into_owned();
            if !pid.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(mi) = std::fs::read_to_string(format!("/proc/{pid}/mountinfo")) {
                if has_source(&mi, &srcs) {
                    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
                    out.push(format!("{pid}:{}", comm.trim()));
                }
            }
            if out.len() >= 10 {
                break;
            }
        }
    }
    if out.is_empty() { "none found".into() } else { out.join(" ") }
}

/// Whether anything of the folder is open: its mount here, or a live
/// mapping. An error asking the kernel is an error (review L-c).
pub fn is_open(user: &str) -> Res<bool> {
    Ok(mounts::is_mounted(&home_of(user)) || live_mapping(user)?.is_some())
}

/// What an interrupted sign-in or sign-out leaves: the mapping still there
/// (open, or half retired) with the folder not mounted, or the folder
/// mounted with its file system already shut down (a sign-out cut short
/// after its first step). Taken down. Returns whether anything was.
pub fn clear_stale(user: &str) -> Res<bool> {
    let home = home_of(user);
    if is_closing(user)? {
        close(user)?;
        return Ok(true);
    }
    // A close that ended but was cut short before it took its mark away.
    let _ = std::fs::remove_file(closing_mark(user));
    crate::changed::ring();
    if mounts::is_mounted(&home) || live_mapping(user)?.is_none() {
        return Ok(false);
    }
    close(user)?;
    Ok(true)
}

/// Set (in memory, under /run) before a close shuts the file system down,
/// taken away once the mapping is gone: a close cut short is seen, and the
/// folder it leaves mounted, which gives only errors once shut down, is
/// not taken for a signed-in one. A power cut clears it with the rest.
fn closing_mark(user: &str) -> String {
    format!("{CLOSING}/{user}")
}

const CLOSING: &str = "/run/rouge/accounts/closing";

/// Whether a close of the folder was begun and is not finished: the mark is
/// there, and something of the folder is (a mount here, or its mapping).
pub fn is_closing(user: &str) -> Res<bool> {
    Ok(closing_seen(user, &closing_mark(user), STAGE)?.0)
}

/// `is_closing` for who says what the folder is: a mark or a shutdown point
/// that could not be looked for is an error, never "not closing".
pub fn is_closing_if_known(user: &str) -> Res<bool> {
    known(closing_seen(user, &closing_mark(user), STAGE)?)
}

fn known((is_closing, unread): (bool, Option<std::io::Error>)) -> Res<bool> {
    match unread {
        Some(e) if !is_closing => Err(format!("whether a close is under way cannot be read: {e}")),
        _ => Ok(is_closing),
    }
}

/// Whether a close is seen to be under way, and what could not be looked for.
fn closing_seen(user: &str, mark: &str, stage: &str) -> Res<(bool, Option<std::io::Error>)> {
    let (is_marked, unmarked) = match Path::new(mark).try_exists() {
        Ok(is_there) => (is_there, None),
        Err(e) => (false, Some(e)),
    };
    let (points, unlisted) = shut_points_in(stage, user);
    // A shutdown point left mounted is a close cut short too (review 5, F5).
    let is_closing = (is_marked && ([home_of(user), stage_of(user)].iter().any(|p| mounts::is_mounted(p)) || live_mapping(user)?.is_some()))
        || points.iter().any(|p| mounts::is_mounted(p));
    Ok((is_closing, unmarked.or(unlisted)))
}

// --- the in-folder copy -------------------------------------------------------

const COPY_MAX: u64 = 64 << 10;

/// The in-folder copy, read beneath the top level: no link followed, a
/// regular file, at most 64 KiB. Anything else is no copy.
pub fn read_folder_copy(top: &Path) -> Option<Record> {
    use std::io::Read;
    let t = sys::open_dir(&top.to_string_lossy()).ok()?;
    let fd = sys::open_beneath(t.as_raw_fd(), "rouge/record.json", libc::O_RDONLY | libc::O_NONBLOCK, Beneath::SameMount).ok()?;
    let st = sys::fstat(fd.as_raw_fd()).ok()?;
    if !sys::is_reg(&st) || st.st_size as u64 > COPY_MAX {
        return None;
    }
    let mut b = Vec::new();
    std::fs::File::from(fd).take(COPY_MAX).read_to_end(&mut b).ok()?;
    Record::from_json(&serde_json::from_slice(&b).ok()?).ok()
}

/// Write the in-folder copy beneath the top level.
pub fn write_folder_copy(top: &Path, rec: &Record) -> Res<()> {
    let data = serde_json::to_vec_pretty(&rec.folder_json()).map_err(|e| e.to_string())?;
    write_own(top, "record.json", &data).map_err(|e| format!("write the in-folder copy: {e}"))
}

/// The folder `rouge` beneath the top level, root's alone, opened without
/// following a link; made where `make` and there is none.
fn own_dir(top: &Path, make: bool) -> Res<Option<OwnedFd>> {
    let t = sys::open_dir(&top.to_string_lossy())?;
    let open = || sys::open_beneath(t.as_raw_fd(), "rouge", libc::O_RDONLY | libc::O_DIRECTORY, Beneath::SameMount);
    match open() {
        Ok(d) => Ok(Some(d)),
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) && !make => Ok(None),
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {
            let n = c("rouge")?;
            // SAFETY: a valid name in an open directory.
            if unsafe { libc::mkdirat(t.as_raw_fd(), n.as_ptr(), 0o700) } != 0 {
                return Err(io("mkdir rouge", std::io::Error::last_os_error()));
            }
            // The new name made durable, through a descriptor that can be.
            std::fs::File::open(format!("/proc/self/fd/{}", t.as_raw_fd())).and_then(|f| f.sync_all()).map_err(|e| io("sync the folder's top", e))?;
            open().map(Some).map_err(|e| io("open rouge", e))
        }
        Err(e) => Err(io("open rouge (it must be a directory in the folder's top level)", e)),
    }
}

/// Write `rouge/<name>`: a temporary file, synced and renamed over the name (a
/// link there is replaced, never followed), and the folder synced.
pub fn write_own(top: &Path, name: &str, data: &[u8]) -> Res<()> {
    let Some(dir) = own_dir(top, true)? else { return Err("open rouge".into()) };
    let df = dir.as_raw_fd();
    // SAFETY: plain calls on an open directory.
    unsafe {
        // In the service, which is root; the unit tests are not.
        if (libc::geteuid() == 0 && libc::fchown(df, 0, 0) != 0) || libc::fchmod(df, 0o700) != 0 {
            return Err(io("own rouge", std::io::Error::last_os_error()));
        }
    }
    let (tmp, name) = (c(&format!(".{name}.tmp"))?, c(name)?);
    // SAFETY: as above.
    unsafe { libc::unlinkat(df, tmp.as_ptr(), 0) };
    let r = (|| -> std::io::Result<()> {
        use std::io::Write;
        // SAFETY: openat beneath an open directory, never following a link.
        let fd = unsafe { libc::openat(df, tmp.as_ptr(), libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC, 0o600) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: a new descriptor.
        let mut f = unsafe { std::fs::File::from_raw_fd(fd) };
        f.write_all(data)?;
        f.sync_all()?;
        // SAFETY: both names are in the open directory.
        if unsafe { libc::renameat(df, tmp.as_ptr(), df, name.as_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        std::fs::File::from(dir.try_clone()?).sync_all()
    })();
    if r.is_err() {
        // What is left of it may be a key.
        // SAFETY: a valid name in an open directory.
        unsafe { libc::unlinkat(df, tmp.as_ptr(), 0) };
    }
    r.map_err(|e| io("write", e))
}

/// `rouge/<name>` read into `buf`, as much as it holds: how many bytes, or None
/// where there is no regular file there. No link is followed.
pub fn read_own(top: &Path, name: &str, buf: &mut [u8]) -> Res<Option<usize>> {
    use std::io::Read;
    let Some(dir) = own_dir(top, false)? else { return Ok(None) };
    let fd = match sys::open_beneath(dir.as_raw_fd(), name, libc::O_RDONLY | libc::O_NONBLOCK, Beneath::SameMount) {
        Ok(fd) => fd,
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => return Ok(None),
        Err(e) => return Err(io(name, e)),
    };
    if !sys::is_reg(&sys::fstat(fd.as_raw_fd()).map_err(|e| io(name, e))?) {
        return Ok(None);
    }
    let (mut f, mut n) = (std::fs::File::from(fd), 0);
    while n < buf.len() {
        match f.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(more) => n += more,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(io(name, e)),
        }
    }
    Ok(Some(n))
}

/// `rouge/<name>` removed, durably. Nothing where there is none.
pub fn remove_own(top: &Path, name: &str) -> Res<()> {
    let Some(dir) = own_dir(top, false)? else { return Ok(()) };
    let n = c(name)?;
    // SAFETY: a valid name in an open directory.
    if unsafe { libc::unlinkat(dir.as_raw_fd(), n.as_ptr(), 0) } != 0 {
        let e = std::io::Error::last_os_error();
        return if e.raw_os_error() == Some(libc::ENOENT) { Ok(()) } else { Err(io(name, e)) };
    }
    std::fs::File::from(dir).sync_all().map_err(|e| io(name, e))
}

// --- the images ---------------------------------------------------------------

pub struct Disk {
    /// The images directory (the users' partition).
    pub home: PathBuf,
}

impl Disk {
    fn dir(&self) -> Res<std::fs::File> {
        std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(&self.home)
            .map_err(|e| format!("{}: {e}", self.home.display()))
    }

    /// At start-up: the images directory is root's alone, whatever its mode
    /// on the disk says.
    pub fn prepare(&self) -> Res<()> {
        let d = self.dir()?;
        // SAFETY: plain calls on an open directory.
        unsafe {
            if libc::fchown(d.as_raw_fd(), 0, 0) != 0 || libc::fchmod(d.as_raw_fd(), 0o700) != 0 {
                return Err(io(&format!("own {}", self.home.display()), std::io::Error::last_os_error()));
            }
        }
        Ok(())
    }

    /// Open the entry `name` of the images directory: never through a link,
    /// and only if it is a regular file.
    /// The user's image file (never through a link, a regular file with one
    /// name).
    pub fn image(&self, user: &str) -> Res<std::fs::File> {
        self.open_image(&format!("{user}.home"))
    }

    fn open_image(&self, name: &str) -> Res<std::fs::File> {
        self.open_image_as(name, libc::O_RDWR)
    }

    /// `access`: O_RDWR, or O_RDONLY for a header that nothing may change.
    fn open_image_as(&self, name: &str, access: libc::c_int) -> Res<std::fs::File> {
        let d = self.dir()?;
        let n = c(name)?;
        // SAFETY: openat beneath an open directory; O_NOFOLLOW refuses a
        // link, O_NONBLOCK keeps a FIFO from blocking the open.
        let fd = unsafe { libc::openat(d.as_raw_fd(), n.as_ptr(), access | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC) };
        if fd < 0 {
            let e = std::io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::ELOOP) {
                return Err(format!("{NOT_AN_IMAGE}: {name} is a link"));
            }
            return Err(io(&format!("open {name}"), e));
        }
        // SAFETY: a new descriptor.
        let f = unsafe { std::fs::File::from_raw_fd(fd) };
        let st = sys::fstat(fd).map_err(|e| io(name, e))?;
        if !sys::is_reg(&st) {
            return Err(format!("{NOT_AN_IMAGE}: {name} is not a regular file"));
        }
        // A second name for the same file (a hard link made offline, maybe
        // to another account's image) is refused (security re-review
        // finding 7).
        if st.st_nlink != 1 {
            return Err(format!("{NOT_AN_IMAGE}: {name} has {} names", st.st_nlink));
        }
        Ok(f)
    }

    fn unlink(&self, d: &std::fs::File, name: &str) -> Res<bool> {
        let n = c(name)?;
        crate::space::removing(|| {
            // SAFETY: unlinkat removes the entry itself, link or not.
            if unsafe { libc::unlinkat(d.as_raw_fd(), n.as_ptr(), 0) } != 0 {
                let e = std::io::Error::last_os_error();
                if e.raw_os_error() == Some(libc::ENOENT) {
                    return Ok(false);
                }
                return Err(io(&format!("remove {name}"), e));
            }
            Ok(true)
        })
    }

    /// The image's LUKS2 header, opened from the image file (spec 26
    /// section 18.1 checks a secret on it before it is opened).
    pub fn device(&self, user: &str) -> Res<Device> {
        let n = format!("{user}.home");
        Device::open(self.open_image(&n)?, &n)
    }

    fn list(&self, suffix: &str) -> Res<Vec<String>> {
        // An entry that cannot be read is an error, not skipped (crash
        // re-check, finding 5).
        let mut v = Vec::new();
        for e in std::fs::read_dir(&self.home).map_err(|e| format!("{}: {e}", self.home.display()))? {
            let e = e.map_err(|e| format!("{}: {e}", self.home.display()))?;
            let t = e.file_type().map_err(|err| format!("{}: {err}", e.path().display()))?;
            if !t.is_file() {
                continue;
            }
            if let Some(n) = e.file_name().to_str().and_then(|n| n.strip_suffix(suffix)) {
                if crate::util::valid_name(n) {
                    v.push(n.to_string());
                }
            }
        }
        v.sort();
        Ok(v)
    }
}

/// The file system a new folder starts with, for an image of `size` bytes:
/// the smallest, so that an account nobody has signed in to holds no more. It
/// is given its share at its sign-ins.
fn initial_fs(size: u64) -> u64 {
    crate::space::MIN_FS.min(size.saturating_sub(HEADER_BYTES as u64) & !(crate::space::PIECE - 1))
}

/// The file system `begin` set aside: the allocated run of the image from
/// the data segment's start (up to the first hole), whole pieces.
fn made_fs(f: &std::fs::File) -> Res<u64> {
    let len = crate::space::file_len(f)?;
    let start = HEADER_BYTES as u64;
    // A file system with no FIEMAP (tmpfs, in tests): what `begin` asked for.
    // Only when FIEMAP is not supported (review 5, F8): any other error is one.
    let holes = match crate::space::holes(f, start, len) {
        Ok(h) => h,
        Err(e) if e.contains(&std::io::Error::from_raw_os_error(libc::EOPNOTSUPP).to_string()) => return Ok(initial_fs(len)),
        Err(e) => return Err(e),
    };
    let end = holes.first().map(|h| h.0).unwrap_or(len);
    let fs = end.saturating_sub(start) & !(crate::space::PIECE - 1);
    if fs < initial_fs(len) {
        return Err(format!("only {} MiB of the new image is set aside", fs >> 20));
    }
    Ok(fs.min(initial_fs(len)))
}

fn set_nocow(f: &std::fs::File) -> Res<()> {
    let mut flags: libc::c_long = 0;
    // SAFETY: FS_IOC_GETFLAGS/SETFLAGS read and write one long.
    unsafe {
        if libc::ioctl(f.as_raw_fd(), FS_IOC_GETFLAGS, &mut flags) != 0 {
            return Err(format!("get file flags: {}", std::io::Error::last_os_error()));
        }
        flags |= FS_NOCOW_FL;
        if libc::ioctl(f.as_raw_fd(), FS_IOC_SETFLAGS, &flags) != 0 {
            return Err(format!("set no copy-on-write: {}", std::io::Error::last_os_error()));
        }
    }
    Ok(())
}

/// Remove /home/<user> (memory) if it is there and nothing is mounted on it.
fn remove_mount_point(user: &str) {
    if mounts::is_mounted(&home_of(user)) {
        return;
    }
    if let (Ok(h), Ok(n)) = (sys::open_dir(HOMES), c(user)) {
        // SAFETY: rmdir of an entry of an open directory.
        unsafe { libc::unlinkat(h.as_raw_fd(), n.as_ptr(), libc::AT_REMOVEDIR) };
    }
}

impl Images for Disk {
    fn names(&self) -> Res<Vec<String>> {
        self.list(".home")
    }

    fn unfinished(&self) -> Res<Vec<String>> {
        self.list(".home.new")
    }

    fn exists(&self, user: &str) -> Res<bool> {
        let d = self.dir()?;
        let n = format!("{user}.home");
        match sys::stat_at(d.as_raw_fd(), &n) {
            Ok(st) if sys::is_reg(&st) && st.st_nlink == 1 => Ok(true),
            Ok(st) if sys::is_reg(&st) => Err(format!("{NOT_AN_IMAGE}: {n} has {} names", st.st_nlink)),
            Ok(_) => Err(format!("{NOT_AN_IMAGE}: {n} is not a regular file")),
            Err(e) if e.raw_os_error() == Some(libc::ENOENT) => Ok(false),
            Err(e) => Err(io(&n, e)),
        }
    }

    fn open(&self, user: &str) -> Res<Box<dyn Keys>> {
        let n = format!("{user}.home");
        Ok(Box::new(Device::open(self.open_image(&n)?, &n)?))
    }

    fn open_to_read(&self, user: &str) -> Res<Box<dyn Keys>> {
        let n = format!("{user}.home");
        Ok(Box::new(Device::open(self.open_image_as(&n, libc::O_RDONLY)?, &n)?))
    }

    fn begin(&self, user: &str, size: u64) -> Res<()> {
        let d = self.dir()?;
        let n = format!("{user}.home.new");
        self.unlink(&d, &n)?;
        let cn = c(&n)?;
        // SAFETY: a new file beneath an open directory, never through a link.
        let fd = unsafe { libc::openat(d.as_raw_fd(), cn.as_ptr(), libc::O_RDWR | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC, 0o600) };
        if fd < 0 {
            return Err(io(&format!("create {n}"), std::io::Error::last_os_error()));
        }
        // SAFETY: a new descriptor.
        let f = unsafe { std::fs::File::from_raw_fd(fd) };
        set_nocow(&f)?;
        // A multiple of 4096 (`parse_size`, `partition_size`), as the
        // payload's offset is, and no growth passes it: libcryptsetup
        // formats no other length, so no image has one.
        f.set_len(size).map_err(|e| format!("size {n}: {e}"))?;
        // The header region and the first file system, allocated in pieces
        // (D155, `space::STEP`): the file system is made at that size, so every
        // block it can use is set aside.
        let fs = initial_fs(size);
        // One hold of the space lock across the room made, the measure and
        // the allocation, so the space manager cannot hand the same free
        // space to an open folder in between (review 2, finding 5).
        // Bounded (review 5, F9): the administrators' lock is held.
        let _space = crate::space::lock_within(crate::space::FOLDER_WAIT).ok_or("Busy: the space of the partition is being rearranged; try again")?;
        let least = HEADER_BYTES as u64 + fs;
        let given = crate::space::make_room_locked(least);
        if !given.is_empty() {
            rouge_peer::log!("{user}: room made for a new folder: {given:?}");
        }
        // It may come out of half the reserve, never out of a floor held for
        // an update.
        let (psize, pfree) = crate::space::partition()?;
        if pfree.saturating_sub(crate::space::creation_floor(psize)) < least {
            return Err(format!("NoDiskSpace: no room for a new folder (the partition has {} MiB free)", pfree >> 20));
        }
        crate::space::allocate(&f, 0, least).map_err(|e| format!("{n}: {e}"))?;
        d.sync_all().map_err(|e| format!("fsync {}: {e}", self.home.display()))
    }

    fn format(&self, user: &str, volume_key: &[u8]) -> Res<Box<dyn Keys>> {
        let n = format!("{user}.home.new");
        Ok(Box::new(Device::format(self.open_image(&n)?, &n, volume_key, user)?))
    }

    fn populate(&self, user: &str, rec: &Record, secret: &[u8]) -> Res<Vec<String>> {
        let dm = new_dm_name(user)?;
        let n = format!("{user}.home.new");
        Device::open(self.open_image(&n)?, &n)?.activate(&dm, secret)?;
        let r = (|| -> Res<Vec<String>> {
            // -K: no trim of the device, which would punch the allocation
            // just made (measured, spec 31 E2); -b: the file system only as
            // large as what is allocated; 4 KiB sectors: one layout for 4 KiB
            // and 16 KiB page kernels (spec 36).
            let size = made_fs(&self.open_image(&n)?)?.to_string();
            crate::util::must("mkfs.btrfs", &["-q", "-f", "-K", "--sectorsize", "4096", "-b", &size, "-L", user, &crate::dm::node(&dm)?])?;
            let top = mount_top(user)?;
            layout(&top, rec)
        })();
        // Closed as at a sign-out: unmounted (which commits everything),
        // the mapping removed (or, if something took a copy of the mount
        // meanwhile, flushed, shut down and retired). A layout that may not
        // have been committed fails the creation, which is then undone
        // (review N2).
        let d = close(user);
        let entries = r?;
        if d?.data_may_be_lost {
            return Err(format!("{user}: the new folder's layout may not have been written; not created"));
        }
        Ok(entries)
    }

    fn commit(&self, user: &str) -> Res<()> {
        let d = self.dir()?;
        let (from, to) = (format!("{user}.home.new"), format!("{user}.home"));
        self.open_image(&from)?.sync_all().map_err(|e| format!("fsync {from}: {e}"))?;
        let (cf, ct) = (c(&from)?, c(&to)?);
        // SAFETY: both names in the open directory; an entry already at the
        // final name (put there by someone else) is never replaced.
        if unsafe { libc::renameat2(d.as_raw_fd(), cf.as_ptr(), d.as_raw_fd(), ct.as_ptr(), libc::RENAME_NOREPLACE) } != 0 {
            return Err(io(&format!("rename {from}"), std::io::Error::last_os_error()));
        }
        d.sync_all().map_err(|e| format!("fsync {}: {e}", self.home.display()))
    }

    fn remove(&self, user: &str) -> Res<()> {
        let d = self.dir()?;
        for n in [format!("{user}.home.new"), format!("{user}.home")] {
            self.unlink(&d, &n)?;
        }
        remove_mount_point(user);
        d.sync_all().map_err(|e| format!("fsync {}: {e}", self.home.display()))
    }

    fn remove_unfinished(&self, user: &str) -> Res<bool> {
        let d = self.dir()?;
        let gone = self.unlink(&d, &format!("{user}.home.new"))?;
        d.sync_all().map_err(|e| format!("fsync {}: {e}", self.home.display()))?;
        Ok(gone)
    }

    fn close(&self, user: &str) -> Res<bool> {
        clear_stale(user)
    }
}

/// The standard folders (D407), as xdg-user-dirs 0.20 names them: the three
/// that `layout` makes in `files`, and `files` itself for those that apps
/// save in, since nothing can be added to Home. Templates and Public
/// are "$HOME/", the format's way to say disabled: with `files`, a file manager
/// would offer every file there as a template and a sharing service would
/// share it all. The file is the person's from then on; nothing here reads it
/// or writes it again.
const USER_DIRS: &str = r#"XDG_DOCUMENTS_DIR="$HOME/files/Documents"
XDG_DOWNLOAD_DIR="$HOME/files/Downloads"
XDG_PROJECTS_DIR="$HOME/files/Projects"
XDG_DESKTOP_DIR="$HOME/files"
XDG_MUSIC_DIR="$HOME/files"
XDG_PICTURES_DIR="$HOME/files"
XDG_VIDEOS_DIR="$HOME/files"
XDG_PUBLICSHARE_DIR="$HOME/"
XDG_TEMPLATES_DIR="$HOME/"
"#;

/// The inside of a new folder, its top level mounted at `top`. The person has
/// no process yet and the stage is root's alone (0700), so nobody else can
/// put a link in the way of what is made here.
fn layout(top: &Path, rec: &Record) -> Res<Vec<String>> {
    let (uid, gid) = (rec.uid, rec.gid);
    let home = top.join("home");
    let sub = |p: &Path| crate::util::must("btrfs", &["-q", "subvolume", "create", &p.to_string_lossy()]).map(|_| ());
    sub(&home)?;
    let own = |p: &Path, u: u32, g: u32, mode: u32| -> Res<()> {
        std::os::unix::fs::chown(p, Some(u), Some(g)).map_err(|e| format!("chown {}: {e}", p.display()))?;
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).map_err(|e| format!("chmod {}: {e}", p.display()))
    };
    // The top: root's, group the user; nothing is added to it, renamed or
    // removed (home.rs). `trash` likewise.
    own(&home, 0, gid, 0o750)?;
    let dir = |p: &str, u: u32, mode: u32| -> Res<()> {
        let p = home.join(p);
        std::fs::create_dir(&p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
        own(&p, u, gid, mode)
    };
    for d in ["apps", "config"] {
        let p = home.join(d);
        sub(&p)?;
        own(&p, uid, gid, 0o700)?;
    }
    dir("files", uid, 0o700)?;
    dir("trash", 0, 0o750)?;
    dir("trash/files", uid, 0o700)?;
    dir("trash/info", uid, 0o700)?;
    // git uses $XDG_CONFIG_HOME/git/config only if it exists (spec 04
    // section 9.3); the XDG folders live in config/xdg.
    // The last three are the standard folders (D407), named in USER_DIRS.
    for d in ["config/xdg", "config/xdg/config", "config/xdg/config/git", "config/xdg/data", "config/xdg/state",
              "files/Documents", "files/Downloads", "files/Projects"] {
        let p = home.join(d);
        std::fs::create_dir_all(&p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
        own(&p, uid, gid, 0o700)?;
    }
    for (f, text) in [("git/config", ""), ("user-dirs.dirs", USER_DIRS)] {
        let p = home.join("config/xdg/config").join(f);
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
        own(&p, uid, gid, 0o600)?;
    }
    crate::session::at_creation(&home.to_string_lossy(), uid, gid)?;
    write_folder_copy(top, rec)?;
    let entries = mounts::root_entries(&home.to_string_lossy());
    // Last: nothing is made in the top or in `trash` after it.
    home::seal(&sys::open_dir_read(&home.to_string_lossy())?)?;
    if entries != ["apps", "config", "files", "trash"] {
        return Err(format!("unexpected entries in the root: {entries:?}"));
    }
    crate::util::must("sync", &["-f", &home.to_string_lossy()])?;
    Ok(entries)
}

/// Holes punched in the image of the open folder of `user` wherever its
/// file system has no chunk (read from its device tree), as an image of
/// the earlier, trimmed format had them.
#[cfg(test)]
pub(crate) fn punch_unallocated(image: &std::fs::File, user: &str) {
    const M: u64 = 1 << 20;
    let dev = crate::dm::node(&dm_name(user).unwrap()).unwrap();
    let out = std::process::Command::new("/bin/sh")
        .args(["-c", &format!("blockdev --flushbufs {dev}; btrfs inspect-internal dump-tree -t dev {dev}")])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    // The first MiB (the superblock) and the mirror at 64 MiB kept.
    let mut used = vec![(0, M), (64 * M, 65 * M)];
    let mut at: Option<u64> = None;
    for l in text.lines() {
        if let Some(i) = l.find("DEV_EXTENT ") {
            at = l[i + 11..].split(')').next().and_then(|x| x.trim().parse().ok());
        } else if let (Some(o), Some(i)) = (at, l.find(" length ")) {
            let len: u64 = l[i + 8..].split_whitespace().next().unwrap().parse().unwrap();
            used.push((o, o + len));
            at = None;
        }
    }
    assert!(used.len() > 2, "no device extent read: {text}");
    let dir = std::fs::File::open(format!("{}/files", home_of(user))).unwrap();
    let (size, _) = crate::space::dev_info(&dir).unwrap();
    used.push((size, size));
    used.sort();
    let mut end: u64 = 0;
    for (a, b) in used {
        let (from, to) = (end.div_ceil(M) * M, a / M * M);
        if to > from {
            crate::space::punch(image, HEADER_BYTES as u64 + from, HEADER_BYTES as u64 + to).unwrap();
        }
        end = end.max(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folders_file_taken_away_counts_as_a_change_of_space() {
        let d = std::env::temp_dir().join(format!("rouge-unlink-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("u.home"), "x").unwrap();
        let disk = Disk { home: d.clone() };
        let dir = std::fs::File::open(&d).unwrap();
        let made = crate::space::changes().0;
        assert!(disk.unlink(&dir, "u.home").unwrap());
        assert!(crate::space::changes().0 > made);
        assert!(!d.join("u.home").exists() && !disk.unlink(&dir, "u.home").unwrap());
        std::fs::remove_dir_all(&d).unwrap();
    }

    // Review finding 2: an image lookup that fails (here ENOTDIR) is an
    // error, not "no image".
    #[test]
    fn a_failed_image_lookup_is_an_error_not_absent() {
        let d = crate::store::temp_dir("exists");
        let f = d.join("not-a-dir");
        std::fs::write(&f, b"").unwrap();
        let r = Disk { home: f }.exists("u");
        assert!(r.is_err(), "a lookup that failed read as {r:?}");
        let disk = Disk { home: d.clone() };
        assert_eq!(format!("{:?}", disk.exists("u")), "Ok(false)");
        std::fs::write(d.join("u.home"), b"").unwrap();
        assert_eq!(format!("{:?}", disk.exists("u")), "Ok(true)");
        std::fs::remove_dir_all(&d).unwrap();
    }

    // Security re-review finding 7: an image with a second name is not an
    // image of this account; a wipe only removes the name.
    #[test]
    fn a_hard_linked_image_is_not_an_image() {
        let d = crate::store::temp_dir("nlink");
        std::fs::write(d.join("bob.home"), b"x").unwrap();
        std::fs::hard_link(d.join("bob.home"), d.join("alice.home")).unwrap();
        let disk = Disk { home: d.clone() };
        for u in ["alice", "bob"] {
            let r = disk.exists(u);
            assert!(matches!(&r, Err(e) if e.starts_with(NOT_AN_IMAGE)), "{u}: {r:?}");
            assert!(matches!(disk.open_image(&format!("{u}.home")), Err(e) if e.starts_with(NOT_AN_IMAGE)), "{u}");
        }
        std::fs::remove_file(d.join("alice.home")).unwrap();
        assert_eq!(format!("{:?}", disk.exists("bob")), "Ok(true)");
        std::fs::remove_dir_all(&d).unwrap();
    }

    // The stage must be a directory of its owner's (root, in the service),
    // closed to others; one that is open is closed, a link is not followed.
    #[test]
    fn a_stage_that_is_a_link_or_another_users_is_refused() {
        let d = crate::store::temp_dir("stage");
        let at = |n: &str| d.join(n).to_string_lossy().into_owned();
        let mode = |n: &str| std::fs::metadata(d.join(n)).unwrap().permissions().mode() & 0o7777;
        // SAFETY: geteuid has no preconditions and cannot fail.
        let me = unsafe { libc::geteuid() };
        for n in ["open", "target"] {
            std::fs::create_dir(d.join(n)).unwrap();
            std::fs::set_permissions(d.join(n), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        closed_to_others(&at("open"), me).unwrap();
        assert_eq!(mode("open"), 0o700);
        let r = closed_to_others(&at("open"), me + 1);
        assert!(matches!(&r, Err(e) if e.contains("not user")), "another user's: {r:?}");
        std::os::unix::fs::symlink(d.join("target"), d.join("link")).unwrap();
        assert!(closed_to_others(&at("link"), me).is_err(), "a link was followed");
        assert_eq!(mode("target"), 0o755, "the link's target was changed");
        std::fs::write(d.join("file"), b"").unwrap();
        assert!(closed_to_others(&at("file"), me).is_err(), "a file was taken");
        std::fs::remove_dir_all(&d).unwrap();
    }

    const ROOT: &str = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored";

    /// A tmpfs of its own for one test, unmounted (lazily) when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Scratch {
            let base = crate::store::temp_dir(tag);
            mount(Some("tmpfs"), &base.to_string_lossy(), Some("tmpfs"), 0, None).unwrap();
            Scratch(base)
        }
        fn p(&self, rel: &str) -> String {
            format!("{}/{rel}", self.0.display())
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let t = CString::new(self.0.to_string_lossy().as_bytes()).unwrap();
            // SAFETY: a valid path.
            unsafe { libc::umount2(t.as_ptr(), libc::MNT_DETACH) };
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn mode(p: &str) -> u32 {
        std::fs::metadata(p).unwrap().permissions().mode() & 0o7777
    }

    /// `f` in a thread, given `secs` to return.
    fn within<T: Send + 'static>(secs: u64, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
        rx.recv_timeout(Duration::from_secs(secs)).ok()
    }

    // Security review finding 5: the folder's top level is the owner's to
    // change offline; the in-folder copy never follows a link out of it.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn the_folder_copy_never_follows_a_link() {
        let _ = ROOT;
        let s = Scratch::new("copy");
        let target = s.p("target");
        std::fs::create_dir(&target).unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755)).unwrap();
        let top = s.p("top");
        std::fs::create_dir(&top).unwrap();
        std::os::unix::fs::symlink(&target, format!("{top}/rouge")).unwrap();
        let _ = write_folder_copy(Path::new(&top), &crate::record::sample("u1"));
        assert_eq!(mode(&target), 0o755, "a directory outside the folder was chmodded");
        assert!(!Path::new(&format!("{target}/record.json")).exists(), "written outside the folder");
        // Reading: a link to a record elsewhere is not read.
        let top2 = s.p("top2");
        std::fs::create_dir_all(format!("{top2}/rouge")).unwrap();
        let elsewhere = s.p("elsewhere.json");
        std::fs::write(&elsewhere, serde_json::to_vec(&crate::record::sample("u1").to_json()).unwrap()).unwrap();
        std::os::unix::fs::symlink(&elsewhere, format!("{top2}/rouge/record.json")).unwrap();
        assert!(read_folder_copy(Path::new(&top2)).is_none(), "a link out of the folder was read");
    }

    /// A top as a folder's, on memory, mounted and marked, with `files` made by
    /// `make`.
    fn top_with(s: &Scratch, make: impl FnOnce(&str)) -> String {
        let home = s.p("home");
        for d in ["apps", "config"] {
            std::fs::create_dir_all(format!("{home}/{d}")).unwrap();
        }
        make(&format!("{home}/files"));
        mount(Some(&home), &home, None, libc::MS_BIND, None).unwrap();
        let c = CString::new(home.clone()).unwrap();
        // SAFETY: a valid path and name, a value of the length given.
        let r = unsafe { libc::setxattr(c.as_ptr(), home::MARK.as_ptr(), home::LAYOUT.as_ptr().cast(), home::LAYOUT.len(), 0) };
        assert_eq!(r, 0, "{}", std::io::Error::last_os_error());
        home
    }

    // Security review finding 5: a folder that is a link is refused, and
    // nothing is looked at where it points.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_folder_that_is_a_link_is_refused() {
        let s = Scratch::new("link");
        let target = s.p("target");
        std::fs::create_dir(&target).unwrap();
        let home = top_with(&s, |f| std::os::unix::fs::symlink(&target, f).unwrap());
        let e = home::ensure_mounted(&home, Some((4242, 4242))).unwrap_err();
        assert!(e.contains("(`files`)"), "a folder that is a link was accepted: {e}");
    }

    // Security review finding 5: a FIFO in place of a folder is refused at
    // once.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_fifo_in_place_of_a_folder_is_refused_without_waiting() {
        let s = Scratch::new("fifo");
        let home = top_with(&s, |f| {
            let c = CString::new(f).unwrap();
            // SAFETY: a valid path.
            assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        });
        let r = within(5, move || home::ensure_mounted(&home, None).is_err());
        assert_eq!(r, Some(true), "a FIFO in place of a folder was accepted (or waited on)");
    }

    /// The first word of `what`, done by the person (`uid`) or by root, refused
    /// by the immutable attribute.
    fn refused(uid: Option<u32>, what: &str) {
        let as_person = uid.map(|u| format!("setpriv --reuid={u} --regid={u} --clear-groups ")).unwrap_or_default();
        let s = std::process::Command::new("/bin/sh").args(["-c", &format!("{as_person}{what}")]).output().unwrap();
        assert!(!s.status.success(), "{uid:?} {what}: done");
    }

    /// The mounts at or below `path`, with their options.
    fn mounted_at(path: &str) -> Vec<(String, String)> {
        std::fs::read_to_string("/proc/self/mountinfo").unwrap().lines().filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            (f[4] == path || f[4].starts_with(&format!("{path}/"))).then(|| (f[4].to_string(), f[5].to_string()))
        }).collect()
    }

    // T2983 (D577): one mount at Home, in which a move to the Trash is one rename;
    // nobody, root included, adds, renames or removes in Home or in `trash`; what
    // of the Trash is missing is made again, and a missing `files` is refused.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_home_is_one_mount_that_nobody_can_change() {
        use std::os::unix::fs::MetadataExt;
        let images = crate::store::temp_dir("t2983");
        fresh_paths();
        let disk = Disk { home: images.clone() };
        let user = "t2983u";
        let (vk, uid) = (signed_in_folder(&disk, user, b"known"), 1000);
        let home = home_of(user);
        let h = home.as_str();
        assert_eq!(mounts::root_entries(h), ["apps", "config", "files", "trash"]);
        let at = mounted_at(h);
        assert_eq!(at.len(), 1, "{at:?}");
        for o in ["rw", "nosuid", "nodev"] {
            assert!(at[0].1.split(',').any(|x| x == o), "{o}: {}", at[0].1);
        }
        let stat = |p: &str| std::fs::symlink_metadata(format!("{h}{p}")).unwrap();
        for (p, owner, mode) in [("", 0, 0o750), ("/trash", 0, 0o750), ("/files", uid, 0o700), ("/trash/files", uid, 0o700), ("/trash/info", uid, 0o700)] {
            assert_eq!((stat(p).uid(), stat(p).gid(), stat(p).mode() & 0o7777), (owner, 1000, mode), "{p:?}");
        }
        assert!(home::locked(h));
        for who in [Some(uid), None] {
            for what in ["touch {h}/new", "mkdir {h}/newdir", "mv {h}/files {h}/other", "rmdir {h}/trash", "mv {h}/trash {h}/files/t",
                         "touch {h}/trash/new", "mkdir {h}/trash/newdir", "mv {h}/trash/info {h}/files/i", "rmdir {h}/trash/info", "chmod 777 {h}"] {
                refused(who, &what.replace("{h}", h));
            }
        }
        // One rename, there and back, by the person; across `apps` it is not.
        let person = format!("setpriv --reuid={uid} --regid={uid} --clear-groups");
        sh(&format!("{person} sh -c 'mkdir {h}/files/d && echo x > {h}/files/d/f'"));
        let ino = stat("/files/d").ino();
        std::fs::rename(format!("{h}/files/d"), format!("{h}/trash/files/d")).unwrap();
        std::fs::rename(format!("{h}/trash/files/d"), format!("{h}/files/d")).unwrap();
        assert_eq!(stat("/files/d").ino(), ino);
        let e = std::fs::rename(format!("{h}/files/d"), format!("{h}/apps/d")).unwrap_err();
        assert_eq!(e.raw_os_error(), Some(libc::EXDEV), "{e}");

        // Made again at a sign-in, what of the Trash is missing; also one that a
        // cut left root's, and the attribute taken away is put back.
        close(user).unwrap();
        sh("udevadm settle -t 10");
        activate(&disk, user, &vk);
        let top = mount_top(user).unwrap();
        let t = top.join("home").display().to_string();
        sh(&format!("chattr -i {t} {t}/trash && rm -r {t}/trash && chmod 755 {t} && chown {uid}:0 {t}"));
        attach(user, Some((uid, 1000))).unwrap();
        for p in ["/trash", "/trash/files", "/trash/info"] {
            assert_eq!(stat(p).uid(), if p == "/trash" { 0 } else { uid }, "{p}");
        }
        assert_eq!((stat("").uid(), stat("").gid(), stat("").mode() & 0o7777), (0, 1000, 0o750));
        assert!(home::locked(h));
        // Append-only stops the same changes, and is taken away with the rest.
        sh(&format!("chattr -i {h} {h}/trash && chmod 755 {h}/trash && chattr +a {h}/trash {h}"));
        home::ensure_mounted(h, Some((uid, 1000))).unwrap();
        assert_eq!((stat("/trash").mode() & 0o7777, home::locked(h)), (0o750, true));
        // Something mounted on one of the folders keeps nobody out.
        sh(&format!("mount -t tmpfs none {h}/files"));
        let mounted = home::ensure_mounted(h, Some((uid, 1000)));
        sh(&format!("umount {h}/files"));
        mounted.unwrap();
        // Whose folder it is: the top's group, whatever `files` says. A group
        // that no account has is refused.
        sh(&format!("chown 1999:1999 {h}/files"));
        assert_eq!(home::person_of(h), Ok(1000));
        sh(&format!("chown {uid}:1000 {h}/files && chattr -ia {h} && chgrp 0 {h}"));
        assert!(home::person_of(h).is_err());
        home::ensure_mounted(h, Some((uid, 1000))).unwrap();
        sh(&format!("chattr -i {h} {h}/trash && rmdir {h}/trash/info && mkdir -m 700 {h}/trash/info"));
        assert!(!home::locked(h));
        home::ensure_mounted(h, Some((uid, 1000))).unwrap();
        assert_eq!((stat("/trash/info").uid(), home::locked(h)), (uid, true));
        // A link where the Trash is to be keeps nobody out, and is not followed.
        sh(&format!("chattr -i {h} {h}/trash && rm -r {h}/trash && ln -s files {h}/trash"));
        home::ensure_mounted(h, Some((uid, 1000))).unwrap();
        assert!(home::locked(h) && !std::path::Path::new(&format!("{h}/files/info")).exists());
        // A Trash that cannot be locked keeps nobody out, and the top is
        // locked all the same.
        sh(&format!("chattr -ia {h} && rm {h}/trash && btrfs -q subvolume create {h}/trash && mkdir -m 700 {h}/trash/files {h}/trash/info \
                     && chown {uid}:1000 {h}/trash/files {h}/trash/info && chown 0:1000 {h}/trash && chmod 750 {h}/trash \
                     && btrfs property set -ts {h}/trash ro true"));
        home::ensure_mounted(h, Some((uid, 1000))).unwrap();
        sh(&format!("lsattr -d {h} | cut -d' ' -f1 | grep -q i && btrfs property set -ts {h}/trash ro false"));
        // A missing `files` is refused by name, and not made.
        sh(&format!("chattr -i {h} && rm -r {h}/files"));
        let e = home::ensure_mounted(h, Some((uid, 1000))).unwrap_err();
        assert!(e.contains("(`files`)"), "{e}");
        assert!(!std::path::Path::new(&format!("{h}/files")).exists(), "made again");
        unmount_top(user).unwrap();
        close(user).unwrap();
        let _ = std::fs::remove_dir_all(&images);
    }

    // T2983: the mark on the top is the truth at the opening. A folder of an
    // earlier layout has none there; nothing of it is mounted at Home.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_folder_without_this_layouts_mark_is_not_opened() {
        let images = crate::store::temp_dir("t2983m");
        fresh_paths();
        let disk = Disk { home: images.clone() };
        let user = "t2983m";
        let vk = signed_in_folder(&disk, user, b"");
        close(user).unwrap();
        for (mark, word) in [(None, "does not say which layout"), (Some("4"), "newer version"), (Some("2"), "newer version")] {
            activate(&disk, user, &vk);
            let t = mount_top(user).unwrap().join("home").display().to_string();
            sh(&format!("chattr -i {t}"));
            let path = CString::new(t.clone()).unwrap();
            // SAFETY: a valid path and name, a value of the length given.
            let r = unsafe {
                match mark {
                    Some(m) => libc::setxattr(path.as_ptr(), home::MARK.as_ptr(), m.as_ptr().cast(), m.len(), 0),
                    None => libc::removexattr(path.as_ptr(), home::MARK.as_ptr()),
                }
            };
            assert_eq!(r, 0, "{}", std::io::Error::last_os_error());
            let e = attach(user, Some((1000, 1000))).unwrap_err();
            assert!(e.contains(word) && !e.contains("nothing") && !mounts::is_mounted(&home_of(user)), "{mark:?}: {e}");
            unmount_top(user).unwrap();
            close(user).unwrap();
        }
        // Refused for another reason than the mark: nothing mounted either.
        activate(&disk, user, &vk);
        let t = mount_top(user).unwrap().join("home").display().to_string();
        let path = CString::new(t.clone()).unwrap();
        // SAFETY: a valid path and name, a value of the length given.
        let r = unsafe { libc::setxattr(path.as_ptr(), home::MARK.as_ptr(), home::LAYOUT.as_ptr().cast(), home::LAYOUT.len(), 0) };
        assert_eq!(r, 0, "{}", std::io::Error::last_os_error());
        sh(&format!("rm -r {t}/files"));
        let e = attach(user, Some((1000, 1000))).unwrap_err();
        assert!(e.contains("(`files`)") && !mounts::is_mounted(&home_of(user)), "{e}");
        unmount_top(user).unwrap();
        close(user).unwrap();
        let _ = std::fs::remove_dir_all(&images);
    }

    // Nor does one given up before its flush take the warning away; a mark
    // without one goes.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_close_given_up_keeps_an_earlier_warning() {
        let user = "givenup";
        let home = home_of(user);
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(CLOSING).unwrap();
        sh(&format!("mount -t tmpfs tmpfs {home}"));
        for (mark, is_kept) in [(LOST, true), (b"".as_slice(), false)] {
            std::fs::write(closing_mark(user), mark).unwrap();
            let e = close_with(user, None, Instant::now(), |_, _| Ok(())).unwrap_err();
            assert!(e.contains("its flush"), "{e}");
            assert_eq!(std::fs::read(closing_mark(user)).ok(), is_kept.then(|| mark.to_vec()));
            let _ = std::fs::remove_file(closing_mark(user));
        }
        sh(&format!("umount {home}"));
        let _ = std::fs::remove_dir(&home);
    }

    // A close that cannot be looked for is not "none".
    #[test]
    fn what_cannot_be_looked_for_is_not_taken_for_no_close() {
        let dir = crate::store::temp_dir("closing-unread");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("file");
        std::fs::write(&file, b"").unwrap();
        let (under, missing) = (file.join("x").display().to_string(), dir.join("none").display().to_string());
        let says = |mark: &str, stage: &str| known(closing_seen("nobody", mark, stage).unwrap());
        assert_eq!(says(&missing, &missing), Ok(false));
        assert!(says(&under, &missing).is_err());
        assert!(says(&missing, &file.display().to_string()).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // A close that stops after its flush failed keeps the warning for the one
    // that finishes it.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_close_that_stops_after_a_failed_flush_keeps_the_warning() {
        let images = crate::store::temp_dir("t2983l");
        fresh_paths();
        let disk = Disk { home: images.clone() };
        let user = "t2983l";
        signed_in_folder(&disk, user, b"");
        sh(&format!("mount -o remount,bind,ro {}", home_of(user)));
        let e = close_with(user, None, Instant::now() + Duration::from_secs(60), |_, _| Err("stopped here".into())).unwrap_err();
        assert_eq!(e, "stopped here");
        assert_eq!(std::fs::read(closing_mark(user)).unwrap(), LOST);
        assert!(close(user).unwrap().data_may_be_lost);
        let _ = std::fs::remove_dir_all(&images);
    }

    /// A folder made, signed in and filled as the service does it, on an
    /// image in `dir`, with `known` written in `files`. Returns its volume key.
    fn signed_in_folder(disk: &Disk, user: &str, known: &[u8]) -> crate::steps::VolumeKey {
        use crate::steps::Kdf;
        let vk = crate::steps::VolumeKey::new(crate::store::random(64).unwrap());
        disk.begin(user, 512 << 20).unwrap();
        let keys = disk.format(user, vk.bytes()).unwrap();
        keys.add_slot(0, vk.bytes(), b"pw", Kdf::Fast).unwrap();
        drop(keys);
        let mut rec = crate::record::sample(user);
        rec.uid = 1000;
        disk.populate(user, &rec, b"pw").unwrap();
        disk.commit(user).unwrap();
        sign_in(disk, user, &vk);
        std::fs::write(format!("{}/files/known", home_of(user)), known).unwrap();
        vk
    }

    // The standard folders (D407): the three and the file that names them,
    // the person's own, whole at the first sign-in.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_new_folder_has_the_standard_folders() {
        use std::os::unix::fs::MetadataExt;
        let images = crate::store::temp_dir("d407");
        fresh_paths();
        let disk = Disk { home: images.clone() };
        let user = "d407u";
        signed_in_folder(&disk, user, b"");
        let home = PathBuf::from(home_of(user));
        let top = std::fs::metadata(home.join("files")).unwrap();
        for (p, mode) in [("files/Documents", 0o40700), ("files/Downloads", 0o40700), ("files/Projects", 0o40700),
                          ("config/xdg/config/user-dirs.dirs", 0o100600)] {
            let m = std::fs::symlink_metadata(home.join(p)).unwrap();
            assert_eq!((m.mode(), m.uid(), m.gid()), (mode, top.uid(), top.gid()), "{p}");
        }
        assert_eq!(std::fs::read_to_string(home.join("config/xdg/config/user-dirs.dirs")).unwrap(), USER_DIRS);
        close(user).unwrap();
        let _ = std::fs::remove_dir_all(&images);
    }

    fn sign_in(disk: &Disk, user: &str, vk: &crate::steps::VolumeKey) {
        disk.device(user).unwrap().activate_with_key(&new_dm_name(user).unwrap(), vk).unwrap();
        mount_top(user).unwrap();
        attach(user, None).unwrap();
        unmount_top(user).unwrap();
    }

    /// The folder open as `user`, nothing mounted.
    fn activate(disk: &Disk, user: &str, vk: &crate::steps::VolumeKey) -> String {
        sh("udevadm settle -t 10");
        disk.device(user).unwrap().activate_with_key(&new_dm_name(user).unwrap(), vk).unwrap();
        crate::dm::node(&dm_name(user).unwrap()).unwrap()
    }

    fn sh(command: &str) {
        let s = std::process::Command::new("/bin/sh").args(["-c", command]).status().unwrap();
        assert!(s.success(), "{command}: {s}");
    }

    /// Where on `dev` the tree block lies whose address the superblock has at
    /// `root` (80: of the trees; 96: of the log), every copy of it.
    fn tree_blocks(dev: &str, root: usize) -> Vec<u64> {
        use std::os::unix::fs::FileExt;
        let f = std::fs::File::open(dev).unwrap();
        let mut sb = [0u8; 104];
        f.read_exact_at(&mut sb, SUPERBLOCK).unwrap();
        let address = &sb[root..root + 8];
        assert_ne!(address, [0; 8], "no tree there");
        let (mut block, mut at, mut found) = (vec![0u8; 1 << 20], 0u64, Vec::new());
        loop {
            let n = f.read_at(&mut block, at).unwrap();
            if n == 0 {
                break;
            }
            // A tree block says its file system and its own address.
            for o in (0..n.saturating_sub(4095)).step_by(4096) {
                if block[o + 32..o + 48] == sb[32..48] && block[o + 48..o + 56] == *address {
                    found.push(at + o as u64);
                }
            }
            at += n as u64;
        }
        assert!(!found.is_empty(), "the tree block is not on the device");
        found
    }

    /// Those blocks overwritten.
    fn damage(dev: &str, root: usize) {
        use std::os::unix::fs::FileExt;
        let blocks = tree_blocks(dev, root);
        let f = std::fs::OpenOptions::new().write(true).open(dev).unwrap();
        for at in blocks {
            f.write_all_at(&[0x5a; 4096], at).unwrap();
        }
        f.sync_all().unwrap();
    }

    /// A folder as a power cut leaves it, not open: `files/old` in its last
    /// commit, `files/last` only in its log.
    fn cut_folder(images: &std::path::Path, user: &str) -> (Disk, crate::steps::VolumeKey) {
        use std::io::Write;
        let disk = Disk { home: images.to_path_buf() };
        let vk = signed_in_folder(&disk, user, b"");
        let home = home_of(user);
        std::fs::write(format!("{home}/files/old"), b"old").unwrap();
        sh(&format!("sync -f {home}/files"));
        let mut last = std::fs::File::create(format!("{home}/files/last")).unwrap();
        last.write_all(b"last").unwrap();
        last.sync_all().unwrap();
        // The image as it is now, before the close commits.
        let (image, cut) = (images.join(format!("{user}.home")), images.join("cut"));
        sh(&format!("cp -p --sparse=always {} {}", image.display(), cut.display()));
        drop(last);
        close(user).unwrap();
        std::fs::rename(&cut, &image).unwrap();
        (disk, vk)
    }

    fn open_after(user: &str) -> (bool, bool) {
        attach(user, None).unwrap();
        unmount_top(user).unwrap();
        let has = |f: &str| std::path::Path::new(&format!("{}/files/{f}", home_of(user))).exists();
        (has("old"), has("last"))
    }

    fn mounts_without_its_log(user: &str, dev: &str) -> bool {
        let st = stage_of(user);
        std::fs::create_dir_all(&st).unwrap();
        let flags = libc::MS_RDONLY | libc::MS_NODEV | libc::MS_NOSUID;
        let ok = mount(Some(dev), &st, Some("btrfs"), flags, Some("rescue=nologreplay")).is_ok();
        if ok {
            unmount_top(user).unwrap();
        }
        ok
    }

    // Task T1621: a folder whose log cannot be played back opens with the
    // log set aside, once; so it does where the service ended between the
    // command and the mount, the mark made before both. The same folder cut
    // the same way and not damaged has its log played back.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_folder_whose_log_cannot_be_played_back_opens_without_it() {
        for ended_between in [false, true] {
            let images = crate::store::temp_dir("t1621");
            fresh_paths();
            let user = "t1621u";
            let (disk, vk) = cut_folder(&images, user);
            let (image, spare) = (images.join(format!("{user}.home")), images.join("spare"));
            sh(&format!("cp -p --sparse=always {} {}", image.display(), spare.display()));
            activate(&disk, user, &vk);
            let (_, set_aside) = mount_top_at_sign_in(user, |_| panic!("an undamaged log set aside")).unwrap();
            assert_eq!((set_aside, open_after(user)), (false, (true, true)));
            close(user).unwrap();
            std::fs::rename(&spare, &image).unwrap();

            let dev = activate(&disk, user, &vk);
            damage(&dev, 96);
            assert!(mount_top(user).is_err(), "the damaged log did not stop the mount");
            let mut marks = Vec::new();
            if ended_between {
                assert!(set_log_aside(user, &dev, "test", &mut |v| marks.push(v)).unwrap());
                assert!(!mounts::is_mounted(&stage_of(user)));
                close(user).unwrap();
                activate(&disk, user, &vk);
            }
            let (_, set_aside) = mount_top_at_sign_in(user, |v| marks.push(v)).unwrap();
            assert_eq!(set_aside, !ended_between);
            assert_eq!((marks, open_after(user)), (vec![true], (true, false)));
            close(user).unwrap();
            activate(&disk, user, &vk);
            assert!(!mount_top_at_sign_in(user, |_| panic!("set aside again")).unwrap().1);
            assert_eq!(open_after(user), (true, false));
            close(user).unwrap();
            let _ = std::fs::remove_dir_all(&images);
        }
    }

    // Task T1621: any other folder that does not open is not written to: the
    // trees' root damaged, with a good log, with a damaged one, and with none.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_folder_that_fails_for_another_reason_is_left_byte_for_byte() {
        for (log, damaged) in [(true, &[80][..]), (true, &[96, 80]), (false, &[80])] {
            let images = crate::store::temp_dir("t1621no");
            fresh_paths();
            let user = "t1621n";
            let image = images.join(format!("{user}.home"));
            let (disk, vk) = cut_folder(&images, user);
            let dev = activate(&disk, user, &vk);
            if !log {
                sh(&format!("btrfs rescue zero-log {dev}"));
            }
            for root in damaged {
                damage(&dev, *root);
            }
            assert_eq!(log_of(&dev).unwrap().is_some(), log);
            close(user).unwrap();
            let before = std::fs::read(&image).unwrap();
            activate(&disk, user, &vk);
            mount_top_at_sign_in(user, |_| panic!("set aside")).unwrap_err();
            close(user).unwrap();
            assert!(std::fs::read(&image).unwrap() == before, "a refused folder was written to (log: {log}, {damaged:?})");
            let _ = std::fs::remove_dir_all(&images);
        }
    }

    // Task T1621: a log on a device whose reads fail is not set aside, though
    // the folder mounts without it.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_log_that_the_device_fails_to_read_is_left_byte_for_byte() {
        use std::io::Write;
        let images = crate::store::temp_dir("t1621rd");
        fresh_paths();
        let user = "t1621r";
        let image = images.join(format!("{user}.home"));
        let (disk, vk) = cut_folder(&images, user);
        let before = std::fs::read(&image).unwrap();
        let dev = activate(&disk, user, &vk);
        // The mapping again with an error where the log's blocks are.
        let name = format!("t1621err-{}", std::process::id());
        let sectors = std::fs::File::open(&dev).unwrap().seek(SeekFrom::End(0)).unwrap() / 512;
        let (mut table, mut from) = (String::new(), 0);
        for at in tree_blocks(&dev, 96) {
            let at = at / 512;
            table += &format!("{from} {} linear {dev} {from}\n{at} 32 error\n", at - from);
            from = at + 32;
        }
        table += &format!("{from} {} linear {dev} {from}\n", sectors - from);
        let mut c = std::process::Command::new("dmsetup").args(["create", &name]).stdin(std::process::Stdio::piped()).spawn().unwrap();
        c.stdin.take().unwrap().write_all(table.as_bytes()).unwrap();
        assert!(c.wait().unwrap().success(), "{table}");
        sh("udevadm settle -t 10");
        let failing = format!("/dev/mapper/{name}");
        let works = mounts_without_its_log(user, &failing);
        let mut kernel = KernelLog::open().unwrap();
        let e = mount_top_checked(user, &failing, &mut |_| panic!("set aside")).map(|_| ());
        let said = kernel.read().unwrap();
        sh(&format!("dmsetup remove --retry {name}"));
        close(user).unwrap();
        assert!(works, "the folder did not mount without its log");
        assert!(e.is_err(), "it opened");
        let ours: Vec<&String> = said.iter().filter(|l| l.starts_with("BTRFS ")).collect();
        assert!(ours.iter().any(|l| l.contains("failed to read log tree")) && ours.iter().any(|l| l.contains(" errs: ")), "{ours:?}");
        assert!(std::fs::read(&image).unwrap() == before, "a folder on a failing device was written to");
        let _ = std::fs::remove_dir_all(&images);
    }

    #[test]
    fn only_the_kernels_word_on_the_log_puts_the_fault_on_it() {
        let lines = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let read = "BTRFS error (device dm-3): failed to read log tree with error: -EIO";
        let played = "BTRFS error (device dm-3 state EA): failed to recover log trees with error: -EUCLEAN";
        let other = "BTRFS error (device dm-3): open_ctree failed: -5";
        let none = "BTRFS error (device dm-3): bdev /dev/dm-3 errs: wr 0, rd 0, flush 0, corrupt 2, gen 0";
        let failed = "BTRFS error (device dm-3): bdev /dev/dm-3 errs: wr 0, rd 1, flush 0, corrupt 0, gen 0";
        assert!(names_the_log("dm-3", &[], &lines(&[none, read, other])));
        assert!(names_the_log("dm-3", &lines(&[read]), &lines(&[played])));
        assert!(!names_the_log("dm-3", &lines(&[read]), &lines(&[other])), "said of the first try only");
        assert!(!names_the_log("dm-3", &lines(&[failed]), &lines(&[read])));
        assert!(!names_the_log("dm-3", &[], &lines(&[failed, read])));
        assert!(!names_the_log("dm-3", &lines(&["_btrfs_printk: 7 callbacks suppressed"]), &lines(&[read])));
        assert!(!names_the_log("dm-30", &[], &lines(&[read])), "another device");
        assert!(!names_the_log("dm-3", &[], &lines(&["BTRFS error (device dm-3): log tree unreadable"])), "other words");
    }

    /// A process in a mount namespace of its own, holding a copy of every
    /// mount; killed when dropped, even when the test fails.
    struct Holder(std::process::Child);

    impl Holder {
        fn new() -> Holder {
            let c = std::process::Command::new("/usr/bin/unshare")
                .args(["-m", "--propagation", "private", "/usr/bin/sleep", "600"])
                .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
            std::thread::sleep(Duration::from_millis(500));
            Holder(c)
        }
        fn end(mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    impl Drop for Holder {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// After a retirement: no key of this image in a kernel keyring under
    /// libcryptsetup's description (review L-f), and no loop device left on
    /// the image. (The keys of the whole machine are listed: others may be
    /// there.)
    fn no_key_left(images: &std::path::Path, user: &str) {
        // The kernel frees an unlinked key asynchronously: given 5 s.
        let img = images.join(format!("{user}.home"));
        // The UUID in the LUKS2 header, which the key's description holds.
        let mut header = [0u8; 208];
        std::io::Read::read_exact(&mut std::fs::File::open(&img).unwrap(), &mut header).unwrap();
        let key = format!("cryptsetup:{}", std::str::from_utf8(&header[168..204]).unwrap());
        let t0 = Instant::now();
        let left = || std::fs::read_to_string("/proc/keys").unwrap_or_default().lines().any(|l| l.contains(&key));
        while left() && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(100));
        }
        let keys = std::fs::read_to_string("/proc/keys").unwrap_or_default();
        assert!(!keys.lines().any(|l| l.contains(&key)), "a keyring entry is left: {keys}");
        for e in std::fs::read_dir("/sys/block").unwrap().flatten() {
            let bf = e.path().join("loop/backing_file");
            if let Ok(b) = std::fs::read_to_string(&bf) {
                assert!(!b.trim().starts_with(&*img.to_string_lossy()), "{} still on the image", e.path().display());
            }
        }
    }

    /// A write into `path` whose source buffer faults into a userfaultfd
    /// nobody serves: the write stays in progress, holding the file system's
    /// write reference, until the returned descriptor is dropped (what a
    /// FUSE server that never answers does; review M1).
    fn stuck_write(path: &str) -> (std::os::fd::OwnedFd, std::thread::JoinHandle<isize>) {
        use std::os::fd::{FromRawFd, IntoRawFd};
        // SAFETY: plain system calls on memory and descriptors made here.
        unsafe {
            let u = libc::syscall(libc::SYS_userfaultfd, libc::O_CLOEXEC) as i32;
            assert!(u >= 0, "userfaultfd: {}", std::io::Error::last_os_error());
            let mut api = [0xAAu64, 0, 0];
            assert_eq!(libc::ioctl(u, 0xC018_AA3F_u32 as _, api.as_mut_ptr()), 0, "UFFDIO_API");
            // userfaultfd registers whole pages: the page size, not 4096 (16 KiB
            // on Apple Silicon kernels, spec 36).
            let ps = libc::sysconf(libc::_SC_PAGESIZE) as usize;
            let page = libc::mmap(std::ptr::null_mut(), ps, libc::PROT_READ | libc::PROT_WRITE,
                                  libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0);
            assert_ne!(page, libc::MAP_FAILED);
            let mut reg = [page as u64, ps as u64, 1, 0];
            assert_eq!(libc::ioctl(u, 0xC020_AA00_u32 as _, reg.as_mut_ptr()), 0, "UFFDIO_REGISTER");
            let f = std::fs::File::create(path).unwrap().into_raw_fd();
            let addr = page as usize;
            let t = std::thread::spawn(move || {
                let n = libc::write(f, addr as *const libc::c_void, ps);
                libc::close(f);
                n
            });
            std::thread::sleep(Duration::from_millis(500));
            (std::os::fd::OwnedFd::from_raw_fd(u), t)
        }
    }

    // Review 5, C2 and F8: a close's step is given up at its one bound, no
    // sooner; a slot is reserved for every running step and let go when it
    // ends; a step given up on is cleaned up when it ends (review L-7).
    #[test]
    fn a_step_is_given_up_at_its_bound_and_cleaned_up() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let ms = Duration::from_millis;
        let now = Instant::now;
        let sleeper = |d: Duration, v: u32| worker(now(), move || { std::thread::sleep(d); v }, |_| ()).unwrap();
        assert_eq!(sleeper(ms(300), 1).wait(Instant::now() + ms(2000)), Ok(1));
        let t0 = Instant::now();
        let r = sleeper(ms(1500), 2).wait(Instant::now() + ms(400));
        assert!(r.as_ref().is_err_and(|e| e.contains("ceiling")) && t0.elapsed() >= ms(400) && t0.elapsed() < ms(1400), "{r:?}");
        let cleaned = Arc::new(AtomicBool::new(false));
        let c2 = cleaned.clone();
        std::thread::sleep(ms(1300));
        let before = LEFT.load(Ordering::SeqCst);
        let job = worker(now(), move || { std::thread::sleep(ms(300)); 6 }, move |v| c2.store(v == 6, Ordering::SeqCst)).unwrap();
        assert_eq!(LEFT.load(Ordering::SeqCst), before + 1, "a running step holds no slot");
        assert!(job.wait(Instant::now() + ms(50)).is_err());
        let t0 = Instant::now();
        while !cleaned.load(Ordering::SeqCst) && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(ms(20));
        }
        assert!(cleaned.load(Ordering::SeqCst), "the abandoned result was not cleaned up");
        assert_eq!(LEFT.load(Ordering::SeqCst), before, "an ended step kept its slot");
        // No more than LEFT_MAX at once.
        let jobs: Vec<_> = (0..LEFT_MAX - before).map(|_| worker(now(), || std::thread::sleep(Duration::from_millis(500)), |_| ()).unwrap()).collect();
        assert!(worker(now(), || (), |_| ()).is_none(), "a step past the limit was started");
        // A ninth waits for a slot, within its deadline (review 6, item 2).
        let t0 = now();
        let ninth = worker(now() + ms(2000), || 9, |_| ()).expect("a slot within the deadline");
        assert!(t0.elapsed() >= ms(300), "the ninth started before a slot was free");
        assert_eq!(ninth.wait(now() + ms(1000)), Ok(9));
        drop(jobs);
    }

    // Review 6, item 3: the source field, parsed.
    #[test]
    fn a_holder_is_found_by_its_mount_source() {
        let srcs = vec!["/dev/mapper/home-ua".to_string(), "/dev/dm-3".to_string()];
        let line = |src: &str| format!("36 35 0:52 /home /home/ua rw,nodev - btrfs {src} rw,compress=zstd:1\n");
        assert!(has_source(&line("/dev/mapper/home-ua"), &srcs));
        assert!(has_source(&line("/dev/dm-3"), &srcs));
        assert!(!has_source(&line("/dev/mapper/home-uab"), &srcs));
        assert!(!has_source(&line("/dev/dm-30"), &srcs));
        // A device number or path elsewhere on the line is not the source.
        assert!(!has_source("36 35 253:3 /dev/dm-3 /x rw - tmpfs tmpfs rw\n", &srcs));
    }

    // Review 6, item 2: a flush thread is counted for its folder until its
    // descriptor is closed, and a close waits for it.
    #[test]
    fn a_flush_thread_is_counted_until_it_ends() {
        let user = "flushcount";
        let c = Flushing::new(user);
        assert!(!wait_flushes(user, Instant::now() + Duration::from_millis(100)));
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(c);
        });
        assert!(wait_flushes(user, Instant::now() + Duration::from_secs(5)));
        t.join().unwrap();
    }

    /// The service's paths, on fresh tmpfs mounts in this (private)
    /// namespace; a stage bind left by an earlier test dropped first.
    fn fresh_paths() {
        let _ = umount_all(STAGE, Duration::from_secs(1));
        for p in [HOMES, "/run/rouge/accounts"] {
            std::fs::create_dir_all(p).unwrap();
            mount(Some("tmpfs"), p, Some("tmpfs"), 0, None).unwrap();
        }
    }

    /// Mappings whose name starts with `prefix`, with their tables.
    fn mappings(prefix: &str) -> Vec<(String, Vec<String>)> {
        crate::dm::names().unwrap().into_iter().filter(|n| n.starts_with(prefix))
            .map(|n| { let t = crate::dm::state(&n).unwrap().map(|s| s.targets).unwrap_or_default(); (n, t) }).collect()
    }

    // Q144 (spec 26 section 6.6), on the real kernel: another mount
    // namespace keeps a copy of a signed-in folder's mounts. Sign-out still
    // succeeds; the holder can no longer read the folder (the file system is
    // shut down); no mapping of the folder has a crypt target (the volume key
    // is out of the kernel) and the name is free; the next sign-in opens the
    // folder with its data whole, and signs out normally; once the holder
    // ends, nothing is left mapped. A retirement cut short is finished.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_folder_held_by_another_namespace_is_closed_at_sign_out() {
        let images = crate::store::temp_dir("q144");
        // The service's paths, in this private namespace only.
        fresh_paths();
        let disk = Disk { home: images.clone() };
        let user = "q144u";
        let vk = signed_in_folder(&disk, user, b"the known content");
        let known = format!("{}/files/known", home_of(user));
        // The holder: a mount namespace of its own, a copy of every mount.
        // A large write just before the sign-out, held: flushed through the
        // stage before the shutdown, so kept (review N1).
        let big: Vec<u8> = (0..48u32 << 20).map(|i| (i.wrapping_mul(40503) >> 7) as u8).collect();
        std::fs::write(format!("{}/files/big-held", home_of(user)), &big).unwrap();
        let holder = Holder::new();
        let through = format!("/proc/{}/root{known}", holder.0.id());
        assert_eq!(std::fs::read(&through).unwrap(), b"the known content", "the holder's copy, before");
        let c = close(user).unwrap();
        assert!(c.shut_down && c.retired.is_some() && c.flushed == Some(true) && !c.data_may_be_lost, "{c:?}");
        assert!(!is_open(user).unwrap(), "still open: {c:?}");
        let r = std::fs::read(&through);
        assert!(r.is_err(), "the holder still reads the folder: {r:?}");
        let e = r.unwrap_err().raw_os_error();
        assert_eq!(e, Some(libc::EIO), "the holder's read fails, but not with EIO");
        let maps = mappings(&format!("{}.", dm_name(user).unwrap()));
        assert!(!maps.is_empty() && maps.iter().all(|(_, t)| t == &["error".to_string()]), "{maps:?}");
        no_key_left(&images, user);
        // The next sign-in, while the holder lives: the data whole, on a
        // file system of its own (not the holder's shut-down one).
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(&known).unwrap(), b"the known content");
        assert!(std::fs::read(format!("{}/files/big-held", home_of(user))).unwrap() == big, "the held write was lost");
        let here = crate::sys::stat_path(&home_of(user), true).unwrap().st_dev;
        let there = crate::sys::stat_path(&format!("/proc/{}/root{}", holder.0.id(), home_of(user)), true).unwrap().st_dev;
        assert_ne!(here, there, "the new sign-in got the holder's file system");
        std::fs::write(format!("{}/files/after", home_of(user)), b"x").unwrap();
        // A second holder while the first one's retired mapping (the same
        // file system ID) is still held: the mount for the shutdown reaches
        // the second holder's file system, not a new one (re-review, VM
        // question 1), and a write made just before is kept.
        let holder2 = Holder::new();
        let through2 = format!("/proc/{}/root{}/files/after", holder2.0.id(), home_of(user));
        assert_eq!(std::fs::read(&through2).unwrap(), b"x");
        let big2: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(97) >> 3) as u8).collect();
        std::fs::write(format!("{}/files/big-held2", home_of(user)), &big2).unwrap();
        let c = close(user).unwrap();
        assert!(c.shut_down && c.retired.is_some() && c.flushed == Some(true) && !c.data_may_be_lost, "{c:?}");
        let r = std::fs::read(&through2);
        assert_eq!(r.as_ref().map_err(|e| e.raw_os_error()).err(), Some(Some(libc::EIO)), "the second holder still reads: {r:?}");
        no_key_left(&images, user);
        sign_in(&disk, user, &vk);
        assert!(std::fs::read(format!("{}/files/big-held2", home_of(user))).unwrap() == big2, "the second held write was lost");
        holder2.end();
        // Not held this time: a plain unmount, which commits everything
        // (review N1), even a large write made just before.
        let big: Vec<u8> = (0..48u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        std::fs::write(format!("{}/files/big-unheld", home_of(user)), &big).unwrap();
        let c2 = close(user).unwrap();
        assert!(!c2.shut_down && c2.flushed.is_none() && !c2.data_may_be_lost && c2.retired.is_none(), "the second sign-out: {c2:?}");
        // The holder ends: the retired mapping goes with it.
        holder.end();
        let t0 = Instant::now();
        while !mappings(&dm_name(user).unwrap()).is_empty() && t0.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(200));
        }
        assert!(mappings(&dm_name(user).unwrap()).is_empty(), "left mapped: {:?}", mappings(&dm_name(user).unwrap()));
        // A retirement cut short after its suspend, then one renamed before
        // its table was replaced: finished by the next close and by the sweep.
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(format!("{}/files/after", home_of(user))).unwrap(), b"x");
        assert!(std::fs::read(format!("{}/files/big-unheld", home_of(user))).unwrap() == big, "the unheld write was lost");
        let holder = Holder::new();
        umount_all(&home_of(user), Duration::from_secs(5)).unwrap();
        crate::dm::suspend(&dm_name(user).unwrap(), true).unwrap();
        let c3 = close(user).unwrap();
        assert!(c3.retired.is_some(), "{c3:?}");
        assert!(mappings(&format!("{}.", dm_name(user).unwrap())).iter().all(|(_, t)| t == &["error".to_string()]));
        sign_in(&disk, user, &vk);
        umount_all(&home_of(user), Duration::from_secs(5)).unwrap();
        let renamed = crate::dm::retired_name(&dm_name(user).unwrap());
        crate::dm::rename(&dm_name(user).unwrap(), &renamed).unwrap();
        assert_eq!(crate::dm::state(&renamed).unwrap().unwrap().targets, vec!["crypt".to_string()]);
        let swept = sweep_retired().unwrap();
        assert!(swept.iter().any(|l| l.contains(&renamed)), "{swept:?}");
        // Nothing holds this one (the holder predates its sign-in): removed.
        let left = crate::dm::state(&renamed).unwrap();
        assert!(left.as_ref().is_none_or(|st| st.only("error")), "{left:?}");
        holder.end();
        let t0 = Instant::now();
        while !mappings(&dm_name(user).unwrap()).is_empty() && t0.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(200));
        }
        assert!(mappings(&dm_name(user).unwrap()).is_empty(), "left mapped: {:?}", mappings(&dm_name(user).unwrap()));
        // The image is whole: one more sign-in reads both files.
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(&known).unwrap(), b"the known content");
        // A sign-out cut short after its shutdown: the folder still mounted
        // here, giving errors. Seen as stale, and taken down.
        assert!(!is_closing(user).unwrap());
        std::fs::create_dir_all(CLOSING).unwrap();
        std::fs::write(closing_mark(user), b"").unwrap();
        umount_all(&home_of(user), Duration::from_secs(5)).unwrap();
        assert!(is_closing(user).unwrap(), "a close cut short not seen as such");
        assert!(clear_stale(user).unwrap());
        assert!(!is_open(user).unwrap() && mappings(&dm_name(user).unwrap()).is_empty(), "{:?}", mappings(&dm_name(user).unwrap()));
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(&known).unwrap(), b"the known content");
        let c4 = close(user).unwrap();
        assert!(c4.retired.is_none(), "{c4:?}");
        assert!(!std::path::Path::new(&closing_mark(user)).exists());
        for p in ["/run/rouge/accounts", HOMES] {
            let t = CString::new(p).unwrap();
            // SAFETY: a valid path.
            unsafe { libc::umount2(t.as_ptr(), libc::MNT_DETACH) };
        }
        let _ = std::fs::remove_dir_all(&images);
    }

    // Review M1 and L-a, on the real kernel: a write held in progress for
    // ever (its buffer faults into a userfaultfd nobody serves) does not hold
    // a sign-out: the close ends in bounded time, shut down and retired, and
    // the folder is whole at the next sign-in. And a held folder unmounted
    // here beforehand is still shut down (through a mount at the stage).
    // Part C's partition case: the images' file system full while a folder
    // is open. A write the image has no room for fails at commit; the
    // sign-out must say so (data_may_be_lost, flush_error), not report a
    // clean close; and once space is freed the folder opens with what was
    // committed before.
    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_write_the_partition_has_no_room_for_is_reported_at_sign_out() {
        let base = crate::store::temp_dir("full");
        fresh_paths();
        // A small btrfs for the images, in this namespace only.
        let host = base.join("host.img");
        let imgs = base.join("imgs");
        std::fs::create_dir_all(&imgs).unwrap();
        let sh = |c: &str| std::process::Command::new("/bin/sh").args(["-c", c]).status().unwrap().success();
        assert!(sh(&format!("truncate -s 900M {h} && mkfs.btrfs -q -f {h} && mount -o loop {h} {i}", h = host.display(), i = imgs.display())));
        let disk = Disk { home: imgs.clone() };
        let user = "fullu";
        let vk = signed_in_folder(&disk, user, b"committed");
        crate::sys::syncfs(crate::sys::open_dir_read(&format!("{}/files", home_of(user))).unwrap().as_raw_fd()).unwrap();
        // Since D155 a folder's file system is set aside, and this loss
        // cannot happen; the report stays as a backstop for device errors.
        // Made possible again here as an image of the earlier format would
        // be: holes punched in the image where the folder's file system has
        // no chunk (the mapping passes no discards since review 6, so no
        // trim can make them).
        punch_unallocated(&disk.image(user).unwrap(), user);
        // Fill the images' file system.
        let fill = imgs.join("fill");
        assert!(sh(&format!("fallocate -l $(( $(stat -f -c '%a*%S' {i}) - 4096 )) {f}; i=0; while head -c 65536 /dev/zero > {f}.$i 2>/dev/null; do i=$((i+1)); done; sync",
                            i = imgs.display(), f = fill.display())));
        // A write the image has no room for (accepted into the cache).
        let big: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 11) as u8).collect();
        std::fs::write(format!("{}/files/lost", home_of(user)), &big).unwrap();
        let c = close(user).unwrap();
        assert!(c.data_may_be_lost && c.flushed == Some(false) && c.flush_error.is_some() && !c.shut_down, "{c:?}");
        assert!(!is_open(user).unwrap(), "{c:?}");
        no_key_left(&imgs, user);
        // Space freed: the folder opens with what was committed.
        assert!(sh(&format!("rm -f {f} {f}.*; sync", f = fill.display())));
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(format!("{}/files/known", home_of(user))).unwrap(), b"committed");
        let c = close(user).unwrap();
        assert!(!c.data_may_be_lost && c.flushed.is_none(), "{c:?}");
        let _ = umount_all(&imgs.display().to_string(), Duration::from_secs(5));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    #[ignore = "needs root in a private mount namespace, libcryptsetup, dm-crypt and btrfs: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_stuck_writer_does_not_hold_a_sign_out() {
        let images = crate::store::temp_dir("m1");
        fresh_paths();
        let disk = Disk { home: images.clone() };
        let user = "m1u";
        let vk = signed_in_folder(&disk, user, b"kept");
        // M1: the stuck writer, in this process (so not ended by a sign-out).
        let (uffd, writer) = stuck_write(&format!("{}/files/stuck", home_of(user)));
        assert!(!writer.is_finished(), "the write did not stay in progress");
        let t0 = Instant::now();
        let c = close(user).unwrap();
        let took = t0.elapsed();
        assert!(took < Duration::from_secs(40), "the close took {took:?}: {c:?}");
        assert!(c.shut_down && c.retired.is_some(), "{c:?}");
        assert!(!is_open(user).unwrap());
        no_key_left(&images, user);
        drop(uffd);
        let n = writer.join().unwrap();
        rouge_peer::log!("the stuck write ended with {n} once released; the close took {took:?}");
        let t1 = Instant::now();
        while !mappings(&format!("home-{user}")).is_empty() && t1.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(200));
        }
        assert!(mappings(&format!("home-{user}")).is_empty(), "{:?}", mappings(&format!("home-{user}")));
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(format!("{}/files/known", home_of(user))).unwrap(), b"kept");
        // L-a: a holder, then everything unmounted here by hand, then the close.
        let holder = Holder::new();
        let through = format!("/proc/{}/root{}/files/known", holder.0.id(), home_of(user));
        assert_eq!(std::fs::read(&through).unwrap(), b"kept");
        umount_all(&home_of(user), Duration::from_secs(5)).unwrap();
        let c = close(user).unwrap();
        assert!(c.shut_down && c.retired.is_some(), "{c:?}");
        let r = std::fs::read(&through);
        assert_eq!(r.as_ref().map_err(|e| e.raw_os_error()).err(), Some(Some(libc::EIO)), "{r:?}");
        holder.end();
        let t1 = Instant::now();
        while !mappings(&format!("home-{user}")).is_empty() && t1.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(200));
        }
        assert!(mappings(&format!("home-{user}")).is_empty());
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(format!("{}/files/known", home_of(user))).unwrap(), b"kept");
        close(user).unwrap();
        for p in ["/run/rouge/accounts", HOMES] {
            let t = CString::new(p).unwrap();
            // SAFETY: a valid path.
            unsafe { libc::umount2(t.as_ptr(), libc::MNT_DETACH) };
        }
        let _ = std::fs::remove_dir_all(&images);
    }

    // Review L-c: when the kernel cannot be asked (here: not root, so
    // /dev/mapper/control does not open), the mapping's name and "is it
    // open" are errors, never "none".
    #[test]
    fn a_device_mapper_that_cannot_be_asked_is_an_error() {
        // SAFETY: a plain call.
        if unsafe { libc::geteuid() } == 0 {
            return;
        }
        assert!(dm_name("nobody-here").is_err());
        assert!(is_open("nobody-here").is_err());
        assert!(live_mapping("nobody-here").is_err());
    }
}
