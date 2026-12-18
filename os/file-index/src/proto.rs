//! The query protocol (spec 33 section 5.1): one message per packet of a
//! Unix SOCK_SEQPACKET socket, little-endian, version 1.
//!
//! Client to index:
//!
//! ```text
//! Query    01 flags:u8 limit:u16 seq:u32 text:utf8...   (text at most 1024 bytes; flags 0)
//! Open     02 0:u8     row:u16   seq:u32                (row of the answer numbered seq)
//! Prepare  03 0:u8     0:u16     seq:u32                (the launcher is shown: catch up now)
//! ```
//!
//! Index to client:
//!
//! ```text
//! Answer   81 flags:u8 count:u16 seq:u32 total:u32 micros:u32, then count rows:
//!          kind:u8 rowflags:u8 len:u16 path:bytes[len]
//! Opened   82 0:u8     row:u16   seq:u32 path:bytes...  (with an O_PATH descriptor of the file)
//! Gone     83 0:u8     row:u16   seq:u32                (no such row, or no longer the same file)
//! Prepared 84 0:u8     0:u16     seq:u32
//! Error    FF code:u8  0:u16     seq:u32 message:utf8...
//! ```
//!
//! Answer flags: 1 ready (the index is built; without it, no rows), 2 fuzzy
//! matching ran, 4 fuzzy matching stopped at its budget, 8 rows were left
//! out to keep the packet under 64 KiB, 16 `total` is an upper bound (so
//! many names matched that only the best kind of match was checked). Row kind: 0 exact name, 1 the name
//! starts with the query, 2 a word starts with it, 3 inside a word, 4 fuzzy.
//! Row flags: 1 folder. `total` is how many names matched; `micros` is the
//! time the index spent. Paths are absolute and exactly as on disk (bytes,
//! not always UTF-8).
//!
//! Every answer carries its query's number, and Open names a row of one
//! numbered answer, so what opens is what was on screen (D175). The index
//! keeps the last 8 answers of each connection; their numbers must be
//! unique among them (a query that reuses the number of a kept answer gets
//! Error 3). A row is the file that was there when the answer was built:
//! its folder (by inode) and its name. Open checks that the folder is still
//! there with that inode and still holds that name, as a folder or not as
//! it was, and answers Gone if not; Opened carries a descriptor (O_PATH) of
//! exactly what was checked, so a rename after the check does not change
//! what opens. A query that a later query on the same connection overtakes
//! before it starts is not answered.
//!
//! Error codes: 1 a bad request, 2 busy, 3 a reused number.

pub const QUERY: u8 = 0x01;
pub const OPEN: u8 = 0x02;
pub const PREPARE: u8 = 0x03;
pub const ANSWER: u8 = 0x81;
pub const OPENED: u8 = 0x82;
pub const GONE: u8 = 0x83;
pub const PREPARED: u8 = 0x84;
pub const ERROR: u8 = 0xFF;

pub const A_READY: u8 = 1;
pub const A_FUZZY: u8 = 2;
pub const A_CUT: u8 = 4;
pub const A_TRUNCATED: u8 = 8;
pub const A_ESTIMATE: u8 = 16;

pub const MAX_TEXT: usize = 1024;
pub const MAX_PACKET: usize = 64 * 1024;
pub const KEPT_ANSWERS: usize = 8;

pub const E_BAD: u8 = 1;
pub const E_BUSY: u8 = 2;
pub const E_REUSED: u8 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Query { seq: u32, limit: u16, text: String },
    Open { seq: u32, row: u16 },
    Prepare { seq: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub kind: u8,
    pub dir: bool,
    pub path: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Answer { seq: u32, flags: u8, total: u32, micros: u32, rows: Vec<Row> },
    Opened { seq: u32, row: u16, path: Vec<u8> },
    Gone { seq: u32, row: u16 },
    Prepared { seq: u32 },
    Error { seq: u32, code: u8, message: String },
}

fn head(kind: u8, b1: u8, w: u16, seq: u32) -> Vec<u8> {
    let mut v = vec![kind, b1];
    v.extend_from_slice(&w.to_le_bytes());
    v.extend_from_slice(&seq.to_le_bytes());
    v
}

impl Request {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Request::Query { seq, limit, text } => {
                let mut v = head(QUERY, 0, *limit, *seq);
                v.extend_from_slice(text.as_bytes());
                v
            }
            Request::Open { seq, row } => head(OPEN, 0, *row, *seq),
            Request::Prepare { seq } => head(PREPARE, 0, 0, *seq),
        }
    }

    pub fn decode(p: &[u8]) -> Result<Request, (u32, String)> {
        if p.len() < 8 {
            return Err((0, "a request is at least 8 bytes".into()));
        }
        let w = u16::from_le_bytes([p[2], p[3]]);
        let seq = u32::from_le_bytes(p[4..8].try_into().unwrap());
        match p[0] {
            QUERY => {
                let t = &p[8..];
                if t.len() > MAX_TEXT {
                    return Err((seq, format!("a query is at most {MAX_TEXT} bytes")));
                }
                let text = std::str::from_utf8(t).map_err(|_| (seq, "a query is UTF-8".to_string()))?;
                Ok(Request::Query { seq, limit: w, text: text.to_string() })
            }
            OPEN if p.len() == 8 => Ok(Request::Open { seq, row: w }),
            PREPARE if p.len() == 8 => Ok(Request::Prepare { seq }),
            k => Err((seq, format!("unknown request {k:#04x} of {} bytes", p.len()))),
        }
    }
}

impl Reply {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Reply::Answer { seq, flags, total, micros, rows } => {
                let mut v = head(ANSWER, *flags, 0, *seq);
                v.extend_from_slice(&total.to_le_bytes());
                v.extend_from_slice(&micros.to_le_bytes());
                let mut count = 0u16;
                for r in rows {
                    if v.len() + 4 + r.path.len() > MAX_PACKET || r.path.len() > u16::MAX as usize {
                        v[1] |= A_TRUNCATED;
                        break;
                    }
                    v.push(r.kind);
                    v.push(r.dir as u8);
                    v.extend_from_slice(&(r.path.len() as u16).to_le_bytes());
                    v.extend_from_slice(&r.path);
                    count += 1;
                }
                v[2..4].copy_from_slice(&count.to_le_bytes());
                v
            }
            Reply::Opened { seq, row, path } => {
                let mut v = head(OPENED, 0, *row, *seq);
                v.extend_from_slice(path);
                v
            }
            Reply::Gone { seq, row } => head(GONE, 0, *row, *seq),
            Reply::Prepared { seq } => head(PREPARED, 0, 0, *seq),
            Reply::Error { seq, code, message } => {
                let mut v = head(ERROR, *code, 0, *seq);
                v.extend_from_slice(message.as_bytes());
                v
            }
        }
    }

    pub fn decode(p: &[u8]) -> Result<Reply, String> {
        if p.len() < 8 {
            return Err("a reply is at least 8 bytes".into());
        }
        let w = u16::from_le_bytes([p[2], p[3]]);
        let seq = u32::from_le_bytes(p[4..8].try_into().unwrap());
        match p[0] {
            ANSWER => {
                if p.len() < 16 {
                    return Err("short answer".into());
                }
                let total = u32::from_le_bytes(p[8..12].try_into().unwrap());
                let micros = u32::from_le_bytes(p[12..16].try_into().unwrap());
                let mut rows = Vec::with_capacity(w as usize);
                let mut off = 16;
                for _ in 0..w {
                    if off + 4 > p.len() {
                        return Err("short row".into());
                    }
                    let len = u16::from_le_bytes([p[off + 2], p[off + 3]]) as usize;
                    if off + 4 + len > p.len() {
                        return Err("short path".into());
                    }
                    rows.push(Row { kind: p[off], dir: p[off + 1] & 1 != 0, path: p[off + 4..off + 4 + len].to_vec() });
                    off += 4 + len;
                }
                Ok(Reply::Answer { seq, flags: p[1], total, micros, rows })
            }
            OPENED => Ok(Reply::Opened { seq, row: w, path: p[8..].to_vec() }),
            GONE => Ok(Reply::Gone { seq, row: w }),
            PREPARED => Ok(Reply::Prepared { seq }),
            ERROR => Ok(Reply::Error { seq, code: p[1], message: String::from_utf8_lossy(&p[8..]).into_owned() }),
            k => Err(format!("unknown reply {k:#04x}")),
        }
    }
}

// ---- sockets ----

use std::io;
use std::os::fd::RawFd;

pub fn send(fd: RawFd, p: &[u8]) -> io::Result<()> {
    // SAFETY: sends p.len() bytes from p.
    let r = unsafe { libc::send(fd, p.as_ptr().cast(), p.len(), libc::MSG_NOSIGNAL) };
    if r < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// One packet; Ok(None) at the end of the connection, or with `nonblock`
/// when none is waiting.
pub fn recv(fd: RawFd, buf: &mut [u8], nonblock: bool) -> io::Result<Option<usize>> {
    // SAFETY: receives at most buf.len() bytes into buf.
    let r = unsafe { libc::recv(fd, buf.as_mut_ptr().cast(), buf.len(), if nonblock { libc::MSG_DONTWAIT } else { 0 } | libc::MSG_TRUNC) };
    if r < 0 {
        let e = io::Error::last_os_error();
        if nonblock && e.raw_os_error() == Some(libc::EAGAIN) {
            return Ok(None);
        }
        return Err(e);
    }
    if r == 0 {
        return Ok(None);
    }
    if r as usize > buf.len() {
        return Err(io::Error::other("packet larger than the buffer"));
    }
    Ok(Some(r as usize))
}

fn sockaddr(path: &[u8]) -> io::Result<(libc::sockaddr_un, libc::socklen_t)> {
    // SAFETY: plain data.
    let mut a: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    a.sun_family = libc::AF_UNIX as _;
    if path.len() >= a.sun_path.len() {
        return Err(io::Error::other("socket path too long"));
    }
    for (i, &b) in path.iter().enumerate() {
        a.sun_path[i] = b as _;
    }
    let len = (std::mem::size_of::<libc::sa_family_t>() + path.len() + 1) as libc::socklen_t;
    Ok((a, len))
}

pub fn connect(path: &[u8]) -> io::Result<RawFd> {
    let (a, len) = sockaddr(path)?;
    // SAFETY: a new socket, owned by `fd` until returned.
    let fd = crate::fsx::Fd(unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0) });
    if fd.raw() < 0 {
        std::mem::forget(fd);
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a valid address of the given length.
    if unsafe { libc::connect(fd.raw(), (&a as *const libc::sockaddr_un).cast(), len) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(fd.into_raw())
}

pub fn listen(path: &[u8], kind: libc::c_int, mode: u32) -> io::Result<RawFd> {
    let c = std::ffi::CString::new(path.to_vec()).map_err(|_| io::Error::other("NUL in path"))?;
    let (a, len) = sockaddr(path)?;
    // SAFETY: as above.
    let fd = crate::fsx::Fd(unsafe { libc::socket(libc::AF_UNIX, kind | libc::SOCK_CLOEXEC, 0) });
    if fd.raw() < 0 {
        std::mem::forget(fd);
        return Err(io::Error::last_os_error());
    }
    unsafe { libc::unlink(c.as_ptr()) };
    if unsafe { libc::bind(fd.raw(), (&a as *const libc::sockaddr_un).cast(), len) } != 0 || unsafe { libc::chmod(c.as_ptr(), mode) } != 0 || unsafe { libc::listen(fd.raw(), 16) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(fd.into_raw())
}

/// A control buffer aligned for `cmsghdr`.
#[repr(C, align(8))]
struct Control([u8; 64]);

/// Sends one packet with one descriptor attached.
pub fn send_fd(sock: RawFd, p: &[u8], fd: RawFd, flags: libc::c_int) -> io::Result<()> {
    let mut iov = libc::iovec { iov_base: p.as_ptr() as *mut _, iov_len: p.len() };
    let mut cbuf = Control([0; 64]);
    // SAFETY: a msghdr over one iovec and an aligned control buffer large
    // enough for one fd.
    unsafe {
        let mut m: libc::msghdr = std::mem::zeroed();
        m.msg_iov = &mut iov;
        m.msg_iovlen = 1;
        m.msg_control = cbuf.0.as_mut_ptr().cast();
        m.msg_controllen = libc::CMSG_SPACE(4) as _;
        let c = libc::CMSG_FIRSTHDR(&m);
        (*c).cmsg_level = libc::SOL_SOCKET;
        (*c).cmsg_type = libc::SCM_RIGHTS;
        (*c).cmsg_len = libc::CMSG_LEN(4) as _;
        std::ptr::copy_nonoverlapping((&fd as *const RawFd).cast::<u8>(), libc::CMSG_DATA(c), 4);
        if libc::sendmsg(sock, &m, libc::MSG_NOSIGNAL | flags) < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Receives one packet and the first descriptor attached to it (closing
/// any other).
pub fn recv_fd(sock: RawFd, buf: &mut [u8]) -> io::Result<(usize, Option<crate::fsx::Fd>)> {
    let mut iov = libc::iovec { iov_base: buf.as_mut_ptr().cast(), iov_len: buf.len() };
    let mut cbuf = Control([0; 64]);
    // SAFETY: as above; every descriptor received is either returned or closed.
    unsafe {
        let mut m: libc::msghdr = std::mem::zeroed();
        m.msg_iov = &mut iov;
        m.msg_iovlen = 1;
        m.msg_control = cbuf.0.as_mut_ptr().cast();
        m.msg_controllen = cbuf.0.len() as _;
        let n = libc::recvmsg(sock, &mut m, libc::MSG_CMSG_CLOEXEC);
        if n < 0 {
            return Err(io::Error::last_os_error());
        }
        let mut got = None;
        let mut c = libc::CMSG_FIRSTHDR(&m);
        while !c.is_null() {
            if (*c).cmsg_level == libc::SOL_SOCKET && (*c).cmsg_type == libc::SCM_RIGHTS {
                let count = ((*c).cmsg_len as usize - libc::CMSG_LEN(0) as usize) / 4;
                for i in 0..count {
                    let mut f: RawFd = -1;
                    std::ptr::copy_nonoverlapping(libc::CMSG_DATA(c).add(i * 4), (&mut f as *mut RawFd).cast::<u8>(), 4);
                    let f = crate::fsx::Fd(f);
                    if got.is_none() {
                        got = Some(f);
                    }
                }
            }
            c = libc::CMSG_NXTHDR(&m, c);
        }
        if m.msg_flags & (libc::MSG_TRUNC | libc::MSG_CTRUNC) != 0 {
            return Err(io::Error::other("message truncated"));
        }
        Ok((n as usize, got))
    }
}

/// Sends with a time limit on a blocked send (a reader that does not read).
pub fn set_timeouts(fd: RawFd, recv: Option<std::time::Duration>, send: Option<std::time::Duration>) {
    for (opt, d) in [(libc::SO_RCVTIMEO, recv), (libc::SO_SNDTIMEO, send)] {
        if let Some(d) = d {
            let tv = libc::timeval { tv_sec: d.as_secs() as _, tv_usec: d.subsec_micros() as _ };
            // SAFETY: one timeval of the size given.
            unsafe { libc::setsockopt(fd, libc::SOL_SOCKET, opt, (&tv as *const libc::timeval).cast(), std::mem::size_of::<libc::timeval>() as _) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_and_replies_round_trip() {
        for r in [
            Request::Query { seq: 7, limit: 50, text: "résumé 2024".into() },
            Request::Open { seq: 7, row: 2 },
            Request::Prepare { seq: 1 },
        ] {
            assert_eq!(Request::decode(&r.encode()), Ok(r));
        }
        let a = Reply::Answer {
            seq: 9,
            flags: A_READY,
            total: 3,
            micros: 120,
            rows: vec![Row { kind: 1, dir: false, path: b"/home/u/user/a.txt".to_vec() }, Row { kind: 3, dir: true, path: b"/home/u/user/\xff".to_vec() }],
        };
        assert_eq!(Reply::decode(&a.encode()), Ok(a));
        for r in [
            Reply::Opened { seq: 9, row: 1, path: b"/x".to_vec() },
            Reply::Gone { seq: 9, row: 4 },
            Reply::Prepared { seq: 2 },
            Reply::Error { seq: 3, code: 1, message: "no".into() },
        ] {
            assert_eq!(Reply::decode(&r.encode()), Ok(r));
        }
    }

    #[test]
    fn bad_requests_are_refused() {
        assert!(Request::decode(&[1, 0, 0]).is_err());
        assert!(Request::decode(&[9, 0, 0, 0, 1, 0, 0, 0]).is_err());
        let mut q = Request::Query { seq: 1, limit: 5, text: String::new() }.encode();
        q.extend(std::iter::repeat(b'a').take(MAX_TEXT + 1));
        assert!(Request::decode(&q).is_err());
        let mut bad = Request::Query { seq: 1, limit: 5, text: String::new() }.encode();
        bad.push(0xff);
        assert!(Request::decode(&bad).is_err());
    }

    #[test]
    fn a_large_answer_is_cut_under_the_packet_limit() {
        let rows: Vec<Row> = (0..200).map(|_| Row { kind: 3, dir: false, path: vec![b'a'; 1000] }).collect();
        let p = Reply::Answer { seq: 1, flags: A_READY, total: 200, micros: 1, rows }.encode();
        assert!(p.len() <= MAX_PACKET);
        match Reply::decode(&p).unwrap() {
            Reply::Answer { flags, rows, .. } => {
                assert!(flags & A_TRUNCATED != 0);
                assert!(rows.len() < 200 && rows.len() > 50);
            }
            _ => panic!(),
        }
    }

    #[test]
    fn a_descriptor_travels_with_a_packet() {
        let mut sv = [0; 2];
        // SAFETY: a socket pair, closed at the end.
        assert_eq!(unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0, sv.as_mut_ptr()) }, 0);
        let (a, b) = (crate::fsx::Fd(sv[0]), crate::fsx::Fd(sv[1]));
        let dir = crate::fsx::openat2(libc::AT_FDCWD, b"/", libc::O_PATH | libc::O_DIRECTORY, 0, 0).unwrap();
        send_fd(a.raw(), &Reply::Opened { seq: 1, row: 0, path: b"/".to_vec() }.encode(), dir.raw(), 0).unwrap();
        let mut buf = [0u8; 64];
        let (n, f) = recv_fd(b.raw(), &mut buf).unwrap();
        assert_eq!(Reply::decode(&buf[..n]), Ok(Reply::Opened { seq: 1, row: 0, path: b"/".to_vec() }));
        let f = f.unwrap();
        assert_eq!(crate::fsx::fstat(f.raw()).unwrap().st_ino, crate::fsx::fstat(dir.raw()).unwrap().st_ino);
    }
}
