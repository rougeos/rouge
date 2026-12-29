//! rouge-session: holds one terminal session inside an environment (spec 43,
//! "Terminal and the session keeper"; task T2354).
//!
//!     rouge-session --socket PATH --rows N --columns N [--name NAME] [-- COMMAND...]
//!
//! It runs a shell, or the command, at a terminal of its own and listens on the
//! socket for windows (`frame`). It reads what the program writes whether a
//! window is there or not, so a program is never stopped by one. It goes when
//! the program has ended, or when the session is ended.
//!
//! It takes no SIGHUP and no SIGTERM: a sign-out and a stop of the environment
//! send them to every process at once, and the holder ending at one would take
//! the terminal away from a program that is still saving. Its program gets them.
//!
//! Anything in the environment can connect to the socket. It can do as much by
//! changing the shell's start files.

#[path = "../frame.rs"]
#[allow(dead_code)]
mod frame;
mod keeper;
mod screen;

use keeper::Keeper;
use std::collections::BTreeMap;
use std::ffi::CStr;
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

/// Windows of one session at once, and connections that only ask or end.
const WINDOWS: usize = 8;
const CONNECTIONS: usize = 16;
/// Input that may wait for the program before windows are no longer read.
const INPUT: usize = 1 << 20;
/// While more than this waits for a window, the program's output is not read,
/// as a terminal's own slowness holds a program back.
const BEHIND: usize = 1 << 20;
/// A window that takes nothing for this long while it is behind is dropped, so
/// that it holds nobody back.
const STALLED: Duration = Duration::from_secs(5);
/// How long a program that is ended has, before it is killed.
const GRACE: Duration = Duration::from_secs(2);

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

/// Every process of the program's session, those in groups of their own too.
fn of_session(session: libc::pid_t) -> Vec<libc::pid_t> {
    let Ok(processes) = std::fs::read_dir("/proc") else { return Vec::new() };
    processes
        .filter_map(|p| p.ok()?.file_name().to_str()?.parse().ok())
        .filter(|pid: &libc::pid_t| {
            let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
            // After the name: state, parent, group, session.
            let fields = stat.rsplit_once(") ").map(|(_, rest)| rest).unwrap_or_default();
            fields.split(' ').nth(3).and_then(|s| s.parse().ok()) == Some(session)
        })
        .collect()
}

struct Connection {
    stream: UnixStream,
    reader: frame::Reader,
    /// What it is owed while it is no window.
    owed: Vec<u8>,
    window: bool,
    /// When it last took something, or had little waiting.
    moved: Instant,
}

/// What a connection asked for that is the holder's to do.
enum Did {
    Nothing,
    Attached,
    End,
    Gone,
}

fn take(c: &mut Connection, id: u64, keeper: &mut Keeper, name: &str, input: &mut Vec<u8>) -> Did {
    let mut bytes = [0; 65536];
    match c.stream.read(&mut bytes) {
        Ok(0) => return Did::Gone,
        Ok(n) => c.reader.push(&bytes[..n]),
        Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => return Did::Nothing,
        Err(_) => return Did::Gone,
    }
    let mut did = Did::Nothing;
    loop {
        let (kind, payload) = match c.reader.next() {
            Ok(Some(next)) => next,
            Ok(None) => return did,
            Err(()) => return Did::Gone,
        };
        match (kind, frame::read_size(&payload)) {
            (frame::ATTACH, Some((rows, columns))) if !c.window && keeper.windows() < WINDOWS => {
                keeper.attach(id, rows, columns);
                c.window = true;
                did = Did::Attached;
            }
            (frame::SIZE, Some((rows, columns))) if c.window => keeper.want(id, rows, columns),
            (frame::INPUT, _) if c.window => {
                keeper.typed(id);
                input.extend_from_slice(&payload);
            }
            (frame::INFO, _) => {
                let info = serde_json::json!({"name": name, "windows": keeper.windows()});
                c.owed.clear();
                frame::put(&mut c.owed, frame::INFO, info.to_string().as_bytes());
            }
            (frame::END, _) => return Did::End,
            _ => return Did::Gone,
        }
    }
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

fn hold(a: Asked) -> Result<(), String> {
    let (mut master, program) = terminal()?;
    resize(&master, (a.rows, a.columns));
    // Ignored before the program is there, which takes them again.
    // SAFETY: no conditions.
    unsafe {
        for signal in [libc::SIGHUP, libc::SIGTERM, libc::SIGINT] {
            libc::signal(signal, libc::SIG_IGN);
        }
    }
    let mut child = start(&a.command, &program)?;
    let pid = child.id() as libc::pid_t;
    // SAFETY: no conditions; the descriptor is ours alone.
    let ended = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) } as RawFd;
    if ended < 0 {
        return Err(last("pidfd"));
    }
    // SAFETY: as above.
    let ended = unsafe { OwnedFd::from_raw_fd(ended) };
    let at = |e: Error| format!("{}: {e}", a.socket.display());
    // Under another name until it listens: one that refuses is taken for left
    // behind by a holder that was killed, and removed.
    let new = a.socket.with_extension("new");
    let listener = UnixListener::bind(&new).map_err(at)?;
    // The folder it is in is what keeps others out; the person reaches it from
    // outside as another ID where the image has a user of its own.
    std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o666)).map_err(at)?;
    std::fs::rename(&new, &a.socket).map_err(at)?;
    listener.set_nonblocking(true).map_err(at)?;

    let mut keeper = Keeper::new(a.rows, a.columns, screen::Screen::new(screen::HISTORY, screen::FULL));
    let mut connections: BTreeMap<u64, Connection> = BTreeMap::new();
    let mut next = 0;
    let mut input = Vec::new();
    let mut size = (a.rows, a.columns);
    // When to give the true size again, and when to kill what is being ended.
    let (mut redraw, mut kill): (Option<Instant>, Option<Instant>) = (None, None);
    let status = loop {
        let want = |on: bool, what: i16| if on { what } else { 0 };
        // The windows that hold the program back, and since when the one that
        // is stuck longest.
        let now = Instant::now();
        let mut stuck: Option<Instant> = None;
        for (id, c) in &mut connections {
            if keeper.waiting(*id).is_some_and(|w| w.len() > BEHIND) {
                stuck = Some(stuck.map_or(c.moved, |s| s.min(c.moved)));
            } else {
                c.moved = now;
            }
        }
        let mut polled = vec![
            (master.as_raw_fd(), want(stuck.is_none(), libc::POLLIN) | want(!input.is_empty(), libc::POLLOUT)),
            (ended.as_raw_fd(), libc::POLLIN),
            (listener.as_raw_fd(), want(connections.len() < CONNECTIONS, libc::POLLIN)),
        ];
        let ids: Vec<u64> = connections.keys().copied().collect();
        for id in &ids {
            let c = &connections[id];
            let waits = !c.owed.is_empty() || keeper.waiting(*id).is_some_and(|w| !w.is_empty());
            polled.push((c.stream.as_raw_fd(), want(input.len() < INPUT, libc::POLLIN) | want(waits, libc::POLLOUT)));
        }
        let mut polled: Vec<libc::pollfd> =
            polled.into_iter().map(|(fd, events)| libc::pollfd { fd, events, revents: 0 }).collect();
        let timeout = [redraw, kill, stuck.map(|s| s + STALLED)]
            .iter()
            .flatten()
            .min()
            .map_or(-1, |d| d.saturating_duration_since(Instant::now()).as_millis() as i32 + 1);
        // SAFETY: as many as are named.
        if unsafe { libc::poll(polled.as_mut_ptr(), polled.len() as libc::nfds_t, timeout) } < 0 {
            if Error::last_os_error().kind() == ErrorKind::Interrupted {
                continue;
            }
            return Err(last("poll"));
        }
        let now = Instant::now();
        if redraw.is_some_and(|d| d <= now) {
            redraw = None;
            resize(&master, size);
        }
        if kill.is_some_and(|d| d <= now) {
            kill = None;
            of_session(pid).into_iter().for_each(|p| signal(p, libc::SIGKILL));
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
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                Err(_) => input.clear(),
            }
        }
        for (id, polled) in ids.iter().zip(&polled[3..]) {
            let Some(c) = connections.get_mut(id) else { continue };
            let mut there = true;
            if polled.revents & libc::POLLOUT != 0 {
                if !c.owed.is_empty() {
                    there = give(&mut c.stream, &mut c.owed);
                } else if let Some(waiting) = keeper.waiting(*id) {
                    let had = waiting.len();
                    there = give(&mut c.stream, waiting);
                    if waiting.len() < had {
                        c.moved = now;
                    }
                }
            }
            if there && polled.revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
                match take(c, *id, &mut keeper, &a.name, &mut input) {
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
                        // SAFETY: a descriptor that is open.
                        let front = unsafe { libc::tcgetpgrp(master.as_raw_fd()) };
                        for group in [pid, front] {
                            if group > 0 {
                                signal(-group, libc::SIGHUP);
                                signal(-group, libc::SIGCONT);
                            }
                        }
                        kill.get_or_insert(now + GRACE);
                    }
                    Did::Gone => there = false,
                }
            }
            if !there {
                keeper.detach(*id);
                connections.remove(id);
            }
        }
        let now = Instant::now();
        connections.retain(|id, c| {
            let holds = keeper.waiting(*id).is_some_and(|w| w.len() > BEHIND);
            let dropped = holds && now.duration_since(c.moved) >= STALLED;
            if dropped {
                keeper.detach(*id);
            }
            !dropped
        });
        // One that let too much wait is no window any more.
        connections.retain(|id, c| !c.window || keeper.attached(*id));
        if keeper.size() != size {
            size = keeper.size();
            if redraw.is_none() {
                resize(&master, size);
            }
        }
        if polled[2].revents & libc::POLLIN != 0
            && let Ok((stream, _)) = listener.accept()
            && stream.set_nonblocking(true).is_ok()
        {
            next += 1;
            connections
                .insert(next, Connection {
                    stream,
                    reader: Default::default(),
                    owed: Vec::new(),
                    window: false,
                    moved: now,
                });
        }
        if polled[1].revents != 0
            && let Some(status) = child.try_wait().map_err(|e| format!("the program: {e}"))?
        {
            break status;
        }
    };
    // Ended by the person: nothing of it stays.
    if kill.is_some() {
        of_session(pid).into_iter().for_each(|p| signal(p, libc::SIGKILL));
    }
    let _ = std::fs::remove_file(&a.socket);
    // What it wrote last, but not for ever: what it started may write on.
    let mut bytes = [0; 65536];
    for _ in 0..64 {
        match master.read(&mut bytes) {
            Ok(n) if n > 0 => keeper.output(&bytes[..n]),
            _ => break,
        }
    }
    keeper.ended(status.into_raw() as u32);
    let until = Instant::now() + GRACE;
    while !connections.is_empty() && Instant::now() < until {
        connections.retain(|id, c| match keeper.waiting(*id) {
            Some(waiting) => !waiting.is_empty() && give(&mut c.stream, waiting) && !waiting.is_empty(),
            None => false,
        });
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}

fn main() -> ExitCode {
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
