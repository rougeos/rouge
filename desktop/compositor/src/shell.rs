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
//! line. Exit status 69 (`EX_UNAVAILABLE`) means "do not start me again"
//! (a kit app that asked for a shell surface where none can be had): it is
//! left stopped at once, with its last line of standard error in our log.
//! The compositor, the windows and the other shell processes go on at every
//! step. On the compositor's clean exit, shell processes get SIGTERM, then
//! SIGKILL after `GRACE`.
//!
//! While a shell process is away, the exclusive zones of its layer surfaces
//! are held (state.rs, `held_zones`), so that windows do not move out and
//! back in during a restart; they are released when a surface of the same
//! namespace comes back, or when the process is left stopped.

use std::{
    collections::VecDeque,
    io::Read,
    os::{
        fd::{AsFd, AsRawFd, FromRawFd, OwnedFd},
        unix::{net::UnixStream, process::CommandExt},
    },
    process::{Child, Command, Stdio},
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
/// The exit status that asks not to be started again (as ours for "the
/// seat cannot be taken").
const EXIT_DO_NOT_RESTART: i32 = 69;
/// The longest line of a shell process's standard error we keep.
const MAX_LINE: usize = 4096;

/// Whether a client is one of the shell's processes: the filter of every
/// privileged global.
pub fn is_shell(client: &Client) -> bool {
    client.get_data::<ClientState>().is_some_and(|d| d.shell.is_some())
}

pub enum Launch {
    Sh(String),
    Argv(Vec<String>),
}

impl Launch {
    fn describe(&self) -> String {
        match self {
            Launch::Sh(c) => c.clone(),
            Launch::Argv(a) => a.join(" "),
        }
    }
}

pub struct ShellProc {
    /// The name in the logs: the piece's (its file's), or the command line
    /// given with `--shell`.
    name: String,
    /// What to run.
    launch: Launch,
    child: Option<Child>,
    /// Which start this is: a source of an earlier start does nothing.
    generation: u64,
    /// The pidfd's source (the child ended) and the standard error's.
    watch: Option<RegistrationToken>,
    stderr_source: Option<RegistrationToken>,
    /// Our own handle on the child's standard error, to read the rest
    /// when it ends.
    stderr: Option<OwnedFd>,
    /// What came after the last newline, and the last whole line.
    partial: Vec<u8>,
    last_line: String,
    /// When it ended, within the last `WINDOW`.
    deaths: VecDeque<Instant>,
    /// Left stopped (it ended too often, or asked to be).
    pub stopped: bool,
}

impl ShellProc {
    /// A `--shell` command line, run by `/bin/sh -c 'exec ...'`.
    pub fn new(cmd: String) -> Self {
        Self::with(cmd.clone(), Launch::Sh(cmd))
    }

    /// A piece from a folder: a program and its arguments, run with no shell.
    pub fn piece(name: String, argv: Vec<String>) -> Self {
        Self::with(name, Launch::Argv(argv))
    }

    fn with(name: String, launch: Launch) -> Self {
        Self {
            name,
            launch,
            child: None,
            generation: 0,
            watch: None,
            stderr_source: None,
            stderr: None,
            partial: Vec::new(),
            last_line: String::new(),
            deaths: VecDeque::new(),
            stopped: false,
        }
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
        tracing::warn!("shell process `{}`: {e}", state.shell[i].name);
        // Counted as an end, so a command that cannot start is given up on.
        died(state, i, None);
    }
}

fn try_spawn(state: &mut Comp, i: usize) -> std::io::Result<()> {
    // Both ends are close-on-exec; the child's end is made inheritable in
    // the child only, after fork, so no other process we start gets it.
    let (ours, theirs) = UnixStream::pair()?;
    let fd = theirs.as_raw_fd();
    let mut cmd = match &state.shell[i].launch {
        Launch::Sh(c) => {
            let mut cmd = Command::new("/bin/sh");
            cmd.arg("-c").arg(format!("exec {c}"));
            cmd
        }
        Launch::Argv(a) => {
            let mut cmd = Command::new(&a[0]);
            cmd.args(&a[1..]);
            cmd
        }
    };
    cmd.env("WAYLAND_SOCKET", fd.to_string()).env("WAYLAND_DISPLAY", &state.socket_name);
    cmd.stderr(Stdio::piped());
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
    let mut child = cmd.spawn()?;
    drop(theirs);
    let pid = child.id();
    let generation = state.shell[i].generation + 1;
    state.shell[i].generation = generation;
    state
        .dh
        .insert_client(ours, Arc::new(ClientState { shell: Some(i), ..ClientState::default() }))
        .map_err(std::io::Error::other)?;

    // Its standard error goes to our log, a line at a time, and its last
    // line is kept for the log line that says why it stopped.
    let (err_source, err_fd) = match child.stderr.take() {
        Some(err) => {
            // SAFETY: fcntl on a descriptor we own.
            unsafe {
                let fl = libc::fcntl(err.as_raw_fd(), libc::F_GETFL);
                libc::fcntl(err.as_raw_fd(), libc::F_SETFL, fl | libc::O_NONBLOCK);
            }
            let ours = err.as_fd().try_clone_to_owned()?;
            let token = state
                .handle
                .insert_source(Generic::new(err, Interest::READ, Mode::Level), move |_, _, state| {
                    if state.shell[i].generation != generation {
                        return Ok(PostAction::Remove);
                    }
                    if read_stderr(state, i) {
                        state.shell[i].stderr = None;
                        state.shell[i].stderr_source = None;
                        return Ok(PostAction::Remove);
                    }
                    Ok(PostAction::Continue)
                })
                .ok();
            (token, Some(ours))
        }
        None => (None, None),
    };

    // SAFETY: pidfd_open takes a pid and flags and returns a new descriptor.
    let pidfd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0) };
    let watch = if pidfd >= 0 {
        // SAFETY: a descriptor we were just given and own.
        let pidfd = unsafe { OwnedFd::from_raw_fd(pidfd as i32) };
        state
            .handle
            .insert_source(Generic::new(pidfd, Interest::READ, Mode::Level), move |_, _, state| {
                if state.shell[i].generation == generation {
                    let status = state.shell[i].child.take().and_then(|mut c| c.wait().ok());
                    died(state, i, status);
                }
                Ok(PostAction::Remove)
            })
            .ok()
    } else {
        tracing::warn!("shell process `{}`: no pidfd ({}); it will not be restarted", state.shell[i].name, std::io::Error::last_os_error());
        None
    };
    tracing::info!("shell process `{}` started (pid {pid}): {}", state.shell[i].name, state.shell[i].launch.describe());
    let p = &mut state.shell[i];
    p.child = Some(child);
    p.watch = watch;
    p.stderr_source = err_source;
    p.stderr = err_fd;
    p.partial.clear();
    p.last_line.clear();
    Ok(())
}

/// Read what the child wrote to its standard error, logging whole lines.
/// True at its end (or an error).
fn read_stderr(state: &mut Comp, i: usize) -> bool {
    let p = &mut state.shell[i];
    let Some(fd) = p.stderr.as_ref() else { return true };
    let mut file = std::fs::File::from(match fd.try_clone() {
        Ok(f) => f,
        Err(_) => return true,
    });
    let mut buf = [0u8; 4096];
    loop {
        match file.read(&mut buf) {
            Ok(0) => return true,
            Ok(n) => {
                p.partial.extend_from_slice(&buf[..n]);
                while let Some(nl) = p.partial.iter().position(|b| *b == b'\n') {
                    let line: Vec<u8> = p.partial.drain(..=nl).collect();
                    let line = String::from_utf8_lossy(&line[..line.len() - 1]).into_owned();
                    tracing::info!("shell process `{}`: {line}", p.name);
                    p.last_line = line;
                }
                if p.partial.len() > MAX_LINE {
                    p.last_line = String::from_utf8_lossy(&p.partial).into_owned();
                    p.partial.clear();
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return false,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return true,
        }
    }
}

/// The child ended (or could not start): start it again, unless it asked
/// not to be or has ended too often.
fn died(state: &mut Comp, i: usize, status: Option<std::process::ExitStatus>) {
    // The rest of its standard error first: its last line says why.
    read_stderr(state, i);
    if !state.shell[i].partial.is_empty() {
        let p = &mut state.shell[i];
        p.last_line = String::from_utf8_lossy(&p.partial).into_owned();
        p.partial.clear();
    }
    let p = &mut state.shell[i];
    p.watch = None; // the pidfd's source removes itself
    if let Some(t) = p.stderr_source.take() {
        state.handle.remove(t);
    }
    let p = &mut state.shell[i];
    p.stderr = None;
    let how = status.map_or("did not start".into(), |s| s.to_string());
    if status.and_then(|s| s.code()) == Some(EXIT_DO_NOT_RESTART) {
        p.stopped = true;
        tracing::warn!("shell process `{}` ended ({how}), asking not to be started again: {}", p.name, p.last_line);
        state.release_held_zones(i);
        return;
    }
    let now = Instant::now();
    p.deaths.push_back(now);
    while p.deaths.front().is_some_and(|t| now.duration_since(*t) > WINDOW) {
        p.deaths.pop_front();
    }
    if p.deaths.len() > RESTARTS {
        p.stopped = true;
        tracing::warn!(
            "shell process `{}` ended ({how}) {} times in {} s: left stopped (last line: {})",
            p.name,
            p.deaths.len(),
            WINDOW.as_secs(),
            p.last_line
        );
        state.release_held_zones(i);
        return;
    }
    tracing::info!("shell process `{}` ended ({how}); starting it again", p.name);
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
        if let Some(t) = p.stderr_source.take() {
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
