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
//! /home/<user>: root-owned, group the user, 0750, always read-only) with
//! `apps`, `config` and `user` in it, and `rouge/record.json`, the in-folder
//! copy of the record. The top level is mounted only for a moment, at a
//! root-only path, by the service.

use crate::luks::{self, Device};
use crate::mounts;
use crate::record::Record;
use crate::steps::{Images, Keys, Res};
use crate::sys::{self, Beneath};
use std::ffi::CString;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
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
/// open goes back at the trim of sign-out, or at a shrink.
const OPTIONS: &str = "compress=zstd:1,nodiscard";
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

fn stage_of(user: &str) -> String {
    format!("{STAGE}/{user}")
}

fn c(s: &str) -> Res<CString> {
    CString::new(s).map_err(|_| format!("{s:?}: NUL in path"))
}

fn mount(src: Option<&str>, target: &str, fstype: Option<&str>, flags: libc::c_ulong, data: Option<&str>) -> Res<()> {
    let (s, t, f, d) = (src.map(c).transpose()?, c(target)?, fstype.map(c).transpose()?, data.map(c).transpose()?);
    let p = |x: &Option<CString>| x.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null());
    // SAFETY: valid C strings or NULL, as mount(2) accepts.
    let r = unsafe { libc::mount(p(&s), t.as_ptr(), p(&f), flags, p(&d).cast()) };
    if r != 0 {
        return Err(format!("mount {} on {target}: {}", src.unwrap_or("-"), std::io::Error::last_os_error()));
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
fn umount_all(target: &str, limit: Duration) -> Res<()> {
    let t0 = Instant::now();
    while mounts::is_mounted(target) {
        match umount_once(target) {
            Ok(()) => {}
            Err(e) if e.raw_os_error() == Some(libc::EBUSY) && t0.elapsed() < limit => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(format!("unmount {target}: {e}")),
        }
    }
    Ok(())
}

/// The same; still busy after `limit`, detached (MNT_DETACH): gone from
/// this namespace at once, the file system kept until its last user lets go.
/// Returns whether it had to be detached.
fn umount_or_detach(target: &str, limit: Duration) -> Res<bool> {
    match umount_all(target, limit) {
        Ok(()) => Ok(false),
        Err(e) if e.contains(&std::io::Error::from_raw_os_error(libc::EBUSY).to_string()) => {
            let t = CString::new(target).map_err(|_| format!("{target:?}: NUL in path"))?;
            while mounts::is_mounted(target) {
                // SAFETY: a valid path; a link as its last part is not followed.
                if unsafe { libc::umount2(t.as_ptr(), libc::MNT_DETACH | libc::UMOUNT_NOFOLLOW) } != 0 {
                    return Err(format!("detach {target}: {}", std::io::Error::last_os_error()));
                }
            }
            Ok(true)
        }
        Err(e) => Err(e),
    }
}

fn io(what: &str, e: std::io::Error) -> String {
    format!("{what}: {e}")
}

/// Mount the top level of the open device at the staging path.
pub fn mount_top(user: &str) -> Res<PathBuf> {
    // Refused rather than mounted where it would reach every namespace made
    // as a slave of /run (review L-5).
    private_stage().map_err(|e| format!("{user}: the stage is not private, so the folder is not opened: {e}"))?;
    let st = stage_of(user);
    std::fs::create_dir_all(&st).map_err(|e| format!("mkdir {st}: {e}"))?;
    if !mounts::is_mounted(&st) {
        // The kernel's node for this mapping, not the udev link: a link not
        // yet moved off a retired mapping of the same name never gets
        // mounted (section 6.6).
        let dev = crate::dm::node(&dm_name(user)?)?;
        mount(Some(&dev), &st, Some("btrfs"), libc::MS_NODEV | libc::MS_NOSUID, Some(OPTIONS))?;
    }
    // Private: /run is a shared mount, so without this /home/<user> (bound
    // from here) would join this mount's peer group, the folders' own binds
    // would propagate back under it, and it could not be unmounted.
    mount(None, &st, None, libc::MS_PRIVATE, None)?;
    Ok(PathBuf::from(st))
}

pub fn unmount_top(user: &str) -> Res<()> {
    let st = stage_of(user);
    umount_all(&st, Duration::from_secs(5))?;
    let _ = std::fs::remove_dir(&st);
    Ok(())
}

/// With the top level mounted: `home` onto /home/<user>, read-only, then
/// each of the three folders bound onto itself read-write. Everything is
/// done on descriptors: the mount point is made here, on /home (memory), and
/// `home` is reached beneath the top level without following a link.
pub fn attach(user: &str) -> Res<()> {
    let home = home_of(user);
    if !mounts::is_mounted(&home) {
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
        let top = sys::open_dir(&stage_of(user))?;
        let src = sys::open_beneath(top.as_raw_fd(), "home", libc::O_PATH | libc::O_DIRECTORY, Beneath::SameMount)
            .map_err(|e| io("the folder's root", e))?;
        let tree = sys::clone_tree(src.as_raw_fd())?;
        sys::set_attr(tree.as_raw_fd(), sys::MOUNT_ATTR_RDONLY | sys::MOUNT_ATTR_NOSUID | sys::MOUNT_ATTR_NODEV, 0)?;
        sys::attach_onto(tree.as_raw_fd(), mp.as_raw_fd())?;
    }
    ensure_locked(&home)
}

/// The lock of spec 26 section 2: every folder bound read-write onto itself,
/// the root's mount read-only. Also used at start-up on folders that were
/// open when the service stopped, so every step is repeatable. A folder that
/// is missing, a link or not a directory is refused (the owner can make it
/// so offline): nothing is bound for it, and the sign-in fails.
pub fn ensure_locked(home: &str) -> Res<()> {
    if !mounts::is_mounted(home) {
        return Err(format!("{home} is not mounted"));
    }
    let root = sys::open_dir(home)?;
    for d in mounts::FOLDERS {
        let p = format!("{home}/{d}");
        let f = sys::open_beneath(root.as_raw_fd(), d, libc::O_PATH | libc::O_DIRECTORY, Beneath::AnyMount)
            .map_err(|e| io(&format!("{p} (a folder must be a directory in the folder's root)"), e))?;
        if !mounts::is_mounted(&p) {
            let tree = sys::clone_tree(f.as_raw_fd())?;
            sys::set_attr(tree.as_raw_fd(), sys::MOUNT_ATTR_NOSUID | sys::MOUNT_ATTR_NODEV, sys::MOUNT_ATTR_RDONLY)?;
            sys::attach_onto(tree.as_raw_fd(), f.as_raw_fd())?;
        } else {
            // Always, not only for a bind made here: a repair cut short may
            // have left one read-only.
            sys::set_attr(f.as_raw_fd(), sys::MOUNT_ATTR_NOSUID | sys::MOUNT_ATTR_NODEV, sys::MOUNT_ATTR_RDONLY)?;
        }
    }
    sys::set_attr(root.as_raw_fd(), sys::MOUNT_ATTR_RDONLY | sys::MOUNT_ATTR_NOSUID | sys::MOUNT_ATTR_NODEV, 0)?;
    if !mounts::locked(home) {
        return Err(format!("{home}: not locked after locking"));
    }
    Ok(())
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
    /// The flush was given up (writes had stopped making progress, or the
    /// ceiling was reached) or could not run: what was written in the folder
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
    pub device_seconds: f64,
    /// How long the flush before the unmount took (0 when it did not run).
    pub flush_seconds: f64,
}

/// Close the folder (spec 26 section 6.6), whoever else holds it:
/// 1. unmount the three folders, the root and the top level (detached if
///    still busy after 5 s). With nothing else holding the file system, the
///    last unmount writes and commits everything, however long it takes;
/// 2. remove the mapping. If something still holds it after 3 s: mount it at
///    a private point (the kernel gives back the file system the holders
///    have), flush it, given up only once writes stop making progress, and
///    shut it down (from then on every open, read and write on it fails, in
///    every namespace), unmount it there; then replace the mapping's table
///    with one that fails every I/O (the volume key leaves the kernel, the
///    loop device is let go), rename it and leave its removal to the kernel.
/// Every step is repeatable, so a close cut short anywhere is finished by
/// the next (the start-up pass, or the next sign-in or sign-out).
pub fn close(user: &str) -> Res<Closed> {
    close_within(user, Duration::ZERO, |_, _| Ok(()))
}

/// The same, for a sign-out: `spent` of the flush's ceiling has already
/// gone (its wait for the folder's lock), so the flush is given up that much
/// sooner; and `between` runs after the flush and before the unmount, told
/// whether the flush completed and when the ceiling ends (the shrink and
/// trim at sign-out, spec 26 section 10). Whatever `between` does counts
/// against the same ceiling, so the key leaves within the same bound. If
/// `between` fails (only the test hook makes it), the close stops there,
/// before anything is unmounted, and its closing mark is taken back. The
/// folder is no longer watched by the space manager from the start of any
/// close (review 3, F3).
pub fn close_within(user: &str, spent: Duration, between: impl FnOnce(bool, Instant) -> Res<()>) -> Res<Closed> {
    drop(crate::space::forget(user));
    let home = home_of(user);
    let mut out = Closed::default();
    let deadline = Instant::now() + flush_ceiling().saturating_sub(spent);
    let mut flushed = false;
    // The service's own flush thread, left on the mount on stalled storage.
    let mut own: Option<String> = None;
    std::fs::create_dir_all(CLOSING).map_err(|e| io(CLOSING, e))?;
    std::fs::write(closing_mark(user), b"").map_err(|e| io(&closing_mark(user), e))?;
    // 1. First, through a mount of it here, flush it and ask whether its
    // writes reached the disk: a write the image's partition has no room
    // for fails, the commit is aborted and the file system turns read-only,
    // and the unmount below still succeeds, having lost everything since
    // the last commit. Measured (kernel 7.2, a full host file system): the
    // write and the unmount return 0, `syncfs` returns ENOSPC or EIO, and
    // the file is gone at the next mount. So that is reported, not hidden.
    if let Some(at) = [format!("{home}/user"), stage_of(user)].into_iter().find(|p| mounts::is_mounted(p)) {
        let tf = Instant::now();
        let r = flush_check(user, &at, deadline);
        out.flush_seconds = tf.elapsed().as_secs_f64();
        match r {
            Ok(Flush::Done) => flushed = true,
            Ok(Flush::NotRun) => {}
            Ok(Flush::GivenUp(why)) => own = Some(format!("the service's own flush of this folder, given up ({why})")),
            Err(e) => {
                eprintln!("{user}: the folder's last writes did not reach the disk: {e}");
                out.flushed = Some(false);
                out.data_may_be_lost = true;
                out.flush_error = Some(e);
            }
        }
    }
    if let Err(e) = between(flushed, deadline) {
        let _ = std::fs::remove_file(closing_mark(user));
        return Err(e);
    }
    // (and any shutdown point a close cut short left mounted)
    let mut points = vec![format!("{home}/user"), format!("{home}/config"), format!("{home}/apps"), home.clone(), stage_of(user)];
    let leftovers = shut_points(user);
    points.extend(leftovers.iter().cloned());
    for p in points {
        if umount_or_detach(&p, Duration::from_secs(5))? {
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
                eprintln!("{user}: {e}; retrying");
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                let h = match (&own, holders(user)) {
                    (Some(o), h) if h == "none found" => o.clone(),
                    (Some(o), h) => format!("{o}; {h}"),
                    (None, h) => h,
                };
                eprintln!("{user}: {e}: still held after 3 s (holders: {h}); shutting its file system down and retiring the mapping");
                out.holders = Some(h);
                match shut_down_held(user, &dm, &st) {
                    Ok(flushed) => {
                        out.shut_down = true;
                        out.flushed = Some(flushed);
                        out.data_may_be_lost = !flushed;
                    }
                    Err(e) => {
                        eprintln!("{user}: the held file system was not shut down: {e}");
                        out.not_shut_down = Some(e);
                        out.flushed = Some(false);
                        out.data_may_be_lost = true;
                    }
                }
                out.retired = Some(retire(user)?);
                forget_shut(&st);
                break;
            }
        }
    }
    out.device_seconds = t0.elapsed().as_secs_f64();
    if out.data_may_be_lost {
        // Whoever asked for the close (a sign-out, a sign-in or the start-up
        // clearing one cut short, a wipe): logged here, so it is never lost
        // with a reply nobody received (review L-2).
        eprintln!("{user}: DATA MAY BE LOST: the folder was closed without its last writes being committed ({out:?})");
        crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "data_may_be_lost",
            "user": user, "holders": out.holders, "not_shut_down": out.not_shut_down, "retired": out.retired}).to_string());
    }
    let _ = std::fs::remove_file(closing_mark(user));
    Ok(out)
}

/// Wait until `done` says so, under the flush's rule (spec 26 sections
/// 6.6 and 10): given up only when nothing has moved under the folder's
/// mapping for `STALL_LIMIT`, or once `deadline` has passed while someone
/// else holds the folder (`others_hold`). Without a mapping, given up at
/// `deadline`. A sign-out's wait for its folder's lock is part of its
/// flush in this way (review 4, finding 1).
pub fn wait_moving(user: &str, deadline: Instant, done: &mut dyn FnMut() -> bool) -> Res<()> {
    let minor = crate::dm::state(&dm_name(user)?)?.map(|st| st.minor);
    let sample = || minor.and_then(activity);
    let (mut last, mut since) = (sample().map(|a| a.0), Instant::now());
    let mut asked: Option<(Instant, bool)> = None;
    loop {
        if done() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50));
        if let Some((sig, busy)) = sample() {
            if busy || Some(&sig) != last.as_ref() {
                since = Instant::now();
            }
            last = Some(sig);
        }
        if minor.is_some() && since.elapsed() >= STALL_LIMIT {
            return Err(format!("nothing moved under the mapping for {STALL_LIMIT:?}"));
        }
        if Instant::now() >= deadline {
            if minor.is_none() {
                return Err("the ceiling was reached".into());
            }
            // Asked again every 10 s: whether anyone else holds the folder.
            let free = match asked {
                Some((t, free)) if t.elapsed() < Duration::from_secs(10) => free,
                _ => {
                    let free = others_hold(user).is_none();
                    asked = Some((Instant::now(), free));
                    free
                }
            };
            if !free {
                return Err("the ceiling was reached with the folder held by others".into());
            }
        }
    }
}

/// Who else holds the folder, as far as /proc shows, at the moment of the
/// question: a process of another mount namespace with a mount of the
/// folder's mapping, or a process of this one (other than this service and
/// its own programs) with a descriptor, a working or root directory, or a
/// mapped file on one of the folder's mounts here. None when no one does.
/// Not seen: a descriptor of another namespace's process on a copy of the
/// mount that it has since unmounted. Used only past the flush's ceiling
/// (spec 26 section 6.6 step 2).
pub fn others_hold(user: &str) -> Option<String> {
    let dm = dm_name(user).ok()?;
    let minor = crate::dm::state(&dm).ok().flatten().map(|s| s.minor);
    let ours = |src: &str| src == format!("/dev/mapper/{dm}") || minor.is_some_and(|m| src == format!("/dev/dm-{m}"));
    // (mount ID, device) of each mount of the mapping in a mountinfo text.
    let of = |mi: &str| -> Vec<(u64, String)> {
        mi.lines()
            .filter_map(|l| {
                let (a, b) = l.split_once(" - ")?;
                let src = b.split_whitespace().nth(1)?;
                if !ours(src) {
                    return None;
                }
                let mut f = a.split_whitespace();
                let id = f.next()?.parse().ok()?;
                let dev = f.nth(1)?.to_string();
                Some((id, dev))
            })
            .collect()
    };
    let here = of(&std::fs::read_to_string("/proc/self/mountinfo").ok()?);
    let me = std::process::id();
    let my_ns = std::fs::read_link("/proc/self/ns/mnt").ok();
    for e in std::fs::read_dir("/proc").ok()?.flatten() {
        let pid = e.file_name().to_string_lossy().into_owned();
        let Ok(n) = pid.parse::<u32>() else { continue };
        if n == me {
            continue;
        }
        let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        if status.lines().any(|l| l.split_whitespace().collect::<Vec<_>>() == ["PPid:", &me.to_string()]) {
            // Our own programs (a `btrfs` killed and not ended is counted
            // by the space manager, not here).
            continue;
        }
        let comm = || std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default().trim().to_string();
        if std::fs::read_link(format!("/proc/{pid}/ns/mnt")).ok() != my_ns {
            if !of(&std::fs::read_to_string(format!("/proc/{pid}/mountinfo")).unwrap_or_default()).is_empty() {
                return Some(format!("{pid}:{} (another mount namespace)", comm()));
            }
            continue;
        }
        let mut paths = vec![format!("/proc/{pid}/cwd"), format!("/proc/{pid}/root")];
        for d in ["fd", "map_files"] {
            if let Ok(rd) = std::fs::read_dir(format!("/proc/{pid}/{d}")) {
                paths.extend(rd.flatten().map(|x| x.path().to_string_lossy().into_owned()));
            }
        }
        for p in paths {
            if let Some((id, dev)) = mount_of(&p) {
                if here.iter().any(|(i, d)| *i == id || *d == dev) {
                    return Some(format!("{pid}:{} ({p})", comm()));
                }
            }
        }
    }
    None
}

/// The mount ID and device ("major:minor") of what `path` names (statx,
/// following the link: for /proc's descriptor links, the open file).
fn mount_of(path: &str) -> Option<(u64, String)> {
    let c = CString::new(path).ok()?;
    // SAFETY: a zeroed struct for the kernel to fill.
    let mut st: libc::statx = unsafe { std::mem::zeroed() };
    // SAFETY: a valid path and buffer.
    if unsafe { libc::statx(libc::AT_FDCWD, c.as_ptr(), libc::AT_STATX_DONT_SYNC, libc::STATX_MNT_ID, &mut st) } != 0 {
        return None;
    }
    Some((st.stx_mnt_id, format!("{}:{}", st.stx_dev_major, st.stx_dev_minor)))
}

/// Where a held file system is mounted for its shutdown: under the stage,
/// whose own mount is private (`private_stage`), so this never propagates
/// into another namespace.
fn shut_point(user: &str) -> String {
    format!("{STAGE}/.shut-{user}-{}", crate::util::now_ns())
}

/// Shutdown points of the user's left by a close cut short.
fn shut_points(user: &str) -> Vec<String> {
    let pre = format!(".shut-{user}-");
    let mut v: Vec<String> = std::fs::read_dir(STAGE)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.strip_prefix(&pre).is_some_and(|r| !r.is_empty() && r.bytes().all(|c| c.is_ascii_digit())))
                .map(|n| format!("{STAGE}/{n}"))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// The stage directory is a mount of its own, private: a mount made under
/// it never propagates to another namespace (a namespace made as a slave of
/// /run would otherwise get a copy of every top level mounted there, and
/// hold it after the unmount here: section 6.6).
pub fn private_stage() -> Res<()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(STAGE).map_err(|e| format!("mkdir {STAGE}: {e}"))?;
    let _ = std::fs::set_permissions(STAGE, std::fs::Permissions::from_mode(0o700));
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

/// The held path's mount and flush are given up only once nothing has
/// moved at any layer under the mapping for this long (review N1, M-1)...
const STALL_LIMIT: Duration = Duration::from_secs(20);
/// ... or, as a backstop that keeps the key's removal bounded, once the
/// mount and the flush together have taken this long.
pub const FLUSH_CEILING: Duration = Duration::from_secs(120);

static CEILING_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(120_000);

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

/// Run `f` in a thread of its own. If its caller gives up on it, the thread
/// counts against `LEFT_MAX` until it ends, and then hands its result to
/// `cleanup` (an abandoned mount unmounts what it made). The two decide
/// under one lock, so a result is either taken by the caller or cleaned up,
/// never neither (review L-7). None: no thread could be had (too many left,
/// or none could be created).
fn worker<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static, cleanup: impl FnOnce(T) + Send + 'static) -> Option<Job<T>> {
    use std::sync::atomic::Ordering;
    if LEFT.load(Ordering::SeqCst) >= LEFT_MAX {
        eprintln!("{LEFT_MAX} flush or mount threads given up on are still blocked: no new one");
        return None;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let st = std::sync::Arc::new(std::sync::Mutex::new((false, false)));
    let st2 = st.clone();
    let r = std::thread::Builder::new().name("close-worker".into()).spawn(move || {
        let v = f();
        let mut g = st2.lock().unwrap_or_else(|e| e.into_inner());
        g.0 = true;
        if g.1 {
            LEFT.fetch_sub(1, Ordering::SeqCst);
            drop(g);
            cleanup(v);
        } else {
            let _ = tx.send(v);
        }
    });
    match r {
        Ok(_) => Some(Job { rx, st }),
        Err(e) => {
            eprintln!("no thread for the close: {e}");
            None
        }
    }
}

impl<T> Job<T> {
    /// The result; given up only once `activity` has shown nothing moving
    /// for `stall`, or at `deadline` unless `past` says it may be waited for
    /// beyond it (asked at the deadline, then every 10 s). Activity that
    /// cannot be read never counts as movement.
    fn wait(self, mut activity: impl FnMut() -> Option<(Vec<u64>, bool)>, stall: Duration, deadline: Instant, mut past: impl FnMut() -> bool) -> Res<T> {
        use std::sync::mpsc::RecvTimeoutError;
        let (mut last, mut since) = (activity().map(|a| a.0), Instant::now());
        let tick = (stall / 20).clamp(Duration::from_millis(1), Duration::from_secs(1));
        let mut asked: Option<(Instant, bool)> = None;
        let why = loop {
            match self.rx.recv_timeout(tick) {
                Ok(v) => return Ok(v),
                Err(RecvTimeoutError::Disconnected) => return Err("the thread ended without a result".into()),
                Err(RecvTimeoutError::Timeout) => {
                    if let Some((sig, busy)) = activity() {
                        if busy || Some(&sig) != last.as_ref() {
                            since = Instant::now();
                        }
                        last = Some(sig);
                    }
                    if since.elapsed() >= stall {
                        break format!("nothing moved under the mapping for {stall:?}");
                    }
                    if Instant::now() >= deadline {
                        let go_on = match asked {
                            Some((t, v)) if t.elapsed() < Duration::from_secs(10) => v,
                            _ => {
                                let v = past();
                                asked = Some((Instant::now(), v));
                                v
                            }
                        };
                        if !go_on {
                            break "still moving at the ceiling".to_string();
                        }
                    }
                }
            }
        };
        let mut g = self.st.lock().unwrap_or_else(|e| e.into_inner());
        if g.0 {
            // It ended meanwhile: its result is taken, not left.
            drop(g);
            return self.rx.recv().map_err(|_| "the thread ended without a result".into());
        }
        g.1 = true;
        LEFT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Err(format!("{why}; given up"))
    }
}

/// What moves under mapping `minor`: the written-sector counts of the
/// mapping and of every device under it (the loop device), and whether any
/// of them has I/O in flight. Measured on kernel 7.2 (section 6.6): during
/// the commit's flush, which makes the buffered loop device write the
/// image's backlog to the host, neither sector count moves, but the
/// mapping's in-flight count is 1; so in-flight I/O counts as movement
/// (review M-1).
fn activity(minor: u32) -> Option<(Vec<u64>, bool)> {
    let mut devs = vec![format!("dm-{minor}")];
    if let Ok(rd) = std::fs::read_dir(format!("/sys/block/dm-{minor}/slaves")) {
        let mut v: Vec<String> = rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        devs.extend(v);
    }
    let (mut sig, mut busy) = (Vec::new(), false);
    for d in devs {
        let s = std::fs::read_to_string(format!("/sys/block/{d}/stat")).ok()?;
        sig.push(s.split_whitespace().nth(6)?.parse().ok()?);
        let i = std::fs::read_to_string(format!("/sys/block/{d}/inflight")).ok()?;
        busy |= i.split_whitespace().any(|n| n != "0");
    }
    Some((sig, busy))
}

/// Step 3 for a mapping still held: mounted at a point of its own, flushed,
/// shut down without a freeze (a freeze waits for every write in progress,
/// which another namespace's process can hold for ever: review M1),
/// unmounted there. The mount (which waits for the superblock's lock: a
/// `sync` by anyone, or a holder's last unmount committing) and the flush
/// are given up only when nothing moves under the mapping for 20 s, or
/// once both have taken 120 s. Returns whether the flush completed.
fn shut_down_held(user: &str, dm: &str, st: &crate::dm::State) -> Res<bool> {
    if let Some(f) = shut_result(st) {
        eprintln!("{user}: already shut down by an earlier close of this process (flushed: {f})");
        return Ok(f);
    }
    if let Err(e) = private_stage() {
        eprintln!("{user}: the stage is not private ({e})");
    }
    let deadline = Instant::now() + FLUSH_CEILING;
    let at = shut_point(user);
    std::fs::create_dir(&at).map_err(|e| format!("mkdir {at}: {e}"))?;
    let dev = crate::dm::node(dm)?;
    let (at2, at3) = (at.clone(), at.clone());
    let job = worker(
        move || mount(Some(&dev), &at2, Some("btrfs"), libc::MS_NODEV | libc::MS_NOSUID, Some(OPTIONS)),
        move |r: Res<()>| {
            if r.is_ok() {
                let _ = umount_or_detach(&at3, Duration::from_secs(1));
            }
            let _ = std::fs::remove_dir(&at3);
        },
    )
    .ok_or("no thread to mount the held file system")?;
    let minor = st.minor;
    job.wait(|| activity(minor), STALL_LIMIT, deadline, || false).map_err(|e| format!("the mount of the held file system: {e}"))??;
    let r = flush_and_shut(&at, minor, deadline);
    if let Ok(f) = r {
        SHUT.lock().unwrap_or_else(|e| e.into_inner()).push(((st.minor, st.uuid.clone()), f));
    }
    let u = umount_or_detach(&at, Duration::from_secs(5));
    let _ = std::fs::remove_dir(&at);
    let flushed = r?;
    u?;
    Ok(flushed)
}

/// What step 1's flush did.
enum Flush {
    Done,
    /// Not run: no mapping, no thread to be had, or the ceiling had passed
    /// with the folder held by others.
    NotRun,
    /// Given up: its thread is still in `syncfs`, on the mount.
    GivenUp(String),
}

/// Step 1's check: `syncfs` on the mount at `at`, then whether its file
/// system has turned read-only (a commit aborted earlier, by the kernel's
/// own writeback, makes `syncfs` fail too, measured). Given up when nothing
/// moves under the mapping for 20 s (storage stalled), or at `deadline`
/// (120 s from the close's start) if someone else holds the folder, so that
/// a holder that keeps writing cannot keep the key in past a bound. While
/// no one else holds it and something moves, it is waited for past the
/// deadline: a flush thread given up on would itself hold the mount and
/// send the close down the held path (review 4, finding 2).
fn flush_check(user: &str, at: &str, deadline: Instant) -> Res<Flush> {
    // Past the ceiling with others holding the folder: not tried, so no
    // thread is left on the mount for nothing.
    if Instant::now() >= deadline && others_hold(user).is_some() {
        return Ok(Flush::NotRun);
    }
    let Some(st) = crate::dm::state(&dm_name(user)?)? else { return Ok(Flush::NotRun) };
    let fd = sys::open_dir_read(at)?;
    let flush_fd = fd.try_clone().map_err(|e| io(at, e))?;
    let Some(job) = worker(move || sys::syncfs(flush_fd.as_raw_fd()), |_| ()) else { return Ok(Flush::NotRun) };
    let minor = st.minor;
    match job.wait(|| activity(minor), STALL_LIMIT, deadline, || others_hold(user).is_none()) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return Err(format!("syncfs {at}: {e}")),
        Err(e) => {
            eprintln!("{user}: syncfs {at}: {e}");
            return Ok(Flush::GivenUp(e));
        }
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

/// Flush the file system mounted at `at` (on mapping `minor`), given up as
/// above, then shut it down. Returns whether the flush completed.
fn flush_and_shut(at: &str, minor: u32, deadline: Instant) -> Res<bool> {
    let fd = sys::open_dir_read(at)?;
    if !sys::is_btrfs(fd.as_raw_fd()).map_err(|e| io(at, e))? {
        return Err(format!("{at}: not a btrfs file system"));
    }
    let flush_fd = fd.try_clone().map_err(|e| io(at, e))?;
    let flushed = match worker(move || sys::syncfs(flush_fd.as_raw_fd()), |_| ()) {
        None => false,
        Some(job) => match job.wait(|| activity(minor), STALL_LIMIT, deadline, || false) {
            Ok(Ok(())) => true,
            Ok(Err(e)) => {
                eprintln!("syncfs {at}: {e}");
                false
            }
            Err(e) => {
                eprintln!("syncfs {at}: {e}");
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
    let dev = dm_name(user).ok().and_then(|n| crate::dm::state(&n).ok().flatten()).map(|s| format!("/dev/dm-{} ", s.minor)).unwrap_or_else(|| "-".into());
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for e in rd.flatten() {
            let pid = e.file_name().to_string_lossy().into_owned();
            if !pid.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(mi) = std::fs::read_to_string(format!("/proc/{pid}/mountinfo")) {
                if mi.lines().any(|l| l.contains(&dev) || l.contains(&format!(" /home/{user} ")) || l.contains(&format!("/mapper/home-{user} "))) {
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

/// Give the partition back the blocks the folder freed and has not
/// discarded yet (btrfs's async discard waits a while before it does):
/// FITRIM on the open folder. Returns the bytes trimmed. Best effort.
/// (The sign-out trims through its own descriptor, `trim_fd`; this is for
/// the tests.)
#[cfg(test)]
pub fn trim(user: &str) -> Res<u64> {
    trim_at(&home_of(user))
}

#[cfg(test)]
fn trim_at(home: &str) -> Res<u64> {
    let p = format!("{home}/user");
    // A directory, or nothing: a FIFO put there offline is not waited on.
    let f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&p)
        .map_err(|e| format!("{p}: {e}"))?;
    trim_fd(&f).map_err(|e| format!("{p}: {e}"))
}

/// FITRIM on the file system `f` is on (the open folder's own descriptor
/// at sign-out, review 3, F7). Returns the bytes trimmed.
pub fn trim_fd(f: &std::fs::File) -> Res<u64> {
    use std::os::unix::io::AsRawFd;
    #[repr(C)]
    struct Range {
        start: u64,
        len: u64,
        minlen: u64,
    }
    const FITRIM: libc::c_ulong = 0xC018_5879;
    let mut r = Range { start: 0, len: u64::MAX, minlen: 0 };
    // SAFETY: FITRIM reads and writes one fstrim_range.
    if unsafe { libc::ioctl(f.as_raw_fd(), FITRIM, &mut r) } != 0 {
        return Err(format!("trim: {}", std::io::Error::last_os_error()));
    }
    Ok(r.len)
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
    Ok(std::path::Path::new(&closing_mark(user)).exists()
        && ([home_of(user), stage_of(user)].iter().any(|p| mounts::is_mounted(p)) || live_mapping(user)?.is_some()))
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

/// Write the in-folder copy beneath the top level: `rouge` made or opened
/// without following a link, then a temporary file in it, synced and
/// renamed over `record.json` (a link there is replaced, never followed).
pub fn write_folder_copy(top: &Path, rec: &Record) -> Res<()> {
    let t = sys::open_dir(&top.to_string_lossy())?;
    let open = || sys::open_beneath(t.as_raw_fd(), "rouge", libc::O_RDONLY | libc::O_DIRECTORY, Beneath::SameMount);
    let dir = match open() {
        Ok(d) => d,
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {
            let n = c("rouge")?;
            // SAFETY: a valid name in an open directory.
            if unsafe { libc::mkdirat(t.as_raw_fd(), n.as_ptr(), 0o700) } != 0 {
                return Err(io("mkdir rouge", std::io::Error::last_os_error()));
            }
            open().map_err(|e| io("open rouge", e))?
        }
        Err(e) => return Err(io("open rouge (it must be a directory in the folder's top level)", e)),
    };
    let df = dir.as_raw_fd();
    // SAFETY: plain calls on an open directory and valid names.
    unsafe {
        if libc::fchown(df, 0, 0) != 0 || libc::fchmod(df, 0o700) != 0 {
            return Err(io("own rouge", std::io::Error::last_os_error()));
        }
    }
    let data = serde_json::to_vec_pretty(&rec.to_json()).map_err(|e| e.to_string())?;
    let (tmp, name) = (c(".record.json.tmp")?, c("record.json")?);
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
        f.write_all(&data)?;
        f.sync_all()?;
        // SAFETY: both names are in the open directory.
        if unsafe { libc::renameat(df, tmp.as_ptr(), df, name.as_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        std::fs::File::from(dir.try_clone()?).sync_all()
    })();
    r.map_err(|e| io("write the in-folder copy", e))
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
        let d = self.dir()?;
        let n = c(name)?;
        // SAFETY: openat beneath an open directory; O_NOFOLLOW refuses a
        // link, O_NONBLOCK keeps a FIFO from blocking the open.
        let fd = unsafe { libc::openat(d.as_raw_fd(), n.as_ptr(), libc::O_RDWR | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC) };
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
        // SAFETY: unlinkat removes the entry itself, link or not.
        if unsafe { libc::unlinkat(d.as_raw_fd(), n.as_ptr(), 0) } != 0 {
            let e = std::io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::ENOENT) {
                return Ok(false);
            }
            return Err(io(&format!("remove {name}"), e));
        }
        Ok(true)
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

/// The file system a new folder starts with, for an image of `size` bytes.
fn initial_fs(size: u64) -> u64 {
    crate::space::INITIAL_FS.min(size.saturating_sub(HEADER_BYTES as u64) & !(crate::space::PIECE - 1))
}

/// The file system `begin` set aside: the allocated run of the image from
/// the data segment's start (up to the first hole), whole pieces.
fn made_fs(f: &std::fs::File) -> Res<u64> {
    let len = crate::space::file_len(f)?;
    let start = HEADER_BYTES as u64;
    // A file system with no FIEMAP (tmpfs, in tests): what `begin` asked for.
    let Ok(holes) = crate::space::holes(f, start, len) else { return Ok(initial_fs(len)) };
    let end = holes.first().map(|h| h.0).unwrap_or(len);
    let fs = end.saturating_sub(start) & !(crate::space::PIECE - 1);
    if fs < crate::space::MIN_FS.min(initial_fs(len)) {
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
        f.set_len(size).map_err(|e| format!("size {n}: {e}"))?;
        // The header region and the first file system, allocated in 1 MiB
        // pieces (D155): the file system is made at that size, so every
        // block it can use is set aside.
        let mut fs = initial_fs(size);
        // One hold of the space lock across the room made, the measure and
        // the allocation, so the space manager cannot hand the same free
        // space to an open folder in between (review 2, finding 5).
        let _space = crate::space::lock();
        let given = crate::space::make_room_locked(HEADER_BYTES as u64 + fs);
        if !given.is_empty() {
            eprintln!("{user}: room made for a new folder: {given:?}");
        }
        // No more than the free space above the reserve, nor less than the
        // smallest folder (that much may come out of the reserve, as for a
        // sign-in; the folder grows at its first sign-in when there is room).
        if let Ok((psize, pfree)) = crate::space::partition() {
            let above = pfree.saturating_sub(crate::space::reserve(psize) + HEADER_BYTES as u64);
            fs = fs.min(above.max(crate::space::MIN_FS) & !(crate::space::PIECE - 1));
        }
        crate::space::allocate(&f, 0, HEADER_BYTES as u64 + fs).map_err(|e| format!("{n}: {e}"))?;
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
            // large as what is allocated.
            let size = made_fs(&self.open_image(&n)?)?.to_string();
            crate::util::must("mkfs.btrfs", &["-q", "-f", "-K", "-b", &size, "-L", user, &crate::dm::node(&dm)?])?;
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

/// The inside of a new folder, its top level mounted at `top`.
fn layout(top: &Path, rec: &Record) -> Res<Vec<String>> {
    let (uid, gid) = (rec.uid, rec.gid);
    let home = top.join("home");
    let sub = |p: &Path| crate::util::must("btrfs", &["-q", "subvolume", "create", &p.to_string_lossy()]).map(|_| ());
    sub(&home)?;
    let own = |p: &Path, u: u32, g: u32, mode: u32| -> Res<()> {
        std::os::unix::fs::chown(p, Some(u), Some(g)).map_err(|e| format!("chown {}: {e}", p.display()))?;
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).map_err(|e| format!("chmod {}: {e}", p.display()))
    };
    // The root: root's, group the user; the user can list it, not change it.
    own(&home, 0, gid, 0o750)?;
    for d in mounts::FOLDERS {
        let p = home.join(d);
        sub(&p)?;
        own(&p, uid, gid, 0o700)?;
    }
    // git uses $XDG_CONFIG_HOME/git/config only if it exists (spec 04
    // section 9.3); the XDG folders live in config/xdg.
    for d in ["config/xdg", "config/xdg/config", "config/xdg/config/git", "config/xdg/data", "config/xdg/state"] {
        let p = home.join(d);
        std::fs::create_dir_all(&p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
        own(&p, uid, gid, 0o700)?;
    }
    let git = home.join("config/xdg/config/git/config");
    std::fs::write(&git, b"").map_err(|e| format!("{}: {e}", git.display()))?;
    own(&git, uid, gid, 0o600)?;
    write_folder_copy(top, rec)?;
    let entries = mounts::root_entries(&home.to_string_lossy());
    if entries != ["apps", "config", "user"] {
        return Err(format!("unexpected entries in the root: {entries:?}"));
    }
    crate::util::must("sync", &["-f", &home.to_string_lossy()])?;
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::OpenOptionsExt;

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

    /// A root as the folder has it, with `user` replaced by `make`.
    fn root_with(s: &Scratch, make: impl FnOnce(&str)) -> String {
        let home = s.p("home");
        for d in ["apps", "config"] {
            std::fs::create_dir_all(format!("{home}/{d}")).unwrap();
        }
        make(&format!("{home}/user"));
        mount(Some(&home), &home, None, libc::MS_BIND, None).unwrap();
        home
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

    // Security review finding 5: a folder that is a link is refused, and
    // nothing is bound where it points.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_folder_that_is_a_link_is_refused_and_binds_nothing() {
        let s = Scratch::new("link");
        let target = s.p("target");
        std::fs::create_dir(&target).unwrap();
        let home = root_with(&s, |u| std::os::unix::fs::symlink(&target, u).unwrap());
        let r = ensure_locked(&home);
        assert!(!mounts::is_mounted(&target), "a bind was made on the link's target");
        assert!(r.is_err(), "a folder that is a link was accepted");
    }

    // Security review finding 5: a FIFO in place of a folder is refused at
    // once, and the trim at sign-out does not wait on it.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn a_fifo_in_place_of_a_folder_is_refused_without_waiting() {
        let s = Scratch::new("fifo");
        let home = root_with(&s, |u| {
            let c = CString::new(u).unwrap();
            // SAFETY: a valid path.
            assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        });
        let h = home.clone();
        let r = within(5, move || ensure_locked(&h).is_err());
        assert_eq!(r, Some(true), "a FIFO in place of a folder was accepted (or waited on)");
        let h = home.clone();
        let t = within(5, move || trim_at(&h).is_err());
        assert_eq!(t, Some(true), "the trim waited on a FIFO or succeeded");
        // Let a trim still stuck in open(2) go, so the test can end.
        let _ = std::fs::OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(format!("{home}/user"));
    }

    fn read_only(p: &str) -> bool {
        let c = CString::new(p).unwrap();
        let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: valid path and output struct.
        assert_eq!(unsafe { libc::statvfs(c.as_ptr(), &mut st) }, 0);
        st.f_flag & libc::ST_RDONLY != 0
    }

    // Review finding 7: a sign-out cut after unmounting a folder, then a
    // start-up killed after binding it again (a bind made under the
    // read-only root starts read-only): the next repair makes it writable.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn lock_repair_makes_a_read_only_folder_writable() {
        let base = crate::store::temp_dir("lock");
        let b = base.to_string_lossy().into_owned();
        mount(Some("tmpfs"), &b, Some("tmpfs"), 0, None).unwrap();
        let home = format!("{b}/home");
        for d in mounts::FOLDERS {
            std::fs::create_dir_all(format!("{home}/{d}")).unwrap();
        }
        mount(Some(&home), &home, None, libc::MS_BIND, None).unwrap();
        ensure_locked(&home).unwrap();
        assert!(read_only(&home) && !read_only(&format!("{home}/user")));
        let user = format!("{home}/user");
        umount_once(&user).unwrap();
        mount(Some(&user), &user, None, libc::MS_BIND, None).unwrap();
        assert!(read_only(&user), "the scenario: the new bind starts read-only");
        let r = ensure_locked(&home);
        assert!(r.is_ok() && !read_only(&user) && mounts::locked(&home), "not repaired: {r:?}");
        std::fs::write(format!("{user}/f"), b"x").unwrap();
        let t = CString::new(b.as_str()).unwrap();
        // SAFETY: a valid path.
        unsafe { libc::umount2(t.as_ptr(), libc::MNT_DETACH) };
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A folder made, signed in and filled as the service does it, on an
    /// image in `dir`, with `known` written in `user`. Returns its volume key.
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
        std::fs::write(format!("{}/user/known", home_of(user)), known).unwrap();
        vk
    }

    fn sign_in(disk: &Disk, user: &str, vk: &crate::steps::VolumeKey) {
        disk.device(user).unwrap().activate_with_key(&new_dm_name(user).unwrap(), vk).unwrap();
        mount_top(user).unwrap();
        attach(user).unwrap();
        unmount_top(user).unwrap();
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

    /// After a retirement: no key in a kernel keyring under libcryptsetup's
    /// description (review L-f), and no loop device left on the image.
    fn no_key_left(images: &std::path::Path, user: &str) {
        let keys = std::fs::read_to_string("/proc/keys").unwrap_or_default();
        assert!(!keys.lines().any(|l| l.contains("cryptsetup:")), "a keyring entry is left: {keys}");
        let img = images.join(format!("{user}.home"));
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
            let page = libc::mmap(std::ptr::null_mut(), 4096, libc::PROT_READ | libc::PROT_WRITE,
                                  libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0);
            assert_ne!(page, libc::MAP_FAILED);
            let mut reg = [page as u64, 4096, 1, 0];
            assert_eq!(libc::ioctl(u, 0xC020_AA00_u32 as _, reg.as_mut_ptr()), 0, "UFFDIO_REGISTER");
            let f = std::fs::File::create(path).unwrap().into_raw_fd();
            let addr = page as usize;
            let t = std::thread::spawn(move || {
                let n = libc::write(f, addr as *const libc::c_void, 4096);
                libc::close(f);
                n
            });
            std::thread::sleep(Duration::from_millis(500));
            (std::os::fd::OwnedFd::from_raw_fd(u), t)
        }
    }

    // Review N1: a flush is given up only when writes stop making progress
    // (or at the ceiling), never while they move.
    #[test]
    fn a_flush_is_given_up_only_when_writes_stop() {
        use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
        use std::sync::Arc;
        let ms = Duration::from_millis;
        let far = || Instant::now() + Duration::from_secs(10);
        let sleeper = |d: Duration, v: u32| worker(move || { std::thread::sleep(d); v }, |_| ()).unwrap();
        // Counters moving for five times the stall limit, then done: waited for.
        let n = AtomicU64::new(0);
        let r = sleeper(ms(500), 1).wait(|| Some((vec![n.fetch_add(1, Ordering::SeqCst)], false)), ms(100), far(), || false);
        assert_eq!(r, Ok(1));
        // Nothing moving but I/O in flight (the commit's flush through the
        // loop device, review M-1): waited for too.
        let r = sleeper(ms(500), 2).wait(|| Some((vec![7], true)), ms(100), far(), || false);
        assert_eq!(r, Ok(2));
        // Nothing moving and nothing in flight: given up after the stall
        // limit, not before.
        let t0 = Instant::now();
        let r = sleeper(ms(1500), 3).wait(|| Some((vec![7], false)), ms(200), far(), || false);
        assert!(r.as_ref().is_err_and(|e| e.contains("nothing moved")) && t0.elapsed() >= ms(200), "{r:?}");
        // Activity that cannot be read: no movement either.
        let r = sleeper(ms(1500), 4).wait(|| None, ms(100), far(), || false);
        assert!(r.is_err(), "{r:?}");
        // Moving for ever: given up at the deadline.
        let t0 = Instant::now();
        let r = sleeper(ms(1500), 5).wait(|| Some((vec![0], true)), ms(100), Instant::now() + ms(400), || false);
        assert!(r.as_ref().is_err_and(|e| e.contains("ceiling")) && t0.elapsed() >= ms(400), "{r:?}");
        // Moving past the deadline while nobody else holds the folder
        // (review 4, finding 2): waited for to its end.
        let r = sleeper(ms(1500), 7).wait(|| Some((vec![0], true)), ms(100), Instant::now() + ms(400), || true);
        assert_eq!(r, Ok(7));
        // ... but a stall past the deadline is still given up.
        let r = sleeper(ms(3000), 8).wait(|| Some((vec![0], false)), ms(300), Instant::now() + ms(100), || true);
        assert!(r.as_ref().is_err_and(|e| e.contains("nothing moved")), "{r:?}");
        // Given up: counted as left until it ends, then cleaned up (review
        // L-1, L-7); a step that runs normally is never counted.
        let cleaned = Arc::new(AtomicBool::new(false));
        let c2 = cleaned.clone();
        let before = LEFT.load(Ordering::SeqCst);
        let job = worker(move || { std::thread::sleep(ms(300)); 6 }, move |v| c2.store(v == 6, Ordering::SeqCst)).unwrap();
        assert_eq!(LEFT.load(Ordering::SeqCst), before, "a running step counted as left");
        assert!(job.wait(|| Some((vec![0], false)), ms(50), far(), || false).is_err());
        assert!(LEFT.load(Ordering::SeqCst) >= before + 1);
        let t0 = Instant::now();
        while !cleaned.load(Ordering::SeqCst) && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(ms(20));
        }
        assert!(cleaned.load(Ordering::SeqCst), "the abandoned result was not cleaned up");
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
        let known = format!("{}/user/known", home_of(user));
        // The holder: a mount namespace of its own, a copy of every mount.
        // A large write just before the sign-out, held: flushed through the
        // stage before the shutdown, so kept (review N1).
        let big: Vec<u8> = (0..48u32 << 20).map(|i| (i.wrapping_mul(40503) >> 7) as u8).collect();
        std::fs::write(format!("{}/user/big-held", home_of(user)), &big).unwrap();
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
        assert!(std::fs::read(format!("{}/user/big-held", home_of(user))).unwrap() == big, "the held write was lost");
        let here = crate::sys::stat_path(&home_of(user), true).unwrap().st_dev;
        let there = crate::sys::stat_path(&format!("/proc/{}/root{}", holder.0.id(), home_of(user)), true).unwrap().st_dev;
        assert_ne!(here, there, "the new sign-in got the holder's file system");
        std::fs::write(format!("{}/user/after", home_of(user)), b"x").unwrap();
        // A second holder while the first one's retired mapping (the same
        // file system ID) is still held: the mount for the shutdown reaches
        // the second holder's file system, not a new one (re-review, VM
        // question 1), and a write made just before is kept.
        let holder2 = Holder::new();
        let through2 = format!("/proc/{}/root{}/user/after", holder2.0.id(), home_of(user));
        assert_eq!(std::fs::read(&through2).unwrap(), b"x");
        let big2: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(97) >> 3) as u8).collect();
        std::fs::write(format!("{}/user/big-held2", home_of(user)), &big2).unwrap();
        let c = close(user).unwrap();
        assert!(c.shut_down && c.retired.is_some() && c.flushed == Some(true) && !c.data_may_be_lost, "{c:?}");
        let r = std::fs::read(&through2);
        assert_eq!(r.as_ref().map_err(|e| e.raw_os_error()).err(), Some(Some(libc::EIO)), "the second holder still reads: {r:?}");
        no_key_left(&images, user);
        sign_in(&disk, user, &vk);
        assert!(std::fs::read(format!("{}/user/big-held2", home_of(user))).unwrap() == big2, "the second held write was lost");
        holder2.end();
        // Not held this time: a plain unmount, which commits everything
        // (review N1), even a large write made just before.
        let big: Vec<u8> = (0..48u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        std::fs::write(format!("{}/user/big-unheld", home_of(user)), &big).unwrap();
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
        assert_eq!(std::fs::read(format!("{}/user/after", home_of(user))).unwrap(), b"x");
        assert!(std::fs::read(format!("{}/user/big-unheld", home_of(user))).unwrap() == big, "the unheld write was lost");
        let holder = Holder::new();
        for p in [format!("{}/user", home_of(user)), format!("{}/config", home_of(user)), format!("{}/apps", home_of(user)), home_of(user)] {
            umount_all(&p, Duration::from_secs(5)).unwrap();
        }
        crate::dm::suspend(&dm_name(user).unwrap(), true).unwrap();
        let c3 = close(user).unwrap();
        assert!(c3.retired.is_some(), "{c3:?}");
        assert!(mappings(&format!("{}.", dm_name(user).unwrap())).iter().all(|(_, t)| t == &["error".to_string()]));
        sign_in(&disk, user, &vk);
        for p in [format!("{}/user", home_of(user)), format!("{}/config", home_of(user)), format!("{}/apps", home_of(user)), home_of(user)] {
            umount_all(&p, Duration::from_secs(5)).unwrap();
        }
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
        umount_all(&format!("{}/user", home_of(user)), Duration::from_secs(5)).unwrap();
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
        crate::sys::syncfs(crate::sys::open_dir_read(&format!("{}/user", home_of(user))).unwrap().as_raw_fd()).unwrap();
        // Since D155 a folder's file system is set aside, and this loss
        // cannot happen; the report stays as a backstop for device errors.
        // Made possible again here as an image of the earlier format would
        // be: the folder's free space trimmed (punched) while it is open.
        trim(user).unwrap();
        // Fill the images' file system.
        let fill = imgs.join("fill");
        assert!(sh(&format!("fallocate -l $(( $(stat -f -c '%a*%S' {i}) - 4096 )) {f}; i=0; while head -c 65536 /dev/zero > {f}.$i 2>/dev/null; do i=$((i+1)); done; sync",
                            i = imgs.display(), f = fill.display())));
        // A write the image has no room for (accepted into the cache).
        let big: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 11) as u8).collect();
        std::fs::write(format!("{}/user/lost", home_of(user)), &big).unwrap();
        let c = close(user).unwrap();
        assert!(c.data_may_be_lost && c.flushed == Some(false) && c.flush_error.is_some() && !c.shut_down, "{c:?}");
        assert!(!is_open(user).unwrap(), "{c:?}");
        no_key_left(&imgs, user);
        // Space freed: the folder opens with what was committed.
        assert!(sh(&format!("rm -f {f} {f}.*; sync", f = fill.display())));
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(format!("{}/user/known", home_of(user))).unwrap(), b"committed");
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
        let (uffd, writer) = stuck_write(&format!("{}/user/stuck", home_of(user)));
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
        eprintln!("the stuck write ended with {n} once released; the close took {took:?}");
        let t1 = Instant::now();
        while !mappings(&format!("home-{user}")).is_empty() && t1.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(200));
        }
        assert!(mappings(&format!("home-{user}")).is_empty(), "{:?}", mappings(&format!("home-{user}")));
        sign_in(&disk, user, &vk);
        assert_eq!(std::fs::read(format!("{}/user/known", home_of(user))).unwrap(), b"kept");
        // L-a: a holder, then everything unmounted here by hand, then the close.
        let holder = Holder::new();
        let through = format!("/proc/{}/root{}/user/known", holder.0.id(), home_of(user));
        assert_eq!(std::fs::read(&through).unwrap(), b"kept");
        for p in [format!("{}/user", home_of(user)), format!("{}/config", home_of(user)), format!("{}/apps", home_of(user)), home_of(user)] {
            umount_all(&p, Duration::from_secs(5)).unwrap();
        }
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
        assert_eq!(std::fs::read(format!("{}/user/known", home_of(user))).unwrap(), b"kept");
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
