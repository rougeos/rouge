//! The client: what the system's own parts link to ask `rouge-who`.
//!
//! A path is opened here, by the caller, with the caller's own rights and in
//! its own view of the file system (O_PATH: nothing is read, and a device
//! node is not opened), and the descriptor is passed to the service. So the
//! service never resolves a caller's path with its own privilege.

use crate::subject::{Holder, Protocol, Subject};
use serde_json::{json, Value};
use std::net::IpAddr;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

pub use crate::server::SOCKET;

/// What to ask about.
#[derive(Debug, Clone)]
pub enum Target {
    /// A file, a folder or a mount point.
    Path(PathBuf),
    /// The locks on a file.
    Lock(PathBuf),
    /// A device node by path.
    Device(PathBuf),
    /// A device by number.
    DeviceNumber { major: u32, minor: u32, block: bool },
    Port { port: u16, protocol: Option<Protocol>, address: Option<IpAddr> },
    /// logind's inhibitors: "sleep", "shutdown", "idle", ...
    Inhibitor(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The Varlink error's name, or "io" for a local failure.
    pub name: String,
    pub reason: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.name, self.reason)
    }
}

fn io(e: impl std::fmt::Display) -> Error {
    Error { name: "io".into(), reason: e.to_string() }
}

fn send(sock: &UnixStream, bytes: &[u8], fds: &[RawFd]) -> std::io::Result<()> {
    let mut iov = libc::iovec { iov_base: bytes.as_ptr() as *mut _, iov_len: bytes.len() };
    let mut cbuf = [0u64; 8];
    // SAFETY: CMSG_SPACE is arithmetic.
    if unsafe { libc::CMSG_SPACE(std::mem::size_of_val(fds) as u32) } as usize > std::mem::size_of_val(&cbuf) {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    // SAFETY: a zeroed msghdr pointing at our buffers.
    let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
    msg.msg_iov = &mut iov;
    msg.msg_iovlen = 1;
    if !fds.is_empty() {
        let len = std::mem::size_of_val(fds);
        // SAFETY: CMSG macros over our control buffer, large enough for 4 fds.
        unsafe {
            msg.msg_control = cbuf.as_mut_ptr().cast();
            msg.msg_controllen = libc::CMSG_SPACE(len as u32) as _;
            let c = libc::CMSG_FIRSTHDR(&msg);
            (*c).cmsg_level = libc::SOL_SOCKET;
            (*c).cmsg_type = libc::SCM_RIGHTS;
            (*c).cmsg_len = libc::CMSG_LEN(len as u32) as _;
            std::ptr::copy_nonoverlapping(fds.as_ptr(), libc::CMSG_DATA(c) as *mut RawFd, fds.len());
        }
    }
    // SAFETY: sendmsg of the buffers above.
    let n = unsafe { libc::sendmsg(sock.as_raw_fd(), &msg, libc::MSG_NOSIGNAL) };
    if n < 0 {
        return Err(std::io::Error::last_os_error());
    }
    if (n as usize) < bytes.len() {
        use std::io::Write;
        (&*sock).write_all(&bytes[n as usize..])?;
    }
    Ok(())
}

/// One call on the socket at `path`: the reply's parameters, or its error.
///
/// The descriptors are closed here once sent, so the caller's own copy of
/// a file it asks about is not counted among the holders.
pub fn call_at(path: &str, method: &str, params: Value, fds: Vec<OwnedFd>) -> Result<Value, Error> {
    use std::io::Read;
    if fds.len() > 4 {
        return Err(io("at most four descriptors with a call"));
    }
    let s = UnixStream::connect(path).map_err(|e| io(format!("{path}: {e}")))?;
    s.set_read_timeout(Some(std::time::Duration::from_secs(60))).map_err(io)?;
    let mut b = json!({"method": method, "parameters": params}).to_string().into_bytes();
    b.push(0);
    let raw: Vec<RawFd> = fds.iter().map(|f| f.as_raw_fd()).collect();
    // A refused caller is answered as it connects and the connection is
    // closed: the send may then fail, and the answer is still there to read.
    let sent = send(&s, &b, &raw);
    drop(fds);
    let mut out = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let n = (&s).read(&mut chunk).map_err(io)?;
        if n == 0 {
            sent.map_err(io)?;
            return Err(io("the service closed the connection"));
        }
        out.extend_from_slice(&chunk[..n]);
        if let Some(i) = out.iter().position(|c| *c == 0) {
            out.truncate(i);
            break;
        }
    }
    let v: Value = serde_json::from_slice(&out).map_err(io)?;
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        let p = v.get("parameters").cloned().unwrap_or(Value::Null);
        let reason = p.get("reason").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| p.to_string());
        return Err(Error { name: e.to_string(), reason });
    }
    Ok(v.get("parameters").cloned().unwrap_or(Value::Null))
}

fn subject(v: &Value) -> Result<Subject, Error> {
    v.get("subject").and_then(Subject::from_json).ok_or_else(|| io("a reply without a subject"))
}

/// Who a process is, by PID.
pub fn identify_pid(pid: i32) -> Result<Subject, Error> {
    subject(&call_at(SOCKET, "io.rouge.Who.Identify", json!({"pid": pid}), vec![])?)
}

/// Who a process is, by a pidfd the caller holds (no PID reuse can mislead).
pub fn identify_pidfd(fd: BorrowedFd<'_>) -> Result<Subject, Error> {
    let dup = fd.try_clone_to_owned().map_err(io)?;
    subject(&call_at(SOCKET, "io.rouge.Who.Identify", json!({"pidfd": 0}), vec![dup])?)
}

fn open_path(p: &Path) -> Result<OwnedFd, Error> {
    let c = std::ffi::CString::new(p.as_os_str().as_encoded_bytes()).map_err(io)?;
    // SAFETY: a valid C string.
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(io(format!("{}: {}", p.display(), std::io::Error::last_os_error())));
    }
    // SAFETY: a new descriptor that we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// The parameters and descriptors of a target.
pub fn encode(t: &Target) -> Result<(Value, Vec<OwnedFd>), Error> {
    Ok(match t {
        Target::Path(p) => (json!({"pathFd": 0}), vec![open_path(p)?]),
        Target::Lock(p) => (json!({"lockFd": 0}), vec![open_path(p)?]),
        Target::Device(p) => (json!({"deviceFd": 0}), vec![open_path(p)?]),
        Target::DeviceNumber { major, minor, block } => (json!({"device": format!("{major}:{minor}"), "block": block}), vec![]),
        Target::Port { port, protocol, address } => {
            let mut v = json!({"port": port});
            if let Some(p) = protocol {
                v["protocol"] = json!(p.as_str());
            }
            if let Some(a) = address {
                v["address"] = json!(a.to_string());
            }
            (v, vec![])
        }
        Target::Inhibitor(w) => (json!({"inhibitor": w}), vec![]),
    })
}

/// Who holds a target.
pub fn holders_at(socket: &str, t: &Target) -> Result<Vec<Holder>, Error> {
    let (target, fds) = encode(t)?;
    let v = call_at(socket, "io.rouge.Who.Holders", json!({"target": target}), fds)?;
    parse_holders(&v)
}

/// A reply's holders, read strictly: a reply without a list, or with one
/// holder that cannot be read, is an error, never "nothing holds it".
pub fn parse_holders(v: &Value) -> Result<Vec<Holder>, Error> {
    let a = v.get("holders").and_then(Value::as_array).ok_or_else(|| io("a reply without a list of holders"))?;
    a.iter().map(|h| Holder::from_json(h).ok_or_else(|| io(format!("a holder that cannot be read: {h}")))).collect()
}

pub fn holders(t: &Target) -> Result<Vec<Holder>, Error> {
    holders_at(SOCKET, t)
}
