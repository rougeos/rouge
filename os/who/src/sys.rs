//! System calls the libc crate does not wrap, and small helpers over /proc.
//! (Copied in spirit from os/accounts, which has its own; not shared, so that
//! the account service's large branch in flight is left alone.)

use std::ffi::CString;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

// The same numbers on x86_64 and aarch64 (the generic table).
const SYS_PIDFD_SEND_SIGNAL: libc::c_long = 424;
const SYS_PIDFD_OPEN: libc::c_long = 434;
const SYS_OPENAT2: libc::c_long = 437;
/// SO_PEERPIDFD (Linux 6.5; asm-generic, the same on both architectures).
pub const SO_PEERPIDFD: libc::c_int = 77;

pub const RESOLVE_NO_XDEV: u64 = 0x01;
pub const RESOLVE_NO_MAGICLINKS: u64 = 0x02;
pub const RESOLVE_NO_SYMLINKS: u64 = 0x04;
pub const RESOLVE_BENEATH: u64 = 0x08;

#[repr(C)]
struct OpenHow {
    flags: u64,
    mode: u64,
    resolve: u64,
}

fn err() -> std::io::Error {
    std::io::Error::last_os_error()
}

/// openat2(2): `path` relative to `dir`, with `resolve` restrictions.
pub fn openat2(dir: RawFd, path: &str, flags: libc::c_int, resolve: u64) -> std::io::Result<OwnedFd> {
    let p = CString::new(path).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    let how = OpenHow { flags: (flags | libc::O_CLOEXEC) as u64, mode: 0, resolve };
    // SAFETY: a valid C string and an open_how of the size given.
    let fd = unsafe { libc::syscall(SYS_OPENAT2, dir, p.as_ptr(), &how as *const OpenHow, std::mem::size_of::<OpenHow>()) };
    if fd < 0 {
        return Err(err());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

/// The host's root, as systemd (PID 1) sees it: every path a caller names
/// is resolved beneath it, whatever the service's own mount namespace.
pub fn host_root() -> std::io::Result<OwnedFd> {
    let p = CString::new("/proc/1/root").unwrap();
    // SAFETY: a valid C string.
    let fd = unsafe { libc::open(p.as_ptr(), libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(err());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// What statx says of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stat {
    pub dev: u64,
    pub ino: u64,
    pub mode: u32,
    pub rdev: u64,
    pub mnt_id: u64,
    pub mount_root: bool,
    pub uid: u32,
    pub size: u64,
}

impl Stat {
    pub fn is_dir(&self) -> bool {
        self.mode & libc::S_IFMT == libc::S_IFDIR
    }
    pub fn is_reg(&self) -> bool {
        self.mode & libc::S_IFMT == libc::S_IFREG
    }
    pub fn is_dev(&self) -> bool {
        matches!(self.mode & libc::S_IFMT, libc::S_IFCHR | libc::S_IFBLK)
    }
}

pub fn makedev(major: u32, minor: u32) -> u64 {
    libc::makedev(major, minor)
}

/// statx(2) of `path` relative to `dir` with `flags`. AT_STATX_DONT_SYNC is
/// always added, so a remote or FUSE file system answers from its cache
/// rather than making the walk wait on it.
pub fn statx(dir: RawFd, path: &str, flags: libc::c_int) -> std::io::Result<Stat> {
    let p = CString::new(path).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: zeroed statx is a valid value; statx fills it.
    let mut sx: libc::statx = unsafe { std::mem::zeroed() };
    let mask = libc::STATX_TYPE | libc::STATX_MODE | libc::STATX_INO | libc::STATX_UID | libc::STATX_SIZE | libc::STATX_MNT_ID;
    // SAFETY: a valid C string and buffer.
    let r = unsafe { libc::statx(dir, p.as_ptr(), flags | libc::AT_STATX_DONT_SYNC, mask, &mut sx) };
    if r != 0 {
        return Err(err());
    }
    Ok(Stat {
        dev: makedev(sx.stx_dev_major, sx.stx_dev_minor),
        ino: sx.stx_ino,
        mode: sx.stx_mode as u32,
        rdev: makedev(sx.stx_rdev_major, sx.stx_rdev_minor),
        mnt_id: if sx.stx_mask & libc::STATX_MNT_ID != 0 { sx.stx_mnt_id } else { 0 },
        mount_root: sx.stx_attributes_mask & libc::STATX_ATTR_MOUNT_ROOT as u64 != 0 && sx.stx_attributes & libc::STATX_ATTR_MOUNT_ROOT as u64 != 0,
        uid: sx.stx_uid,
        size: sx.stx_size,
    })
}

/// statx of an open descriptor.
pub fn fstat(fd: RawFd) -> std::io::Result<Stat> {
    statx(fd, "", libc::AT_EMPTY_PATH)
}

pub fn pidfd_open(pid: i32) -> std::io::Result<OwnedFd> {
    // SAFETY: pidfd_open with no flags.
    let fd = unsafe { libc::syscall(SYS_PIDFD_OPEN, pid, 0) };
    if fd < 0 {
        return Err(err());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

/// Whether the process behind a pidfd is still running (signal 0). The
/// service has no CAP_KILL, so for another user's process the answer is
/// EPERM, which means it is there; only ESRCH means it has ended.
pub fn pidfd_alive(fd: RawFd) -> bool {
    // SAFETY: signal 0 through a pidfd, no siginfo.
    let r = unsafe { libc::syscall(SYS_PIDFD_SEND_SIGNAL, fd, 0, std::ptr::null::<libc::siginfo_t>(), 0) };
    r == 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

/// The PID a pidfd refers to, from its fdinfo ("Pid:"; -1 once it has
/// ended, 0 if it is in another PID namespace).
pub fn pidfd_pid(fd: RawFd) -> Option<i32> {
    let t = std::fs::read_to_string(format!("/proc/self/fdinfo/{fd}")).ok()?;
    t.lines().find_map(|l| l.strip_prefix("Pid:")).and_then(|v| v.trim().parse().ok())
}

/// A file's text, at most `max` bytes, from an open descriptor; refused
/// unless it is a regular file.
pub fn read_regular(fd: &OwnedFd, max: u64) -> std::io::Result<String> {
    use std::io::Read;
    let st = fstat(fd.as_raw_fd())?;
    if !st.is_reg() || st.size > max {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    let mut f = std::fs::File::from(fd.try_clone()?);
    let mut buf = Vec::new();
    f.by_ref().take(max).read_to_end(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// The peer's credentials on a Unix socket.
pub fn peer_cred(fd: RawFd) -> Option<libc::ucred> {
    // SAFETY: getsockopt fills one ucred of the size given.
    let mut c: libc::ucred = unsafe { std::mem::zeroed() };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    let r = unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_PEERCRED, (&mut c as *mut libc::ucred).cast(), &mut len) };
    (r == 0).then_some(c)
}

/// The peer's pidfd on a Unix socket (SO_PEERPIDFD).
pub fn peer_pidfd(fd: RawFd) -> std::io::Result<OwnedFd> {
    let mut pfd: libc::c_int = -1;
    let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: getsockopt fills one int.
    let r = unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, SO_PEERPIDFD, (&mut pfd as *mut libc::c_int).cast(), &mut len) };
    if r != 0 || pfd < 0 {
        return Err(err());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(pfd) })
}

/// The real user ID of a process, from /proc.
pub fn uid_of(pid: i32) -> Option<u32> {
    let s = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    s.lines().find_map(|l| l.strip_prefix("Uid:")).and_then(|v| v.split_whitespace().next()?.parse().ok())
}

/// Whether a process is a kernel thread (PF_KTHREAD in its flags).
pub fn is_kthread(pid: i32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|s| {
            let rest = &s[s.rfind(')')? + 2..];
            // Fields after the name: state(3) ppid(4) ... flags is field 9.
            rest.split(' ').nth(6)?.parse::<u64>().ok()
        })
        .map(|f| f & 0x0020_0000 != 0)
        .unwrap_or(false)
}

/// Every PID in /proc.
pub fn pids() -> Vec<i32> {
    std::fs::read_dir("/proc")
        .map(|rd| rd.flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).collect())
        .unwrap_or_default()
}

/// mountinfo's escaping (\ooo) undone.
pub fn unescape_octal(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 4 <= b.len() {
            if let Some(n) = s.get(i + 1..i + 4).and_then(|o| u8::from_str_radix(o, 8).ok()) {
                out.push(n);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// One line of mountinfo, parsed (proc(5)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountLine {
    pub id: u64,
    pub dev: u64,
    pub root: String,
    pub point: String,
    pub fstype: String,
    pub source: String,
    /// Its peer group, if shared (`shared:N`).
    pub shared: Option<u64>,
    /// The peer group it receives mounts and unmounts from (`master:N`).
    pub master: Option<u64>,
}

pub fn parse_mountinfo(text: &str) -> Vec<MountLine> {
    text.lines()
        .filter_map(|l| {
            let (left, right) = l.split_once(" - ")?;
            let f: Vec<&str> = left.split(' ').collect();
            let r: Vec<&str> = right.split(' ').collect();
            if f.len() < 6 || r.len() < 2 {
                return None;
            }
            let (ma, mi) = f[2].split_once(':')?;
            let tag = |t: &str| f[6..].iter().find_map(|o| o.strip_prefix(t)?.parse().ok());
            Some(MountLine {
                id: f[0].parse().ok()?,
                dev: makedev(ma.parse().ok()?, mi.parse().ok()?),
                root: unescape_octal(f[3]),
                point: unescape_octal(f[4]),
                fstype: r[0].to_string(),
                source: unescape_octal(r[1]),
                shared: tag("shared:"),
                master: tag("master:"),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_process_of_another_user_is_alive() {
        // PID 1 is root's: without CAP_KILL signal 0 gives EPERM, not ESRCH.
        let fd = pidfd_open(1).unwrap();
        assert!(pidfd_alive(fd.as_raw_fd()));
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let fd = pidfd_open(child.id() as i32).unwrap();
        child.wait().unwrap();
        assert!(!pidfd_alive(fd.as_raw_fd()));
    }

    #[test]
    fn mountinfo_is_parsed_by_fields() {
        let t = "36 35 98:0 /mnt1 /mnt\\040two rw,noatime master:1 - ext3 /dev/root rw,errors=continue\n\
                 40 1 0:45 / /home/u1 rw shared:9 - btrfs /dev/mapper/home-u1 rw\n\
                 41 1 0:46 / /x rw - tmpfs tmpfs rw\n";
        let m = parse_mountinfo(t);
        assert_eq!(m.len(), 3);
        assert_eq!(m[0].point, "/mnt two");
        assert_eq!(m[0].dev, makedev(98, 0));
        assert_eq!(m[0].source, "/dev/root");
        assert_eq!(m[1].source, "/dev/mapper/home-u1");
        assert_eq!(m[1].fstype, "btrfs");
        assert_eq!(m[2].id, 41);
        assert_eq!((m[0].shared, m[0].master), (None, Some(1)));
        assert_eq!((m[1].shared, m[1].master), (Some(9), None));
    }
}
