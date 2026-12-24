//! The session's side (spec 34 section 3): put `WAYLAND_DISPLAY` into the
//! user manager's environment, then report ready over `NOTIFY_SOCKET`; and
//! SIGTERM and SIGINT as an event source, so that the compositor leaves
//! through its own loop (seat released, clients closed).

use std::{
    io,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        linux::net::SocketAddrExt,
        unix::net::{SocketAddr, UnixDatagram},
    },
    process::Command,
};

use smithay::reexports::calloop::{Interest, LoopHandle, Mode, PostAction, generic::Generic};

/// Under the user manager as a `Type=notify` unit: `NOTIFY_SOCKET` is set.
/// Taken out of the environment at once, so nothing we start inherits it.
/// Only an absolute path or an abstract name (`@...`) is used.
pub fn take_notify_socket() -> Option<String> {
    let v = std::env::var("NOTIFY_SOCKET").ok().filter(|s| s.len() > 1 && (s.starts_with('/') || s.starts_with('@')));
    // SAFETY: called at the start of main, before any other thread exists.
    unsafe { std::env::remove_var("NOTIFY_SOCKET") };
    v
}

/// The folder of what systemd gave this start alone (`LoadCredential=`), the
/// permission to open among it (lock.rs). Taken out of the environment in the
/// same way.
pub fn take_credentials() -> Option<std::path::PathBuf> {
    let dir = std::env::var_os("CREDENTIALS_DIRECTORY").map(std::path::PathBuf::from).filter(|d| d.is_absolute());
    // SAFETY: called at the start of main, before any other thread exists.
    unsafe { std::env::remove_var("CREDENTIALS_DIRECTORY") };
    dir
}

/// `systemctl --user set-environment WAYLAND_DISPLAY=...`: the contract's
/// first way, so that every unit and app the manager starts finds us. And
/// `XDG_SESSION_ID`, on a screen: the manager outlives a session, and the
/// next one has another id.
/// It is given `SET_ENV_TIMEOUT`: our SIGTERM waits in the signalfd while
/// it runs, so a user manager that does not answer must not hold us.
pub fn export_environment(socket: &str, session: Option<&str>) -> Result<(), String> {
    const SET_ENV_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
    let mut cmd = Command::new("systemctl");
    cmd.args(["--user", "set-environment", &format!("WAYLAND_DISPLAY={socket}")]);
    cmd.args(session.map(|id| format!("XDG_SESSION_ID={id}")));
    unblock_signals_in_child(&mut cmd);
    crate::clients::limit_in_child(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| format!("systemctl: {e}"))?;
    let until = std::time::Instant::now() + SET_ENV_TIMEOUT;
    loop {
        match child.try_wait().map_err(|e| format!("systemctl: {e}"))? {
            Some(st) if st.success() => return Ok(()),
            Some(st) => return Err(format!("systemctl --user set-environment: {st}")),
            None if std::time::Instant::now() >= until => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("systemctl --user set-environment: no answer in {SET_ENV_TIMEOUT:?}"));
            }
            None => std::thread::sleep(std::time::Duration::from_millis(10)),
        }
    }
}

/// One sd_notify datagram (`READY=1`, `STATUS=...`).
pub fn notify(socket: &str, msg: &str) -> io::Result<()> {
    let sock = UnixDatagram::unbound()?;
    let addr = match socket.strip_prefix('@') {
        Some(name) => SocketAddr::from_abstract_name(name.as_bytes())?,
        None => SocketAddr::from_pathname(socket)?,
    };
    sock.send_to_addr(msg.as_bytes(), &addr)?;
    Ok(())
}

/// SIGTERM and SIGINT, blocked and read from a signalfd in the loop; and
/// SIGHUP if `hangup`. Blocked and not ignored, so that what we start has it
/// as usual.
pub fn on_signals<D: 'static>(handle: &LoopHandle<'static, D>, hangup: bool, on_signal: fn(&mut D, i32)) -> io::Result<()> {
    // SAFETY: plain libc calls on a local signal set, at start-up.
    let fd = unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        if hangup {
            libc::sigaddset(&mut set, libc::SIGHUP);
        }
        // pthread_sigmask returns the error number; it does not set errno.
        let r = libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
        if r != 0 {
            return Err(io::Error::from_raw_os_error(r));
        }
        let fd = libc::signalfd(-1, &set, libc::SFD_NONBLOCK | libc::SFD_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        OwnedFd::from_raw_fd(fd)
    };
    handle
        .insert_source(Generic::new(fd, Interest::READ, Mode::Level), move |_, fd, state| {
            let mut info: libc::signalfd_siginfo = unsafe { std::mem::zeroed() };
            let size = std::mem::size_of::<libc::signalfd_siginfo>();
            // SAFETY: reading one siginfo into a value of its size.
            while unsafe { libc::read(fd.as_raw_fd(), &mut info as *mut _ as *mut libc::c_void, size) } == size as isize {
                on_signal(state, info.ssi_signo as i32);
            }
            Ok(PostAction::Continue)
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    Ok(())
}

/// Children started later (none in this stage) get the default mask back.
pub fn unblock_signals_in_child(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    // SAFETY: only async-signal-safe calls between fork and exec.
    unsafe {
        cmd.pre_exec(|| {
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::pthread_sigmask(libc::SIG_SETMASK, &set, std::ptr::null_mut());
            Ok(())
        });
    }
}

/// The logind session this compositor draws for: `XDG_SESSION_ID`, else the
/// user's display session, as libseat's logind backend finds it.
pub fn logind_session_id() -> Option<String> {
    // An id is a name in /run/systemd/sessions: letters, digits, '-' and
    // '_' only (logind's own rule is stricter), so it can name no other file.
    let valid = |s: &String| !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if let Ok(id) = std::env::var("XDG_SESSION_ID")
        && !id.is_empty()
    {
        return Some(id).filter(valid);
    }
    // SAFETY: getuid cannot fail.
    let uid = unsafe { libc::getuid() };
    let user = std::fs::read_to_string(format!("/run/systemd/users/{uid}")).ok()?;
    user.lines().find_map(|l| l.strip_prefix("DISPLAY=")).map(str::to_string).filter(valid)
}

/// Whether logind still has the session: its record in /run/systemd/sessions
/// (the file sd_session_get_state reads) exists and is not closing.
fn session_alive(id: &str) -> bool {
    match std::fs::read_to_string(format!("/run/systemd/sessions/{id}")) {
        Ok(s) => !s.lines().any(|l| l == "STATE=closing"),
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    }
}

/// Whether a session's record says that it is in front.
fn in_front(record: &str) -> Option<bool> {
    record.lines().find_map(|l| l.strip_prefix("ACTIVE=")).map(|v| v == "1")
}

/// Whether logind's record says that our session is behind another. Asked
/// when the card refused us while the seat's last word was that we are in
/// front: looked at for 100 ms, since the card is taken from us before the
/// record is written.
pub fn went_behind() -> bool {
    let Some(id) = logind_session_id() else { return false };
    (0..5).any(|i| {
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        std::fs::read_to_string(format!("/run/systemd/sessions/{id}")).is_ok_and(|r| in_front(&r) == Some(false))
    })
}

/// Whether a person has just signed in here, and this is the start for that: the
/// permit in our unit's credentials (T1306) is good. At any other start, as after
/// an end by a fault, it is the word `none`, and so it is without one.
pub fn is_sign_in() -> bool {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes one timespec into a value of its size.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    let now = t.tv_sec as u64 * 1_000_000 + t.tv_nsec as u64 / 1000;
    let dir = std::env::var_os("CREDENTIALS_DIRECTORY").map(std::path::PathBuf::from);
    dir.and_then(|d| std::fs::read(d.join("permit")).ok()).is_some_and(|text| is_good(&text, now))
}

/// The permit is the moment until which it is good, in microseconds since the
/// machine started, its sleep counted.
fn is_good(permit: &[u8], now: u64) -> bool {
    let until = std::str::from_utf8(permit).ok().and_then(|t| t.trim_end().parse::<u64>().ok());
    until.is_some_and(|until| now <= until)
}

/// Call `on_gone` once when logind removes the session or starts closing it
/// (spec 34 section 3: the compositor leaves when its session goes). Watches
/// /run/systemd/sessions with inotify, as sd_login_monitor does.
pub fn on_session_gone<D: 'static>(handle: &LoopHandle<'static, D>, id: String, on_gone: fn(&mut D, &str)) -> io::Result<()> {
    const DIR: &[u8] = b"/run/systemd/sessions\0";
    // SAFETY: plain libc calls; the path is NUL-terminated.
    let fd = unsafe {
        let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let fd = OwnedFd::from_raw_fd(fd);
        let mask = libc::IN_CREATE | libc::IN_DELETE | libc::IN_MOVED_TO | libc::IN_CLOSE_WRITE;
        if libc::inotify_add_watch(fd.as_raw_fd(), DIR.as_ptr().cast(), mask) < 0 {
            return Err(io::Error::last_os_error());
        }
        fd
    };
    if !session_alive(&id) {
        return Err(io::Error::other(format!("logind has no session {id}")));
    }
    handle
        .insert_source(Generic::new(fd, Interest::READ, Mode::Level), move |_, fd, state| {
            let mut buf = [0u8; 4096];
            // SAFETY: reading into a local buffer of its size; the events are not parsed.
            while unsafe { libc::read(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) } > 0 {}
            if session_alive(&id) {
                return Ok(PostAction::Continue);
            }
            on_gone(state, &id);
            Ok(PostAction::Remove)
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_permit_is_good_until_its_moment() {
        assert!(is_good(b"1000", 1000) && is_good(b"1000\n", 7));
        for bad in [&b"none"[..], b"", b"999", b"-1", b"1000 1000", b"\xff"] {
            assert!(!is_good(bad, 1000), "{bad:?}");
        }
    }

    /// Only a record that says so makes the session one that is behind.
    #[test]
    fn a_session_is_behind_only_if_its_record_says_so() {
        assert_eq!(in_front("UID=1000\nACTIVE=1\nSTATE=active\n"), Some(true));
        assert_eq!(in_front("UID=1000\nACTIVE=0\nSTATE=online\n"), Some(false));
        assert_eq!(in_front("UID=1000\nWAS_ACTIVE=0\n"), None);
    }
}
