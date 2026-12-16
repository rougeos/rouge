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
const OPTIONS: &str = "compress=zstd:1,discard=async";
/// The LUKS2 header and key-slot area: allocated before formatting, so that
/// header writes never need new space on the partition.
const HEADER_BYTES: i64 = 16 << 20;
const FS_IOC_GETFLAGS: libc::c_ulong = 0x8008_6601;
const FS_IOC_SETFLAGS: libc::c_ulong = 0x4008_6602;
const FS_NOCOW_FL: libc::c_long = 0x0080_0000;

pub fn dm_name(user: &str) -> String {
    format!("home-{user}")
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

fn io(what: &str, e: std::io::Error) -> String {
    format!("{what}: {e}")
}

/// Mount the top level of the open device at the staging path.
pub fn mount_top(user: &str) -> Res<PathBuf> {
    let st = stage_of(user);
    std::fs::create_dir_all(&st).map_err(|e| format!("mkdir {st}: {e}"))?;
    let _ = std::fs::set_permissions(STAGE, std::fs::Permissions::from_mode(0o700));
    if !mounts::is_mounted(&st) {
        let dev = format!("/dev/mapper/{}", dm_name(user));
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

/// Close the folder: unmount the folders and the root, then the device.
/// Returns how long the device took to close.
pub fn close(user: &str) -> Res<f64> {
    let home = home_of(user);
    for d in ["user", "config", "apps"] {
        umount_all(&format!("{home}/{d}"), Duration::from_secs(5))?;
    }
    umount_all(&home, Duration::from_secs(5))?;
    unmount_top(user)?;
    let t0 = Instant::now();
    let dm = dm_name(user);
    loop {
        if !luks::is_active(&dm) {
            break;
        }
        match luks::deactivate(&dm) {
            Ok(()) => break,
            Err(e) if t0.elapsed() < Duration::from_secs(10) => {
                eprintln!("{user}: {e}; retrying");
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(format!("{e} (still in use after 10 s; holders: {})", holders(user))),
        }
    }
    Ok(t0.elapsed().as_secs_f64())
}

/// Processes whose mount namespace still has the folder mounted (to say
/// why a device does not close).
fn holders(user: &str) -> String {
    let dev = format!("/dev/mapper/{}", dm_name(user));
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for e in rd.flatten() {
            let pid = e.file_name().to_string_lossy().into_owned();
            if !pid.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(mi) = std::fs::read_to_string(format!("/proc/{pid}/mountinfo")) {
                if mi.lines().any(|l| l.contains(&dev) || l.contains(&format!(" /home/{user} "))) {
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
pub fn trim(user: &str) -> Res<u64> {
    trim_at(&home_of(user))
}

fn trim_at(home: &str) -> Res<u64> {
    use std::os::unix::io::AsRawFd;
    #[repr(C)]
    struct Range {
        start: u64,
        len: u64,
        minlen: u64,
    }
    const FITRIM: libc::c_ulong = 0xC018_5879;
    let p = format!("{home}/user");
    // A directory, or nothing: a FIFO put there offline is not waited on.
    let f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&p)
        .map_err(|e| format!("{p}: {e}"))?;
    let mut r = Range { start: 0, len: u64::MAX, minlen: 0 };
    // SAFETY: FITRIM reads and writes one fstrim_range.
    if unsafe { libc::ioctl(f.as_raw_fd(), FITRIM, &mut r) } != 0 {
        return Err(format!("trim {p}: {}", std::io::Error::last_os_error()));
    }
    Ok(r.len)
}

pub fn is_open(user: &str) -> bool {
    luks::is_active(&dm_name(user)) || mounts::is_mounted(&home_of(user))
}

/// What an interrupted sign-in or sign-out leaves: the device open with the
/// folder not mounted. Taken down. Returns whether anything was.
pub fn clear_stale(user: &str) -> Res<bool> {
    let home = home_of(user);
    if mounts::is_mounted(&home) || !luks::is_active(&dm_name(user)) {
        return Ok(false);
    }
    close(user)?;
    Ok(true)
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
        // SAFETY: fallocate on an open file descriptor.
        if unsafe { libc::fallocate(f.as_raw_fd(), 0, 0, HEADER_BYTES) } != 0 {
            return Err(format!("allocate the header of {n}: {}", std::io::Error::last_os_error()));
        }
        f.sync_all().map_err(|e| format!("fsync {n}: {e}"))?;
        d.sync_all().map_err(|e| format!("fsync {}: {e}", self.home.display()))
    }

    fn format(&self, user: &str, volume_key: &[u8]) -> Res<Box<dyn Keys>> {
        let n = format!("{user}.home.new");
        Ok(Box::new(Device::format(self.open_image(&n)?, &n, volume_key, user)?))
    }

    fn populate(&self, user: &str, rec: &Record, secret: &[u8]) -> Res<Vec<String>> {
        let dm = dm_name(user);
        let n = format!("{user}.home.new");
        Device::open(self.open_image(&n)?, &n)?.activate(&dm, secret)?;
        let r = (|| -> Res<Vec<String>> {
            crate::util::must("mkfs.btrfs", &["-q", "-f", "-L", user, &format!("/dev/mapper/{dm}")])?;
            let top = mount_top(user)?;
            let r = layout(&top, rec);
            let u = unmount_top(user);
            let entries = r?;
            u?;
            Ok(entries)
        })();
        let d = luks::deactivate(&dm);
        let entries = r?;
        d?;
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
}
