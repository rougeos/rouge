//! System calls the libc crate does not wrap, and small helpers over /proc.
//! (Copied in spirit from os/accounts, which has its own; not shared, so that
//! the account service's large branch in flight is left alone.)

use std::ffi::CString;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

// The same numbers on x86_64 and aarch64 (the generic table).
const SYS_PIDFD_SEND_SIGNAL: libc::c_long = 424;
const SYS_PIDFD_OPEN: libc::c_long = 434;
const SYS_OPENAT2: libc::c_long = 437;
const SYS_PIDFD_GETFD: libc::c_long = 438;
/// SO_PEERPIDFD (Linux 6.5; asm-generic, the same on both architectures).
pub const SO_PEERPIDFD: libc::c_int = 77;

pub const RESOLVE_NO_XDEV: u64 = 0x01;
pub const RESOLVE_NO_MAGICLINKS: u64 = 0x02;
pub const RESOLVE_NO_SYMLINKS: u64 = 0x04;
pub const RESOLVE_BENEATH: u64 = 0x08;
/// No link of any kind, nothing outside the starting folder.
pub const BENEATH_STRICT: u64 = RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS;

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
    openat2_b(dir, path.as_bytes(), flags, resolve)
}

/// openat2 of a path given as bytes.
pub fn openat2_b(dir: RawFd, path: &[u8], flags: libc::c_int, resolve: u64) -> std::io::Result<OwnedFd> {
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
    statx_b(dir, path.as_bytes(), flags)
}

/// statx of a path given as bytes.
pub fn statx_b(dir: RawFd, path: &[u8], flags: libc::c_int) -> std::io::Result<Stat> {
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
    r == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// The PID a pidfd refers to, from its fdinfo ("Pid:"; -1 once it has
/// ended, 0 if it is in another PID namespace).
pub fn pidfd_pid(fd: RawFd) -> Option<i32> {
    let t = String::from_utf8(read_small(&format!("/proc/self/fdinfo/{fd}"), 64 << 10).ok()?).ok()?;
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

/// A regular file beneath `dir`, read only once it is known to be one:
/// opened O_PATH (with `resolve`), checked (a regular file of at most `max`
/// bytes, owned by `uid` if given), then opened again through that
/// descriptor and checked to be the same file.
pub fn read_checked(dir: RawFd, rel: &str, resolve: u64, max: u64, uid: Option<u32>) -> std::io::Result<String> {
    let p = openat2(dir, rel, libc::O_PATH, resolve)?;
    let st = fstat(p.as_raw_fd())?;
    if !st.is_reg() || st.size > max || uid.is_some_and(|u| st.uid != u) {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    let again = CString::new(format!("/proc/self/fd/{}", p.as_raw_fd())).unwrap();
    // SAFETY: a valid C string.
    let r = unsafe { libc::open(again.as_ptr(), libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC) };
    if r < 0 {
        return Err(err());
    }
    // SAFETY: a new descriptor that we own.
    let f = unsafe { OwnedFd::from_raw_fd(r) };
    if !fstat(f.as_raw_fd()).is_ok_and(|s| (s.dev, s.ino) == (st.dev, st.ino)) {
        return Err(std::io::Error::from_raw_os_error(libc::EAGAIN));
    }
    read_regular(&f, max)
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
    let s = String::from_utf8(read_small(&format!("/proc/{pid}/status"), 64 << 10).ok()?).ok()?;
    s.lines().find_map(|l| l.strip_prefix("Uid:")).and_then(|v| v.split_whitespace().next()?.parse().ok())
}

/// Whether a process is a kernel thread (PF_KTHREAD in its flags).
pub fn is_kthread(pid: i32) -> bool {
    read_small(&format!("/proc/{pid}/stat"), 4096)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|s| {
            let rest = s.get(s.rfind(')')? + 2..)?;
            // Fields after the name: state(3) ppid(4) ... flags is field 9.
            rest.split(' ').nth(6)?.parse::<u64>().ok()
        })
        .map(|f| f & 0x0020_0000 != 0)
        .unwrap_or(false)
}

/// Whether a failed read of a process's /proc entry means that the process
/// (or the descriptor) is no longer there, rather than that it could not be
/// looked at: ENOENT and ESRCH. Anything else makes the answer incomplete.
pub fn gone(e: &std::io::Error) -> bool {
    matches!(e.raw_os_error(), Some(libc::ENOENT) | Some(libc::ESRCH))
}

/// Every PID in /proc. An error here is an error of the whole look.
pub fn pids() -> std::io::Result<Vec<i32>> {
    let mut out = Vec::new();
    for e in std::fs::read_dir("/proc")? {
        let e = e?;
        if let Some(p) = e.file_name().to_str().and_then(|n| n.parse::<i32>().ok()) {
            out.push(p);
        }
    }
    Ok(out)
}

/// A copy of descriptor `fd` of the process behind `pidfd` (pidfd_getfd).
pub fn pidfd_getfd(pidfd: RawFd, fd: i32) -> std::io::Result<OwnedFd> {
    // SAFETY: pidfd_getfd with no flags.
    let r = unsafe { libc::syscall(SYS_PIDFD_GETFD, pidfd, fd, 0) };
    if r < 0 {
        return Err(err());
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(r as RawFd) })
}

/// At most `max` bytes of a /proc (or sysfs) file; more is an error.
pub fn read_small(path: &str, max: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let f = std::fs::File::open(path)?;
    let mut buf = Vec::new();
    f.take(max as u64 + 1).read_to_end(&mut buf)?;
    if buf.len() > max {
        return Err(std::io::Error::other(format!("{path}: longer than {max} bytes")));
    }
    Ok(buf)
}

/// A file's lines, read as a stream (never the whole file at once), each at
/// most `max` bytes: a longer line is an error, since what it holds cannot be
/// judged. `f` returns false to stop early.
pub fn each_line(path: &str, max: usize, deadline: &Deadline, mut f: impl FnMut(&[u8]) -> bool) -> std::io::Result<()> {
    use std::io::{BufRead, Read};
    let mut r = std::io::BufReader::with_capacity(64 << 10, std::fs::File::open(path)?);
    let mut line = Vec::with_capacity(512);
    let mut n = 0u32;
    loop {
        line.clear();
        let got = Read::by_ref(&mut r).take(max as u64 + 1).read_until(b'\n', &mut line)?;
        if got == 0 {
            return Ok(());
        }
        if line.last() == Some(&b'\n') {
            line.pop();
        } else if line.len() > max {
            return Err(std::io::Error::other(format!("{path}: a line longer than {max} bytes")));
        }
        n = n.wrapping_add(1);
        if n % 1024 == 0 {
            deadline.check()?;
        }
        if !f(&line) {
            return Ok(());
        }
    }
}

/// The time a request may take. Past it the answer is Failed: a look cut
/// short is never "nothing holds it".
#[derive(Debug, Clone, Copy)]
pub struct Deadline(pub std::time::Instant);

impl Deadline {
    pub fn after(d: std::time::Duration) -> Deadline {
        Deadline(std::time::Instant::now() + d)
    }
    pub fn check(&self) -> std::io::Result<()> {
        if std::time::Instant::now() > self.0 {
            return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "the look took longer than the service allows"));
        }
        Ok(())
    }
}

/// Run a program (an absolute path) with a time limit and a bound on what
/// it prints: its standard output, or an error.
pub fn run(path: &str, args: &[&str], time: std::time::Duration, max: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    if !path.starts_with('/') {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    let mut c = std::process::Command::new(path)
        .args(args)
        .env_clear()
        .env("PATH", "/usr/bin")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    let out = c.stdout.take().ok_or_else(|| std::io::Error::other("no output"))?;
    let reader = std::thread::Builder::new().stack_size(64 << 10).spawn(move || {
        let mut buf = Vec::new();
        let r = out.take(max as u64 + 1).read_to_end(&mut buf);
        r.map(|_| buf)
    })?;
    let end = std::time::Instant::now() + time;
    let status = loop {
        if let Some(s) = c.try_wait()? {
            break s;
        }
        if std::time::Instant::now() > end {
            let _ = c.kill();
            let _ = c.wait();
            return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, format!("{path} did not answer in time")));
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    let buf = reader.join().map_err(|_| std::io::Error::other("reader"))??;
    if buf.len() > max {
        return Err(std::io::Error::other(format!("{path} printed more than {max} bytes")));
    }
    if !status.success() {
        return Err(std::io::Error::other(format!("{path} failed: {status}")));
    }
    Ok(buf)
}

/// mountinfo's escaping (\ooo) undone, on bytes.
pub fn unescape_octal(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 4 <= b.len() && b[i + 1..i + 4].iter().all(|c| (b'0'..=b'7').contains(c)) {
            let n = (b[i + 1] - b'0') as u32 * 64 + (b[i + 2] - b'0') as u32 * 8 + (b[i + 3] - b'0') as u32;
            if n <= 255 {
                out.push(n as u8);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// One line of mountinfo, parsed (proc(5)). Paths are bytes: a name that is
/// not UTF-8 is kept as it is and costs nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountLine {
    pub id: u64,
    pub dev: u64,
    pub root: Vec<u8>,
    pub point: Vec<u8>,
    pub fstype: Vec<u8>,
    pub source: Vec<u8>,
    /// Its peer group, if shared (`shared:N`).
    pub shared: Option<u64>,
    /// The peer group it receives mounts and unmounts from (`master:N`).
    pub master: Option<u64>,
}

fn num<T: std::str::FromStr>(b: &[u8]) -> Option<T> {
    std::str::from_utf8(b).ok()?.parse().ok()
}

pub fn parse_mount_line(l: &[u8]) -> Option<MountLine> {
    let f: Vec<&[u8]> = l.split(|c| *c == b' ').collect();
    let sep = f.iter().position(|x| *x == b"-")?;
    if sep < 6 || f.len() < sep + 3 {
        return None;
    }
    let mut dv = f[2].splitn(2, |c| *c == b':');
    let (ma, mi) = (num(dv.next()?)?, num(dv.next()?)?);
    let tag = |t: &[u8]| f[6..sep].iter().find_map(|o| num(o.strip_prefix(t)?));
    Some(MountLine {
        id: num(f[0])?,
        dev: makedev(ma, mi),
        root: unescape_octal(f[3]),
        point: unescape_octal(f[4]),
        fstype: f[sep + 1].to_vec(),
        source: unescape_octal(f[sep + 2]),
        shared: tag(b"shared:"),
        master: tag(b"master:"),
    })
}

pub fn parse_mountinfo(text: &[u8]) -> Vec<MountLine> {
    text.split(|c| *c == b'\n').filter_map(parse_mount_line).collect()
}

/// A line of mountinfo holds at most three escaped paths (each up to 4 KiB,
/// four bytes per escaped byte) and a few fields.
pub const MOUNT_LINE_MAX: usize = 3 * 4 * 4096 + 1024;

/// The host's mounts, PID 1's mountinfo, by mount ID.
pub fn host_mounts(deadline: &Deadline) -> std::io::Result<std::collections::HashMap<u64, MountLine>> {
    let mut out = std::collections::HashMap::new();
    each_line("/proc/1/mountinfo", MOUNT_LINE_MAX, deadline, |l| {
        if let Some(m) = parse_mount_line(l) {
            out.insert(m.id, m);
        }
        true
    })?;
    Ok(out)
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
        let t = b"36 35 98:0 /mnt1 /mnt\\040two rw,noatime master:1 - ext3 /dev/root rw,errors=continue\n\
                 40 1 0:45 / /home/u1 rw shared:9 - btrfs /dev/mapper/home-u1 rw\n\
                 41 1 0:46 / /x rw - tmpfs tmpfs rw\n";
        let m = parse_mountinfo(t);
        assert_eq!(m.len(), 3);
        assert_eq!(m[0].point, b"/mnt two");
        assert_eq!(m[0].dev, makedev(98, 0));
        assert_eq!(m[0].source, b"/dev/root");
        assert_eq!(m[1].source, b"/dev/mapper/home-u1");
        assert_eq!(m[1].fstype, b"btrfs");
        // A name that is not UTF-8 costs only itself.
        let bad = parse_mountinfo(b"50 1 0:60 / /x\\377\xff rw - tmpfs t rw\n51 1 0:61 / /y rw - tmpfs t rw\n");
        assert_eq!(bad.len(), 2);
        assert_eq!(m[2].id, 41);
        assert_eq!((m[0].shared, m[0].master), (None, Some(1)));
        assert_eq!((m[1].shared, m[1].master), (Some(9), None));
    }
}
