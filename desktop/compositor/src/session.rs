//! The session's side (spec 34 section 3): put `WAYLAND_DISPLAY` into the
//! user manager's environment, then report ready over `NOTIFY_SOCKET`, where
//! nothing is waited for (`Manager`); and SIGTERM and SIGINT as an event source,
//! so that the compositor leaves through its own loop (seat released, clients
//! closed).

use std::{
    io,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        linux::net::SocketAddrExt,
        unix::net::{SocketAddr, UnixDatagram},
    },
    process::Command,
    time::Duration,
};

use smithay::reexports::calloop::{
    Interest, LoopHandle, Mode, PostAction, RegistrationToken,
    generic::Generic,
    timer::{TimeoutAction, Timer},
};

use crate::state::Comp;

/// When a word is told again that the service manager did not take, if no other comes.
const AGAIN: Duration = Duration::from_millis(100);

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

/// The service manager, and what it is still to be told of our unit (sd_notify). It is never
/// waited for: a word that it does not take, as its socket is full, is told again with the
/// next one, or `AGAIN` later. Of each name only the last word counts, so what is left is
/// never more than a line for each.
#[derive(Default)]
pub struct Manager {
    /// None: there is none.
    socket: Option<String>,
    left: Vec<(&'static str, String)>,
    again: Option<RegistrationToken>,
}

impl Manager {
    pub fn new(socket: Option<String>) -> Self {
        Manager { socket, ..Default::default() }
    }

    fn adds(&mut self, words: &[(&'static str, &str)]) {
        for (name, word) in words {
            self.left.retain(|(n, _)| n != name);
            self.left.push((name, word.to_string()));
        }
    }

    fn lines(&self) -> String {
        self.left.iter().map(|(name, word)| format!("{name}={word}")).collect::<Vec<_>>().join("\n")
    }
}

impl Comp {
    /// Our unit says this. Whether the service manager has taken it, or there is none.
    pub fn unit_says(&mut self, words: &[(&'static str, &str)]) -> bool {
        let is_late = !self.manager.left.is_empty();
        self.manager.adds(words);
        self.manager_told(is_late)
    }

    /// What is left is told. `is_late`: some of it was not taken before.
    fn manager_told(&mut self, is_late: bool) -> bool {
        if let Some(timer) = self.manager.again.take() {
            self.handle.remove(timer);
        }
        let words = self.manager.lines();
        let Some(told) = self.manager.socket.as_deref().map(|socket| notify(socket, &words)) else {
            self.manager.left.clear();
            return true;
        };
        match told {
            Ok(()) => {
                self.manager.left.clear();
                if is_late {
                    tracing::info!("the service manager has taken it now: {words:?}");
                }
                return true;
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                if !is_late {
                    tracing::warn!("the service manager does not take {words:?}, its socket is full: it is told again until it does");
                }
                let timer = self.handle.insert_source(Timer::from_duration(AGAIN), |_, _, state| {
                    state.manager.again = None;
                    state.manager_told(true);
                    TimeoutAction::Drop
                });
                // (Without a timer the next word takes it along.)
                self.manager.again = timer.map_err(|e| tracing::warn!("no timer for it: {e}")).ok();
            }
            // Nobody would learn that we are ready, and our unit would be ended for it.
            Err(e) if self.manager.left.iter().any(|(name, _)| *name == "READY") => {
                self.failure = Some(format!("sd_notify: {e}"));
                self.loop_signal.stop();
            }
            Err(e) => tracing::warn!("our unit is not told {words:?}: {e}"),
        }
        false
    }
}

/// One sd_notify datagram. `WouldBlock`: the socket is full.
fn notify(socket: &str, msg: &str) -> io::Result<()> {
    let sock = UnixDatagram::unbound()?;
    sock.set_nonblocking(true)?;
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

/// The least speed asked for the thread that draws at rest, in 1024ths of the fastest core's: meant to
/// be more than a slow core gives, on a processor with both kinds (T1513).
pub const SPEED_MIN: u32 = 512;
/// The least speed asked for it while pictures follow each other: the whole (T1591, speed.rs).
pub const SPEED_FULL: u32 = 1024;

/// The kernel's `struct sched_attr` since 5.3, with the two fields that libc's lacks.
#[repr(C)]
struct SchedAttr {
    base: libc::sched_attr,
    util_min: u32,
    util_max: u32,
}

/// The time slice asked for the thread that draws, in nanoseconds (the kernel takes 0.1 to 100 ms).
const SLICE_NS: u64 = 300_000;

/// Asks the kernel for a short time slice for the calling thread, the one that draws. With every
/// processor busy, a thread that wakes waits for the kernel's next tick, unless its slice is shorter
/// than that of the one that runs and the kernel lets it cut in at once (`preempt=full`, which is the
/// image's to say). Its share of the processor stays what it was, in shorter turns. A kernel before
/// 6.12 takes the call and has no slice to set. No thread or program started from here inherits it.
pub fn ask_for_short_turns() -> io::Result<()> {
    let size = std::mem::size_of::<SchedAttr>() as u32;
    // SAFETY: numbers only, and zero is a value of each.
    let mut attr: SchedAttr = unsafe { std::mem::zeroed() };
    // SAFETY: the kernel writes `size` bytes of `attr` at most, about the calling thread (0).
    if unsafe { libc::syscall(libc::SYS_sched_getattr, 0, &mut attr, size, 0) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // The thread's policy and nice value go back as they were read. SCHED_FLAG_KEEP_PARAMS would keep
    // them too, and the slice with them.
    attr.base.size = size;
    attr.base.sched_flags = libc::SCHED_FLAG_RESET_ON_FORK as u64;
    attr.base.sched_runtime = SLICE_NS;
    // SAFETY: the kernel reads `size` bytes of `attr`, for the calling thread (0).
    match unsafe { libc::syscall(libc::SYS_sched_setattr, 0, &attr, 0) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

/// Asks the kernel to run the calling thread, the one that draws, at `least` or faster. It rests
/// until something moves and then has to be quick at once; by its past the kernel takes it for a
/// thread with little to do, and runs it on a slow core at a low speed. It counts only while the
/// thread runs, so rest costs nothing. No thread or program started from here inherits it.
pub fn ask_for_speed(least: u32) -> io::Result<()> {
    let size = std::mem::size_of::<SchedAttr>() as u32;
    // Reset on fork is read only with a policy named: ours is the ordinary one, its nice value kept.
    let flags = libc::SCHED_FLAG_RESET_ON_FORK | libc::SCHED_FLAG_KEEP_PARAMS | libc::SCHED_FLAG_UTIL_CLAMP_MIN;
    let attr = SchedAttr {
        base: libc::sched_attr {
            size,
            sched_policy: libc::SCHED_OTHER as u32,
            sched_flags: flags as u64,
            sched_nice: 0,
            sched_priority: 0,
            sched_runtime: 0,
            sched_deadline: 0,
            sched_period: 0,
        },
        util_min: least,
        util_max: 0,
    };
    // SAFETY: the kernel reads `size` bytes of `attr`, for the calling thread (0).
    match unsafe { libc::syscall(libc::SYS_sched_setattr, 0, &attr, 0) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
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
    fn of_each_name_the_service_manager_is_told_the_last_word() {
        let mut m = Manager::default();
        m.adds(&[("READY", "1"), ("STATUS", "listening")]);
        m.adds(&[("WATCHDOG", "1"), ("WATCHDOG_USEC", "300")]);
        m.adds(&[("WATCHDOG", "1")]);
        m.adds(&[("WATCHDOG_USEC", "0")]);
        assert_eq!(m.lines(), "READY=1\nSTATUS=listening\nWATCHDOG=1\nWATCHDOG_USEC=0");
    }

    /// Only a record that says so makes the session one that is behind.
    #[test]
    fn a_session_is_behind_only_if_its_record_says_so() {
        assert_eq!(in_front("UID=1000\nACTIVE=1\nSTATE=active\n"), Some(true));
        assert_eq!(in_front("UID=1000\nACTIVE=0\nSTATE=online\n"), Some(false));
        assert_eq!(in_front("UID=1000\nWAS_ACTIVE=0\n"), None);
    }
}
