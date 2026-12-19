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
pub fn take_notify_socket() -> Option<String> {
    let v = std::env::var("NOTIFY_SOCKET").ok().filter(|s| !s.is_empty());
    // SAFETY: called at the start of main, before any other thread exists.
    unsafe { std::env::remove_var("NOTIFY_SOCKET") };
    v
}

/// `systemctl --user set-environment WAYLAND_DISPLAY=...`: the contract's
/// first way, so that every unit and app the manager starts finds us.
pub fn export_wayland_display(socket: &str) -> Result<(), String> {
    let mut cmd = Command::new("systemctl");
    cmd.args(["--user", "set-environment", &format!("WAYLAND_DISPLAY={socket}")]);
    unblock_signals_in_child(&mut cmd);
    let st = cmd
        .status()
        .map_err(|e| format!("systemctl: {e}"))?;
    if st.success() { Ok(()) } else { Err(format!("systemctl --user set-environment: {st}")) }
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

/// SIGTERM and SIGINT, blocked and read from a signalfd in the loop.
pub fn quit_on_signals<D: 'static>(handle: &LoopHandle<'static, D>, on_signal: fn(&mut D, i32)) -> io::Result<()> {
    // SAFETY: plain libc calls on a local signal set, at start-up.
    let fd = unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        if libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut()) != 0 {
            return Err(io::Error::last_os_error());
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
