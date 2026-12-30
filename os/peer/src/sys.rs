//! The kernel calls behind the check. Every read is bounded, and nothing is
//! opened from a path that the caller names. One exception to leaving its root
//! alone: the mark of an app's bus proxy (`read_info`).

use crate::{rule, Cred, Info, Kernel, CGROUP_MAX, MOUNTS_MAX};
use std::io::{self, Read};
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd};

const SO_PEERPIDFD: libc::c_int = 77;
const PIDFD_INFO_PID: u64 = 1;
const PIDFD_INFO_CREDS: u64 = 2;
const PIDFD_INFO_CGROUPID: u64 = 4;

/// `struct pidfd_info`, its first version (64 bytes, Linux 6.13).
#[repr(C)]
#[derive(Default)]
struct PidfdInfo {
    mask: u64,
    cgroupid: u64,
    pid: u32,
    tgid: u32,
    ppid: u32,
    ruid: u32,
    rgid: u32,
    euid: u32,
    egid: u32,
    suid: u32,
    sgid: u32,
    fsuid: u32,
    fsgid: u32,
    exit_code: i32,
}

// _IOWR(0xFF, 11, 64 bytes)
const PIDFD_GET_INFO: libc::c_ulong = (3 << 30) | (64 << 16) | (0xFF << 8) | 11;

pub fn peer_cred(sock: BorrowedFd<'_>) -> io::Result<Cred> {
    // SAFETY: getsockopt fills one ucred of the size given.
    let mut c: libc::ucred = unsafe { std::mem::zeroed() };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    let r = unsafe { libc::getsockopt(sock.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&mut c as *mut libc::ucred).cast(), &mut len) };
    if r != 0 {
        return Err(io::Error::last_os_error());
    }
    if len as usize != std::mem::size_of::<libc::ucred>() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "SO_PEERCRED gave a short answer"));
    }
    Ok(Cred { uid: c.uid, pid: c.pid })
}

pub fn peer_pidfd(sock: BorrowedFd<'_>) -> io::Result<OwnedFd> {
    let mut fd: libc::c_int = -1;
    let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: getsockopt fills one int.
    let r = unsafe { libc::getsockopt(sock.as_raw_fd(), libc::SOL_SOCKET, SO_PEERPIDFD, (&mut fd as *mut libc::c_int).cast(), &mut len) };
    if r != 0 {
        return Err(io::Error::last_os_error());
    }
    if len as usize != std::mem::size_of::<libc::c_int>() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "SO_PEERPIDFD gave a short answer"));
    }
    if fd < 0 {
        return Err(io::Error::from_raw_os_error(libc::EBADF));
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// A descriptor of the process that has this number now. Number 0 and those that
/// are no process's are refused by the kernel.
pub fn pidfd_open(pid: u32) -> io::Result<OwnedFd> {
    let pid = libc::pid_t::try_from(pid).map_err(|_| io::Error::from_raw_os_error(libc::ERANGE))?;
    // SAFETY: a system call with two integers.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd as libc::c_int) })
}

pub struct Real;

impl Kernel for Real {
    type Pidfd = OwnedFd;

    fn info(&self, pidfd: &OwnedFd) -> io::Result<Info> {
        let mut i = PidfdInfo { mask: PIDFD_INFO_PID | PIDFD_INFO_CREDS | PIDFD_INFO_CGROUPID, ..Default::default() };
        // SAFETY: the ioctl fills at most the 64 bytes of `i`.
        let r = unsafe { libc::ioctl(pidfd.as_raw_fd(), PIDFD_GET_INFO as _, &mut i as *mut PidfdInfo) };
        if r != 0 {
            return Err(io::Error::last_os_error());
        }
        let want = PIDFD_INFO_PID | PIDFD_INFO_CREDS | PIDFD_INFO_CGROUPID;
        if i.mask & want != want {
            return Err(io::Error::new(io::ErrorKind::Unsupported, "the kernel did not give the process's control group"));
        }
        let pid = i32::try_from(i.pid).map_err(|_| io::Error::from_raw_os_error(libc::ERANGE))?;
        Ok(Info { pid, euid: i.euid, cgroup_id: i.cgroupid })
    }

    fn read_cgroup(&self, pid: i32, max: usize) -> io::Result<Vec<u8>> {
        read_bounded(&format!("/proc/{pid}/cgroup"), max)
    }

    fn read_mounts(&self, pid: i32, max: usize) -> io::Result<Vec<u8>> {
        read_bounded(&format!("/proc/{pid}/mountinfo"), max)
    }

    fn read_info(&self, pid: i32, max: usize) -> io::Result<Vec<u8>> {
        use std::os::unix::fs::OpenOptionsExt;
        let no = |why| Err(io::Error::new(io::ErrorKind::InvalidData, why));
        // `root` is the kernel's link to the process's own root. O_PATH: nothing
        // is asked of the filesystem there.
        let root = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_PATH | libc::O_DIRECTORY).open(format!("/proc/{pid}/root"))?;
        // Only a root in memory, as the proxy has it, where an open and a read end
        // at once. Told by the mount's number, which stays its own while `root` is
        // open, so that nothing is asked of the filesystem.
        let fdinfo = read_bounded(&format!("/proc/self/fdinfo/{}", root.as_raw_fd()), CGROUP_MAX)?;
        let mounts = self.read_mounts(pid, MOUNTS_MAX)?;
        if rule::mount_of(&fdinfo).and_then(|id| rule::mount_type(&mounts, id)) != Some(b"tmpfs") {
            return no("its root is not held in memory");
        }
        let f = open_in(&root, c".flatpak-info")?;
        if !f.metadata()?.is_file() {
            return no("not a file");
        }
        let mut buf = Vec::with_capacity(512);
        f.take((max as u64).saturating_add(1)).read_to_end(&mut buf)?;
        if buf.len() > max {
            return no("longer than the bound");
        }
        Ok(buf)
    }

    fn cgroup_id(&self, path: &str) -> io::Result<u64> {
        use std::os::unix::fs::MetadataExt;
        let root = std::fs::symlink_metadata("/sys/fs/cgroup")?;
        let m = std::fs::symlink_metadata(format!("/sys/fs/cgroup{path}"))?;
        // A group of the one cgroup2 tree: a directory on the root's own
        // filesystem (an inode number is only an ID within its device).
        if !m.is_dir() || m.dev() != root.dev() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "not a control group"));
        }
        Ok(m.ino())
    }
}

/// Opens `name` in `dir` to read, without waiting: no link followed, nothing
/// outside `dir`, and nothing that is mounted there, which is refused before it
/// is opened.
fn open_in(dir: &std::fs::File, name: &std::ffi::CStr) -> io::Result<std::fs::File> {
    // SAFETY: an open_how of zeroes is one that asks for nothing.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    how.flags = (libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC) as u64;
    how.resolve = libc::RESOLVE_NO_XDEV | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS | libc::RESOLVE_BENEATH;
    // SAFETY: openat2 with a valid name and an open_how of the size given.
    let fd = unsafe { libc::syscall(libc::SYS_openat2, dir.as_raw_fd(), name.as_ptr(), &how, std::mem::size_of::<libc::open_how>()) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { std::fs::File::from_raw_fd(fd as libc::c_int) })
}

fn read_bounded(path: &str, max: usize) -> io::Result<Vec<u8>> {
    let f = std::fs::File::open(path)?;
    let mut buf = Vec::with_capacity(512);
    f.take((max as u64).saturating_add(1)).read_to_end(&mut buf)?;
    if buf.len() > max {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "longer than the bound"));
    }
    Ok(buf)
}
