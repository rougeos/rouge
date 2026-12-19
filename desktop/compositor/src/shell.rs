//! The shell's processes: the desktop's own pieces (background, menu bar,
//! dock, overlays), each a separate process that the compositor starts
//! itself (`--shell <command line>`, repeatable).
//!
//! A shell process is told apart from an ordinary app by how it connects,
//! not by who it says it is: the compositor makes a socket pair, keeps one
//! end as the client's connection, marked as the shell's in its client data,
//! and hands the other to the child as `WAYLAND_SOCKET`. There is no path
//! another process could open, and no pid, executable or name is checked.
//! Privileged globals (layer-shell today) are offered on those connections
//! only, through `is_shell`.
//!
//! A shell process that exits or is killed is started again, at most
//! `RESTARTS` times in `WINDOW`; after that it is left stopped, with one log
//! line. The compositor, the windows and the other shell processes go on at
//! every step. On the compositor's clean exit, shell processes get SIGTERM,
//! then SIGKILL after `GRACE`.

use std::{
    collections::VecDeque,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{net::UnixStream, process::CommandExt},
    },
    process::{Child, Command},
    sync::Arc,
    time::{Duration, Instant},
};

use smithay::reexports::{
    calloop::{
        Interest, Mode, PostAction, RegistrationToken,
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    wayland_server::Client,
};

use crate::state::{ClientState, Comp};

const RESTARTS: usize = 3;
const WINDOW: Duration = Duration::from_secs(60);
const RESTART_DELAY: Duration = Duration::from_millis(100);
const GRACE: Duration = Duration::from_millis(1500);

/// Whether a client is one of the shell's processes: the filter of every
/// privileged global.
pub fn is_shell(client: &Client) -> bool {
    client.get_data::<ClientState>().is_some_and(|d| d.shell)
}

pub struct ShellProc {
    /// The command line, run by `/bin/sh -c 'exec ...'`.
    cmd: String,
    child: Option<Child>,
    /// The pidfd's source, which tells us the child ended.
    watch: Option<RegistrationToken>,
    /// When it ended, within the last `WINDOW`.
    deaths: VecDeque<Instant>,
    /// Given up on (it died more than `RESTARTS` times in `WINDOW`).
    stopped: bool,
}

impl ShellProc {
    pub fn new(cmd: String) -> Self {
        Self { cmd, child: None, watch: None, deaths: VecDeque::new(), stopped: false }
    }
}

/// Start every shell process.
pub fn start_all(state: &mut Comp) {
    for i in 0..state.shell.len() {
        spawn(state, i);
    }
}

fn spawn(state: &mut Comp, i: usize) {
    if let Err(e) = try_spawn(state, i) {
        tracing::warn!("shell process `{}`: {e}", state.shell[i].cmd);
        // Counted as a death, so a command that cannot start is given up on.
        died(state, i);
    }
}

fn try_spawn(state: &mut Comp, i: usize) -> std::io::Result<()> {
    // Both ends are close-on-exec; the child's end is made inheritable in
    // the child only, after fork, so no other process we start gets it.
    let (ours, theirs) = UnixStream::pair()?;
    let fd = theirs.as_raw_fd();
    let mut cmd = Command::new("/bin/sh");
    cmd.arg("-c").arg(format!("exec {}", state.shell[i].cmd));
    cmd.env("WAYLAND_SOCKET", fd.to_string()).env("WAYLAND_DISPLAY", &state.socket_name);
    crate::session::unblock_signals_in_child(&mut cmd);
    // SAFETY: only async-signal-safe calls between fork and exec.
    unsafe {
        cmd.pre_exec(move || {
            let flags = libc::fcntl(fd, libc::F_GETFD);
            if flags < 0 || libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            // The shell process ends with us, should we die without our
            // clean exit (its connection would close too).
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    let child = cmd.spawn()?;
    drop(theirs);
    let pid = child.id();
    state
        .dh
        .insert_client(ours, Arc::new(ClientState { shell: true, ..ClientState::default() }))
        .map_err(std::io::Error::other)?;
    // SAFETY: pidfd_open takes a pid and flags and returns a new descriptor.
    let pidfd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0) };
    let watch = if pidfd >= 0 {
        // SAFETY: a descriptor we were just given and own.
        let pidfd = unsafe { OwnedFd::from_raw_fd(pidfd as i32) };
        state
            .handle
            .insert_source(Generic::new(pidfd, Interest::READ, Mode::Level), move |_, _, state| {
                died(state, i);
                Ok(PostAction::Remove)
            })
            .ok()
    } else {
        tracing::warn!("shell process `{}`: no pidfd ({}); it will not be restarted", state.shell[i].cmd, std::io::Error::last_os_error());
        None
    };
    tracing::info!("shell process `{}` started (pid {pid})", state.shell[i].cmd);
    let p = &mut state.shell[i];
    p.child = Some(child);
    p.watch = watch;
    Ok(())
}

/// The child ended (or could not start): reap it, then start it again
/// unless it has died too often.
fn died(state: &mut Comp, i: usize) {
    let p = &mut state.shell[i];
    p.watch = None; // the source removes itself
    let status = p.child.take().and_then(|mut c| c.wait().ok());
    let now = Instant::now();
    p.deaths.push_back(now);
    while p.deaths.front().is_some_and(|t| now.duration_since(*t) > WINDOW) {
        p.deaths.pop_front();
    }
    if p.deaths.len() > RESTARTS {
        p.stopped = true;
        tracing::warn!(
            "shell process `{}` ended ({}) {} times in {} s: left stopped",
            p.cmd,
            status.map_or("did not start".into(), |s| s.to_string()),
            p.deaths.len(),
            WINDOW.as_secs()
        );
        return;
    }
    tracing::info!("shell process `{}` ended ({}); starting it again", p.cmd, status.map_or("did not start".into(), |s| s.to_string()));
    let _ = state.handle.insert_source(Timer::from_duration(RESTART_DELAY), move |_, _, state| {
        if !state.shell[i].stopped && state.shell[i].child.is_none() {
            spawn(state, i);
        }
        TimeoutAction::Drop
    });
}

/// On the compositor's clean exit: SIGTERM to each shell process, then
/// SIGKILL to those still there after `GRACE`.
pub fn stop_all(state: &mut Comp) {
    let mut children: Vec<Child> = Vec::new();
    for p in state.shell.iter_mut() {
        p.stopped = true;
        if let Some(t) = p.watch.take() {
            state.handle.remove(t);
        }
        if let Some(c) = p.child.take() {
            // SAFETY: a signal to a child we have not reaped (its pid is ours).
            unsafe { libc::kill(c.id() as libc::pid_t, libc::SIGTERM) };
            children.push(c);
        }
    }
    let until = Instant::now() + GRACE;
    while !children.is_empty() {
        children.retain_mut(|c| !matches!(c.try_wait(), Ok(Some(_)) | Err(_)));
        if Instant::now() >= until {
            for c in children.iter_mut() {
                tracing::warn!("shell process {} did not leave on SIGTERM: killed", c.id());
                let _ = c.kill();
                let _ = c.wait();
            }
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
