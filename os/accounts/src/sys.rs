//! System calls the service uses so that it never follows a name it did not
//! make (security review of 2026-12-15, spec 26 section 2): opening beneath a
//! directory without symbolic links (openat2), mounting from and onto
//! descriptors (open_tree, move_mount, mount_setattr), a loop device made
//! from an open file. Calls numbered from 424 up
//! have the same number on every architecture.

use std::ffi::CString;
use std::fs::File;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

pub type Res<T> = Result<T, String>;

const SYS_OPEN_TREE: libc::c_long = 428;
const SYS_MOVE_MOUNT: libc::c_long = 429;
const SYS_OPENAT2: libc::c_long = 437;
const SYS_MOUNT_SETATTR: libc::c_long = 442;

const OPEN_TREE_CLONE: libc::c_uint = 1;
const MOVE_MOUNT_F_EMPTY_PATH: libc::c_uint = 0x04;
const MOVE_MOUNT_T_EMPTY_PATH: libc::c_uint = 0x40;
pub const MOUNT_ATTR_RDONLY: u64 = 0x01;
pub const MOUNT_ATTR_NOSUID: u64 = 0x02;
pub const MOUNT_ATTR_NODEV: u64 = 0x04;

const RESOLVE_NO_XDEV: u64 = 0x01;
const RESOLVE_NO_MAGICLINKS: u64 = 0x02;
const RESOLVE_NO_SYMLINKS: u64 = 0x04;
const RESOLVE_BENEATH: u64 = 0x08;

#[repr(C)]
struct OpenHow {
    flags: u64,
    mode: u64,
    resolve: u64,
}

#[repr(C)]
struct MountAttr {
    attr_set: u64,
    attr_clr: u64,
    propagation: u64,
    userns_fd: u64,
}

fn c(s: &str) -> Res<CString> {
    CString::new(s).map_err(|_| format!("{s:?}: NUL in name"))
}

fn last_err() -> std::io::Error {
    std::io::Error::last_os_error()
}

/// How a name beneath a directory may be resolved.
#[derive(Clone, Copy)]
pub enum Beneath {
    /// No symbolic link anywhere, never above the directory, never into
    /// another mount: for the inside of a folder before it is attached.
    SameMount,
    /// The same, but crossing into mounts beneath is allowed: for folders
    /// already bound onto themselves.
    AnyMount,
}

/// openat2 beneath `dir`: no symbolic link followed, nothing outside `dir`.
pub fn open_beneath(dir: RawFd, name: impl AsRef<[u8]>, flags: libc::c_int, how: Beneath) -> std::io::Result<OwnedFd> {
    let n = CString::new(name.as_ref()).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    let mut resolve = RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_BENEATH;
    if let Beneath::SameMount = how {
        resolve |= RESOLVE_NO_XDEV;
    }
    let h = OpenHow { flags: (flags | libc::O_CLOEXEC | libc::O_NOFOLLOW) as u64, mode: 0, resolve };
    // SAFETY: openat2 with a valid path and an open_how of the size given.
    let r = unsafe { libc::syscall(SYS_OPENAT2, dir, n.as_ptr(), &h as *const OpenHow, std::mem::size_of::<OpenHow>()) };
    if r < 0 {
        return Err(last_err());
    }
    // SAFETY: a new descriptor that nothing else owns.
    Ok(unsafe { OwnedFd::from_raw_fd(r as RawFd) })
}

/// A path opened without following a symbolic link in any part of it: O_PATH,
/// so that nothing is opened of what is there (a last part that is a link gives
/// the link).
pub fn open_no_links(path: &std::path::Path) -> std::io::Result<OwnedFd> {
    use std::os::unix::ffi::OsStrExt;
    let p = CString::new(path.as_os_str().as_bytes()).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    let h = OpenHow { flags: (libc::O_PATH | libc::O_CLOEXEC | libc::O_NOFOLLOW) as u64, mode: 0, resolve: RESOLVE_NO_SYMLINKS };
    // SAFETY: openat2 with a valid path and an open_how of the size given.
    let r = unsafe { libc::syscall(SYS_OPENAT2, libc::AT_FDCWD, p.as_ptr(), &h as *const OpenHow, std::mem::size_of::<OpenHow>()) };
    if r < 0 {
        return Err(last_err());
    }
    // SAFETY: a new descriptor that nothing else owns.
    Ok(unsafe { OwnedFd::from_raw_fd(r as RawFd) })
}

/// Open an absolute path the OS made (not one on the users' partition),
/// refusing a symbolic link as its last part.
pub fn open_dir(path: &str) -> Res<OwnedFd> {
    let p = c(path)?;
    // SAFETY: a valid path.
    let r = unsafe { libc::open(p.as_ptr(), libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC) };
    if r < 0 {
        return Err(format!("open {path}: {}", last_err()));
    }
    // SAFETY: a new descriptor.
    Ok(unsafe { OwnedFd::from_raw_fd(r) })
}

/// The same, opened for reading (not O_PATH): what syncfs and an ioctl
/// need.
pub fn open_dir_read(path: &str) -> Res<OwnedFd> {
    let p = c(path)?;
    // SAFETY: a valid path.
    let r = unsafe { libc::open(p.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC) };
    if r < 0 {
        return Err(format!("open {path}: {}", last_err()));
    }
    // SAFETY: a new descriptor.
    Ok(unsafe { OwnedFd::from_raw_fd(r) })
}

pub fn fstat(fd: RawFd) -> std::io::Result<libc::stat> {
    // SAFETY: fstat fills the struct.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        return Err(last_err());
    }
    Ok(st)
}

/// lstat of `name` in `dir`.
pub fn stat_at(dir: RawFd, name: &str) -> std::io::Result<libc::stat> {
    let n = CString::new(name).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: fstatat fills the struct; AT_SYMLINK_NOFOLLOW never follows.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatat(dir, n.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } != 0 {
        return Err(last_err());
    }
    Ok(st)
}

pub fn is_reg(st: &libc::stat) -> bool {
    st.st_mode & libc::S_IFMT == libc::S_IFREG
}

pub fn is_blk(st: &libc::stat) -> bool {
    st.st_mode & libc::S_IFMT == libc::S_IFBLK
}

/// stat (`follow`) or lstat of an absolute path.
pub fn stat_path(path: &str, follow: bool) -> std::io::Result<libc::stat> {
    let p = CString::new(path).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: stat and lstat fill the struct.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    let r = if follow { unsafe { libc::stat(p.as_ptr(), &mut st) } } else { unsafe { libc::lstat(p.as_ptr(), &mut st) } };
    if r != 0 {
        return Err(last_err());
    }
    Ok(st)
}

/// syncfs(2) on the file system of `fd`.
pub fn syncfs(fd: RawFd) -> std::io::Result<()> {
    // SAFETY: a plain call on an open descriptor. Its error is read inside the
    // step, whose end makes calls of its own.
    crate::slow::timed("syncing a file system", || match unsafe { libc::syncfs(fd) } {
        0 => Ok(()),
        _ => Err(last_err()),
    })
}

const BTRFS_SUPER_MAGIC: i64 = 0x9123_683E;

/// Whether `fd` is on a btrfs file system.
pub fn is_btrfs(fd: RawFd) -> std::io::Result<bool> {
    // SAFETY: fstatfs fills the struct.
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatfs(fd, &mut st) } != 0 {
        return Err(last_err());
    }
    Ok(st.f_type as i64 == BTRFS_SUPER_MAGIC)
}

/// BTRFS_IOC_SHUTDOWN, _IOR('X', 125, __u32) (linux/btrfs.h).
const BTRFS_IOC_SHUTDOWN: libc::c_ulong = 0x8004_587D;
/// No freeze: the file system is marked shut down at once. The default (0)
/// and LOGFLUSH (1) freeze it first, and a freeze waits for every write in
/// progress, which another namespace's process can hold for ever (spec 26
/// section 6.6, review M1); the flush is done before, by `syncfs`.
const BTRFS_SHUTDOWN_FLAGS_NOLOGFLUSH: u32 = 2;

/// Shut down the btrfs file system of `fd`, in every mount of it in every
/// namespace, without freezing it: from then on every open, read, write
/// and mapping on it fails (spec 26 section 6.6). Flush it first.
pub fn btrfs_shutdown(fd: RawFd) -> std::io::Result<()> {
    let flags = BTRFS_SHUTDOWN_FLAGS_NOLOGFLUSH;
    // SAFETY: the ioctl reads one u32.
    if unsafe { libc::ioctl(fd, BTRFS_IOC_SHUTDOWN as _, &flags as *const u32) } != 0 {
        return Err(last_err());
    }
    Ok(())
}

/// A detached copy of the mount at `fd` (a bind, not yet attached).
pub fn clone_tree(fd: RawFd) -> Res<OwnedFd> {
    let e = c("")?;
    // SAFETY: open_tree on a descriptor with an empty path.
    let r = unsafe { libc::syscall(SYS_OPEN_TREE, fd, e.as_ptr(), OPEN_TREE_CLONE | libc::O_CLOEXEC as libc::c_uint | libc::AT_EMPTY_PATH as libc::c_uint) };
    if r < 0 {
        return Err(format!("open_tree: {}", last_err()));
    }
    // SAFETY: a new descriptor.
    Ok(unsafe { OwnedFd::from_raw_fd(r as RawFd) })
}

/// Set and clear mount attributes of the mount at `fd` (not recursive).
pub fn set_attr(fd: RawFd, set: u64, clear: u64) -> Res<()> {
    mount_setattr(fd, MountAttr { attr_set: set, attr_clr: clear, propagation: 0, userns_fd: 0 })
}

/// Take the mount at `fd` out of its peer group.
pub fn set_private(fd: RawFd) -> Res<()> {
    mount_setattr(fd, MountAttr { attr_set: 0, attr_clr: 0, propagation: libc::MS_PRIVATE, userns_fd: 0 })
}

fn mount_setattr(fd: RawFd, a: MountAttr) -> Res<()> {
    let e = c("")?;
    // SAFETY: mount_setattr on a descriptor with an empty path.
    let r = unsafe {
        libc::syscall(SYS_MOUNT_SETATTR, fd, e.as_ptr(), libc::AT_EMPTY_PATH as libc::c_uint, &a as *const MountAttr,
                      std::mem::size_of::<MountAttr>())
    };
    if r < 0 {
        return Err(format!("mount_setattr: {}", last_err()));
    }
    Ok(())
}

/// Attach the detached mount `tree` onto the directory `onto`.
pub fn attach_onto(tree: RawFd, onto: RawFd) -> Res<()> {
    let e = c("")?;
    // SAFETY: move_mount between two descriptors, empty paths.
    let r = unsafe { libc::syscall(SYS_MOVE_MOUNT, tree, e.as_ptr(), onto, e.as_ptr(), MOVE_MOUNT_F_EMPTY_PATH | MOVE_MOUNT_T_EMPTY_PATH) };
    if r < 0 {
        return Err(format!("move_mount: {}", last_err()));
    }
    Ok(())
}

// --- loop devices ---------------------------------------------------------------

const LOOP_CTL_GET_FREE: libc::c_ulong = 0x4C82;
const LOOP_CONFIGURE: libc::c_ulong = 0x4C0A;
const LOOP_GET_STATUS64: libc::c_ulong = 0x4C05;
const LO_FLAGS_READ_ONLY: u32 = 1;
const LO_FLAGS_AUTOCLEAR: u32 = 4;
const LO_FLAGS_DIRECT_IO: u32 = 16;
/// The loop device's block: what a folder's encryption works in (spec 26),
/// and enough for direct I/O on a disk of 4096-byte sectors.
const LOOP_BLOCK: u32 = 4096;

#[repr(C)]
struct LoopInfo64 {
    lo_device: u64,
    lo_inode: u64,
    lo_rdevice: u64,
    lo_offset: u64,
    lo_sizelimit: u64,
    lo_number: u32,
    lo_encrypt_type: u32,
    lo_encrypt_key_size: u32,
    lo_flags: u32,
    lo_file_name: [u8; 64],
    lo_crypt_name: [u8; 64],
    lo_encrypt_key: [u8; 32],
    lo_init: [u64; 2],
}

#[repr(C)]
struct LoopConfig {
    fd: u32,
    block_size: u32,
    info: LoopInfo64,
    reserved: [u64; 8],
}

/// A loop device backed by the open file `image` (never by a name), which
/// goes away by itself once nothing holds it open. Returns the open device
/// and its path under /dev.
///
/// The device has an open file description of the image to itself: a write
/// that fails behind it is then reported to its own flush, which a sync of
/// the service on `image` cannot take from it.
///
/// It reads and writes `image` with direct I/O: what is written through it
/// does not wait in the memory cache of the image's partition, so a program
/// that waits for its write to be handed to the disk is not answered before
/// that (nor is it durable before a flush), and nothing is cached twice. A
/// kernel that cannot do this goes through the cache without an error: said
/// in the log, and the device is used all the same.
///
/// It comes back with a lock on it (`unlock_loop`), taken before it is bound:
/// udev does not probe a device someone holds locked, and a probe that reads
/// while the device is being bound or let go gets an I/O error from the
/// kernel. A lock that cannot be had is done without.
pub fn loop_from(image: &File, label: &str) -> Res<(File, String)> {
    // SAFETY: F_GETFL takes no argument.
    let flags = unsafe { libc::fcntl(image.as_raw_fd(), libc::F_GETFL) };
    if flags < 0 {
        return Err(format!("loop device for {label}: the image's access mode: {}", last_err()));
    }
    // A file opened only for reading gets a device that cannot be written.
    let read_only = flags & libc::O_ACCMODE == libc::O_RDONLY;
    let own = std::fs::OpenOptions::new().read(true).write(!read_only).open(format!("/proc/self/fd/{}", image.as_raw_fd()))
        .map_err(|e| format!("loop device for {label}: the image, opened again: {e}"))?;
    let ctl = std::fs::OpenOptions::new().read(true).write(true).open("/dev/loop-control")
        .map_err(|e| format!("/dev/loop-control: {e}"))?;
    for _ in 0..16 {
        // SAFETY: LOOP_CTL_GET_FREE takes no argument.
        let n = unsafe { libc::ioctl(ctl.as_raw_fd(), LOOP_CTL_GET_FREE) };
        if n < 0 {
            return Err(format!("no free loop device: {}", last_err()));
        }
        let path = format!("/dev/loop{n}");
        let dev = match std::fs::OpenOptions::new().read(true).write(true).open(&path) {
            Ok(d) => d,
            Err(_) => continue,
        };
        // SAFETY: an all-zero loop_config is valid; fields set below.
        let mut cfg: LoopConfig = unsafe { std::mem::zeroed() };
        cfg.fd = own.as_raw_fd() as u32;
        cfg.block_size = LOOP_BLOCK;
        cfg.info.lo_flags = LO_FLAGS_AUTOCLEAR | LO_FLAGS_DIRECT_IO | if read_only { LO_FLAGS_READ_ONLY } else { 0 };
        #[cfg(test)]
        if THROUGH_THE_CACHE.load(std::sync::atomic::Ordering::SeqCst) {
            // As a folder was opened before (512-byte blocks, through the cache).
            (cfg.block_size, cfg.info.lo_flags) = (0, cfg.info.lo_flags & !LO_FLAGS_DIRECT_IO);
        }
        for (i, b) in label.bytes().take(63).enumerate() {
            cfg.info.lo_file_name[i] = b;
        }
        // SAFETY: flock takes an open descriptor.
        if unsafe { libc::flock(dev.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            // The lock only keeps probes away: the device is bound without it.
            rouge_peer::log!("{label:?}: the loop device of the folder's image could not be locked: {}", last_err());
        }
        // SAFETY: LOOP_CONFIGURE reads one loop_config.
        if unsafe { libc::ioctl(dev.as_raw_fd(), LOOP_CONFIGURE, &cfg as *const LoopConfig) } == 0 {
            match direct_io(&dev) {
                // Not asked for by a test that wants the cache: nothing to say.
                Ok(false) if cfg.info.lo_flags & LO_FLAGS_DIRECT_IO != 0 => rouge_peer::log!("{label:?}: the loop device of the folder's image goes through the memory cache: the kernel did not take direct I/O"),
                Ok(_) => {}
                Err(e) => rouge_peer::log!("{label:?}: whether the loop device of the folder's image has direct I/O is not known: {e}"),
            }
            return Ok((dev, path));
        }
        let e = last_err();
        if e.raw_os_error() != Some(libc::EBUSY) {
            return Err(format!("loop device for {label}: {e}"));
        }
        // Taken by someone else between the two calls: try the next one.
    }
    Err(format!("loop device for {label}: every free one was taken"))
}

/// Let udev probe the loop device `loop_from` gave: once what is on it is
/// open. One that is closed instead needs no call.
pub fn unlock_loop(dev: &File) {
    // SAFETY: flock takes an open descriptor.
    unsafe { libc::flock(dev.as_raw_fd(), libc::LOCK_UN) };
}

/// Whether the kernel reads and writes the loop device's file with direct I/O.
fn direct_io(dev: &File) -> Res<bool> {
    // SAFETY: an all-zero loop_info64 is valid; LOOP_GET_STATUS64 writes one.
    let mut info: LoopInfo64 = unsafe { std::mem::zeroed() };
    if unsafe { libc::ioctl(dev.as_raw_fd(), LOOP_GET_STATUS64, &mut info as *mut LoopInfo64) } != 0 {
        return Err(last_err().to_string());
    }
    Ok(info.lo_flags & LO_FLAGS_DIRECT_IO != 0)
}

/// A test's say: loop devices as they were made before direct I/O.
#[cfg(test)]
pub static THROUGH_THE_CACHE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
