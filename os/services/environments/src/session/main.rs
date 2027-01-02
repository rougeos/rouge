//! rouge-session: holds one terminal session inside an environment (spec 43,
//! "Terminal and the session keeper"; task T2354).
//!
//!     rouge-session --socket PATH --rows N --columns N [--name NAME] [-- COMMAND...]
//!     rouge-session --run PROGRAM [WORD...]
//!     rouge-session --account NAME
//!
//! `--run` is how a linked app's command starts (spec 43 section 3): see `run`.
//! `--account` names the person in the environment's main container: see
//! `account.rs`.
//!
//! It runs a shell, or the command, at a terminal of its own and listens on the
//! socket for windows (`frame`). It reads what the program writes whether a
//! window is there or not, so a program is never stopped by one. It goes when
//! the program has ended, or when the session is ended.
//!
//! It ends at no SIGHUP and no SIGTERM: a sign-out and a stop of the
//! environment send them to every process at once, and the holder ending at one
//! would take the terminal away from a program that is still saving. Its program
//! gets them. A SIGTERM it takes note of, and holds nothing back from then on.
//!
//! Anything in the environment can connect to the socket. It can do as much by
//! changing the shell's start files.

mod account;
#[path = "../frame.rs"]
#[allow(dead_code)]
mod frame;
mod keeper;
mod screen;

use keeper::Keeper;
use std::collections::BTreeMap;
use std::ffi::{CStr, OsStr, OsString};
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{Duration, Instant};

/// Windows of one session at once.
const WINDOWS: usize = 8;
/// Connections that are no window at once. One more takes the place of the
/// oldest, so that however many say nothing, the next is heard.
const ASKERS: usize = 8;
/// Input that waits for the program: with this much, no more is taken.
const INPUT: usize = 1 << 20;
/// With more than this waiting for a window it is behind, and the program's
/// output is not read until less than half of it waits, as a terminal's own
/// slowness holds a program back.
const BEHIND: usize = 1 << 20;
/// A window that has been behind for this long is dropped, so that it holds
/// nobody back, however little by little it takes. One that only reads slowly
/// is behind for moments; the longest it has to make up is a whole replay, some
/// 5 MiB, at half a MiB a second.
const STALLED: Duration = Duration::from_secs(10);
/// How long a program that is ended has, before it is killed.
const GRACE: Duration = Duration::from_secs(2);
/// What is left after that is killed, and again this long after, as one may
/// start another while we look.
const AGAIN: Duration = Duration::from_millis(10);
/// Not for ever: one that the kernel holds does not go.
const KILLING: Duration = Duration::from_secs(1);
/// How long the terminal stays for what is left when the program was ended by a
/// signal, as at a stop or a sign-out: as long as a stop gives (`life::GRACE`).
const LINGER: Duration = Duration::from_secs(10);

struct Asked {
    socket: PathBuf,
    rows: u16,
    columns: u16,
    name: String,
    command: Vec<String>,
}

fn asked(mut words: impl Iterator<Item = String>) -> Option<Asked> {
    let mut a = Asked { socket: PathBuf::new(), rows: 24, columns: 80, name: String::new(), command: Vec::new() };
    while let Some(word) = words.next() {
        match word.as_str() {
            "--" => {
                a.command = words.collect();
                break;
            }
            "--socket" => a.socket = words.next()?.into(),
            "--rows" => a.rows = words.next()?.parse().ok().filter(|&n| n > 0)?,
            "--columns" => a.columns = words.next()?.parse().ok().filter(|&n| n > 0)?,
            "--name" => a.name = words.next()?,
            _ => return None,
        }
    }
    (!a.socket.as_os_str().is_empty()).then_some(a)
}

fn last(what: &str) -> String {
    format!("{what}: {}", Error::last_os_error())
}

/// The two ends of a new terminal. The second stays open here as long as the
/// holder runs, so that the first never reports an end while the program only
/// has closed it for a moment.
fn terminal() -> Result<(File, File), String> {
    // SAFETY: the new descriptor is ours alone.
    let fd = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(last("a terminal"));
    }
    // SAFETY: as above.
    let holder = File::from(unsafe { OwnedFd::from_raw_fd(fd) });
    let mut name = [0; 128];
    // SAFETY: a descriptor that is open, and as much room as is named.
    let failed = unsafe {
        libc::grantpt(fd) < 0 || libc::unlockpt(fd) < 0 || libc::ptsname_r(fd, name.as_mut_ptr(), name.len()) != 0
    };
    if failed {
        return Err(last("a terminal"));
    }
    // SAFETY: ptsname_r ended it with a NUL.
    let name = unsafe { CStr::from_ptr(name.as_ptr()) }.to_string_lossy().into_owned();
    // Not the holder's own terminal, which a session leader would otherwise take
    // it for, and could then not give it to the program.
    let program = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(&name)
        .map_err(|e| format!("{name}: {e}"))?;
    // SAFETY: as above.
    if unsafe { libc::fcntl(fd, libc::F_SETFL, libc::O_NONBLOCK) } < 0 {
        return Err(last("a terminal"));
    }
    Ok((holder, program))
}

fn resize(terminal: &File, (rows, columns): (u16, u16)) {
    let size = libc::winsize { ws_row: rows, ws_col: columns, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: a descriptor that is open and a size that lives through the call.
    unsafe { libc::ioctl(terminal.as_raw_fd(), libc::TIOCSWINSZ, &size) };
}

/// The program, at the terminal, as a session of its own.
fn start(command: &[String], program: &File) -> Result<std::process::Child, String> {
    let shell = || if Path::new("/bin/bash").exists() { "/bin/bash" } else { "/bin/sh" };
    let mut run = match command.split_first() {
        Some((first, rest)) => {
            let mut run = Command::new(first);
            run.args(rest);
            run
        }
        None => {
            let shell = shell();
            let mut run = Command::new(shell);
            // A dash first: a login shell.
            run.arg0(format!("-{}", &shell[5..])).env("SHELL", shell);
            run
        }
    };
    let end = || program.try_clone().map(Stdio::from).map_err(|e| format!("a terminal: {e}"));
    run.stdin(end()?).stdout(end()?).stderr(end()?);
    // SAFETY: only calls that may be made between fork and exec.
    unsafe {
        run.pre_exec(|| {
            for signal in [libc::SIGHUP, libc::SIGTERM, libc::SIGINT, libc::SIGQUIT, libc::SIGPIPE] {
                libc::signal(signal, libc::SIG_DFL);
            }
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY, 0) < 0 {
                return Err(Error::last_os_error());
            }
            Ok(())
        })
    };
    run.spawn().map_err(|e| format!("the program: {e}"))
}

fn signal(pid: libc::pid_t, what: i32) {
    // SAFETY: no conditions.
    unsafe { libc::kill(pid, what) };
}

/// Whether a SIGTERM has come, and what it wakes the holder through.
static TOLD: AtomicBool = AtomicBool::new(false);
static WAKE: AtomicI32 = AtomicI32::new(-1);

extern "C" fn told(_: libc::c_int) {
    TOLD.store(true, Ordering::Relaxed);
    // SAFETY: one byte that lives through the call; a full pipe says it already.
    unsafe { libc::write(WAKE.load(Ordering::Relaxed), b"t".as_ptr().cast(), 1) };
}

/// Every process of the program's session that still runs, those in groups of
/// their own too.
fn of_session(session: libc::pid_t) -> Vec<libc::pid_t> {
    let Ok(processes) = std::fs::read_dir("/proc") else { return Vec::new() };
    processes
        .filter_map(|p| p.ok()?.file_name().to_str()?.parse().ok())
        .filter(|pid: &libc::pid_t| {
            // As bytes: a name need not be UTF-8.
            let stat = std::fs::read(format!("/proc/{pid}/stat")).unwrap_or_default();
            let stat = String::from_utf8_lossy(&stat);
            // After the name: state, parent, group, session.
            let fields = stat.rsplit_once(") ").map(|(_, rest)| rest).unwrap_or_default();
            !fields.starts_with('Z') && fields.split(' ').nth(3).and_then(|s| s.parse().ok()) == Some(session)
        })
        .collect()
}

struct Connection {
    stream: UnixStream,
    reader: frame::Reader,
    /// What it is owed while it is no window.
    owed: Vec<u8>,
    window: bool,
    /// It asked for the end, and hears of it when the stream ends.
    ends: bool,
    /// Since when more than `BEHIND` has waited for it.
    behind: Option<Instant>,
}

/// What a connection asked for that is the holder's to do.
enum Did {
    Nothing,
    Attached,
    End,
    Gone,
}

/// Reads what a connection has sent. False: it is gone.
fn take(c: &mut Connection) -> bool {
    let mut bytes = [0; 65536];
    match c.stream.read(&mut bytes) {
        Ok(0) => false,
        Ok(n) => {
            c.reader.push(&bytes[..n]);
            true
        }
        Err(e) => matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted),
    }
}

/// Does what has been read asks, as far as it may be done now: input that
/// finds no room stays where it is, with all behind it.
fn heed(c: &mut Connection, id: u64, keeper: &mut Keeper, name: &str, input: &mut Vec<u8>) -> Did {
    let mut did = Did::Nothing;
    // What is no window has no input to send: looked at whatever waits.
    while !c.window || input.len() < INPUT || !c.reader.is_input() {
        let (kind, payload) = match c.reader.next() {
            Ok(Some(next)) => next,
            Ok(None) => break,
            Err(()) => return Did::Gone,
        };
        match (kind, frame::read_size(&payload)) {
            (frame::ATTACH | frame::ATTACH_SIZED, Some((rows, columns)))
                if !c.window && c.owed.is_empty() && keeper.windows() < WINDOWS =>
            {
                keeper.attach(id, rows, columns, kind == frame::ATTACH_SIZED);
                c.window = true;
                did = Did::Attached;
            }
            (frame::SIZE, Some((rows, columns))) if c.window => keeper.want(id, rows, columns),
            (frame::INPUT, _) if c.window => {
                if !payload.is_empty() {
                    keeper.typed(id);
                    input.extend_from_slice(&payload);
                }
            }
            // One answer: a window's stream takes none between its frames.
            (frame::INFO, _) if !c.window => {
                if c.owed.is_empty() {
                    let info = serde_json::json!({"name": name, "windows": keeper.windows()});
                    frame::put(&mut c.owed, frame::INFO, info.to_string().as_bytes());
                }
            }
            (frame::END, _) => return Did::End,
            _ => return Did::Gone,
        }
    }
    did
}

/// Writes what waits, as much as is taken now. False: the connection is gone.
fn give(stream: &mut UnixStream, waiting: &mut Vec<u8>) -> bool {
    match stream.write(waiting) {
        Ok(n) => {
            waiting.drain(..n);
            true
        }
        Err(e) => matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted),
    }
}

fn want(on: bool, what: i16) -> i16 {
    if on { what } else { 0 }
}

/// `poll`, until `until` at the latest.
fn wait(polled: &mut [libc::pollfd], until: Option<Instant>) -> Result<(), String> {
    let timeout = until.map_or(-1, |d| d.saturating_duration_since(Instant::now()).as_millis() as i32 + 1);
    // SAFETY: as many as are named.
    if unsafe { libc::poll(polled.as_mut_ptr(), polled.len() as libc::nfds_t, timeout) } < 0
        && Error::last_os_error().kind() != ErrorKind::Interrupted
    {
        return Err(last("poll"));
    }
    Ok(())
}

/// The socket, listening at its name.
fn listen(at: &Path) -> Result<UnixListener, String> {
    let said = |e: Error| format!("{}: {e}", at.display());
    // Under another name until it listens: one that refuses is taken for left
    // behind by a holder that was killed, and removed.
    let new = at.with_extension("new");
    let made = UnixListener::bind(&new).and_then(|listener| {
        // The folder it is in is what keeps others out; the person reaches it
        // from outside as another ID where the image has a user of its own.
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o666))?;
        listener.set_nonblocking(true)?;
        std::fs::rename(&new, at)?;
        Ok(listener)
    });
    if made.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    made.map_err(said)
}

/// The program, and what tells that it has ended.
fn program_at(command: &[String], program: &File) -> Result<(std::process::Child, OwnedFd), String> {
    let mut child = start(command, program)?;
    // SAFETY: no conditions; the descriptor is ours alone.
    let ended = unsafe { libc::syscall(libc::SYS_pidfd_open, child.id() as libc::pid_t, 0) } as RawFd;
    if ended < 0 {
        let failed = last("pidfd");
        let _ = child.kill();
        let _ = child.wait();
        return Err(failed);
    }
    // SAFETY: as above.
    Ok((child, unsafe { OwnedFd::from_raw_fd(ended) }))
}

/// The session, from the start of its program to its end.
///
/// Whom it hears: a connection that is no window, always, until it has asked
/// for the end; a window, while less than `INPUT` waits for the program. One that has gone and is not being read
/// is dropped with what it sent, and so is what a window that was dropped had
/// sent.
///
/// What holds the program back: a window that is behind. Nothing does once the
/// session is being ended, the program has ended, or a SIGTERM has come, as at a
/// stop or a sign-out: what saves may write. A window that is behind is dropped
/// all the same, after `STALLED` or with too much waiting (`keeper::WAITING`).
///
/// When it ends: when its program has, at once. Two things keep the terminal
/// longer for what else is in the program's session: `END`, after which each
/// has `GRACE` and is then killed; and a program that was ended by a signal, or
/// that ended after a SIGTERM to the holder, after which they have `LINGER` and
/// are left alone.
///
/// Every deadline is judged by the time at the end of a round, and one that has
/// passed stays in what `poll` waits for, so that it returns at once: none is
/// lost between the two.
fn hold(a: Asked) -> Result<(), String> {
    let (mut master, program) = terminal()?;
    resize(&master, (a.rows, a.columns));
    let (woken, wake) = UnixStream::pair().map_err(|e| format!("a pipe: {e}"))?;
    wake.set_nonblocking(true).map_err(|e| format!("a pipe: {e}"))?;
    WAKE.store(wake.as_raw_fd(), Ordering::Relaxed);
    // Before the program is there, which takes them again.
    // SAFETY: the handler makes one call that a handler may make.
    unsafe {
        libc::signal(libc::SIGHUP, libc::SIG_IGN);
        libc::signal(libc::SIGINT, libc::SIG_IGN);
        let handler: extern "C" fn(libc::c_int) = told;
        libc::signal(libc::SIGTERM, handler as libc::sighandler_t);
    }
    // Before the program: a holder with no socket starts none.
    let listener = listen(&a.socket)?;
    let (mut child, pidfd) = program_at(&a.command, &program).inspect_err(|_| {
        let _ = std::fs::remove_file(&a.socket);
    })?;
    let pid = child.id() as libc::pid_t;

    let mut keeper = Keeper::new(a.rows, a.columns, screen::Screen::new(screen::HISTORY, screen::FULL, (a.rows, a.columns)));
    let mut connections: BTreeMap<u64, Connection> = BTreeMap::new();
    let mut next = 0;
    let mut input = Vec::new();
    let mut size = (a.rows, a.columns);
    // When to give the true size again.
    let mut redraw: Option<Instant> = None;
    // How the program ended, whether `END` was asked for, until when the
    // terminal stays for what is left of the session, and after `END` when
    // that is killed next.
    let mut exited: Option<std::process::ExitStatus> = None;
    let mut ending = false;
    let mut until: Option<Instant> = None;
    let mut kill: Option<Instant> = None;
    let status = loop {
        // The windows that hold the program back, and since when the one that
        // has done so longest.
        let now = Instant::now();
        let mut stuck: Option<Instant> = None;
        for (id, c) in &mut connections {
            let waiting = keeper.waiting(*id).map_or(0, |w| w.len());
            if waiting > BEHIND {
                c.behind.get_or_insert(now);
            } else if waiting <= BEHIND / 2 {
                c.behind = None;
            }
            if let Some(since) = c.behind {
                stuck = Some(stuck.map_or(since, |s| s.min(since)));
            }
        }
        // What is being ended, or may be, is not held back: it has to write and go.
        let told = TOLD.load(Ordering::Relaxed);
        let read = stuck.is_none() || ending || exited.is_some() || told;
        let mut polled = vec![
            (master.as_raw_fd(), want(read, libc::POLLIN) | want(!input.is_empty(), libc::POLLOUT)),
            (if exited.is_none() { pidfd.as_raw_fd() } else { -1 }, libc::POLLIN),
            (listener.as_raw_fd(), libc::POLLIN),
            // Never read, so left out once it has said what it says.
            (if told { -1 } else { woken.as_raw_fd() }, libc::POLLIN),
        ];
        let ids: Vec<u64> = connections.keys().copied().collect();
        for id in &ids {
            let c = &connections[id];
            let waits = !c.owed.is_empty() || keeper.waiting(*id).is_some_and(|w| !w.is_empty());
            // Not one that asked for the end: it has said what it had to, and
            // what it sent with that is all that is looked at.
            let hears = !c.ends && (!c.window || input.len() < INPUT);
            polled.push((c.stream.as_raw_fd(), want(hears, libc::POLLIN) | want(waits, libc::POLLOUT)));
        }
        let mut polled: Vec<libc::pollfd> =
            polled.into_iter().map(|(fd, events)| libc::pollfd { fd, events, revents: 0 }).collect();
        // Nothing tells that the last of the session has gone: looked for.
        let look = exited.map(|_| now + Duration::from_millis(20));
        let stalled = stuck.filter(|_| !read).map(|s| s + STALLED);
        let due = exited.and(until);
        wait(&mut polled, [redraw, kill, due, stalled, look].into_iter().flatten().min())?;
        let now = Instant::now();
        if redraw.is_some_and(|d| d <= now) {
            redraw = None;
            resize(&master, size);
        }
        // The program's output, one read a round, so that windows are heard
        // while it writes without end.
        if polled[0].revents & libc::POLLIN != 0 {
            let mut bytes = [0; 65536];
            if let Ok(n) = master.read(&mut bytes) {
                keeper.output(&bytes[..n]);
            }
        }
        if polled[0].revents & libc::POLLOUT != 0 {
            match master.write(&input) {
                Ok(n) => drop(input.drain(..n)),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                Err(_) => input.clear(),
            }
        }
        for (id, polled) in ids.iter().zip(&polled[4..]) {
            // A window that was dropped, by the output just read or by another
            // that attached: what it sent is not heeded.
            if connections.get(id).is_some_and(|c| c.window && !keeper.attached(*id)) {
                connections.remove(id);
            }
            let Some(c) = connections.get_mut(id) else { continue };
            let mut there = true;
            if polled.revents & libc::POLLOUT != 0 {
                if !c.owed.is_empty() {
                    there = give(&mut c.stream, &mut c.owed);
                } else if let Some(waiting) = keeper.waiting(*id) {
                    there = give(&mut c.stream, waiting);
                }
            }
            // A hang-up is told whether asked for or not.
            if there && polled.revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
                there = polled.events & libc::POLLIN != 0 && take(c);
            }
            // Also when nothing came: what waited for room may have it now.
            match heed(c, *id, &mut keeper, &a.name, &mut input) {
                Did::Nothing => {}
                Did::Attached => {
                    if keeper.needs_redraw() {
                        // A size that changes is what makes it draw anew.
                        let (rows, columns) = keeper.size();
                        resize(&master, (if rows > 1 { rows - 1 } else { 2 }, columns));
                        redraw = Some(now + Duration::from_millis(50));
                    }
                }
                Did::End => {
                    c.ends = true;
                    if !ending {
                        ending = true;
                        kill = Some(now + GRACE);
                        until = Some(now + GRACE + KILLING);
                        for process in of_session(pid) {
                            signal(process, libc::SIGHUP);
                            signal(process, libc::SIGCONT);
                        }
                    }
                }
                Did::Gone => there = false,
            }
            if !there {
                keeper.detach(*id);
                connections.remove(id);
            }
        }
        connections.retain(|id, c| {
            let dropped = c.behind.is_some_and(|b| now.duration_since(b) >= STALLED)
                && keeper.waiting(*id).is_some_and(|w| w.len() > BEHIND / 2);
            if dropped {
                keeper.detach(*id);
            }
            !dropped
        });
        // One that let too much wait is no window any more.
        connections.retain(|id, c| !c.window || keeper.attached(*id));
        keeper.announce();
        if keeper.size() != size {
            size = keeper.size();
            if redraw.is_none() {
                resize(&master, size);
            }
        }
        if polled[2].revents & libc::POLLIN != 0 {
            match listener.accept() {
                Ok((stream, _)) if stream.set_nonblocking(true).is_ok() => {
                    let full = connections.values().filter(|c| !c.window).count() >= ASKERS;
                    // One that asked for the end hears of it by the end of its
                    // stream: it never makes room.
                    let oldest = connections.iter().find(|(_, c)| !c.window && !c.ends).map(|(id, _)| *id);
                    if full && let Some(oldest) = oldest {
                        connections.remove(&oldest);
                    }
                    next += 1;
                    let new = Connection {
                        stream,
                        reader: Default::default(),
                        owed: Vec::new(),
                        window: false,
                        ends: false,
                        behind: None,
                    };
                    // With no room to be made, the new one is closed.
                    if !full || oldest.is_some() {
                        connections.insert(next, new);
                    }
                }
                // Out of descriptors, say: waited out, not spun on.
                Err(e) if e.kind() != ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
                _ => {}
            }
        }
        if polled[1].revents != 0
            && let Some(status) = child.try_wait().map_err(|e| format!("the program: {e}"))?
        {
            exited = Some(status);
            if !ending && (status.signal().is_some() || TOLD.load(Ordering::Relaxed)) {
                until = Some(now + LINGER);
            }
        }
        // The time now, not from before all that this round did.
        let now = Instant::now();
        if kill.is_some_and(|k| k <= now) {
            of_session(pid).into_iter().for_each(|p| signal(p, libc::SIGKILL));
            kill = Some(now + AGAIN);
        }
        if let Some(status) = exited
            && (until.is_none_or(|u| u <= now) || of_session(pid).is_empty())
        {
            break status;
        }
    };
    let _ = std::fs::remove_file(&a.socket);
    // What it wrote last, but not for ever: what it started may write on.
    let (mut rest, mut bytes) = (Vec::new(), [0; 65536]);
    for _ in 0..64 {
        match master.read(&mut bytes) {
            Ok(n) if n > 0 => rest.extend_from_slice(&bytes[..n]),
            _ => break,
        }
    }
    keeper.ended(&rest, status.into_raw() as u32);
    // The windows have a while to take it. Whoever asked for the end hears of
    // it now, by the end of its stream.
    connections.retain(|_, c| c.window);
    let limit = Instant::now() + STALLED;
    while !connections.is_empty() && Instant::now() < limit {
        let mut polled: Vec<libc::pollfd> = connections
            .values()
            .map(|c| libc::pollfd { fd: c.stream.as_raw_fd(), events: libc::POLLOUT, revents: 0 })
            .collect();
        wait(&mut polled, Some(limit))?;
        connections.retain(|id, c| {
            keeper.waiting(*id).is_some_and(|waiting| give(&mut c.stream, waiting) && !waiting.is_empty())
        });
    }
    Ok(())
}

/// A linked app's command, as a child of this one, which stays until it ends.
/// It was started with the variable that marks the command, and shows it
/// whatever the program keeps of its variables and whichever user it runs as:
/// what the program starts is found by its parent. Gives the program's status,
/// as `podman exec` gives it.
fn run(program: &OsStr, words: impl Iterator<Item = OsString>) -> u8 {
    // What a child of the command's leaves behind stays below this one.
    // SAFETY: no conditions.
    unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1) };
    // What a terminal or the program's group is sent is the program's: the
    // service sends the app's to it. All that can be ignored is, but the one
    // that tells of children.
    let ignorable = || (1..=64).filter(|&s| ![libc::SIGKILL, libc::SIGSTOP, libc::SIGCHLD].contains(&s));
    for signal in ignorable() {
        // SAFETY: no handler of ours.
        unsafe { libc::signal(signal, libc::SIG_IGN) };
    }
    let mut command = Command::new(program);
    command.args(words);
    // SAFETY: only calls that may be made between fork and exec.
    unsafe {
        command.pre_exec(move || {
            for signal in ignorable() {
                libc::signal(signal, libc::SIG_DFL);
            }
            Ok(())
        })
    };
    let child = match command.spawn() {
        Ok(child) => child.id() as libc::pid_t,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{}: {e}", program.display());
            return if e.kind() == ErrorKind::NotFound { 127 } else { 126 };
        }
    };
    loop {
        let mut status = 0;
        // SAFETY: as much room as the call writes.
        let ended = unsafe { libc::waitpid(-1, &mut status, 0) };
        if ended == child {
            return if libc::WIFSIGNALED(status) {
                (128 + libc::WTERMSIG(status)) as u8
            } else {
                libc::WEXITSTATUS(status) as u8
            };
        }
        if ended < 0 && Error::last_os_error().kind() != ErrorKind::Interrupted {
            return 126;
        }
    }
}

fn main() -> ExitCode {
    let mut words = std::env::args_os().skip(1);
    let first = words.next();
    if first.as_ref().is_some_and(|w| w == "--account") {
        let Some(name) = words.next().and_then(|n| n.into_string().ok()) else { return ExitCode::from(2) };
        return match account::add(Path::new("/etc/passwd"), &name) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                let _ = writeln!(std::io::stderr(), "rouge-session: /etc/passwd: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if first.is_some_and(|w| w == "--run") {
        let Some(program) = words.next() else { return ExitCode::from(2) };
        return ExitCode::from(run(&program, words));
    }
    let Some(asked) = asked(std::env::args().skip(1)) else {
        let _ = writeln!(std::io::stderr(), "usage: rouge-session --socket PATH --rows N --columns N [--name NAME] [-- COMMAND...]");
        return ExitCode::from(2);
    };
    match hold(asked) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "rouge-session: {e}");
            ExitCode::FAILURE
        }
    }
}
