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
/// EPERM, which means it is there; only ESRCH means it has ended, and any
/// other error is an error (not "ended").
pub fn pidfd_alive(fd: RawFd) -> std::io::Result<bool> {
    // SAFETY: signal 0 through a pidfd, no siginfo.
    let r = unsafe { libc::syscall(SYS_PIDFD_SEND_SIGNAL, fd, 0, std::ptr::null::<libc::siginfo_t>(), 0) };
    if r == 0 {
        return Ok(true);
    }
    let e = err();
    match e.raw_os_error() {
        Some(libc::EPERM) => Ok(true),
        Some(libc::ESRCH) => Ok(false),
        _ => Err(e),
    }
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

fn invalid(what: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{what} could not be read"))
}

/// The real user ID of a process, from /proc.
pub fn uid_of(pid: i32) -> std::io::Result<u32> {
    let b = read_small(&format!("/proc/{pid}/status"), 64 << 10)?;
    let s = String::from_utf8_lossy(&b);
    s.lines().find_map(|l| l.strip_prefix("Uid:")).and_then(|v| v.split_whitespace().next()?.parse().ok()).ok_or_else(|| invalid("a process's status"))
}

/// Whether a process is a kernel thread (PF_KTHREAD in its flags).
pub fn is_kthread(pid: i32) -> std::io::Result<bool> {
    let b = read_small(&format!("/proc/{pid}/stat"), 4096)?;
    let s = String::from_utf8_lossy(&b);
    // Fields after the name: state(3) ppid(4) ... flags is field 9.
    let flags = s.rfind(')').and_then(|i| s.get(i + 2..)).and_then(|r| r.split(' ').nth(6)?.parse::<u64>().ok()).ok_or_else(|| invalid("a process's stat"))?;
    Ok(flags & 0x0020_0000 != 0)
}

/// Whether a failed read of a process's /proc entry means that the process
/// (or the descriptor) is no longer there, rather than that it could not be
/// looked at: ENOENT and ESRCH. Anything else makes the answer incomplete.
pub fn gone(e: &std::io::Error) -> bool {
    matches!(e.raw_os_error(), Some(libc::ENOENT) | Some(libc::ESRCH))
}

/// Every PID in /proc. An error here is an error of the whole look.
pub fn pids(deadline: &Deadline) -> std::io::Result<Vec<i32>> {
    let mut out = Vec::new();
    for (i, e) in std::fs::read_dir("/proc")?.enumerate() {
        if i % 1024 == 1023 {
            deadline.check()?;
        }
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

/// The time a request may take: one for the whole call, made when the call
/// is read and passed to everything it does (every collector, the naming,
/// and the last check before the answer is sent). Past it the answer is
/// Failed: a look cut short is never "nothing holds it". Nothing makes a
/// deadline of its own; a program it runs or a socket it waits on gets
/// what is left of this one.
#[derive(Debug, Clone)]
pub struct Deadline {
    at: std::time::Instant,
    /// Tests: the deadline passes after this many checks, so that a test can
    /// make it pass in the middle of a call, at any point.
    checks: Option<std::sync::Arc<std::sync::atomic::AtomicU32>>,
}

impl Deadline {
    pub fn after(d: std::time::Duration) -> Deadline {
        Deadline { at: std::time::Instant::now() + d, checks: None }
    }
    /// A deadline that passes after `n` checks (tests).
    pub fn after_checks(n: u32) -> Deadline {
        Deadline { at: std::time::Instant::now() + std::time::Duration::from_secs(3600), checks: Some(std::sync::Arc::new(n.into())) }
    }
    fn timed_out() -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::TimedOut, "the look took longer than the service allows")
    }
    pub fn check(&self) -> std::io::Result<()> {
        if let Some(c) = &self.checks {
            use std::sync::atomic::Ordering;
            let mut v = c.load(Ordering::SeqCst);
            loop {
                if v == 0 {
                    return Err(Self::timed_out());
                }
                match c.compare_exchange(v, v - 1, Ordering::SeqCst, Ordering::SeqCst) {
                    Ok(_) => break,
                    Err(now) => v = now,
                }
            }
        }
        if std::time::Instant::now() > self.at {
            return Err(Self::timed_out());
        }
        Ok(())
    }
    /// What is left, or an error if nothing is.
    pub fn left(&self) -> std::io::Result<std::time::Duration> {
        self.check()?;
        self.at.checked_duration_since(std::time::Instant::now()).filter(|d| !d.is_zero()).ok_or_else(Self::timed_out)
    }
}

/// Run a program (an absolute path) with a time limit (at most `time`, and
/// never past the call's deadline) and a bound on what it prints: its
/// standard output, or an error. The program gets none of the service's
/// capabilities: the ambient set is cleared before it starts.
pub fn run(path: &str, args: &[&str], time: std::time::Duration, max: usize, deadline: &Deadline) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    use std::os::unix::process::CommandExt;
    if !path.starts_with('/') {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    let time = std::cmp::min(time, deadline.left()?);
    let mut c = std::process::Command::new(path);
    // SAFETY: prctl is async-signal-safe; nothing else runs in the child.
    unsafe {
        c.pre_exec(|| {
            if libc::prctl(libc::PR_CAP_AMBIENT, libc::PR_CAP_AMBIENT_CLEAR_ALL, 0, 0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut c = c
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
    /// Its root or its mount point was longer than `FIELD_MAX` and only its
    /// beginning is kept: neither is used as a path.
    pub cut: bool,
}

fn num<T: std::str::FromStr>(b: &[u8]) -> Option<T> {
    std::str::from_utf8(b).ok()?.parse().ok()
}

/// The longest field of a line of /proc kept whole: a path of PATH_MAX
/// (4096) bytes with every byte escaped (four bytes each), and a little
/// more. A longer field is cut there (see `each_record`): such a path can
/// be made (a mount point or a file deep in folders reached step by step),
/// and one user's must not make everyone's answer fail.
pub const FIELD_MAX: usize = 4 * 4096 + 64;

/// A line of mountinfo from its fields (split at spaces, as `each_record`
/// gives them). A line that is not mountinfo's form is an error, never
/// skipped: what it would have said cannot be known. Only the root and the
/// mount point may have been cut (`MountLine::cut`).
pub fn parse_mount_fields(f: &[Vec<u8>], cut: &[bool]) -> std::io::Result<MountLine> {
    let bad = || invalid("a line of mountinfo");
    let sep = f.iter().position(|x| x == b"-").ok_or_else(bad)?;
    if sep < 6 || f.len() < sep + 3 || [0, 2, sep + 1, sep + 2].iter().any(|i| cut[*i]) {
        return Err(bad());
    }
    let (ma, mi) = f[2].split(|c| *c == b':').collect::<Vec<_>>().as_slice().split_first().and_then(|(a, r)| Some((num(a)?, num(r.first()?)?))).ok_or_else(bad)?;
    if f[2].iter().filter(|c| **c == b':').count() != 1 {
        return Err(bad());
    }
    let tag = |t: &[u8]| f[6..sep].iter().find_map(|o| num(o.strip_prefix(t)?));
    Ok(MountLine {
        id: num(&f[0]).ok_or_else(bad)?,
        dev: makedev(ma, mi),
        root: unescape_octal(&f[3]),
        point: unescape_octal(&f[4]),
        fstype: unescape_octal(&f[sep + 1]),
        source: unescape_octal(&f[sep + 2]),
        shared: tag(b"shared:"),
        master: tag(b"master:"),
        cut: cut[3] || cut[4],
    })
}

/// The fields of one line (tests, and text already in memory).
pub fn split_fields(l: &[u8], n: usize) -> (Vec<Vec<u8>>, Vec<bool>) {
    let f: Vec<Vec<u8>> = l.splitn(n, |c| *c == b' ').map(|x| x.to_vec()).collect();
    let cut = vec![false; f.len()];
    (f, cut)
}

pub fn parse_mount_line(l: &[u8]) -> std::io::Result<MountLine> {
    let (f, cut) = split_fields(l, MOUNT_FIELDS);
    parse_mount_fields(&f, &cut)
}

pub fn parse_mountinfo(text: &[u8]) -> std::io::Result<Vec<MountLine>> {
    text.split(|c| *c == b'\n').filter(|l| !l.is_empty()).map(parse_mount_line).collect()
}

/// A line of mountinfo has a dozen fields; more than this is not one.
pub const MOUNT_FIELDS: usize = 64;

/// The mounts of a mountinfo file, each to `f`, read as a stream. `f`
/// returns false to stop.
pub fn each_mount(path: &str, deadline: &Deadline, mut f: impl FnMut(MountLine) -> std::io::Result<bool>) -> std::io::Result<()> {
    each_record(path, MOUNT_FIELDS, FIELD_MAX, deadline, |fields, cut| f(parse_mount_fields(fields, cut)?))
}

/// The host's mounts, PID 1's mountinfo, by mount ID.
pub fn host_mounts(deadline: &Deadline) -> std::io::Result<std::collections::HashMap<u64, MountLine>> {
    let mut out = std::collections::HashMap::new();
    each_mount("/proc/1/mountinfo", deadline, |m| {
        out.insert(m.id, m);
        Ok(true)
    })?;
    Ok(out)
}

/// A file's lines, as a stream, split at single spaces into at most `n`
/// fields (the last takes the rest of the line, spaces and all), each kept
/// to at most `cap` bytes: `cut[i]` says field i was longer and its end was
/// dropped. No line is ever held whole, so no line can be too long: a long
/// field costs only its first `cap` bytes, and the fields before and after
/// it are read as usual. `f` returns false to stop, or an error.
pub fn each_record(path: &str, n: usize, cap: usize, deadline: &Deadline, mut f: impl FnMut(&[Vec<u8>], &[bool]) -> std::io::Result<bool>) -> std::io::Result<()> {
    use std::io::BufRead;
    let mut r = std::io::BufReader::with_capacity(64 << 10, std::fs::File::open(path)?);
    let mut fields: Vec<Vec<u8>> = vec![Vec::new()];
    let mut cut: Vec<bool> = vec![false];
    let mut k = 1usize;
    let mut started = false;
    let mut lines = 0u32;
    loop {
        let buf = r.fill_buf()?;
        let len = buf.len();
        if len == 0 {
            if started {
                f(&fields[..k], &cut[..k])?;
            }
            return Ok(());
        }
        // A long line is long reading too: the deadline is checked for each
        // buffer as well as every 1024 lines.
        deadline.check()?;
        for &c in buf {
            if c == b'\n' {
                lines = lines.wrapping_add(1);
                if lines % 1024 == 0 {
                    deadline.check()?;
                }
                if !f(&fields[..k], &cut[..k])? {
                    return Ok(());
                }
                k = 1;
                fields[0].clear();
                cut[0] = false;
                started = false;
                continue;
            }
            started = true;
            if c == b' ' && k < n {
                if fields.len() == k {
                    fields.push(Vec::new());
                    cut.push(false);
                }
                fields[k].clear();
                cut[k] = false;
                k += 1;
                continue;
            }
            let last = &mut fields[k - 1];
            if last.len() < cap {
                last.push(c);
            } else {
                cut[k - 1] = true;
            }
        }
        r.consume(len);
    }
}

/// File systems on which a lookup cannot be made to wait by whoever serves
/// them: no FUSE, no network file system, no automounter. The service never
/// looks a name up in a folder on any other (spec 32 section 1.2, "As
/// built"): users' network shares and FUSE mounts answer by identity, so a
/// slow or vanished server costs an answer nothing.
const LOCAL_FS: [&[u8]; 33] = [
    b"tmpfs", b"ramfs", b"rootfs", b"btrfs", b"ext2", b"ext3", b"ext4", b"xfs", b"f2fs", b"vfat", b"msdos", b"exfat", b"ntfs3", b"erofs", b"squashfs",
    b"iso9660", b"udf", b"overlay", b"composefs", b"devtmpfs", b"proc", b"sysfs", b"cgroup2", b"devpts", b"mqueue", b"hugetlbfs", b"debugfs",
    b"tracefs", b"securityfs", b"pstore", b"bpf", b"efivarfs", b"configfs",
];

pub fn local_fs(t: &[u8]) -> bool {
    LOCAL_FS.contains(&t)
}

/// `rel` beneath `dir`, a folder of the host's (the host's root, or one
/// reached from it), one name at a time with no link of any kind and never
/// above `dir`, and never looking a name up in a folder whose mount (in the
/// host's table, `host`) is not a local file system (`local_fs`), or is not
/// in the table at all. Ok(None) when the way crosses such a folder: the
/// caller answers by identity, or "could not look"; never a thread blocked
/// on a server. The last name may be the root of any mount (crossing onto
/// a mount asks nothing of its file system); what it is, is only statx'd.
pub fn lookup_local(dir: &OwnedFd, rel: &[u8], host: &std::collections::HashMap<u64, MountLine>, deadline: &Deadline) -> std::io::Result<Option<OwnedFd>> {
    let mut cur = dir.try_clone()?;
    for (i, name) in rel.split(|c| *c == b'/').filter(|n| !n.is_empty() && *n != b".").enumerate() {
        if i % 64 == 63 {
            deadline.check()?;
        }
        if name == b".." {
            return Err(std::io::Error::from_raw_os_error(libc::EXDEV));
        }
        let s = fstat(cur.as_raw_fd())?;
        if !host.get(&s.mnt_id).is_some_and(|m| local_fs(&m.fstype)) {
            return Ok(None);
        }
        cur = openat2_b(cur.as_raw_fd(), name, libc::O_PATH | libc::O_NOFOLLOW, BENEATH_STRICT)?;
    }
    Ok(Some(cur))
}

/// Where `lookup_local_upto` stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// Nothing is there by that name: `rel[..n]` leads nowhere (no such
    /// name, not a folder, a link, or "..").
    Absent(usize),
    /// The way crosses a file system that is not local, or a lookup failed
    /// for another reason: whether it is there is not known.
    Unknown,
}

/// `lookup_local`, saying where a way that leads nowhere stopped, so that a
/// caller may remember that prefix: `Err(Stop::Absent(n))` when the name
/// ending at byte `n` of `rel` is not there.
pub fn lookup_local_upto(dir: &OwnedFd, rel: &[u8], host: &std::collections::HashMap<u64, MountLine>, deadline: &Deadline) -> std::io::Result<Result<OwnedFd, Stop>> {
    let mut cur = dir.try_clone()?;
    let mut at = 0;
    let mut i = 0;
    while at < rel.len() {
        let end = rel[at..].iter().position(|c| *c == b'/').map_or(rel.len(), |p| at + p);
        let name = &rel[at..end];
        let next = end + 1;
        if name.is_empty() || name == b"." {
            at = next;
            continue;
        }
        i += 1;
        if i % 64 == 63 {
            deadline.check()?;
        }
        if name == b".." {
            return Ok(Err(Stop::Absent(end)));
        }
        let s = fstat(cur.as_raw_fd())?;
        if !host.get(&s.mnt_id).is_some_and(|m| local_fs(&m.fstype)) {
            return Ok(Err(Stop::Unknown));
        }
        cur = match openat2_b(cur.as_raw_fd(), name, libc::O_PATH | libc::O_NOFOLLOW, BENEATH_STRICT) {
            Ok(fd) => fd,
            Err(e) if matches!(e.raw_os_error(), Some(libc::ENOENT) | Some(libc::ENOTDIR) | Some(libc::ELOOP) | Some(libc::EXDEV)) => return Ok(Err(Stop::Absent(end))),
            Err(_) => return Ok(Err(Stop::Unknown)),
        };
        at = next;
    }
    Ok(Ok(cur))
}

/// The type of the file system a held descriptor is on, from the mountinfo
/// of `pid`'s mount namespace, by the device statx gives for it (with no
/// sync: nothing is asked of the file system). While the descriptor is
/// held its file system cannot go, so its device number names it and no
/// other (a mount ID can be reused; and fstatfs would ask a FUSE daemon or
/// a network server). None if no mount there has that device (a btrfs
/// subvolume shows a device of its own): the caller fails closed.
pub fn fstype_by_dev(pid: i32, fd: &OwnedFd, deadline: &Deadline) -> std::io::Result<Option<Vec<u8>>> {
    let dev = fstat(fd.as_raw_fd())?.dev;
    let mut out = None;
    each_mount(&format!("/proc/{pid}/mountinfo"), deadline, |m| {
        if m.dev == dev {
            out = Some(m.fstype);
            return Ok(false);
        }
        Ok(true)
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
        assert!(pidfd_alive(fd.as_raw_fd()).unwrap());
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let fd = pidfd_open(child.id() as i32).unwrap();
        child.wait().unwrap();
        assert!(!pidfd_alive(fd.as_raw_fd()).unwrap());
        // Not a pidfd: an error, never "it has ended".
        let f = std::fs::File::open("/proc/self/stat").unwrap();
        assert!(pidfd_alive(f.as_raw_fd()).is_err());
    }

    #[test]
    fn mountinfo_is_parsed_by_fields() {
        let t = b"36 35 98:0 /mnt1 /mnt\\040two rw,noatime master:1 - ext3 /dev/root rw,errors=continue\n\
                 40 1 0:45 / /home/u1 rw shared:9 - btrfs /dev/mapper/home-u1 rw\n\
                 41 1 0:46 / /x rw - tmpfs tmpfs rw\n";
        let m = parse_mountinfo(t).unwrap();
        assert_eq!(m.len(), 3);
        assert_eq!(m[0].point, b"/mnt two");
        assert_eq!(m[0].dev, makedev(98, 0));
        assert_eq!(m[0].source, b"/dev/root");
        assert_eq!(m[1].source, b"/dev/mapper/home-u1");
        assert_eq!(m[1].fstype, b"btrfs");
        // A name that is not UTF-8 costs only itself.
        let bad = parse_mountinfo(b"50 1 0:60 / /x\\377\xff rw - tmpfs t rw\n51 1 0:61 / /y rw - tmpfs t rw\n").unwrap();
        assert_eq!(bad.len(), 2);
        // A line that is not mountinfo's form is an error, not skipped.
        assert!(parse_mountinfo(b"50 1 0:60 / /x rw tmpfs t rw\n").is_err());
        assert!(parse_mountinfo(b"5x 1 0:60 / /x rw - tmpfs t rw\n").is_err());
        assert_eq!(m[2].id, 41);
        assert_eq!((m[0].shared, m[0].master), (None, Some(1)));
        assert_eq!((m[1].shared, m[1].master), (Some(9), None));
    }

    fn temp(name: &str, body: &[u8]) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("who-sys-{}-{name}", std::process::id()));
        std::fs::write(&p, body).unwrap();
        p
    }

    #[test]
    fn a_long_field_is_cut_and_the_rest_read() {
        // A mount point far longer than the cap, then the fields after it.
        let deep = "/d".repeat(30_000);
        let text = format!("50 1 0:60 / {deep} rw shared:3 - tmpfs who-test rw\n51 1 0:61 / /y rw - tmpfs t rw\n");
        let p = temp("mi", text.as_bytes());
        let mut got = Vec::new();
        each_mount(p.to_str().unwrap(), &Deadline::after(std::time::Duration::from_secs(60)), |m| {
            got.push(m);
            Ok(true)
        })
        .unwrap();
        let _ = std::fs::remove_file(&p);
        assert_eq!(got.len(), 2);
        assert!(got[0].cut && got[0].point.len() == FIELD_MAX && got[0].point.starts_with(b"/d/d"));
        assert_eq!((got[0].fstype.as_slice(), got[0].source.as_slice(), got[0].shared), (&b"tmpfs"[..], &b"who-test"[..], Some(3)));
        assert!(!got[1].cut && got[1].point == b"/y");
        // A malformed line fails the read.
        let p = temp("bad", b"50 1 0:60 / /x rw tmpfs t rw\n");
        let r = each_mount(p.to_str().unwrap(), &Deadline::after(std::time::Duration::from_secs(60)), |_| Ok(true));
        let _ = std::fs::remove_file(&p);
        assert!(r.is_err());
    }

    #[test]
    fn a_deadline_passes_in_the_middle() {
        let d = Deadline::after_checks(2);
        assert!(d.check().is_ok() && d.check().is_ok());
        assert_eq!(d.check().unwrap_err().kind(), std::io::ErrorKind::TimedOut);
        assert!(d.left().is_err());
        // A program run under it gets what is left, and none once it passed.
        assert!(run("/usr/bin/true", &[], std::time::Duration::from_secs(5), 64, &d).is_err());
        let ok = Deadline::after(std::time::Duration::from_secs(10));
        assert!(run("/usr/bin/true", &[], std::time::Duration::from_secs(5), 64, &ok).is_ok());
    }

    #[test]
    fn lookups_stop_before_a_file_system_that_is_not_local() {
        let dir = std::env::temp_dir().join(format!("who-lookup-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("a/b")).unwrap();
        let top = {
            let c = std::ffi::CString::new("/").unwrap();
            let fd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) };
            unsafe { OwnedFd::from_raw_fd(fd) }
        };
        let rel = dir.join("a/b");
        let rel = rel.to_str().unwrap().trim_start_matches('/').as_bytes().to_vec();
        let d = Deadline::after(std::time::Duration::from_secs(60));
        let mut host = std::collections::HashMap::new();
        each_mount("/proc/self/mountinfo", &d, |m| {
            host.insert(m.id, m);
            Ok(true)
        })
        .unwrap();
        // Every mount said to be local, whatever this machine has (the
        // build's sandbox has its root on whatever its host has).
        for m in host.values_mut() {
            m.fstype = b"ext4".to_vec();
        }
        let got = lookup_local(&top, &rel, &host, &d).unwrap().unwrap();
        let want = statx(libc::AT_FDCWD, dir.join("a/b").to_str().unwrap(), 0).unwrap();
        assert_eq!(fstat(got.as_raw_fd()).unwrap().ino, want.ino);
        // The same, with the temporary folder's mount said to be FUSE: the
        // lookup stops before looking into it.
        let a = statx(libc::AT_FDCWD, dir.join("a").to_str().unwrap(), 0).unwrap();
        host.get_mut(&a.mnt_id).unwrap().fstype = b"fuse.sshfs".to_vec();
        assert!(lookup_local(&top, &rel, &host, &d).unwrap().is_none());
        // A mount missing from the table counts as not local.
        host.remove(&a.mnt_id);
        assert!(lookup_local(&top, &rel, &host, &d).unwrap().is_none());
        assert!(lookup_local(&top, b"tmp/../etc", &host, &d).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
