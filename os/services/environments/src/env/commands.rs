//! A linked app's host commands (spec 43 section 3; task T2356), in
//! `rouge-env serve`. The service that answers host commands passes each call
//! here (command.rs). Here the caller is proved by its pidfd; the environment
//! is started (`rouge-env ready`) with nothing of the app's; then, holding the
//! links' lock, the link is looked at a last time and the command is given to
//! the engine.

use crate::command::{self, Call};
use crate::link::{self, Reach};
use crate::record::{Person, dev_mode_of};
use crate::sessions;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{Error, ErrorKind, Read, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Commands running at once: of one app, and of all.
const OF_ONE: usize = 32;
const MOST: usize = 64;
/// Connections at once: the commands and some that are being refused.
const CONNECTIONS: usize = MOST + 16;
/// How long the service has to send a call, whole.
const CALL: Duration = Duration::from_secs(10);
/// How long the engine has to take a command, and how often that is looked.
const TAKING: Duration = Duration::from_secs(30);
const SOON: Duration = Duration::from_millis(20);
const LATE: Duration = Duration::from_millis(500);
/// The status of a command that was not run after all, as a shell's 126.
const NOT_RUN: i32 = 126 << 8;
/// What ends a command before it runs in the environment.
const ENDS: [i32; 4] = [libc::SIGHUP, libc::SIGINT, libc::SIGKILL, libc::SIGTERM];

static RUNNING: Mutex<Option<HashMap<String, usize>>> = Mutex::new(None);
/// What no program can tell ahead: the end of a command's mark.
fn token() -> std::io::Result<String> {
    let mut bytes = [0u8; 16];
    // SAFETY: as many as there is room for.
    let got = unsafe { libc::getrandom(bytes.as_mut_ptr().cast(), bytes.len(), 0) };
    if got != bytes.len() as isize {
        return Err(std::io::Error::last_os_error());
    }
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn running() -> MutexGuard<'static, Option<HashMap<String, usize>>> {
    // Counts: whole whatever panicked.
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A place among the running commands, given back when dropped.
struct Place(String);

impl Place {
    fn of(app: &str) -> Option<Place> {
        let mut held = running();
        let held = held.get_or_insert_default();
        if held.values().sum::<usize>() >= MOST || held.get(app).is_some_and(|&n| n >= OF_ONE) {
            return None;
        }
        *held.entry(app.to_owned()).or_default() += 1;
        Some(Place(app.to_owned()))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut held = running();
        let held = held.get_or_insert_default();
        if let Some(n) = held.get_mut(&self.0) {
            *n -= 1;
        }
        held.retain(|_, n| *n > 0);
    }
}

/// The app that calls: its id, its sandbox and the install it is of.
struct Caller {
    app: String,
    instance: String,
    install: String,
}

/// A key of `[Instance]` in a `.flatpak-info`.
fn instance_key(info: &str, key: &str) -> Option<String> {
    let mut lines = info.lines().skip_while(|l| *l != "[Instance]").skip(1).take_while(|l| !l.starts_with('['));
    lines.find_map(|l| Some(l.strip_prefix(key)?.strip_prefix('=')?.to_owned()))
}

/// The sandbox and the install that a `.flatpak-info` names. None without an
/// install, and for a smaller sandbox inside the app's.
fn of_info(info: &str) -> Option<(String, String)> {
    if instance_key(info, "sandbox").is_some_and(|v| v == "true") {
        return None;
    }
    let install = instance_key(info, "rouge-app-install").filter(|i| !i.is_empty())?;
    Some((instance_key(info, "instance-id").unwrap_or_default(), install))
}

/// The number of the process that `pidfd` names, while it runs.
fn pid_of(pidfd: &OwnedFd) -> Option<u32> {
    let said = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", pidfd.as_raw_fd())).ok()?;
    let pid = said.lines().find_map(|l| l.strip_prefix("Pid:"))?.trim().parse::<i64>().ok()?;
    u32::try_from(pid).ok().filter(|&p| p > 0)
}

/// Whether what `pidfd` names has ended.
fn has_ended(pidfd: &OwnedFd) -> bool {
    let mut ended = libc::pollfd { fd: pidfd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one, as said.
    unsafe { libc::poll(&mut ended, 1, 0) != 0 }
}

/// The app of the process that the bus gave a descriptor of: its bus proxy.
fn identify(person: &Person, pidfd: &OwnedFd) -> Option<Caller> {
    let pid = pid_of(pidfd)?;
    let found = rouge_peer::process(pid).ok()?;
    let rouge_peer::Kind::User { sandbox: rouge_peer::Sandbox::Flatpak { app_id } } = found.kind() else {
        return None;
    };
    if found.uid() != person.uid {
        return None;
    }
    let info = std::fs::read_to_string(format!("/proc/{pid}/root/.flatpak-info")).ok()?;
    // Still the same process: what was read by its number is its own.
    if has_ended(pidfd) {
        return None;
    }
    let (instance, install) = of_info(&info)?;
    Some(Caller { app: app_id.clone(), instance, install })
}

/// Dev mode, and the person an administrator, now. Both: the account's list
/// follows a right that was taken a moment later. Asked of this process, which
/// is the same person outside any sandbox.
fn may_link(person: &Person) -> bool {
    dev_mode_of(person.uid) == Some(true)
        && rouge_peer::process(std::process::id()).is_ok_and(|own| own.is_administrator())
}

/// The environment where `caller`'s command runs, if the person linked it: the
/// sandbox's install, the link's and the one installed now are the same. Where
/// there is no link and could be, the request for one is kept.
fn environment_of(person: &Person, caller: &Caller, is_asking: bool) -> Option<String> {
    if !may_link(person) || link::install_of(&caller.app).as_ref() != Some(&caller.install) {
        return None;
    }
    let found = link::load(person, &caller.app).filter(|l| l.install == caller.install);
    if let Some(found) = found {
        if found.refused {
            return None;
        }
        if let Some(id) = found.environments.iter().find(|id| person.load(id).is_ok()) {
            return Some(id.clone());
        }
    }
    if is_asking {
        link::ask_for(person, &caller.app, &caller.instance);
    }
    None
}

fn is_linked(person: &Person, caller: &Caller, environment: &str) -> bool {
    link::load(person, &caller.app)
        .is_some_and(|l| !l.refused && l.install == caller.install && l.environments.iter().any(|e| e == environment))
}

/// What happens on a command's line or to the program that is waited for.
enum Event {
    Exited,
    /// A signal, and whether to the whole group.
    Signal(i32, bool),
    /// The service has gone, or took no answer.
    Closed,
    /// The app's end of the command's terminal is gone.
    HungUp,
    Time,
}

/// The connection of one command.
struct Line {
    conn: UnixStream,
    said: Vec<u8>,
    /// The app's terminal, while its hang-up is waited for.
    terminal: Option<OwnedFd>,
}

impl Line {
    fn say(&mut self, message: &Value) -> std::io::Result<()> {
        let mut bytes = message.to_string().into_bytes();
        bytes.push(0);
        self.conn.write_all(&bytes)
    }

    /// The next signal that the service sent and was read.
    fn signal(&mut self) -> Option<Event> {
        while let Some(end) = self.said.iter().position(|&b| b == 0) {
            let message: Vec<u8> = self.said.drain(..=end).take(end).collect();
            let message: Value = serde_json::from_slice(&message).unwrap_or_default();
            let signal = message.get("signal").and_then(Value::as_u64).and_then(|s| i32::try_from(s).ok());
            if let Some(signal) = signal.filter(|s| (1..=64).contains(s)) {
                return Some(Event::Signal(signal, message.get("group").and_then(Value::as_bool) == Some(true)));
            }
        }
        None
    }

    /// Waits for the program that `exited` is of, or for the service, until
    /// `end`, which no message puts off.
    fn wait(&mut self, exited: &OwnedFd, end: Option<Instant>) -> Event {
        loop {
            let left = end.map(|end| end.saturating_duration_since(Instant::now()));
            if left.is_some_and(|l| l.is_zero()) {
                return Event::Time;
            }
            if let Some(event) = self.signal() {
                return event;
            }
            // A hang-up is told whatever is asked for; no terminal is no wait.
            let terminal = self.terminal.as_ref().map_or(-1, AsRawFd::as_raw_fd);
            let mut polled = [
                libc::pollfd { fd: exited.as_raw_fd(), events: libc::POLLIN, revents: 0 },
                libc::pollfd { fd: self.conn.as_raw_fd(), events: libc::POLLIN, revents: 0 },
                libc::pollfd { fd: terminal, events: 0, revents: 0 },
            ];
            let time = left.map_or(-1, |l| l.as_millis().max(1) as libc::c_int);
            // SAFETY: as many as are named.
            if unsafe { libc::poll(polled.as_mut_ptr(), 3, time) } < 0 {
                if Error::last_os_error().kind() == ErrorKind::Interrupted {
                    continue;
                }
                return Event::Closed;
            }
            // Before the client's end: where that came of the hang-up, the
            // hang-up is there to be seen already.
            if polled[2].revents != 0 {
                self.terminal = None;
                return Event::HungUp;
            }
            if polled[0].revents != 0 {
                return Event::Exited;
            }
            if polled[1].revents != 0 {
                let mut bytes = [0; 512];
                match self.conn.read(&mut bytes) {
                    Ok(n) if n > 0 && self.said.len() < 4096 => self.said.extend_from_slice(&bytes[..n]),
                    Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                    _ => return Event::Closed,
                }
            }
        }
    }
}

/// A program of one command, killed and waited for when dropped.
struct Program {
    child: Child,
    exited: OwnedFd,
}

impl Program {
    fn start(command: &mut Command) -> std::io::Result<Program> {
        // When the unit's memory runs out, a command's program is what the
        // kernel ends, not the service. Raising the figure asks no privilege.
        // SAFETY: only calls that may be made between a fork and an exec.
        unsafe {
            command.pre_exec(|| {
                let fd = libc::open(c"/proc/self/oom_score_adj".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
                if fd >= 0 {
                    libc::write(fd, b"500".as_ptr().cast(), 3);
                    libc::close(fd);
                }
                Ok(())
            });
        }
        let mut child = command.spawn()?;
        // SAFETY: no conditions; a new descriptor of ours.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, child.id() as libc::pid_t, 0) };
        if fd < 0 {
            let error = std::io::Error::last_os_error();
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        // SAFETY: as above.
        let exited = unsafe { OwnedFd::from_raw_fd(fd as i32) };
        Ok(Program { child, exited })
    }

    fn send(&self, signal: i32) {
        // SAFETY: a child of ours that has not been waited for.
        unsafe { libc::kill(self.child.id() as libc::pid_t, signal) };
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // Neither does anything where it was waited for already.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

const LINE: usize = 64 << 10;

/// A file in memory with the app's variables, a line each, for `podman exec`:
/// so they are in no argument, and none is Podman's own by its name. The mark
/// is ours to set, and a value of several lines is not passed on.
fn variables_file(variables: &HashMap<String, String>) -> std::io::Result<std::fs::File> {
    // SAFETY: a text with a NUL; a new descriptor of ours.
    let fd = unsafe { libc::memfd_create(c"app-variables".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: as above.
    let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
    for (name, value) in variables {
        if name == link::MARK {
            continue;
        }
        let is_name = !name.is_empty() && !name.starts_with('#') && !name.contains(|c: char| c == '=' || c.is_whitespace() || c.is_control());
        // Podman reads the file a line at a time, of 64 KiB at most.
        if !is_name || value.contains(['\n', '\r', '\0']) || name.len() + value.len() + 2 > LINE {
            rouge_peer::log!("rouge-env: a variable is not passed on: {}", rouge_peer::one_line(name));
            continue;
        }
        writeln!(file, "{name}={value}")?;
    }
    Ok(file)
}

/// The folder a command of an app starts in: the one it was in where the
/// environment has it, else the environment's first. None where it has none.
fn folder_for<'a>(named: Option<&'a Path>, folders: &'a [PathBuf]) -> Option<&'a Path> {
    let is_plain = |f: &&Path| f.components().all(|c| matches!(c, Component::RootDir | Component::Normal(_)));
    named
        .filter(is_plain)
        .filter(|named| folders.iter().any(|f| named.starts_with(f)))
        .or_else(|| folders.first().map(PathBuf::as_path))
}

/// A call that was taken: who, where, what and its descriptors.
struct Taken {
    caller: Caller,
    environment: String,
    call: Call,
    /// The standard three.
    stdio: [Stdio; 3],
    is_terminal: bool,
    /// The app's end of it that the command was given, to hear it hang up.
    terminal: Option<OwnedFd>,
    _place: Place,
}

/// A variable with which a linked app's shell (linked-shell) asks, once its
/// command has ended, whether the app is still linked. Nothing is run for such
/// a call, and the person is not asked to link.
const ASKS: &str = "ROUGE_LINK_ASKED";

/// Takes the call of an app that is linked, or says why not. None where the
/// call only asked that.
fn take(person: &Person, message: &[u8], mut fds: Vec<OwnedFd>) -> Result<Option<Taken>, &'static str> {
    let call: Call = serde_json::from_slice(message).map_err(|_| "failed")?;
    if call.argv.is_empty() || fds.len() != call.fds.len() + 1 || call.fds.iter().any(|&n| n > 2) {
        return Err("failed");
    }
    let pidfd = fds.remove(0);
    let caller = identify(person, &pidfd).ok_or("denied")?;
    let is_only_asked = call.env.contains_key(ASKS);
    let environment = environment_of(person, &caller, !is_only_asked).ok_or("denied")?;
    if is_only_asked {
        return Ok(None);
    }
    let place = Place::of(&caller.app).ok_or("limit")?;
    let mut given: HashMap<u32, OwnedFd> = call.fds.iter().copied().zip(fds).collect();
    // SAFETY: no conditions.
    let is_terminal = [0, 1].iter().all(|n| given.get(n).is_some_and(|fd| unsafe { libc::isatty(fd.as_raw_fd()) } == 1));
    let terminal = given.get(&0).filter(|_| is_terminal).map(OwnedFd::try_clone).transpose().map_err(|_| "failed")?;
    let stdio = [0, 1, 2].map(|n| given.remove(&n).map_or_else(Stdio::null, Stdio::from));
    Ok(Some(Taken { caller, environment, call, stdio, is_terminal, terminal, _place: place }))
}

/// Long, as an image may have to be fetched and unpacked.
const STARTING: Duration = Duration::from_secs(15 * 60);

/// Has `rouge-env ready` start the environment, and gives its folders. An end
/// that the service says ends it, and is the command's status.
fn ready(line: &mut Line, environment: &str) -> Result<Vec<PathBuf>, i32> {
    let failed = |e: std::io::Error| {
        rouge_peer::log!("rouge-env: {environment}: {e}");
        NOT_RUN
    };
    let mut command = Command::new(std::env::current_exe().map_err(failed)?);
    command.args(["ready", environment]).stdin(Stdio::null()).stdout(Stdio::piped());
    let mut program = finished(line, &mut command, STARTING).map_err(|status| status.unwrap_or(NOT_RUN))?;
    // A few folders: less than a pipe holds.
    let mut said = String::new();
    let out = program.child.stdout.take().ok_or(NOT_RUN)?;
    let status = program.child.wait().map_err(failed)?;
    out.take(1 << 20).read_to_string(&mut said).map_err(failed)?;
    serde_json::from_str(&said).ok().filter(|_| status.success()).ok_or(NOT_RUN)
}

/// Whether a client of Podman ended by a signal or by an error of its own,
/// which says nothing of the command.
fn is_cut_off(status: std::process::ExitStatus) -> bool {
    status.signal().is_some() || status.code() == Some(125)
}

/// How the wait for a command to begin ended.
#[derive(Debug, PartialEq)]
enum Begun {
    Seen,
    /// Its client ended first.
    Exited,
    /// The command is to be ended, with this status.
    End(i32),
    /// It did not begin in its time.
    Late,
}

/// Waits until `is_seen` for a command whose client `exited` is of, `taking`
/// long at most, whatever is heard meanwhile: the links' lock is held.
fn until_begun(line: &mut Line, exited: &OwnedFd, mut is_seen: impl FnMut() -> bool, taking: Duration) -> Begun {
    let (end, mut pause) = (Instant::now() + taking, SOON);
    // The next look, which no signal brings nearer.
    let mut look = Instant::now();
    loop {
        if Instant::now() >= look {
            if is_seen() {
                return Begun::Seen;
            }
            look = Instant::now() + pause;
            pause = (pause * 2).min(LATE);
        }
        if Instant::now() >= end {
            return Begun::Late;
        }
        match line.wait(exited, Some(look.min(end))) {
            Event::Exited => return Begun::Exited,
            Event::Signal(signal, _) if ENDS.contains(&signal) => return Begun::End(signal),
            Event::Closed => return Begun::End(libc::SIGKILL),
            Event::Signal(..) | Event::HungUp | Event::Time => {}
        }
    }
}

/// Runs `command` to its end, in a process group of its own, so that what it
/// started goes with it where it is ended: by the service, or past `limit`.
/// The error is the command's status, where there is one to give.
fn finished(line: &mut Line, command: &mut Command, limit: Duration) -> Result<Program, Option<i32>> {
    command.process_group(0);
    let program = Program::start(command).map_err(|e| {
        rouge_peer::log!("rouge-env: {e}");
        None
    })?;
    let end = Instant::now() + limit;
    let status = loop {
        match line.wait(&program.exited, Some(end)) {
            Event::Exited => return Ok(program),
            Event::Signal(signal, _) if ENDS.contains(&signal) => break Some(signal),
            Event::Closed => break Some(libc::SIGKILL),
            Event::Time => break None,
            Event::Signal(..) | Event::HungUp => {
                if Instant::now() >= end {
                    break None;
                }
            }
        }
    };
    // SAFETY: the group of a child of ours that has not been waited for.
    unsafe { libc::kill(-(program.child.id() as libc::pid_t), libc::SIGKILL) };
    Err(status)
}

/// Runs a call that was taken and gives its wait status.
fn run(person: &Person, line: &mut Line, taken: Taken) -> Result<i32, i32> {
    let Taken { caller, environment, call, stdio, is_terminal, terminal, .. } = &mut { taken };
    // An Unlink that has answered is not followed by the environment starting.
    if !is_linked(person, caller, environment) {
        return Err(NOT_RUN);
    }
    let folders = ready(line, environment)?;
    // Where there is no folder, and asked before the links' lock is held.
    let home = match folders.is_empty() {
        true => Some(crate::home_in(person, environment).map_err(|e| {
            rouge_peer::log!("rouge-env: {environment}: {e}");
            NOT_RUN
        })?),
        false => None,
    };
    let group = link::group_of(&link::engine(environment)).ok_or(NOT_RUN)?;
    let failed = |e: std::io::Error| {
        rouge_peer::log!("rouge-env: a command of {}: {e}", caller.app);
        NOT_RUN
    };
    let mark = format!("{}:{environment}:{}", caller.app, token().map_err(failed)?);

    // Starting took a while: all of it is looked at again. This first, as it
    // starts a program.
    let is_current = link::install_of(&caller.app).as_ref() == Some(&caller.install);
    // From here to the moment that the engine has the command, no link is
    // changed: an Unlink that answers has seen it, or it does not begin.
    let lock = link::lock(person, false).map_err(|e| {
        rouge_peer::log!("rouge-env: {e}");
        NOT_RUN
    })?;
    if !may_link(person) || !is_current || !is_linked(person, caller, environment) {
        return Err(NOT_RUN);
    }
    let variables = variables_file(&call.env).map_err(failed)?;
    let held = variables.as_raw_fd();
    let mut command = crate::client(person, environment);
    command.args(["exec", "-i"]);
    if *is_terminal {
        command.arg("-t");
    }
    if let Some(folder) = folder_for(Some(Path::new(&call.cwd)), &folders).or(home.as_deref()) {
        command.arg("-w").arg(folder);
    }
    command.arg("--env-file").arg(format!("/proc/self/fd/{held}"));
    command.arg("--env").arg(format!("{}={mark}", link::MARK));
    // The command is a child of the holder's, which shows the mark whatever the
    // program keeps of its variables and whichever user it runs as.
    command.args(["--", crate::MAIN, sessions::PROGRAM, "--run"]).args(&call.argv).env(link::MARK, &mark);
    let [stdin, stdout, stderr] = std::mem::replace(stdio, [Stdio::null(), Stdio::null(), Stdio::null()]);
    command.stdin(stdin).stdout(stdout).stderr(stderr);
    let is_terminal = *is_terminal;
    // SAFETY: only calls that may be made between a fork and an exec.
    unsafe {
        command.pre_exec(move || {
            // The variables' file is this client's alone.
            libc::fcntl(held, libc::F_SETFD, 0);
            // A terminal becomes the command's own, so that it hears of a new
            // size. One that is another's already stays so.
            if is_terminal {
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY, 0);
            }
            Ok(())
        });
    }
    let mut program = Program::start(&mut command).map_err(failed)?;
    // The app's descriptors are the client's now.
    drop((command, variables));

    let is_mine = |m: &[u8]| m == mark.as_bytes();
    let groups = [group.clone()];
    let end = |program: &Program| {
        program.send(libc::SIGKILL);
        // What the engine was asked for may only now be there.
        std::thread::sleep(LATE);
        link::kill(&groups, std::slice::from_ref(&mark));
    };
    let mut has_exited = false;
    let is_seen = || !link::signal(&group, is_mine, 0, Reach::Leader).is_empty();
    match until_begun(line, &program.exited, is_seen, TAKING) {
        Begun::Seen => {}
        Begun::Exited => {
            has_exited = true;
            // A client that was cut off may have left the engine asked for the
            // command: ended as one that did not begin, the lock still held.
            if is_cut_off(program.child.wait().map_err(failed)?) {
                end(&program);
            }
        }
        Begun::End(signal) => {
            end(&program);
            return Ok(signal);
        }
        Begun::Late => {
            end(&program);
            return Err(NOT_RUN);
        }
    }
    drop(lock);

    // The engine holds the controlling end of the command's terminal for as
    // long as it runs, so the app's hang-up reaches nothing in the environment
    // by itself. The program is given it, as the kernel gives it to the process
    // that a terminal is controlled by; what is in the terminal's foreground
    // has it from the kernel when that ends. What ignores it goes on.
    line.terminal = terminal.take();
    while !has_exited {
        match line.wait(&program.exited, None) {
            Event::Exited => has_exited = true,
            // A new size of the terminal is the client's to read and pass on.
            // And what is not in the environment is the client alone.
            Event::Signal(signal, to_group) => {
                let to = if to_group { Reach::Program } else { Reach::Leader };
                if signal == libc::SIGWINCH || link::signal(&group, is_mine, signal, to).is_empty() {
                    program.send(signal);
                }
            }
            Event::Closed => {
                end(&program);
                return Ok(libc::SIGKILL);
            }
            Event::HungUp => {
                for signal in [libc::SIGHUP, libc::SIGCONT] {
                    link::signal(&group, is_mine, signal, Reach::Leader);
                }
            }
            Event::Time => {}
        }
    }
    let status = program.child.wait().map_err(failed)?;
    // One that ended before it was seen may have left something running.
    if !is_linked(person, caller, environment) {
        link::kill(&groups, std::slice::from_ref(&mark));
    }
    Ok(status.into_raw())
}

fn connection(person: &Person, conn: UnixStream) {
    let Ok((message, fds)) = command::receive(&conn, CALL) else { return };
    let mut line = Line { conn, said: Vec::new(), terminal: None };
    if line.conn.set_read_timeout(Some(CALL)).is_err() || line.conn.set_write_timeout(Some(CALL)).is_err() {
        return;
    }
    match take(person, &message, fds) {
        Ok(taken) => {
            // A call whose answer is not taken is not run.
            if line.say(&json!({"ok": true})).is_ok() {
                let status = taken.map_or(0, |taken| run(person, &mut line, taken).unwrap_or_else(|status| status));
                let _ = line.say(&json!({ "exit": status }));
            }
        }
        Err(why) => {
            let _ = line.say(&json!({ "error": why }));
        }
    }
}

/// One of the connections held, given back when dropped.
struct Held(Arc<AtomicUsize>);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Serves the socket of commands: the person's own programs outside a sandbox
/// alone, as the sessions'.
pub fn serve(person: Arc<Person>, listener: UnixListener) {
    let count = Arc::new(AtomicUsize::new(0));
    loop {
        let conn = match listener.accept() {
            Ok((conn, _)) => conn,
            Err(e) => {
                rouge_peer::log!("rouge-env: accepting: {e}");
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
        };
        match rouge_peer::caller(conn.as_fd()) {
            Ok(caller) if caller.uid() == person.uid && caller.is_user_unsandboxed() => {}
            _ => continue,
        }
        let held = Held(Arc::clone(&count));
        if count.fetch_add(1, Ordering::Relaxed) >= CONNECTIONS {
            continue;
        }
        let person = Arc::clone(&person);
        let made = std::thread::Builder::new().stack_size(512 << 10).spawn(move || {
            connection(&person, conn);
            drop(held);
        });
        if let Err(e) = made {
            rouge_peer::log!("rouge-env: a thread: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signals_without_a_pause_do_not_keep_a_command_beginning() {
        let (conn, mut service) = UnixStream::pair().unwrap();
        std::thread::spawn(move || while service.write_all(b"{\"signal\":10}\0").is_ok() {});
        let (done, heard) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut line = Line { conn, said: Vec::new(), terminal: None };
            // Never readable while its other end is open.
            let (never, _open) = UnixStream::pair().unwrap();
            let mut looks = 0;
            let look = || {
                looks += 1;
                false
            };
            let begun = until_begun(&mut line, &OwnedFd::from(never), look, Duration::from_millis(200));
            // No more looks for the signals.
            let _ = done.send((begun, looks < 20));
        });
        assert_eq!(heard.recv_timeout(Duration::from_secs(10)), Ok((Begun::Late, true)));
    }

    #[test]
    fn a_variable_that_podman_could_not_read_is_left_out() {
        let variables = HashMap::from([("LONG".to_owned(), "x".repeat(LINE)), ("SHORT".to_owned(), "y".to_owned())]);
        let mut file = variables_file(&variables).unwrap();
        std::io::Seek::rewind(&mut file).unwrap();
        let mut written = String::new();
        file.read_to_string(&mut written).unwrap();
        assert_eq!(written, "SHORT=y\n");
    }

    #[test]
    fn what_is_ended_while_it_starts_takes_what_it_started_along() {
        let (conn, _service) = UnixStream::pair().unwrap();
        let mut line = Line { conn, said: Vec::new(), terminal: None };
        let file = std::env::temp_dir().join(format!("rouge-env-started-{}", std::process::id()));
        let mut command = Command::new("/usr/bin/sh");
        command.arg("-c").arg(format!("sleep 60 & echo $! > {}; wait", file.display()));
        assert_eq!(finished(&mut line, &mut command, Duration::from_millis(500)).err(), Some(None));
        let child = std::fs::read_to_string(&file).unwrap().trim().to_owned();
        std::thread::sleep(Duration::from_millis(200));
        let runs = std::fs::read_to_string(format!("/proc/{child}/cmdline")).is_ok_and(|c| !c.is_empty());
        std::fs::remove_file(file).unwrap();
        assert!(!runs);
    }

    #[test]
    fn a_client_that_was_cut_off_says_nothing_of_the_command() {
        let status = |script: &str| Command::new("/usr/bin/sh").args(["-c", script]).status().unwrap();
        assert!(is_cut_off(status("kill -KILL $$")));
        assert!(is_cut_off(status("exit 125")));
        assert!(!is_cut_off(status("exit 0")));
        assert!(!is_cut_off(status("exit 1")));
    }

    #[test]
    fn a_commands_program_is_the_first_to_go_when_memory_runs_out() {
        let program = Program::start(Command::new("/usr/bin/sleep").arg("30")).unwrap();
        let score = std::fs::read_to_string(format!("/proc/{}/oom_score_adj", program.child.id())).unwrap();
        assert_eq!(score.trim(), "500");
    }

    #[test]
    fn one_app_has_32_places_and_all_have_64() {
        let held: Vec<Place> = (0..OF_ONE).map(|_| Place::of("a.b").unwrap()).collect();
        assert!(Place::of("a.b").is_none());
        let others: Vec<Place> =
            (0..MOST - OF_ONE).map(|n| Place::of(&format!("c.d{}", n / OF_ONE)).unwrap()).collect();
        assert!(Place::of("e.f").is_none());
        drop(held);
        assert!(Place::of("e.f").is_some());
        drop(others);
    }

    #[test]
    fn a_sandbox_with_no_install_or_smaller_than_the_app_is_not_taken() {
        let info = |more: &str| {
            format!("[Application]\nname=a.b\nrouge-app-install=no\n[Instance]\ninstance-id=42\n{more}[Context]\nsandbox=true\n")
        };
        assert_eq!(of_info(&info("rouge-app-install=a-b\n")), Some(("42".into(), "a-b".into())));
        assert_eq!(of_info(&info("")), None);
        assert_eq!(of_info(&info("rouge-app-install=a-b\nsandbox=true\n")), None);
    }
}
