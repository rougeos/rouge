//! What is asked about an app of ours that may be ended before anything is
//! paused (D225, point 3): which units are such apps, which processes have a
//! line in the login service's list of work under way (T859), and the ask to
//! end.

use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The image's list of our own system apps (os/elements/apps/system-apps.bst):
/// in the read-only /usr, so nothing a person installs is on it.
const LIST: &str = "/usr/lib/rouge/system-apps.list";
const LOGIN: &str = "/run/systemd/io.systemd.Login";
/// How long the login service has. Its answer is waited for while memory is
/// short, so: not long, and no answer means that nothing is ended.
const ANSWER_WITHIN: Duration = Duration::from_millis(100);
/// More than this is no list that is read.
const REPLY_MAX: usize = 256 << 10;

/// Sends `SIGTERM` to a process, if `is_still_its` holds once the process is
/// pinned down.
pub type Signal = fn(u32, &dyn Fn() -> bool) -> io::Result<()>;

pub struct Apps {
    /// The unit of each: `app-<id>.service`, the id as systemd escapes it.
    pub units: Vec<String>,
    pub login: PathBuf,
    pub signal: Signal,
}

impl Default for Apps {
    /// No app at all: nothing is ever asked to end.
    fn default() -> Self {
        Apps { units: Vec::new(), login: LOGIN.into(), signal: terminate }
    }
}

impl Apps {
    /// What the image keeps; none where it has no list.
    pub fn of_the_image() -> Apps {
        let list = std::fs::read_to_string(LIST).unwrap_or_default();
        Apps { units: units_of(&list), ..Apps::default() }
    }
}

/// One id a line, `#` begins a comment.
fn units_of(list: &str) -> Vec<String> {
    let ids = list.lines().map(|l| l.split('#').next().unwrap_or("").trim()).filter(|id| !id.is_empty());
    ids.map(|id| format!("app-{}.service", id.replace('-', "\\x2d"))).collect()
}

/// The processes that have a line, of any kind, in the login service's list.
/// None: it did not say in time, or a line does not say whose it is.
pub fn with_work(login: &Path) -> Option<Vec<u32>> {
    let end = Instant::now() + ANSWER_WITHIN;
    let mut s = connect(login).ok()?;
    s.write_all(b"{\"method\":\"io.systemd.Login.ListInhibitors\",\"parameters\":{},\"more\":true}\0").ok()?;
    let (mut heard, mut buf, mut pids) = (Vec::new(), [0; 4096], Vec::new());
    let mut read = 0;
    loop {
        while let Some(at) = heard.iter().position(|b| *b == 0) {
            let message: Vec<u8> = heard.drain(..=at).take(at).collect();
            let v: serde_json::Value = serde_json::from_slice(&message).ok()?;
            if let Some(e) = v.get("error") {
                // How it says that there is nothing to list.
                return (e.as_str() == Some("io.systemd.Login.NoSuchInhibitor") && pids.is_empty()).then_some(pids);
            }
            // A line is its `context` and its `runtime`; the process is in
            // the second (systemd 261, varlink-io.systemd.Login.c).
            if let Some(line) = v.get("parameters") {
                let pid = line.get("runtime")?.get("PID")?.get("pid")?.as_u64()?;
                pids.push(u32::try_from(pid).ok()?);
            }
            if v.get("continues").and_then(serde_json::Value::as_bool) != Some(true) {
                return Some(pids);
            }
        }
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        s.set_read_timeout(Some(left)).ok()?;
        let n = s.read(&mut buf).ok().filter(|n| *n > 0)?;
        read += n;
        if read > REPLY_MAX {
            return None;
        }
        heard.extend_from_slice(&buf[..n]);
    }
}

/// Never waits: a login service that has stopped accepting is an error.
fn connect(path: &Path) -> io::Result<UnixStream> {
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: a zeroed sockaddr_un is a valid one.
    let mut to: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    to.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let p = path.as_os_str().as_bytes();
    if p.len() >= to.sun_path.len() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    for (to, from) in to.sun_path.iter_mut().zip(p) {
        *to = *from as libc::c_char;
    }
    // SAFETY: a new socket, owned from here on.
    let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: nothing else has this number.
    let s = UnixStream::from(unsafe { OwnedFd::from_raw_fd(fd) });
    let size = std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t;
    // SAFETY: an address of ours, with its own size.
    if unsafe { libc::connect(s.as_raw_fd(), std::ptr::from_ref(&to).cast(), size) } < 0 {
        return Err(io::Error::last_os_error());
    }
    s.set_nonblocking(false)?;
    s.set_write_timeout(Some(ANSWER_WITHIN))?;
    Ok(s)
}

/// By a process descriptor: the number cannot be another process's by the time
/// the signal is sent.
fn terminate(pid: u32, is_still_its: &dyn Fn() -> bool) -> io::Result<()> {
    // SAFETY: a number and no flags.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new descriptor that we own.
    let fd = unsafe { OwnedFd::from_raw_fd(fd as i32) };
    if !is_still_its() {
        return Err(io::ErrorKind::NotFound.into());
    }
    // SAFETY: a descriptor of ours, a signal, no information and no flags.
    let sent = unsafe { libc::syscall(libc::SYS_pidfd_send_signal, fd.as_raw_fd(), libc::SIGTERM, std::ptr::null::<libc::c_void>(), 0) };
    if sent < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
