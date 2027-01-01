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
//! A piece whose file asks for it (`feed = yes`) is also handed the
//! focused window's feed the same way, as `ROUGE_SHELL_FEED` (feed.rs); a
//! `--shell` command never is. The piece that draws the locked screen
//! (`lock = yes`) has a line of its own instead, `ROUGE_SHELL_LOCK`, and is
//! offered fewer globals (lock_program.rs, globals.rs). Personal setup's
//! (`personal_setup = yes`) has `ROUGE_SHELL_SETUP`, which it only reads (personal_setup.rs).
//!
//! A shell process that exits, is killed or cannot be started is started
//! again, always: after `FIRST_WAIT`, then after twice as long at each end
//! in a row, `LONGEST_WAIT` at most, and from the start again once it has run
//! for `STEADY` (T809). One log line at each end says why, with its last line
//! of standard error, and how long the wait is. Exit status 69
//! (`EX_UNAVAILABLE`) means "do not start me again" (a kit app that asked
//! for a shell surface where none can be had): it is left stopped at once.
//! The compositor, the windows and the other shell processes go on at every
//! step. On the compositor's clean exit, shell processes get SIGTERM, then
//! SIGKILL after `GRACE`. One that writes its core is not killed (`dumping`).
//!
//! While a shell process is away, the exclusive zones of its layer surfaces
//! are held (state.rs, `held_zones`), so that windows do not move out and
//! back in during a restart; they are released when a surface of the same
//! namespace comes back, or when the process is left stopped.

use std::{
    io::Read,
    os::{
        fd::{AsFd, AsRawFd, FromRawFd, OwnedFd},
        unix::{net::UnixStream, process::CommandExt},
    },
    process::{Child, Command, ExitStatus, Stdio},
    sync::Arc,
    time::{Duration, Instant},
};

use smithay::reexports::{
    calloop::{
        Dispatcher, Interest, Mode, PostAction, RegistrationToken,
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    wayland_server::{Client, Display, Resource, backend::ClientId, protocol::wl_surface::WlSurface},
};

use smithay::{
    desktop::{Window, layer_map_for_output},
    wayland::{compositor::SurfaceData, shell::wlr_layer::ExclusiveZone},
};

use crate::{
    backend::Backend,
    dumping,
    screens::ScreenId,
    state::{ClientState, Comp},
};

/// How long after its first end a shell process is started again: a menu bar
/// killed once is back in under a second.
const FIRST_WAIT: Duration = Duration::from_millis(100);
/// The longest it waits, as an app's unit does (T693).
const LONGEST_WAIT: Duration = Duration::from_secs(30);
/// A process that ran this long was well: its next end counts as a first.
const STEADY: Duration = Duration::from_secs(60);
const GRACE: Duration = Duration::from_millis(1500);
/// How often one that was set aside is looked at (`set_aside`).
const LOOK: Duration = Duration::from_millis(200);
/// The exit status that asks not to be started again (as ours for "the
/// seat cannot be taken").
const EXIT_DO_NOT_RESTART: i32 = 69;
/// The longest line of a shell process's standard error we keep.
const MAX_LINE: usize = 4096;
/// How much of it is read in a turn of the loop: one that writes without end holds nothing up.
const PART: usize = 4096;
/// The parts read when it has ended: what a pipe holds, though a child of it may go on writing.
const LAST_PARTS: usize = 16;
/// The lines of it that go to our log in a second; the others are counted there in one line. (A piece
/// of ours whose menus say all they do writes some 230.)
const LINES_A_SECOND: u32 = 1000;
/// What a piece from a folder is given of the compositor's environment
/// (with every `LC_*`), besides `PATH=/usr/bin` and the two Wayland
/// variables. Nothing else: a variable planted in the session's
/// environment (`NODE_OPTIONS`, `LD_PRELOAD`, `PATH`) must not run code in
/// a process with the shell's rights. The user's four base folders are
/// passed: on our image they are not at the defaults (the home is
/// read-only), and they only name folders the process could write anyway.
/// The list grows on request.
const PASSED: [&str; 17] = [
    "HOME",
    "USER",
    "LOGNAME",
    "XDG_RUNTIME_DIR",
    "XDG_SESSION_ID",
    "XDG_SEAT",
    // Tells our framework that the logo key is Command (kit/docs/commands.md).
    "XDG_CURRENT_DESKTOP",
    "XDG_CONFIG_HOME",
    "XDG_CACHE_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "LANG",
    "LANGUAGE",
    // All the languages the person reads, for the shapes of Han characters (os spec 26, section 6).
    "PANGO_LANGUAGE",
    // The language our framework takes before the session's
    // (kit/packages/intl): matched against the app's own files, never a path.
    "KIT_LANG",
    "TZ",
    "DBUS_SESSION_BUS_ADDRESS",
];

/// A test-only fault (headless, `ROUGE_COMPOSITOR_TEST_INPUT=1` and
/// `ROUGE_COMPOSITOR_TEST_FAULT`): `watch`, `timer` or `stderr` makes that
/// step fail, so the checks can see what happens then.
fn fault(state: &Comp, what: &str) -> bool {
    state.test_fault.as_deref() == Some(what)
}

/// The descriptor, moved above 0 to 2 if it is one of them (the compositor
/// started with one of them closed): the child's standard streams are put
/// there before exec.
pub fn above_stdio(fd: OwnedFd) -> std::io::Result<OwnedFd> {
    if fd.as_raw_fd() > 2 {
        return Ok(fd);
    }
    // SAFETY: duplicating a descriptor we own; the new one is ours.
    let new = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 3) };
    if new < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: a descriptor we were just given.
    Ok(unsafe { OwnedFd::from_raw_fd(new) })
}

/// Kill a child that started and wait for it: never one nobody watches.
fn abandon(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Whether a client is one of the shell's processes: the filter of every
/// privileged global.
pub fn is_shell(client: &Client) -> bool {
    client.get_data::<ClientState>().is_some_and(|d| d.shell.is_some())
}

/// Whether a client is the piece of personal setup (personal_setup.rs).
pub fn draws_personal_setup(client: &Client) -> bool {
    client.get_data::<ClientState>().is_some_and(|d| d.draws_personal_setup)
}

/// Whether a client is the piece that draws the locked screen (lock_program.rs).
pub fn draws_lock(client: &Client) -> bool {
    client.get_data::<ClientState>().is_some_and(|d| d.draws_lock)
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
    /// The connection that its last start was given.
    pub client: Option<ClientId>,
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
    /// The lines that came in the second that began then.
    lines: u32,
    lines_since: Option<Instant>,
    /// When it was started; none while it does not run.
    started: Option<Instant>,
    /// Its ends in a row, a start that failed included, with no run of
    /// `STEADY` between.
    ends: u32,
    /// Left stopped (it asked to be, or its restart could not be scheduled).
    pub stopped: bool,
    /// It is handed the focused window's feed (`feed = yes` in its piece
    /// file; a `--shell` command never is): feed.rs.
    pub feed: bool,
    /// It is told of the system keys the compositor keeps and of Caps
    /// Lock, on its feed (`keys = system` in its piece file, which needs
    /// `feed = yes`; a `--shell` command never is): feed.rs, T555.
    pub keys: bool,
    /// It is told on its feed which apps keep the screen on, and may stop one
    /// (`awake = yes` in its piece file, which needs `feed = yes`; a `--shell`
    /// command never is): awake.rs, T868.
    pub awake: bool,
    /// It is told on its feed how each app is (`apps = yes` in its piece file,
    /// which needs `feed = yes`; a `--shell` command never is): apps.rs, T662.
    pub apps: bool,
    pub restores: bool,
    /// It is told on its feed where the front window's menus are (`app_menus = yes` in
    /// its piece file, which needs `feed = yes`; a `--shell` command never is):
    /// app_menus.rs, T741.
    pub app_menus: bool,
    /// It may ask on its feed for the screen to be locked (`may_lock = yes` in
    /// its piece file, which needs `feed = yes`; a `--shell` command never may):
    /// feed.rs, T1516.
    pub may_lock: bool,
    /// It keeps space from windows (`reserves = yes` in its piece file,
    /// `--shell-reserving`): READY=1 waits until one of its layer surfaces
    /// holds a non-zero exclusive zone in the layout, not for its first
    /// commit, which carries no zone yet (T351).
    pub reserves: bool,
    /// The namespaces of those that do, where its piece file names them
    /// (`zones`): READY=1 waits for the zone of each (T780).
    pub zones: Vec<String>,
    /// It makes a surface, so READY=1 waits for it (all but a piece whose
    /// file says `shows = no`, T1505, or the locked screen's, which the cover
    /// stands in for).
    pub shows: bool,
    /// The namespace of the layer surface of its that is the launcher's
    /// (`launcher` in its piece file, which needs `feed = yes`; a `--shell`
    /// command never has one): launcher.rs, T972.
    pub launcher: Option<String>,
    /// The namespace of the one that shows the apps while one is chosen (switcher_row.rs).
    pub switcher: Option<String>,
    /// The namespace of the one that shows the words of a typing method (word_list.rs).
    pub words: Option<String>,
    /// The namespace of the one that shows the person's windows (dock.rs).
    pub dock: Option<String>,
    /// The namespace of the layer surface of its that lies beside the desktop's
    /// area (`area` in its piece file, by the same rules): edge.rs, T1731.
    pub area: Option<String>,
    /// The namespace of the layer surface of its that shows the system's
    /// questions (questions.rs).
    pub questions: Option<String>,
    /// The namespace of the one that shows notifications as they come (waiting_key.rs).
    pub banners: Option<String>,
    /// The namespace of the layer surface of its that asks about the paused apps (paused.rs).
    pub memory: Option<String>,
    /// The namespace of the layer surface of its that has the system menu
    /// (`menu` in its piece file): menu_key.rs, T2200.
    pub menu: Option<String>,
    /// It may order an end's closing on its feed (`ends = yes`): closing.rs.
    pub may_end: bool,
    /// It draws the locked screen (`lock = yes` in its piece file, which one
    /// piece has): lock_program.rs, T2218.
    pub lock: bool,
    /// It is personal setup's (`personal_setup = yes`, which one piece has): personal_setup.rs, T2946.
    pub personal_setup: bool,
    /// When a layer surface of its had its first picture, since it started.
    pub drew: Option<Instant>,
}

impl ShellProc {
    /// A `--shell` (or `--shell-reserving`) command line, run by
    /// `/bin/sh -c 'exec ...'`.
    pub fn new(cmd: String, reserves: bool) -> Self {
        Self::with(cmd.clone(), Launch::Sh(cmd), reserves, false, false, false)
    }

    /// A piece from a folder: a program and its arguments, run with no shell.
    pub fn piece(name: String, d: crate::pieces::Decl) -> Self {
        Self { zones: d.zones, launcher: d.launcher, switcher: d.switcher, words: d.words, dock: d.dock, area: d.area, questions: d.questions, banners: d.banners, memory: d.memory, menu: d.menu, may_end: d.ends, apps: d.apps, restores: d.restores, app_menus: d.app_menus, may_lock: d.may_lock, lock: d.lock, personal_setup: d.personal_setup, shows: d.shows && !d.lock, ..Self::with(name, Launch::Argv(d.argv), d.reserves, d.feed, d.keys, d.awake) }
    }

    /// For how long it has run; none while it does not.
    pub fn ran(&self) -> Option<Duration> {
        self.started.map(|t| t.elapsed())
    }

    /// Its process runs now (not between two starts, not stopped).
    pub fn is_running(&self) -> bool {
        self.child.is_some()
    }

    /// Which start this is.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Its name in the logs.
    pub fn name(&self) -> &str {
        &self.name
    }

    fn with(name: String, launch: Launch, reserves: bool, feed: bool, keys: bool, awake: bool) -> Self {
        Self {
            name,
            launch,
            reserves,
            zones: Vec::new(),
            shows: true,
            feed,
            keys,
            awake,
            apps: false,
            restores: false,
            app_menus: false,
            may_lock: false,
            child: None,
            client: None,
            generation: 0,
            watch: None,
            stderr_source: None,
            stderr: None,
            partial: Vec::new(),
            last_line: String::new(),
            lines: 0,
            lines_since: None,
            started: None,
            ends: 0,
            stopped: false,
            launcher: None,
            switcher: None,
            words: None,
            dock: None,
            area: None,
            questions: None,
            banners: None,
            memory: None,
            menu: None,
            may_end: false,
            lock: false,
            personal_setup: false,
            drew: None,
        }
    }
}

/// Start every shell process.
pub fn start_all(state: &mut Comp) {
    for i in 0..state.shell.len() {
        // (Personal setup's, where it is not due: personal_setup.rs.)
        if !state.shell[i].stopped {
            spawn(state, i);
        }
    }
}

fn spawn(state: &mut Comp, i: usize) {
    if let Err(e) = try_spawn(state, i) {
        // Counted as an end, so a command that cannot start is tried more
        // and more slowly.
        died(state, i, Err(e));
    }
}

fn try_spawn(state: &mut Comp, i: usize) -> std::io::Result<()> {
    // Both ends are close-on-exec; the child's end is made inheritable in
    // the child only, after fork, so no other process we start gets it.
    let (ours, theirs) = UnixStream::pair()?;
    let theirs = above_stdio(OwnedFd::from(theirs))?;
    let fd = theirs.as_raw_fd();
    // The focused window's feed (feed.rs), the same way: for a piece whose
    // file asks for it only (never a `--shell` command, `feed` is false).
    let feed = match state.shell[i].feed {
        true => {
            let p = &state.shell[i];
            let (ours, theirs) = crate::feed::pair(p.keys || p.awake || p.apps || p.restores || p.app_menus || p.may_lock || p.may_end || p.launcher.is_some() || p.switcher.is_some() || p.words.is_some() || p.dock.is_some() || p.area.is_some() || p.questions.is_some() || p.memory.is_some())?;
            Some((ours, above_stdio(theirs)?))
        }
        false => None,
    };
    // The locked screen's line, the same way (lock_program.rs).
    let lock = match state.shell[i].lock {
        true => {
            let (ours, theirs) = crate::feed::pair(true)?;
            Some((ours, above_stdio(theirs)?))
        }
        false => None,
    };
    // Personal setup's, which its program only reads (personal_setup.rs).
    let setup = match state.shell[i].personal_setup {
        true => {
            let (ours, theirs) = crate::feed::pair(false)?;
            Some((ours, above_stdio(theirs)?))
        }
        false => None,
    };
    let feed_fd = feed.as_ref().map(|(_, t)| t.as_raw_fd());
    let setup_fd = setup.as_ref().map(|(_, t)| t.as_raw_fd());
    let lock_fd = lock.as_ref().map(|(_, t)| t.as_raw_fd());
    // A failed start never reports the previous run's line.
    state.shell[i].partial.clear();
    state.shell[i].last_line.clear();
    let mut cmd = match &state.shell[i].launch {
        Launch::Sh(c) => {
            let mut cmd = Command::new("/bin/sh");
            cmd.arg("-c").arg(format!("exec {c}"));
            cmd
        }
        Launch::Argv(a) => {
            let mut cmd = Command::new(&a[0]);
            cmd.args(&a[1..]);
            cmd.env_clear();
            for (k, v) in std::env::vars_os() {
                if k.to_str().is_some_and(|k| PASSED.contains(&k) || k.starts_with("LC_")) {
                    cmd.env(k, v);
                }
            }
            cmd.env("PATH", "/usr/bin");
            cmd
        }
    };
    cmd.stdin(Stdio::null());
    cmd.env("WAYLAND_SOCKET", fd.to_string()).env("WAYLAND_DISPLAY", &state.socket_name);
    match feed_fd {
        Some(f) => cmd.env(crate::feed::ENV, f.to_string()),
        None => cmd.env_remove(crate::feed::ENV),
    };
    match lock_fd {
        Some(f) => cmd.env(crate::lock_program::ENV, f.to_string()),
        None => cmd.env_remove(crate::lock_program::ENV),
    };
    match setup_fd {
        Some(f) => cmd.env(crate::personal_setup::ENV, f.to_string()),
        None => cmd.env_remove(crate::personal_setup::ENV),
    };
    cmd.stderr(Stdio::piped());
    crate::session::unblock_signals_in_child(&mut cmd);
    crate::clients::limit_in_child(&mut cmd);
    // SAFETY: only async-signal-safe calls between fork and exec.
    unsafe {
        cmd.pre_exec(move || {
            for fd in std::iter::once(fd).chain(feed_fd).chain(lock_fd).chain(setup_fd) {
                let flags = libc::fcntl(fd, libc::F_GETFD);
                if flags < 0 || libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            // The shell process ends with us, should we die without our
            // clean exit (its connection would close too).
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    let mut child = cmd.spawn()?;
    drop(theirs);
    let feed_ours = feed.map(|(ours, _theirs)| ours);
    let lock_ours = lock.map(|(ours, _theirs)| ours);
    let setup_ours = setup.map(|(ours, _theirs)| ours);
    let pid = child.id();
    let generation = state.shell[i].generation + 1;
    state.shell[i].generation = generation;

    // Its end is watched first: a child nobody watches is never left
    // running. If the watch cannot be set up, it is killed, reaped, and the
    // start counts as failed.
    // SAFETY: pidfd_open takes a pid and flags and returns a new descriptor.
    let pidfd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0) };
    // SAFETY: a descriptor we were just given and own (closed on any way out).
    let pidfd = (pidfd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(pidfd as i32) });
    let watch = match pidfd {
        None => Err(std::io::Error::last_os_error()),
        // (The descriptor is dropped, closed, with the arm.)
        Some(_) if fault(state, "watch") => Err(std::io::Error::other("test fault")),
        Some(pidfd) => state
            .handle
            .insert_source(Generic::new(pidfd, Interest::READ, Mode::Level), move |_, _, state| {
                if state.shell[i].generation == generation
                    && let Some(mut c) = state.shell[i].child.take()
                {
                    let end = c.wait();
                    died(state, i, end.map(Some));
                }
                Ok(PostAction::Remove)
            })
            .map_err(|e| std::io::Error::other(e.to_string())),
    };
    let watch = match watch {
        Ok(t) => t,
        Err(e) => {
            abandon(child);
            return Err(std::io::Error::other(format!("could not watch the process ({e}): killed")));
        }
    };
    let socket = Some(std::os::fd::AsRawFd::as_raw_fd(&ours));
    match state.dh.insert_client(ours, Arc::new(ClientState { socket, shell: Some(i), shell_run: generation, draws_lock: state.shell[i].lock, draws_personal_setup: state.shell[i].personal_setup, takes_text: state.typing.is_offered_to_pieces(), ..ClientState::default() })) {
        Ok(client) => state.shell[i].client = Some(client.id()),
        Err(e) => {
            state.handle.remove(watch);
            abandon(child);
            return Err(std::io::Error::other(format!("could not make its connection ({e}): killed")));
        }
    }

    // Its standard error goes to our log, a line at a time, and its last
    // line is kept for the log line that says why it stopped. If that
    // cannot be set up, our end is closed, so the child cannot block on it.
    let (err_source, err_fd) = match child.stderr.take() {
        Some(err) => match stderr_reader(state, i, generation, err) {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!("shell process `{}`: its standard error is not read ({e}); closed", state.shell[i].name);
                (None, None)
            }
        },
        None => (None, None),
    };
    tracing::info!("shell process `{}` started (pid {pid}): {}", state.shell[i].name, state.shell[i].launch.describe());
    if let Some(f) = feed_ours {
        state.feed_attach(i, generation, f);
    }
    if let Some(l) = lock_ours {
        state.lock_program_attach(generation, l);
    }
    if let Some(s) = setup_ours {
        state.personal_setup_attach(s);
    }
    let p = &mut state.shell[i];
    p.child = Some(child);
    p.started = Some(Instant::now());
    p.watch = Some(watch);
    p.stderr_source = err_source;
    p.stderr = err_fd;
    state.personal_setup_started(i, generation);
    Ok(())
}

/// The reader of a child's standard error; on an error, `err` is dropped
/// (closed) with it.
fn stderr_reader(
    state: &mut Comp,
    i: usize,
    generation: u64,
    err: std::process::ChildStderr,
) -> std::io::Result<(Option<RegistrationToken>, Option<OwnedFd>)> {
    if fault(state, "stderr") {
        return Err(std::io::Error::other("test fault"));
    }
    // SAFETY: fcntl on a descriptor we own.
    unsafe {
        let fl = libc::fcntl(err.as_raw_fd(), libc::F_GETFL);
        if fl < 0 || libc::fcntl(err.as_raw_fd(), libc::F_SETFL, fl | libc::O_NONBLOCK) < 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    let ours = err.as_fd().try_clone_to_owned()?;
    let token = state
        .handle
        .insert_source(Generic::new(err, Interest::READ, Mode::Level), move |_, _, state| {
            if state.shell[i].generation != generation {
                return Ok(PostAction::Remove);
            }
            if read_stderr(state, i).is_none() {
                state.shell[i].stderr = None;
                state.shell[i].stderr_source = None;
                return Ok(PostAction::Remove);
            }
            Ok(PostAction::Continue)
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok((Some(token), Some(ours)))
}

/// Read a part of what the child wrote to its standard error, logging whole lines: how much there
/// was. None at its end (or an error).
fn read_stderr(state: &mut Comp, i: usize) -> Option<usize> {
    let mut file = std::fs::File::from(state.shell[i].stderr.as_ref()?.try_clone().ok()?);
    let mut buf = [0u8; PART];
    let n = match file.read(&mut buf) {
        Ok(0) => return None,
        Ok(n) => n,
        Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted) => return Some(0),
        Err(_) => return None,
    };
    state.shell[i].partial.extend_from_slice(&buf[..n]);
    let mut came = std::mem::take(&mut state.shell[i].partial);
    while let Some(nl) = came.iter().position(|b| *b == b'\n') {
        let line: Vec<u8> = came.drain(..=nl).collect();
        log_line(state, i, String::from_utf8_lossy(&line[..nl]).into_owned());
    }
    if came.len() > MAX_LINE {
        log_line(state, i, format!("{} (cut)", String::from_utf8_lossy(&came[..MAX_LINE])));
        came.clear();
    }
    state.shell[i].partial = came;
    Some(n)
}

/// A whole line of its standard error, to our log: at most `LINES_A_SECOND`, then one that says how
/// many were left out.
fn log_line(state: &mut Comp, i: usize, line: String) {
    let p = &mut state.shell[i];
    let ago = p.lines_since.map(|t| t.elapsed());
    // A second with lines left out ends with the line that says so.
    if ago.is_none_or(|a| a >= Duration::from_secs(1) && p.lines <= LINES_A_SECOND) {
        (p.lines, p.lines_since) = (0, Some(Instant::now()));
    }
    p.lines = p.lines.saturating_add(1);
    if p.lines <= LINES_A_SECOND {
        tracing::info!("shell process `{}`: {line}", p.name);
    } else if p.lines == LINES_A_SECOND + 1 {
        let rest = Duration::from_secs(1).saturating_sub(ago.unwrap_or_default());
        let told = state.handle.insert_source(Timer::from_duration(rest), move |_, _, state| {
            let p = &mut state.shell[i];
            tracing::warn!("shell process `{}` wrote {} lines in a second: {} are left out", p.name, p.lines, p.lines - LINES_A_SECOND);
            p.lines_since = None;
            TimeoutAction::Drop
        });
        if told.is_err() {
            state.shell[i].lines_since = None;
        }
    }
    state.shell[i].last_line = line;
}

/// Which end in a row this is, after `before` others: the first again when
/// the process had run for `STEADY`. `ran` is none for a start that failed.
fn ends_in_a_row(before: u32, ran: Option<Duration>) -> u32 {
    if ran.is_some_and(|r| r >= STEADY) { 1 } else { before.saturating_add(1) }
}

/// How long after its `ends`th end in a row (from 1) a process is started
/// again.
fn wait_after(ends: u32) -> Duration {
    // 2^16 times the first wait is far past the longest.
    (FIRST_WAIT * (1 << ends.saturating_sub(1).min(16))).min(LONGEST_WAIT)
}

/// The child ended, or could not be started (`end` says why), or is not waited for (none,
/// `set_aside`): start it again, unless it asked not to be.
fn died(state: &mut Comp, i: usize, end: std::io::Result<Option<ExitStatus>>) {
    state.feed_detach(i);
    // The rest of its standard error first: its last line says why.
    for _ in 0..LAST_PARTS {
        if read_stderr(state, i).is_none_or(|n| n == 0) {
            break;
        }
    }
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
    p.drew = None;
    state.launcher_died(i);
    state.kept_died(i);
    if state.shell[i].lock {
        state.lock_program_gone();
    }
    if state.shell[i].personal_setup {
        state.personal_setup_line_gone();
    }
    state.edge_died(i);
    let p = &mut state.shell[i];
    let ran = p.started.take().map(|t| t.elapsed());
    let how = match &end {
        Ok(Some(s)) => s.to_string(),
        Ok(None) => "not waited for, as it writes its core".to_string(),
        Err(e) => format!("did not start: {e}"),
    };
    let is_for_good = end.as_ref().is_ok_and(|s| s.is_some_and(|s| s.code() == Some(EXIT_DO_NOT_RESTART)));
    // Personal setup's is not started again once it is over or given up (personal_setup.rs).
    if state.personal_setup_died(i, is_for_good) {
        tracing::info!("shell process `{}` ended ({how}): it is over", state.shell[i].name);
        state.shell[i].stopped = true;
        ready_in(state, i, "it is left stopped");
        return;
    }
    let p = &mut state.shell[i];
    if is_for_good {
        p.stopped = true;
        tracing::warn!("shell process `{}` ended ({how}), asking not to be started again: {}", p.name, p.last_line);
        keys_given_back(state, i);
        state.release_held_zones(i);
        ready_in(state, i, "it is left stopped");
        return;
    }
    p.ends = ends_in_a_row(p.ends, ran);
    let wait = wait_after(p.ends);
    tracing::warn!(
        "shell process `{}` ended ({how}), {} in a row; starting it again in {} ms (last line: {})",
        p.name,
        p.ends,
        wait.as_millis(),
        p.last_line
    );
    let timer = if fault(state, "timer") {
        Err("test fault".to_string())
    } else {
        state
            .handle
            .insert_source(Timer::from_duration(wait), move |_, _, state| {
                if !state.shell[i].stopped && state.shell[i].child.is_none() {
                    spawn(state, i);
                }
                TimeoutAction::Drop
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    };
    if let Err(e) = timer {
        let p = &mut state.shell[i];
        p.stopped = true;
        tracing::warn!("shell process `{}`: the restart timer could not be registered ({e}): left stopped", p.name);
        keys_given_back(state, i);
        state.release_held_zones(i);
        ready_in(state, i, "it is left stopped");
    }
}

/// A piece that took the system keys, or has the launcher, is left stopped:
/// those keys are the focused client's again (state.rs, `system_keys_kept`;
/// launcher.rs), said in one line each. A key
/// held now stays kept until its release, and its repeat has ended with the
/// piece's feed.
fn keys_given_back(state: &mut Comp, i: usize) {
    if state.shell[i].keys {
        tracing::warn!("shell process `{}` is left stopped: the system keys go to the focused window again", state.shell[i].name);
    }
    if state.shell[i].launcher.is_some() {
        tracing::warn!("shell process `{}` is left stopped: the launcher's key goes to the focused window again", state.shell[i].name);
        state.launcher_forget();
    }
}

/// End shell process `i`, which starts again as after any end. Killed: one
/// that hangs may not act on a request to leave. Whether it was. One that writes its core is not
/// killed (`set_aside`).
pub fn end(state: &mut Comp, i: usize) -> bool {
    if state.shell[i].child.as_ref().is_some_and(|c| dumping::is_dumping(c.id())) {
        set_aside(state, i);
        return true;
    }
    match state.shell[i].child.as_mut().map(Child::kill) {
        Some(Ok(())) => true,
        Some(Err(e)) => {
            tracing::warn!("shell process `{}` could not be ended: {e}", state.shell[i].name);
            false
        }
        None => false,
    }
}

/// Shell process `i` writes its core: it is left to finish that, and the next one starts beside it,
/// which takes nothing from it, as each start has connections of its own. So its connection and what
/// it feeds are ended here, as its end would have done.
fn set_aside(state: &mut Comp, i: usize) {
    let Some(mut child) = state.shell[i].child.take() else { return };
    let (name, pid, bound) = (state.shell[i].name.clone(), child.id(), dumping::bound());
    tracing::warn!("shell process `{name}` writes its core (pid {pid}): not killed for {} s", bound.as_secs());
    // (After the child is taken: the space of its bar is then held, as for one that ended.)
    if let Some(client) = state.shell[i].client.clone() {
        state.cut_off(client);
    }
    dumping::end_fed(pid);
    died(state, i, Ok(None));
    let mut until = Some(Instant::now() + bound);
    let look = state.handle.insert_source(Timer::from_duration(LOOK), move |_, _, _| {
        if !matches!(child.try_wait(), Ok(None)) {
            return TimeoutAction::Drop;
        }
        if until.is_some_and(|at| Instant::now() >= at) {
            until = None;
            tracing::warn!("shell process `{name}` still writes its core (pid {pid}): killed");
            if let Err(e) = child.kill() {
                tracing::warn!("shell process `{name}` could not be ended: {e}");
            }
        }
        TimeoutAction::ToDuration(LOOK)
    });
    if let Err(e) = look {
        tracing::warn!("nothing waits for the shell process that writes its core (pid {pid}): {e}");
    }
}

/// The shell process that a client is of, if that process runs now. What is
/// left of a connection is read after its process has ended, when another may
/// run in its place.
pub fn running(state: &Comp, client: &Client) -> Option<usize> {
    let data = client.get_data::<ClientState>()?;
    data.shell.filter(|&i| state.shell[i].is_running() && state.shell[i].generation == data.shell_run)
}

/// The event loop's source of what the programs ask of us.
pub type Clients = Dispatcher<'static, Generic<Display<Comp>>, Comp>;

/// A piece closes only once the frame it drew has been answered: its surfaces
/// are told to draw the next one, though nothing is drawn any more.
fn answer_frames(state: &Comp) {
    let time = state.start.elapsed();
    for screen in state.screens.ids() {
        let output = state.screens[screen].output.clone();
        let to = |_: &WlSurface, _: &SurfaceData| Some(output.clone());
        for l in layer_map_for_output(&output).layers().filter(|l| l.wl_surface().client().is_some_and(|c| is_shell(&c))) {
            l.send_frame(&output, time, None, to);
        }
        for w in state.windows().chain(state.unmapped.iter()) {
            if w.toplevel().and_then(|t| t.wl_surface().client()).is_some_and(|c| is_shell(&c)) {
                w.send_frame(&output, time, None, to);
            }
        }
    }
}

/// Answers what the programs that are there ask, once something has come or
/// `within` has passed, and does nothing else that a turn of the loop does: no
/// device is read, no new program is taken, no timer runs and nothing is drawn.
fn serve(clients: &Clients, state: &mut Comp, within: Duration) {
    let mut display = clients.as_source_mut();
    // SAFETY: the display is not dropped here.
    let display = unsafe { display.get_mut() };
    let mut fds = [libc::pollfd { fd: display.backend().poll_fd().as_raw_fd(), events: libc::POLLIN, revents: 0 }];
    // SAFETY: one descriptor, open as long as the display is.
    unsafe { libc::poll(fds.as_mut_ptr(), 1, within.as_millis() as libc::c_int) };
    if let Err(e) = display.dispatch_clients(state) {
        tracing::warn!("answering the programs while leaving: {e}");
        std::thread::sleep(within);
    }
    answer_frames(state);
    let _ = state.dh.flush_clients();
}

/// On the compositor's clean exit: SIGTERM to each shell process, then
/// SIGKILL to those still there after `GRACE`.
///
/// The programs that are there are answered meanwhile, and no more (`serve`):
/// a piece told to end may be in a round trip to us, as it is while it makes
/// its surfaces, and it hears nothing of its signal until that is answered
/// (T3004: without this it was killed at `GRACE`, and the sign-out waited for
/// it). No window has the keyboard from here on, so a key that is held does not
/// repeat there.
///
/// `listener`, our socket, is closed, so that who connects now is refused at
/// once. One whom nobody takes waits for an answer that never comes, as a piece
/// does that opens a second connection while it starts.
pub fn stop_all(state: &mut Comp, clients: &Clients, listener: Option<RegistrationToken>) {
    if let Some(token) = listener {
        state.handle.remove(token);
    }
    state.personal_setup_leaves();
    state.feed_detach_all();
    state.lock_program_gone();
    state.release_input(&[], None);
    state.keyboard_to_nobody();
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
        children.retain_mut(|c| {
            let is_there = matches!(c.try_wait(), Ok(None));
            // One that writes its core is left to it: we are leaving, and wait for nobody.
            let is_left = is_there && dumping::is_dumping(c.id());
            if is_left {
                tracing::warn!("shell process {} writes its core: left to it", c.id());
            }
            is_there && !is_left
        });
        if Instant::now() >= until {
            for c in children.iter_mut() {
                tracing::warn!("shell process {} did not leave on SIGTERM: killed", c.id());
                let _ = c.kill();
                let _ = c.wait();
            }
            break;
        }
        serve(clients, state, Duration::from_millis(10));
    }
}

/// How long the session's READY=1 may wait for the shell's processes,
/// counted from the compositor's start (T351). Measured on the play image:
/// the strip's first frame came 976 ms after the compositor's start.
pub const READY_BOUND: Duration = Duration::from_secs(2);

/// READY=1, held until every shell process is in (README, "The session's
/// side"): so that the units started with graphical-session.target (the
/// session's first windows) are placed with the shell's exclusive zones
/// already counted.
pub struct ReadyWait {
    status: String,
    /// By shell process: still waited for.
    waiting: Vec<bool>,
    /// By shell process: the surfaces its file names (`ShellProc::zones`)
    /// whose zone is not in yet.
    zones: Vec<Vec<String>>,
    /// Those with a window in the frame that a screen was handed last, by screen: they are in as it
    /// is seen (T2522).
    windows: Vec<(ScreenId, usize)>,
    timer: Option<RegistrationToken>,
    /// The sign-in screen's first finished frame is still to come (T1631): a start that ends in the
    /// early start's picture is none.
    frame: bool,
}

/// Under systemd: send READY=1 once every shell process that shows something is in (its first
/// layer surface's first state committed, its first window on the screen, or
/// the painter's global bound), or is left stopped, or at `READY_BOUND` from
/// `start`, whichever comes first. Called before the shell's processes are
/// started.
///
/// The sign-in screen waits for its first finished frame too, with no bound of its own: without one
/// the unit's limit ends us. Where no frame can come, since another session is in front or no screen
/// is lit, it does not.
pub fn wait_ready(state: &mut Comp, status: String, start: Instant) {
    let waiting: Vec<bool> = state.shell.iter().map(|p| p.shows).collect();
    let none = !waiting.contains(&true);
    let zones = state.shell.iter().map(|p| p.zones.clone()).collect();
    let frame = state.lock.is_greeter && matches!(&state.backend, Backend::Udev(u) if u.is_lit());
    state.ready_wait = Some(ReadyWait { status, waiting, zones, windows: Vec::new(), timer: None, frame });
    if none {
        return ready_look(state, "no shell process to wait for");
    }
    let timer = state.handle.insert_source(Timer::from_deadline(start + READY_BOUND), |_, _, state| {
        if let Some(w) = state.ready_wait.as_mut() {
            w.timer = None;
        }
        ready_bound(state);
        TimeoutAction::Drop
    });
    match timer {
        Ok(t) => state.ready_wait.as_mut().unwrap().timer = Some(t),
        Err(e) => {
            tracing::warn!("session: the bound's timer could not be registered ({e}): READY=1 now");
            send_ready(state, "the bound's timer could not be registered");
        }
    }
}

/// Shell process `i` no longer holds READY=1.
pub fn ready_in(state: &mut Comp, i: usize, how: &str) {
    let Some(w) = state.ready_wait.as_mut() else { return };
    if !w.waiting.get(i).copied().unwrap_or(false) {
        return;
    }
    w.waiting[i] = false;
    tracing::info!("session: shell process `{}` is in: {how}", state.shell[i].name);
    ready_look(state, "every shell process is in");
}

/// READY=1, if nothing holds it any more.
fn ready_look(state: &mut Comp, why: &str) {
    if state.ready_wait.as_ref().is_some_and(|w| !w.frame && !w.waiting.contains(&true)) {
        send_ready(state, why);
    }
}

impl Comp {
    /// The last frame made is on a screen. One that shows the early start's picture is not yet ours.
    pub fn ready_shown(&mut self, how: &str) {
        if self.early.is_none() {
            self.ready_unseen(how);
        }
    }

    /// No frame holds READY=1 any more.
    pub fn ready_unseen(&mut self, why: &str) {
        if let Some(w) = self.ready_wait.as_mut().filter(|w| w.frame) {
            w.frame = false;
            ready_look(self, why);
        }
    }

    /// A frame is handed to `screen`: which shell processes have a window in it, as the setup's program
    /// does, which makes no layer surface. (One that keeps space is waited for until it does.)
    pub fn ready_queued(&mut self, screen: ScreenId) {
        if self.ready_wait.is_none() {
            return;
        }
        let of = |w: &Window| running(self, &w.toplevel()?.wl_surface().client()?).filter(|&i| !self.shell[i].reserves);
        let shown = (!self.desktop_is_covered()).then(|| self.windows_shown(screen)).into_iter().flatten();
        let seen: Vec<_> = shown.filter_map(of).map(|i| (screen, i)).collect();
        if let Some(w) = self.ready_wait.as_mut() {
            w.windows.retain(|(s, _)| *s != screen);
            w.windows.extend(seen);
        }
    }

    /// The frame handed over last to `screen` is on it.
    pub fn ready_on_screen(&mut self, screen: ScreenId) {
        let Some(w) = self.ready_wait.as_ref() else { return };
        let seen: Vec<usize> = w.windows.iter().filter(|(s, _)| *s == screen).map(|(_, i)| *i).collect();
        for i in seen {
            ready_in(self, i, "its first window is on the screen");
        }
    }
}

/// A layer surface of shell process `i`, `namespace`, committed (and the layer
/// map was arranged): its first picture is noted (launcher.rs). While READY=1
/// waits, it is written to the log with the usable area
/// after it (T351). Its process is let go at its first commit, or, one
/// that reserves space, once a surface of it, or each one that its file names,
/// holds a non-zero exclusive zone (the usable area has then changed for it). A
/// dock that hides has none.
pub fn layer_committed(state: &mut Comp, i: usize, namespace: &str, first: bool, buffer: bool, zone: Option<ExclusiveZone>) {
    if buffer && state.shell[i].drew.is_none() {
        state.shell[i].drew = Some(Instant::now());
        state.launcher_drew(i);
    }
    if buffer && state.shell[i].personal_setup {
        state.personal_setup_drew();
    }
    if state.ready_wait.is_none() {
        return;
    }
    let u = state.usable_rect(state.main_screen());
    tracing::info!(
        "session: shell process `{}`: a layer surface committed (first {first}, buffer {buffer}, exclusive zone {zone:?}); usable area {},{} {}x{}; `{namespace}`",
        state.shell[i].name,
        u.loc.x,
        u.loc.y,
        u.size.w,
        u.size.h
    );
    if state.shell[i].reserves {
        // (A dock that keeps no room is one that hides, hiding.rs: it is in with its first commit.)
        let how = match zone {
            Some(ExclusiveZone::Exclusive(n)) if n > 0 => format!("holds its exclusive zone ({n}, `{namespace}`)"),
            Some(_) if first && state.shell[i].dock.as_deref() == Some(namespace) => format!("is a dock that hides (`{namespace}`)"),
            _ => return,
        };
        if let Some(left) = state.ready_wait.as_mut().and_then(|w| w.zones.get_mut(i)) {
            left.retain(|name| name != namespace);
            if left.is_empty() {
                ready_in(state, i, &format!("a layer surface of it {how}, and none is missing"));
            }
        }
    } else if first {
        ready_in(state, i, "its first layer surface is in");
    }
}

/// The bound: READY=1 now, with a warning naming each process still waited
/// for (one that shows nothing and does not bind the painter's global holds
/// every session start to the bound).
fn ready_bound(state: &mut Comp) {
    let Some(w) = state.ready_wait.as_mut() else { return };
    let given_up = vec![false; w.waiting.len()];
    let waiting = std::mem::replace(&mut w.waiting, given_up);
    let late: Vec<String> = waiting
        .iter()
        .enumerate()
        .filter(|(_, x)| **x)
        .map(|(i, _)| {
            let p = &state.shell[i];
            let why = match (p.reserves, w.zones[i].as_slice()) {
                (false, _) => "no layer surface, no window on the screen and no painter's global yet".to_string(),
                (true, []) => "it reserves space, and no exclusive zone yet".to_string(),
                (true, left) => format!("it reserves space, and no exclusive zone yet of `{}`", left.join("`, `")),
            };
            format!("`{}` ({why})", p.name)
        })
        .collect();
    tracing::warn!(
        "session: READY=1 at the bound ({} ms); not waited for: shell process {}",
        READY_BOUND.as_millis(),
        late.join(", ")
    );
    ready_look(state, "the bound");
}

fn send_ready(state: &mut Comp, why: &str) {
    let Some(w) = state.ready_wait.take() else { return };
    if let Some(t) = w.timer {
        state.handle.remove(t);
    }
    // (Not taken yet, it is told again; one that cannot be told at all ends us: session.rs.)
    // A frame that was on the screen before this has been said as `STATUS=shown N` (udev.rs),
    // which the account service reads: it is not written over.
    let is_shown = matches!(&state.backend, Backend::Udev(u) if u.has_shown());
    let words: &[_] = if is_shown { &[("READY", "1")] } else { &[("READY", "1"), ("STATUS", &w.status)] };
    if state.unit_says(words) {
        let u = state.usable_rect(state.main_screen());
        tracing::info!(
            "session: READY=1 sent {:.0} ms after start ({why}); usable area {},{} {}x{}",
            state.ms_since_start(),
            u.loc.x,
            u.loc.y,
            u.size.w,
            u.size.h
        );
    }
    state.alive_start();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T809: a process that keeps ending is started again more and more
    /// slowly and never given up; one that had run a minute starts over.
    #[test]
    fn a_restart_waits_longer_each_time_and_starts_over_after_a_steady_run() {
        let ms: Vec<u128> = (1..=12).map(|n| wait_after(n).as_millis()).collect();
        assert_eq!(ms, [100, 200, 400, 800, 1600, 3200, 6400, 12800, 25600, 30000, 30000, 30000]);
        assert_eq!(wait_after(u32::MAX), LONGEST_WAIT);

        assert_eq!(ends_in_a_row(0, Some(Duration::from_secs(5))), 1);
        assert_eq!(ends_in_a_row(4, Some(Duration::from_secs(59))), 5);
        assert_eq!(ends_in_a_row(4, Some(STEADY)), 1);
        assert_eq!(ends_in_a_row(4, None), 5, "a start that failed is no steady run");
        assert_eq!(ends_in_a_row(u32::MAX, None), u32::MAX);
    }

    /// B9: with descriptor 0 closed, a socket pair's end lands on 0; it is
    /// moved above 2. Run in a forked child, so the test's own descriptors
    /// are left alone; only system calls between fork and _exit.
    #[test]
    fn a_socket_end_on_0_to_2_is_moved_above_them() {
        // SAFETY: fork, then raw system calls only in the child.
        unsafe {
            let pid = libc::fork();
            assert!(pid >= 0);
            if pid == 0 {
                libc::close(0);
                let mut fds = [0i32; 2];
                if libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0, fds.as_mut_ptr()) < 0 || fds[0] != 0 {
                    libc::_exit(2);
                }
                let moved = match above_stdio(OwnedFd::from_raw_fd(fds[0])) {
                    Ok(f) => f,
                    Err(_) => libc::_exit(3),
                };
                let fd = moved.as_raw_fd();
                let cloexec = libc::fcntl(fd, libc::F_GETFD) & libc::FD_CLOEXEC != 0;
                // The old 0 is closed, the new one is the same socket.
                let zero_closed = libc::fcntl(0, libc::F_GETFD) < 0;
                std::mem::forget(moved);
                libc::_exit(if fd > 2 && cloexec && zero_closed { 0 } else { 1 });
            }
            let mut status = 0;
            libc::waitpid(pid, &mut status, 0);
            assert!(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0, "status {status}");
        }
        let f = std::fs::File::open("/dev/null").unwrap();
        let fd = OwnedFd::from(f);
        let raw = fd.as_raw_fd();
        assert_eq!(above_stdio(fd).unwrap().as_raw_fd(), raw, "a descriptor above 2 is kept as it is");
    }
}
