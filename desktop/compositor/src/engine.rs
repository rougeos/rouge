//! fcitx5, started and ended by us, and its two connections (T1922, piece 2;
//! docs/proposals/input-methods.md, sections 2, 9 and 10). What is said on them is engine_line.rs's, what
//! it may do engine_limits.rs's, and when a key is asked about typing.rs's.
//!
//! - **It is ours alone.** It finds a socket that is there until it has come twice, and what comes from
//!   another process is closed unread. Which process that is, the kernel says of the connection itself
//!   (`is_ours`).
//! - **Nothing here waits for it,** nor for whatever else is at the socket's place, nor for its end. In one
//!   turn of the event loop a connection is read once, and what is left waits for the next. Once it has ended
//!   all that is left is read.
//! - **Every start has a number.** What the loop still has of an earlier one is told by it and dropped.
//! - **One way to end:** the `Engine` is dropped, and with it the process, the connections, the socket and
//!   what the loop has of them. That it ended by itself, said what can't be used or was not ready in time
//!   goes to `Comp::typing_ended`, which starts the next one. One that is only not needed any more (`leaves`)
//!   writes down what it learned first, and has `LEAVES_WITHIN` for that.
//! - **What it learned** is in one folder, which goes when the person asks for it (`unlearns`), once it has ended.
//! - Its output is thrown away, so that nothing typed is in a log by it.

use std::{
    io::{ErrorKind, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd, RawFd},
        unix::{
            fs::MetadataExt,
            net::{UnixListener, UnixStream},
            process::CommandExt,
        },
    },
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};

use smithay::reexports::calloop::{
    Interest, LoopHandle, Mode, PostAction, RegistrationToken,
    generic::Generic,
    timer::{TimeoutAction, Timer},
};

use crate::{
    engine_limits::{self, SETTINGS},
    engine_line::{Line, Told},
    record,
    shell::above_stdio,
    socket_file::ControlFile,
    state::Comp,
    test_hooks::{self, Hook},
    typing::Key,
};

/// How long it has from its start until it types. It takes 0.05 s.
const READY_WITHIN: Duration = Duration::from_secs(5);
/// How long it has to end by itself once its connections have closed. It takes 0.01 s.
const LEAVES_WITHIN: Duration = Duration::from_secs(1);
/// How often its folder is tried to be removed, `AGAIN` apart: one that was killed may still write there.
const TRIES: u32 = 20;
const AGAIN: Duration = Duration::from_millis(50);
/// How much is read at once.
const CHUNK: usize = 16 << 10;
/// Its place among what is ended when memory is short: before the apps, since its next start costs a word.
const ENDS_EARLY: &std::ffi::CStr = c"600";

pub struct Engine {
    /// Of this start (`Typing::starts`).
    pub number: u32,
    handle: LoopHandle<'static, Comp>,
    /// There until this is dropped.
    child: Option<Child>,
    line: Line,
    conns: Vec<Conn>,
    /// The socket's file, until both connections are there.
    socket: Option<(ControlFile, RegistrationToken)>,
    /// What the loop has of it besides: its end, and the time that it has to be ready.
    end: Option<RegistrationToken>,
    clock: Option<RegistrationToken>,
    /// It ends by itself, for its connections close.
    is_leaving: bool,
    /// Done once it has ended.
    then: Option<Then>,
}

/// What is done on a thread that waits for the end of one.
pub type Then = Box<dyn FnOnce() + Send>;

/// What one read of a connection found.
#[derive(PartialEq)]
enum Found {
    Something,
    Nothing,
    End,
}

struct Conn {
    stream: UnixStream,
    reads: RegistrationToken,
    /// There while it did not take all that it was sent.
    writes: Option<RegistrationToken>,
}

impl Drop for Engine {
    fn drop(&mut self) {
        let tokens = [self.socket.take().map(|(_, token)| token), self.end.take(), self.clock.take()];
        let of_conns = self.conns.drain(..).flat_map(|conn| [Some(conn.reads), conn.writes]);
        for token in tokens.into_iter().chain(of_conns).flatten() {
            self.handle.remove(token);
        }
        // What it runs in ends with the process that we started (`--die-with-parent`). The kernel may take its
        // time over that, and has it on a thread that waits for nothing else.
        if let Some(mut child) = self.child.take() {
            let (is_leaving, then) = (self.is_leaving, self.then.take());
            if !is_leaving {
                let _ = child.kill();
            }
            on_its_thread(move || {
                if is_leaving {
                    if let Ok(process) = process(child.id()) {
                        let mut end = libc::pollfd { fd: process.as_raw_fd(), events: libc::POLLIN, revents: 0 };
                        // SAFETY: reads and writes the one that it is given.
                        unsafe { libc::poll(&mut end, 1, LEAVES_WITHIN.as_millis() as i32) };
                    }
                    let _ = child.kill();
                }
                let _ = child.wait();
                if let Some(then) = then {
                    then();
                }
            });
        }
    }
}

/// What may take its time. What it was given is dropped if there can be no thread.
pub fn on_its_thread(does: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name("typing-end".into()).stack_size(64 << 10).spawn(does);
}

/// The folder that has the one of what it learned (`WORDS`), which is the person's alone.
fn data() -> std::io::Result<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let data = folder("XDG_DATA_HOME").or_else(|| folder("HOME").map(|home| home.join(".local/share")));
    data.ok_or_else(|| std::io::Error::other("no folder for the learned words"))
}

const WORDS: &str = "fcitx5";

/// What it has learned is removed. None of it may run.
pub fn unlearns() -> std::io::Result<()> {
    let words = data()?.join(WORDS);
    let mut tries = 0;
    loop {
        tries += 1;
        // (No link is followed.)
        match std::fs::remove_dir_all(&words) {
            Err(e) if e.kind() == ErrorKind::DirectoryNotEmpty && tries < TRIES => std::thread::sleep(AGAIN),
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => return Ok(()),
        }
    }
}

impl Engine {
    /// Of its methods the one that makes nothing of the keys. (The first in its settings, `SETTINGS`.)
    pub const PLAIN: &str = "keyboard-us";

    /// Starts it, with the method that it types with. Err: why it can't be started.
    pub fn start(handle: &LoopHandle<'static, Comp>, number: u32, method: &'static str) -> std::io::Result<Engine> {
        let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
        // SAFETY: it cannot fail.
        let person = unsafe { libc::geteuid() };
        let runtime = folder("XDG_RUNTIME_DIR").ok_or_else(|| std::io::Error::other("no runtime folder"))?;
        let words = record::private(&data()?, WORDS, person).map_err(std::io::Error::other)?;
        let ours = record::own(&runtime, person).map_err(std::io::Error::other)?;
        // The folder is ours alone, so what is there was left by a compositor that was killed. It is not asked
        // whether it still listens: that can wait for ever. Nor is the mask for new files changed, which other
        // threads have too.
        let path = ours.join("typing");
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path)?;
        let made = std::fs::symlink_metadata(&path)?;
        let file = ControlFile { path, id: (made.dev(), made.ino()) };
        listener.set_nonblocking(true)?;

        let settings = SETTINGS.map(|(_, text)| readable(text.as_bytes()));
        let settings: Vec<OwnedFd> = settings.into_iter().collect::<std::io::Result<_>>()?;
        let settings: [OwnedFd; SETTINGS.len()] = settings.try_into().map_err(|_| std::io::Error::other("a setting is missing"))?;
        let filter = readable(&engine_limits::filter())?;
        let settings_fds = settings.each_ref().map(AsRawFd::as_raw_fd);
        let passed: Vec<RawFd> = settings_fds.into_iter().chain([filter.as_raw_fd()]).collect();

        // (The check puts a program of its own in its place, which gets the same arguments.)
        let mut cmd = Command::new(test_hooks::var_os(Hook::Engine).unwrap_or(engine_limits::BWRAP.into()));
        cmd.args(engine_limits::arguments(&file.path, &words, settings_fds, filter.as_raw_fd()));
        cmd.env_clear().stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        crate::session::unblock_signals_in_child(&mut cmd);
        // SAFETY: only async-signal-safe calls between fork and exec.
        unsafe {
            cmd.pre_exec(move || {
                for fd in &passed {
                    if libc::fcntl(*fd, libc::F_SETFD, 0) < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                let place = libc::open(c"/proc/self/oom_score_adj".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
                libc::write(place, ENDS_EARLY.as_ptr().cast(), ENDS_EARLY.count_bytes());
                engine_limits::limits()
            });
        }
        let child = cmd.spawn()?;
        // From here on it ends with this, whatever fails.
        let pid = child.id();
        let mut engine = Engine { number, handle: handle.clone(), child: Some(child), line: Line::new(method), conns: Vec::new(), socket: None, end: None, clock: None, is_leaving: false, then: None };

        let insert = |e: smithay::reexports::calloop::Error| std::io::Error::other(e.to_string());
        let end = handle.insert_source(Generic::new(process(pid)?, Interest::READ, Mode::Level), move |_, _, state| {
            state.engine_ends(number, "its program has gone");
            Ok(PostAction::Remove)
        });
        engine.end = Some(end.map_err(|e| insert(e.error))?);
        let clock = handle.insert_source(Timer::from_duration(READY_WITHIN), move |_, _, state| {
            if state.typing.engine(number).is_some_and(|engine| !engine.line.is_ready()) {
                state.typing_ended("it was not ready in time");
            }
            TimeoutAction::Drop
        });
        engine.clock = Some(clock.map_err(|e| insert(e.error))?);
        let comes = handle.insert_source(Generic::new(listener, Interest::READ, Mode::Level), move |_, listener, state| {
            let Some(engine) = state.typing.engine(number) else { return Ok(PostAction::Remove) };
            match listener.accept() {
                Ok((stream, _)) => {
                    if is_ours(&stream, pid)
                        && let Err(e) = engine.takes(stream)
                    {
                        state.typing_ended(&format!("its connection can't be used: {e}"));
                    }
                }
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                // No descriptor is left, say. It would be told of that without end; the clock runs.
                Err(_) => return Ok(PostAction::Remove),
            }
            Ok(PostAction::Continue)
        });
        engine.socket = Some((file, comes.map_err(|e| insert(e.error))?));
        Ok(engine)
    }

    /// Whether it types already (for the check).
    pub fn is_ready(&self) -> bool {
        self.line.is_ready()
    }

    /// One more connection of its own. With the last one the socket goes.
    fn takes(&mut self, stream: UnixStream) -> std::io::Result<()> {
        stream.set_nonblocking(true)?;
        let Some(conn) = self.line.joins() else { return Ok(()) };
        let number = self.number;
        let ear = Generic::new(stream.try_clone()?, Interest::READ, Mode::Level);
        let reads = self.handle.insert_source(ear, move |_, _, state| {
            if state.engine_hears(number, conn) == Found::End {
                state.engine_ends(number, "its connection has closed");
            }
            Ok(PostAction::Continue)
        });
        self.conns.push(Conn { stream, reads: reads.map_err(|e| std::io::Error::other(e.error.to_string()))?, writes: None });
        if self.conns.len() == Line::CONNECTIONS
            && let Some((_file, token)) = self.socket.take()
        {
            self.handle.remove(token);
        }
        Ok(())
    }

    pub fn asks(&mut self, number: u64, key: Key, is_sensitive: bool) -> Result<(), String> {
        self.line.asks(number, key, is_sensitive)?;
        self.writes()
    }

    pub fn forgets(&mut self) {
        self.line.forgets();
    }

    /// Another of its methods, from the next key on.
    pub fn turns(&mut self, method: &'static str) -> Result<(), String> {
        self.line.turns(method)?;
        self.writes()
    }

    /// It writes down what it has learned.
    pub fn saves(&mut self) -> Result<(), String> {
        self.line.saves()?;
        self.writes()
    }

    /// Nobody needs it any more. As its connections close it does the same, and ends.
    /// `then`: once it has ended.
    pub fn leaves(mut self, then: Option<Then>) {
        (self.is_leaving, self.then) = (true, then);
    }

    /// Reads once. `told`: what came of it, up to what can't be read too.
    fn hears(&mut self, conn: usize, told: &mut Vec<Told>) -> Result<Found, String> {
        let mut chunk = [0; CHUNK];
        match (&self.conns[conn].stream).read(&mut chunk) {
            Ok(0) => Ok(Found::End),
            Ok(n) => {
                self.line.hears(conn, &chunk[..n], told)?;
                self.writes().map(|()| Found::Something)
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => Ok(Found::Nothing),
            Err(e) => Err(format!("its connection can't be read: {e}")),
        }
    }

    /// Writes once to each connection that takes something, and looks again when one did not take all.
    fn writes(&mut self) -> Result<(), String> {
        for conn in 0..self.conns.len() {
            if self.conns[conn].writes.is_none() && !self.write(conn)? {
                let number = self.number;
                let said = |e: String| format!("its connection can't be written to: {e}");
                let mouth = self.conns[conn].stream.try_clone().map_err(|e| said(e.to_string()))?;
                let token = self.handle.insert_source(Generic::new(mouth, Interest::WRITE, Mode::Level), move |_, _, state| {
                    let Some(engine) = state.typing.engine(number) else { return Ok(PostAction::Remove) };
                    match engine.write(conn) {
                        Ok(false) => return Ok(PostAction::Continue),
                        Ok(true) => engine.conns[conn].writes = None,
                        Err(why) => state.typing_ended(&why),
                    }
                    Ok(PostAction::Remove)
                });
                self.conns[conn].writes = Some(token.map_err(|e| said(e.error.to_string()))?);
            }
        }
        Ok(())
    }

    /// One write; whether nothing is left.
    fn write(&mut self, conn: usize) -> Result<bool, String> {
        let unsent = self.line.unsent(conn);
        if unsent.is_empty() {
            return Ok(true);
        }
        match (&self.conns[conn].stream).write(unsent) {
            Ok(n) => drop(unsent.drain(..n)),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
            Err(e) => return Err(format!("its connection can't be written to: {e}")),
        }
        Ok(unsent.is_empty())
    }
}

/// A child of ours that was not waited for, so that the number is still its own. It can be read once it has
/// ended.
fn process(pid: u32) -> std::io::Result<OwnedFd> {
    // SAFETY: takes a process's number and flags, and returns a new descriptor, which is ours.
    match unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0) } {
        fd if fd < 0 => Err(std::io::Error::last_os_error()),
        fd => Ok(unsafe { OwnedFd::from_raw_fd(fd as i32) }),
    }
}

/// What a process that is started reads as a file: a pipe that holds all of it.
fn readable(bytes: &[u8]) -> std::io::Result<OwnedFd> {
    let (reads, mut writes) = std::io::pipe()?;
    writes.write_all(bytes)?;
    above_stdio(reads.into())
}

/// Whether the process that connected is the one that runs in `parent`'s walls: its only child. The kernel
/// gives a descriptor of the process that connected, and says of that who its parent is, so no number is
/// looked up that may be another's by now. `parent`'s is its own for as long as it is not waited for.
fn is_ours(stream: &UnixStream, parent: u32) -> bool {
    /// `struct pidfd_info`, its first version (linux/pidfd.h, since 6.13), as eight numbers.
    const GET_INFO: libc::c_ulong = (3 << 30) | (64 << 16) | (0xFF << 8) | 11;
    const HAS_PID: u64 = 1;
    let Some(process) = crate::awake::process_of(stream) else { return false };
    let mut info = [0u64; 8];
    info[0] = HAS_PID;
    // SAFETY: fills at most the 64 bytes that the call's own number names.
    let r = unsafe { libc::ioctl(process.as_raw_fd(), GET_INFO as _, info.as_mut_ptr()) };
    // After the mask and the control group: the process and its thread group, its parent and its user.
    let its_parent = info[3].to_ne_bytes();
    r == 0 && info[0] & HAS_PID != 0 && its_parent[..4] == parent.to_ne_bytes()
}

impl Comp {
    /// One of its connections may have something to read.
    fn engine_hears(&mut self, number: u32, conn: usize) -> Found {
        let Some(engine) = self.typing.engine(number) else { return Found::Nothing };
        let mut told = Vec::new();
        let heard = engine.hears(conn, &mut told);
        for told in told {
            match told {
                Told::Ready => {
                    if let Some(engine) = self.typing.engine(number)
                        && let Some(clock) = engine.clock.take()
                    {
                        engine.handle.remove(clock);
                    }
                }
                Told::Answered(answer) => self.typing_answered(answer),
            }
        }
        heard.unwrap_or_else(|why| {
            // (An answer may have ended it already.)
            if self.typing.engine(number).is_some() {
                self.typing_ended(&why);
            }
            Found::Nothing
        })
    }

    /// It has ended, or one of its connections has. What it said before that still counts, on the other one
    /// too: that is read first. (`Line` lets it say so much and no more.)
    fn engine_ends(&mut self, number: u32, why: &str) {
        let conns = self.typing.engine(number).map_or(0, |engine| engine.conns.len());
        for conn in 0..conns {
            while self.engine_hears(number, conn) == Found::Something {}
        }
        if self.typing.engine(number).is_some() {
            self.typing_ended(why);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A child of this process is its child, and neither this process nor a child of the child is.
    #[test]
    fn who_connects_is_told_by_its_parent() {
        let dir = std::env::temp_dir().join(format!("rouge-engine-{}", std::process::id()));
        let _ = std::fs::remove_file(&dir);
        let listener = UnixListener::bind(&dir).unwrap();
        let connects = "import os, socket, sys, time\nif sys.argv[2] == 'below' and os.fork(): os.wait(); sys.exit()\ns = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); s.recv(1)";
        let of_child = |how: &str| {
            let mut child = Command::new("python3").args(["-I", "-c", connects]).arg(&dir).arg(how).spawn().unwrap();
            let (stream, _) = listener.accept().unwrap();
            let seen = (is_ours(&stream, std::process::id()), is_ours(&stream, child.id()));
            drop(stream);
            child.wait().unwrap();
            seen
        };
        let seen = [of_child("itself"), of_child("below")];
        let _ours = UnixStream::connect(&dir).unwrap();
        let (stream, _) = listener.accept().unwrap();
        std::fs::remove_file(&dir).unwrap();
        assert_eq!(seen, [(true, false), (false, true)]);
        assert!(!is_ours(&stream, std::process::id()));
    }

    #[test]
    fn what_is_passed_can_be_read_whole() {
        let mut text = String::new();
        std::fs::File::from(readable(b"a setting\n").unwrap()).read_to_string(&mut text).unwrap();
        assert_eq!(text, "a setting\n");
        assert!(engine_limits::filter().len().is_multiple_of(8));
    }
}
