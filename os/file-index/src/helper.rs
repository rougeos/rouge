//! The root part (spec 33 section 4.2): one question, "which folders of my
//! `user` subvolume changed since generation G?", answered for the user's
//! own index service and nothing else.
//!
//! The btrfs tree search that answers it needs `CAP_SYS_ADMIN`; nothing
//! else of the index does. So a system service (`rouge-file-changes`,
//! socket-activated, root with only `CAP_SYS_ADMIN` and
//! `CAP_DAC_READ_SEARCH`) answers it, and only when all of these hold:
//!
//! - the peer is `rouge-file-index.service` in the `session.slice` of its
//!   user's service manager (its cgroup, read while its pidfd holds it), and
//!   not root;
//! - the descriptor passed with the question is a folder on btrfs, the root
//!   of a subvolume (inode 256), owned by the peer's user;
//! - it is that user's `~/user`: the same device and inode as
//!   `/home/<user>/user`, which only the account service mounts.
//!
//! The answer is inode numbers, transaction ids and change times of folders
//! in that subvolume: nothing the user could not read with `stat`. It never
//! holds a mount, a mark or a descriptor past the question, and it makes no
//! mount namespace (spec 26 section 6.6: a namespace made while a folder's
//! top level is mounted keeps a copy of it).
//!
//! Wire (SOCK_SEQPACKET, /run/rouge/file-changes.socket): the question is
//! `RFC1 since:u64` with the folder's descriptor attached; the answer is one
//! or more packets `RFC1 status:u8 0:u8 0:u16 count:u32` followed by count
//! records `ino:u64 transid:u64 ctime_s:i64 ctime_ns:u32 0:u32`; status 0 is
//! "more follow", 1 the last, 2 refused (followed by a message, no records).

use crate::btrfs::{self, Changed};
use crate::peer;
use crate::proto;
use std::io;
use std::os::fd::RawFd;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const SOCKET: &str = "/run/rouge/file-changes.socket";
const MAGIC: &[u8; 4] = b"RFC1";
const PER_PACKET: usize = 2000;
static BUSY: AtomicUsize = AtomicUsize::new(0);

fn refuse(fd: RawFd, why: &str) {
    let mut p = MAGIC.to_vec();
    p.extend_from_slice(&[2, 0, 0, 0, 0, 0, 0, 0]);
    p.extend_from_slice(why.as_bytes());
    let _ = proto::send(fd, &p);
    eprintln!("rouge-file-changes: refused: {why}");
}

fn home_user(uid: u32) -> Result<Vec<u8>, String> {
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
    if name.is_empty() || name.contains(&b'/') || name.starts_with(b".") {
        return Err("an unusable user name".into());
    }
    let mut p = b"/home/".to_vec();
    p.extend_from_slice(&name);
    p.extend_from_slice(b"/user");
    Ok(p)
}

/// Checks a question; returns the folder's descriptor to search.
fn check(sock: RawFd, folder: RawFd) -> Result<(), String> {
    let c = peer::cred(sock).map_err(|e| format!("the peer: {e}"))?;
    if !peer::is_index_service(&c) {
        return Err(format!("uid {} in {} is not a user's file index service", c.uid, c.cgroup));
    }
    // SAFETY: fstat fills the struct given.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(folder, &mut st) } != 0 {
        return Err("the descriptor cannot be read".into());
    }
    if st.st_mode & libc::S_IFMT != libc::S_IFDIR || st.st_ino != btrfs::SUBVOL_ROOT_INO || st.st_uid != c.uid || !btrfs::is_btrfs(folder) {
        return Err("the descriptor is not the root of a btrfs subvolume owned by the peer".into());
    }
    let path = home_user(c.uid)?;
    let cp = std::ffi::CString::new(path.clone()).map_err(|_| "NUL in path")?;
    // SAFETY: as above.
    let mut hs: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::stat(cp.as_ptr(), &mut hs) } != 0 {
        return Err(format!("{} cannot be read", String::from_utf8_lossy(&path)));
    }
    if hs.st_dev != st.st_dev || hs.st_ino != st.st_ino {
        return Err(format!("the descriptor is not {}", String::from_utf8_lossy(&path)));
    }
    Ok(())
}

fn answer(sock: RawFd) {
    let mut buf = [0u8; 64];
    let (n, folder) = match proto::recv_fd(sock, &mut buf) {
        Ok(x) => x,
        Err(e) => return refuse(sock, &format!("the question: {e}")),
    };
    let Some(folder) = folder else { return refuse(sock, "no descriptor attached") };
    let since = if n == 12 && &buf[..4] == MAGIC { u64::from_le_bytes(buf[4..12].try_into().unwrap()) } else { u64::MAX };
    let res = if since == u64::MAX { Err("not a question of this version".to_string()) } else { check(sock, folder) };
    let out = res.and_then(|_| btrfs::changed_folders(folder, since).map_err(|e| format!("tree search: {e}")));
    // SAFETY: the descriptor received, closed once.
    unsafe { libc::close(folder) };
    let list = match out {
        Ok(l) => l,
        Err(e) => return refuse(sock, &e),
    };
    let mut chunks = list.chunks(PER_PACKET).peekable();
    if chunks.peek().is_none() {
        let mut p = MAGIC.to_vec();
        p.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0]);
        let _ = proto::send(sock, &p);
        return;
    }
    while let Some(ch) = chunks.next() {
        let mut p = MAGIC.to_vec();
        p.extend_from_slice(&[if chunks.peek().is_none() { 1 } else { 0 }, 0, 0, 0]);
        p.extend_from_slice(&(ch.len() as u32).to_le_bytes());
        for c in ch {
            p.extend_from_slice(&c.ino.to_le_bytes());
            p.extend_from_slice(&c.transid.to_le_bytes());
            p.extend_from_slice(&c.ctime.0.to_le_bytes());
            p.extend_from_slice(&c.ctime.1.to_le_bytes());
            p.extend_from_slice(&[0, 0, 0, 0]);
        }
        if proto::send(sock, &p).is_err() {
            return;
        }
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
        // SAFETY: accept on the listening socket; each connection is closed by its thread.
        let c = unsafe { libc::accept4(listen, std::ptr::null_mut(), std::ptr::null_mut(), libc::SOCK_CLOEXEC) };
        if c < 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) || e.raw_os_error() == Some(libc::ECONNABORTED) {
                continue;
            }
            return Err(format!("accept: {e}"));
        }
        // At most 64 questions at once; more wait in the listen queue.
        while BUSY.load(Ordering::Acquire) >= 64 {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        BUSY.fetch_add(1, Ordering::AcqRel);
        std::thread::spawn(move || {
            // A peer that never sends is not kept: 10 s to ask.
            let tv = libc::timeval { tv_sec: 10, tv_usec: 0 };
            // SAFETY: sets a receive timeout on our own socket.
            unsafe { libc::setsockopt(c, libc::SOL_SOCKET, libc::SO_RCVTIMEO, (&tv as *const libc::timeval).cast(), std::mem::size_of::<libc::timeval>() as _) };
            answer(c);
            unsafe { libc::close(c) };
            BUSY.fetch_sub(1, Ordering::AcqRel);
        });
    }
}

/// The index service's side: asks for the folders of `root` (its `~/user`)
/// changed since `since`.
pub fn ask_at(socket: &[u8], root: RawFd, since: u64) -> Result<Vec<Changed>, String> {
    let s = proto::connect(socket).map_err(|e| format!("{}: {e}", String::from_utf8_lossy(socket)))?;
    let r = (|| {
        let mut q = MAGIC.to_vec();
        q.extend_from_slice(&since.to_le_bytes());
        proto::send_fd(s, &q, root).map_err(|e| format!("asking: {e}"))?;
        let mut out = Vec::new();
        let mut buf = vec![0u8; 16 + PER_PACKET * 32];
        loop {
            let n = proto::recv(s, &mut buf, false).map_err(|e| format!("the answer: {e}"))?.ok_or("the helper closed the connection")?;
            let p = &buf[..n];
            if n < 12 || &p[..4] != MAGIC {
                return Err("not an answer of this version".into());
            }
            match p[4] {
                2 => return Err(format!("refused: {}", String::from_utf8_lossy(&p[12..]))),
                st @ (0 | 1) => {
                    let count = u32::from_le_bytes(p[8..12].try_into().unwrap()) as usize;
                    if n != 12 + count * 32 {
                        return Err("an answer of the wrong length".into());
                    }
                    for i in 0..count {
                        let r = &p[12 + i * 32..12 + (i + 1) * 32];
                        out.push(Changed {
                            ino: u64::from_le_bytes(r[0..8].try_into().unwrap()),
                            transid: u64::from_le_bytes(r[8..16].try_into().unwrap()),
                            ctime: (i64::from_le_bytes(r[16..24].try_into().unwrap()), u32::from_le_bytes(r[24..28].try_into().unwrap())),
                        });
                    }
                    if st == 1 {
                        return Ok(out);
                    }
                }
                _ => return Err("an unknown status".into()),
            }
        }
    })();
    // SAFETY: our own socket.
    unsafe { libc::close(s) };
    r
}
