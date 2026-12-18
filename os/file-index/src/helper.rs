//! The root part (spec 33 section 4.2): one question, "which folders of my
//! `user` subvolume changed since generation G?", answered for the user's
//! own index service and nothing else.
//!
//! The btrfs tree search that answers it needs `CAP_SYS_ADMIN`; nothing
//! else of the index does. So a system service (`rouge-file-changes`,
//! socket-activated, root with only `CAP_SYS_ADMIN` and
//! `CAP_DAC_READ_SEARCH`) answers it. It takes nothing from its caller that
//! it then trusts: no descriptor, no path, no user name. In order:
//!
//! 1. As soon as a connection is accepted, before anything is received and
//!    before any thread or slot is given to it: the peer must be
//!    `rouge-file-index.service` in the `session.slice` of its user's
//!    service manager (its cgroup, read while its pidfd holds it; no pidfd,
//!    refused), and not root. Anything else gets one message, `refused`,
//!    whatever the reason, and the connection is closed.
//! 2. One question at a time per user, 64 in all; more are told `busy`.
//! 3. The question is read with a 2 s limit; any descriptor sent with it is
//!    closed unread.
//! 4. The helper finds the peer's user name itself, opens `/home/<name>/user`
//!    from the host's root with no symbolic or magic link followed, and
//!    checks, from `/proc/self/mountinfo` before reading anything through
//!    it, that the mount it reached is the one the account service made:
//!    btrfs, mounted at exactly that path, from the user's live encrypted
//!    mapping (`home-<name>` or `home-<name>.<n>`). Then that the folder
//!    is a subvolume's root (inode 256) owned by the peer's user, on that
//!    same mount.
//! 5. The search, with limits: 10 s and 500,000 folders; past either the
//!    answer is "over the limit", and the index walks afresh.
//! 6. The answer is sent with a 5 s limit per packet.
//!
//! The answer is inode numbers, transaction ids and change times of folders
//! in that subvolume: nothing the user could not read with `stat`. It never
//! holds a mount, a mark or a descriptor past the question, and it makes no
//! mount namespace (spec 26 section 6.6: a namespace made while a folder's
//! top level is mounted keeps a copy of it).
//!
//! Wire (SOCK_SEQPACKET, /run/rouge/file-changes.socket): the question is
//! `RFC2 since:u64`; the answer is one or more packets `RFC2 status:u8 0:u8
//! 0:u16 count:u32` followed by count records `ino:u64 transid:u64
//! ctime_s:i64 ctime_ns:u32 0:u32`. Status 0 "more follow", 1 the last,
//! 2 refused, 3 over the limit (walk afresh), 4 busy (ask later); 2 to 4
//! carry no records.

use crate::btrfs::{self, Changed, Limits, SearchError};
use crate::fsx;
use crate::peer;
use crate::proto;
use std::collections::HashSet;
use std::io;
use std::os::fd::RawFd;
use std::sync::Mutex;
use std::time::Duration;

pub const SOCKET: &str = "/run/rouge/file-changes.socket";
const MAGIC: &[u8; 4] = b"RFC2";
const PER_PACKET: usize = 2000;
const MAX_IN_FLIGHT: usize = 64;
const LIMITS: Limits = Limits { folders: 500_000, time: Duration::from_secs(10) };

pub const S_MORE: u8 = 0;
pub const S_LAST: u8 = 1;
pub const S_REFUSED: u8 = 2;
pub const S_OVER: u8 = 3;
pub const S_BUSY: u8 = 4;

/// The users with a question in flight.
static IN_FLIGHT: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

fn status(fd: RawFd, st: u8, flags: libc::c_int) {
    let mut p = MAGIC.to_vec();
    p.extend_from_slice(&[st, 0, 0, 0, 0, 0, 0, 0]);
    if st == S_REFUSED {
        p.extend_from_slice(b"refused");
    }
    // SAFETY: sends p.len() bytes from p.
    unsafe { libc::send(fd, p.as_ptr().cast(), p.len(), libc::MSG_NOSIGNAL | flags) };
}

/// Logs a refusal, at most a few a second (a caller that connects in a
/// loop does not fill the journal).
fn log_refusal(why: &str) {
    static LAST: Mutex<(u64, u32)> = Mutex::new((0, 0));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut g = LAST.lock().unwrap();
    if g.0 != now {
        if g.1 > 5 {
            eprintln!("rouge-file-changes: {} more refusals", g.1 - 5);
        }
        *g = (now, 0);
    }
    g.1 += 1;
    if g.1 <= 5 {
        eprintln!("rouge-file-changes: refused: {why}");
    }
}

/// The peer's user, if the peer may ask at all.
fn admit(sock: RawFd) -> Result<u32, String> {
    let c = peer::cred(sock).map_err(|e| format!("the peer: {e}"))?;
    if !peer::is_index_service(&c) {
        return Err(format!("uid {} in {} is not a user's file index service", c.uid, c.cgroup));
    }
    Ok(c.uid)
}

fn user_name(uid: u32) -> Result<Vec<u8>, String> {
    let mut buf = vec![0 as libc::c_char; 4096];
    // SAFETY: getpwuid_r fills pw and buf, and points `out` at pw on success.
    let mut pw: libc::passwd = unsafe { std::mem::zeroed() };
    let mut out: *mut libc::passwd = std::ptr::null_mut();
    let r = unsafe { libc::getpwuid_r(uid, &mut pw, buf.as_mut_ptr(), buf.len(), &mut out) };
    if r != 0 || out.is_null() {
        return Err(format!("uid {uid} has no user record"));
    }
    // SAFETY: a NUL-terminated name owned by buf.
    let name = unsafe { std::ffi::CStr::from_ptr(pw.pw_name) }.to_bytes().to_vec();
    if name.is_empty() || !name.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        return Err("an unusable user name".into());
    }
    Ok(name)
}

/// One line of `/proc/self/mountinfo`, the fields this needs.
#[derive(Debug, PartialEq, Eq)]
pub struct MountLine {
    pub id: u64,
    pub point: Vec<u8>,
    pub fstype: String,
    pub source: String,
}

fn unescape(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 4 <= b.len() {
            if let Ok(n) = u8::from_str_radix(&s[i + 1..i + 4], 8) {
                out.push(n);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

pub fn parse_mountinfo(text: &str) -> Vec<MountLine> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            let sep = f.iter().position(|x| *x == "-")?;
            Some(MountLine { id: f.first()?.parse().ok()?, point: unescape(f.get(4)?), fstype: f.get(sep + 1)?.to_string(), source: String::from_utf8_lossy(&unescape(f.get(sep + 2)?)).into_owned() })
        })
        .collect()
}

/// Whether a mapping name is user `name`'s live one: `home-<name>` or
/// `home-<name>.<digits>` (the account service's names, spec 04).
pub fn is_live_mapping(dm: &str, name: &str) -> bool {
    let Some(rest) = dm.strip_prefix("home-").and_then(|r| r.strip_prefix(name)) else { return false };
    rest.is_empty() || rest.strip_prefix('.').is_some_and(|d| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()))
}

/// The device-mapper name of a mount's source, if it is a mapping.
fn mapping_of(source: &str, sys_name: impl Fn(&str) -> Option<String>) -> Option<String> {
    if let Some(n) = source.strip_prefix("/dev/mapper/") {
        return Some(n.to_string());
    }
    let dm = source.strip_prefix("/dev/")?;
    if dm.strip_prefix("dm-").is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())) {
        return sys_name(dm);
    }
    None
}

/// The mount check: the mount `mnt` is the account service's mount of
/// user `name`'s `user` folder.
pub fn check_mount(mounts: &[MountLine], mnt: u64, name: &[u8], sys_name: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    let m = mounts.iter().find(|m| m.id == mnt).ok_or("the folder's mount is not listed")?;
    let mut want = b"/home/".to_vec();
    want.extend_from_slice(name);
    want.extend_from_slice(b"/user");
    if m.point != want {
        return Err(format!("the mount is at {}", String::from_utf8_lossy(&m.point)));
    }
    if m.fstype != "btrfs" {
        return Err(format!("the mount is {}", m.fstype));
    }
    let dm = mapping_of(&m.source, sys_name).ok_or_else(|| format!("the mount's source {} is not a mapping", m.source))?;
    if !is_live_mapping(&dm, std::str::from_utf8(name).map_err(|_| "a user name that is not UTF-8")?) {
        return Err(format!("the mount's source {dm} is not the user's mapping"));
    }
    Ok(())
}

fn sys_dm_name(dm: &str) -> Option<String> {
    std::fs::read_to_string(format!("/sys/block/{dm}/dm/name")).ok().map(|s| s.trim().to_string())
}

/// Opens user `uid`'s `~/user` the helper's own way, checked (step 4).
fn open_user_folder(uid: u32) -> Result<fsx::Fd, String> {
    let name = user_name(uid)?;
    let mut path = b"/home/".to_vec();
    path.extend_from_slice(&name);
    path.extend_from_slice(b"/user");
    // O_PATH: the lookup reads nothing of the folder itself; the mount it
    // reached is checked before anything is read through it.
    let p = fsx::openat2(libc::AT_FDCWD, &path, libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW, 0, fsx::NO_LINKS).map_err(|e| format!("{}: {e}", String::from_utf8_lossy(&path)))?;
    let mnt = fsx::mount_id(p.raw()).map_err(|e| e.to_string())?;
    let text = std::fs::read_to_string("/proc/self/mountinfo").map_err(|e| e.to_string())?;
    check_mount(&parse_mountinfo(&text), mnt, &name, sys_dm_name)?;
    let f = fsx::openat2(p.raw(), b".", libc::O_RDONLY | libc::O_DIRECTORY, 0, fsx::BENEATH).map_err(|e| e.to_string())?;
    let st = fsx::fstat(f.raw()).map_err(|e| e.to_string())?;
    if st.st_ino != btrfs::SUBVOL_ROOT_INO || st.st_uid != uid || !btrfs::is_btrfs(f.raw()) || fsx::mount_id(f.raw()).ok() != Some(mnt) {
        return Err("the folder is not the root of the user's subvolume".into());
    }
    Ok(f)
}

/// Reads the question (step 3): `since`, or None.
fn question(sock: RawFd) -> Option<u64> {
    let mut buf = [0u8; 64];
    // Any descriptor attached is closed on drop, never used.
    let (n, _fd) = proto::recv_fd(sock, &mut buf).ok()?;
    (n == 12 && &buf[..4] == MAGIC).then(|| u64::from_le_bytes(buf[4..12].try_into().unwrap()))
}

fn answer(sock: RawFd, uid: u32) {
    let Some(since) = question(sock) else {
        log_refusal("not a question of this version");
        return status(sock, S_REFUSED, 0);
    };
    let folder = match open_user_folder(uid) {
        Ok(f) => f,
        Err(e) => {
            log_refusal(&format!("uid {uid}: {e}"));
            return status(sock, S_REFUSED, 0);
        }
    };
    let list = match btrfs::changed_folders(folder.raw(), since, LIMITS) {
        Ok(l) => l,
        Err(SearchError::OverLimit) => return status(sock, S_OVER, 0),
        Err(SearchError::Io(e)) => {
            eprintln!("rouge-file-changes: uid {uid}: tree search: {e}");
            return status(sock, S_REFUSED, 0);
        }
    };
    drop(folder);
    let mut chunks = list.chunks(PER_PACKET).peekable();
    if chunks.peek().is_none() {
        return status(sock, S_LAST, 0);
    }
    while let Some(ch) = chunks.next() {
        let mut p = MAGIC.to_vec();
        p.extend_from_slice(&[if chunks.peek().is_none() { S_LAST } else { S_MORE }, 0, 0, 0]);
        p.extend_from_slice(&(ch.len() as u32).to_le_bytes());
        for c in ch {
            p.extend_from_slice(&c.ino.to_le_bytes());
            p.extend_from_slice(&c.transid.to_le_bytes());
            p.extend_from_slice(&c.ctime.0.to_le_bytes());
            p.extend_from_slice(&c.ctime.1.to_le_bytes());
            p.extend_from_slice(&[0, 0, 0, 0]);
        }
        // A reader that stops reading: the send times out (5 s) and the
        // question ends.
        if proto::send(sock, &p).is_err() {
            return;
        }
    }
}

/// Takes a slot for `uid`: false if the user has one already or all are taken.
fn take_slot(uid: u32) -> bool {
    let mut g = IN_FLIGHT.lock().unwrap();
    let s = g.get_or_insert_with(HashSet::new);
    if s.len() >= MAX_IN_FLIGHT || s.contains(&uid) {
        return false;
    }
    s.insert(uid);
    true
}

fn free_slot(uid: u32) {
    if let Some(s) = IN_FLIGHT.lock().unwrap().as_mut() {
        s.remove(&uid);
    }
}

/// Handles one accepted connection: steps 1 and 2 on the accepting thread,
/// the rest on a thread of its own.
fn accepted(c: fsx::Fd) {
    let uid = match admit(c.raw()) {
        Ok(u) => u,
        Err(why) => {
            log_refusal(&why);
            // Never waits on a refused caller: the refusal, what it already
            // sent read and dropped (so that it reads the refusal and not a
            // reset), closed.
            status(c.raw(), S_REFUSED, libc::MSG_DONTWAIT);
            let mut b = [0u8; 64];
            for _ in 0..16 {
                if !matches!(proto::recv(c.raw(), &mut b, true), Ok(Some(_))) {
                    break;
                }
            }
            return;
        }
    };
    if !take_slot(uid) {
        return status(c.raw(), S_BUSY, libc::MSG_DONTWAIT);
    }
    proto::set_timeouts(c.raw(), Some(Duration::from_secs(2)), Some(Duration::from_secs(5)));
    let spawned = std::thread::Builder::new().name("question".into()).stack_size(256 * 1024).spawn(move || {
        answer(c.raw(), uid);
        drop(c);
        free_slot(uid);
    });
    if spawned.is_err() {
        // The closure, and the connection with it, is dropped.
        free_slot(uid);
    }
}

/// The system service: the socket comes from systemd (LISTEN_FDS), or is
/// made at `SOCKET` when run by hand.
pub fn run() -> Result<(), String> {
    let listen = if std::env::var("LISTEN_FDS").ok().as_deref() == Some("1") && std::env::var("LISTEN_PID").ok() == Some(std::process::id().to_string()) {
        3
    } else {
        proto::listen(SOCKET.as_bytes(), libc::SOCK_SEQPACKET, 0o666).map_err(|e| format!("{SOCKET}: {e}"))?
    };
    loop {
        // SAFETY: accept on the listening socket; the connection is owned by an Fd.
        let c = unsafe { libc::accept4(listen, std::ptr::null_mut(), std::ptr::null_mut(), libc::SOCK_CLOEXEC) };
        if c < 0 {
            let e = io::Error::last_os_error();
            match e.raw_os_error() {
                Some(libc::EINTR) | Some(libc::ECONNABORTED) | Some(libc::EPROTO) => continue,
                // Out of descriptors or memory: wait, then go on (the
                // connections in the queue stay there meanwhile).
                Some(libc::EMFILE) | Some(libc::ENFILE) | Some(libc::ENOBUFS) | Some(libc::ENOMEM) => {
                    eprintln!("rouge-file-changes: accept: {e}");
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }
                _ => return Err(format!("accept: {e}")),
            }
        }
        accepted(fsx::Fd(c));
    }
}

/// Why the helper did not give a list.
#[derive(Debug)]
pub enum AskError {
    /// Too many folders changed, or the search took too long: walk afresh.
    OverLimit,
    Other(String),
}

impl std::fmt::Display for AskError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AskError::OverLimit => write!(f, "over the helper's limit"),
            AskError::Other(s) => write!(f, "{s}"),
        }
    }
}

/// The index service's side: asks for the folders of its user's `~/user`
/// changed since `since`.
pub fn ask(socket: &[u8], since: u64) -> Result<Vec<Changed>, AskError> {
    let s = fsx::Fd(proto::connect(socket).map_err(|e| AskError::Other(format!("{}: {e}", String::from_utf8_lossy(socket))))?);
    proto::set_timeouts(s.raw(), Some(Duration::from_secs(30)), Some(Duration::from_secs(5)));
    let mut q = MAGIC.to_vec();
    q.extend_from_slice(&since.to_le_bytes());
    // A refused caller may find the connection closed before it asks: the
    // refusal is still there to read.
    let sent = proto::send(s.raw(), &q);
    let mut out = Vec::new();
    let mut buf = vec![0u8; 16 + PER_PACKET * 32];
    loop {
        let n = match proto::recv(s.raw(), &mut buf, false) {
            Ok(Some(n)) => n,
            Ok(None) | Err(_) if sent.is_err() => return Err(AskError::Other(format!("asking: {}", sent.as_ref().unwrap_err()))),
            Ok(None) => return Err(AskError::Other("the helper closed the connection".into())),
            Err(e) => return Err(AskError::Other(format!("the answer: {e}"))),
        };
        let p = &buf[..n];
        if n < 12 || &p[..4] != MAGIC {
            return Err(AskError::Other("not an answer of this version".into()));
        }
        match p[4] {
            S_REFUSED => return Err(AskError::Other("refused".into())),
            S_OVER => return Err(AskError::OverLimit),
            S_BUSY => return Err(AskError::Other("busy".into())),
            st @ (S_MORE | S_LAST) => {
                let count = u32::from_le_bytes(p[8..12].try_into().unwrap()) as usize;
                if n != 12 + count * 32 || out.len() + count > LIMITS.folders {
                    return Err(AskError::Other("an answer of the wrong length".into()));
                }
                for i in 0..count {
                    let r = &p[12 + i * 32..12 + (i + 1) * 32];
                    out.push(Changed {
                        ino: u64::from_le_bytes(r[0..8].try_into().unwrap()),
                        transid: u64::from_le_bytes(r[8..16].try_into().unwrap()),
                        ctime: (i64::from_le_bytes(r[16..24].try_into().unwrap()), u32::from_le_bytes(r[24..28].try_into().unwrap())),
                    });
                }
                if st == S_LAST {
                    return Ok(out);
                }
            }
            _ => return Err(AskError::Other("an unknown status".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: &str = "\
22 1 0:21 / / rw,relatime shared:1 - btrfs /dev/vda3 rw
61 22 0:40 / /home rw shared:30 - btrfs /dev/vda3 rw,subvol=/@homes
90 61 0:52 / /home/u1 ro shared:40 - btrfs /dev/mapper/home-u1 rw
91 90 0:52 /user /home/u1/user rw shared:41 - btrfs /dev/mapper/home-u1 rw
92 90 0:53 /user /home/u2/user rw shared:42 - btrfs /dev/dm-3 rw
93 90 0:54 / /home/u3/user rw,nosuid shared:43 - fuse.evil /dev/fuse rw
94 90 0:52 /user /home/u4/user rw shared:44 - btrfs /dev/mapper/home-u4.2 rw
95 90 0:52 /user /home/u5/user rw shared:45 - btrfs /dev/mapper/home-u1 rw
96 90 0:52 /user /home/u6/user rw shared:46 - btrfs /dev/mapper/home-u6.retired-1 rw
";

    #[test]
    fn only_the_account_service_mount_of_the_users_folder_passes() {
        let m = parse_mountinfo(INFO);
        let sys = |dm: &str| (dm == "dm-3").then(|| "home-u2".to_string());
        assert_eq!(check_mount(&m, 91, b"u1", sys), Ok(()));
        assert_eq!(check_mount(&m, 92, b"u2", sys), Ok(()));
        assert_eq!(check_mount(&m, 94, b"u4", sys), Ok(()));
        // Another user's mount; the right path on another user's mapping; a
        // FUSE mount over the folder; a retired mapping; the home folder
        // itself; a mount not listed.
        assert!(check_mount(&m, 91, b"u2", sys).is_err());
        assert!(check_mount(&m, 95, b"u5", sys).is_err());
        assert!(check_mount(&m, 93, b"u3", sys).is_err());
        assert!(check_mount(&m, 96, b"u6", sys).is_err());
        assert!(check_mount(&m, 90, b"u1", sys).is_err());
        assert!(check_mount(&m, 999, b"u1", sys).is_err());
        assert!(is_live_mapping("home-u1.12", "u1") && !is_live_mapping("home-u12", "u1") && !is_live_mapping("home-u1.", "u1"));
    }

    #[test]
    fn a_refused_caller_gets_one_message_and_holds_nothing() {
        // This test process is no index service: refused at accept, before
        // anything is read, with no slot or thread taken; the message is
        // the same whatever the reason.
        let mut sv = [0; 2];
        // SAFETY: a socket pair, owned by the Fds.
        assert_eq!(unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0, sv.as_mut_ptr()) }, 0);
        let them = fsx::Fd(sv[1]);
        // The caller fills its side first: the helper must not wait to read it.
        let mut q = MAGIC.to_vec();
        q.extend_from_slice(&0u64.to_le_bytes());
        proto::send(them.raw(), &q).unwrap();
        let t = std::time::Instant::now();
        accepted(fsx::Fd(sv[0]));
        assert!(t.elapsed() < Duration::from_millis(500));
        // SAFETY: getuid cannot fail.
        let me = unsafe { libc::getuid() };
        assert!(IN_FLIGHT.lock().unwrap().as_ref().map_or(true, |s| !s.contains(&me)));
        let mut buf = [0u8; 64];
        let n = proto::recv(them.raw(), &mut buf, false).unwrap().unwrap();
        assert_eq!(&buf[..n], b"RFC2\x02\0\0\0\0\0\0\0refused");
        // And the connection is closed.
        assert_eq!(proto::recv(them.raw(), &mut buf, false).unwrap(), None);
    }

    #[test]
    fn one_question_at_a_time_per_user() {
        assert!(take_slot(4242));
        assert!(!take_slot(4242));
        assert!(take_slot(4243));
        free_slot(4242);
        free_slot(4243);
        assert!(take_slot(4242));
        free_slot(4242);
    }
}
