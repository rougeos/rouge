//! Starting an app that is not reached on the bus, in a session that has no user manager to start
//! it: its entry's `Exec` line, already made into arguments (docs/proposals/open-file.md, "How an app
//! is started"). Linux. It stays in this process's namespaces, which is why the manager's way is
//! used wherever there is one (crate::bus).
//!
//! The program is started as nobody's part: not this process's child for longer than its start,
//! in a session of its own, with none of this process's open files but its two outputs, and none
//! of its signal handlers or ignored signals. It is held before it runs, and let go only once the
//! caller's `adopt` has agreed: the last moment at which its request can be given up.
//!
//! Its arguments are bytes, passed as they are: a file's name need not be text.

use std::ffi::{CString, c_char, c_int, c_long};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::ptr;
use std::time::{Duration, Instant};

use kit_core::apps::Command;

unsafe extern "C" {
    /// `fork` without the C library's locks and without the handlers that libraries leave it to run
    /// in the new process (glibc 2.34; the `libc` crate does not declare it). It may be called in a
    /// process forked from one with other threads. And it leaves the new process's files alone:
    /// Node's event loop has a handler that makes a pipe, with the first numbers that are free. In
    /// a process that has closed its own output, the program would have that pipe as its output,
    /// read by nobody, and end by a signal as it prints.
    fn _Fork() -> libc::pid_t;
}

/// What is run: a program by its path (never looked for in PATH here, never a shell), its
/// arguments with its own name first, its whole environment and its working folder.
pub struct Program {
    pub path: CString,
    pub args: Vec<CString>,
    pub env: Vec<CString>,
    pub dir: CString,
}

impl Program {
    /// None when a string holds a zero byte, which no program can be given.
    pub fn new(command: &Command) -> Option<Program> {
        let string = |s: &[u8]| CString::new(s).ok();
        Some(Program {
            path: string(command.program.as_os_str().as_encoded_bytes())?,
            args: command.args.iter().map(|a| string(a)).collect::<Option<_>>()?,
            env: command.env.iter().map(|(k, v)| string(&[k.as_encoded_bytes(), b"=", v.as_encoded_bytes()].concat())).collect::<Option<_>>()?,
            dir: string(command.dir.as_os_str().as_encoded_bytes())?,
        })
    }
}

/// Why a program was not started. Nothing of it ran, nor will, but for `Late`.
#[derive(Debug)]
pub enum NotStarted<E> {
    /// The system gave no process for it, or its folder could not be entered.
    Process(io::Error),
    /// `adopt` refused: the held process ended without running the program.
    NotAdopted(E),
    /// The system would not run the program (no such file, not allowed, not a program).
    Program(io::Error),
    /// It was told to run and has not begun in time, its disk not answering: it may yet.
    Late,
}

/// How long the held process may take to be there, and the system to begin the program (which it
/// reads from a disk that may have to wake).
const HELD_WITHIN: Duration = Duration::from_secs(5);
const BEGUN_WITHIN: Duration = Duration::from_secs(10);

/// What the held process says: its number, or the step that failed with the system's error.
const HELD: u8 = b'h';
const FAILED: u8 = b'f';
/// What it is told: run the program. Its end closing instead means end without running it.
const RUN: u8 = b'r';

/// Starts `program`, held until `adopt` has answered for its process number. Ok once the system
/// has begun it, which is all that is known: it may still end at once.
pub fn start<E>(program: &Program, adopt: impl FnOnce(u32) -> Result<(), E>) -> Result<u32, NotStarted<E>> {
    // Everything the new process needs is made before the fork: after it, in a process that had
    // other threads, only calls that are safe in a signal handler may be made.
    let args = pointers(&program.args);
    let env = pointers(&program.env);
    let (ours, theirs) = pair().map_err(NotStarted::Process)?;
    let last_signal = libc::SIGRTMAX();

    // No signal is handled between the fork and the reset of the handlers in the new process.
    let mut all = unsafe { std::mem::zeroed::<libc::sigset_t>() };
    let mut before = unsafe { std::mem::zeroed::<libc::sigset_t>() };
    // SAFETY: both sets are ours and live through the calls.
    unsafe {
        libc::sigfillset(&mut all);
        libc::pthread_sigmask(libc::SIG_SETMASK, &all, &mut before);
    }
    let held_by = Instant::now() + HELD_WITHIN;
    // SAFETY: the child calls `child` alone, which keeps to calls that are safe there and never
    // returns; every pointer it is given lives in this frame, which the child has a copy of.
    let first = unsafe { _Fork() };
    if first == 0 {
        unsafe { child(program.path.as_ptr(), args.as_ptr(), env.as_ptr(), program.dir.as_ptr(), theirs.as_raw_fd(), last_signal) }
    }
    let forked = if first < 0 { Err(io::Error::last_os_error()) } else { Ok(()) };
    // SAFETY: puts this thread's own mask back.
    unsafe { libc::pthread_sigmask(libc::SIG_SETMASK, &before, ptr::null_mut()) };
    forked.map_err(NotStarted::Process)?;
    drop(theirs);
    let said = hear(ours.as_raw_fd(), held_by);
    reap(first, held_by);

    let pid = match said {
        Ok(Some((HELD, pid))) => pid as u32,
        Ok(Some((_, errno))) => return Err(NotStarted::Process(io::Error::from_raw_os_error(errno))),
        Ok(None) => return Err(NotStarted::Process(io::Error::other("the new process ended before it was ready"))),
        Err(e) => return Err(NotStarted::Process(e)),
    };
    // A refusal drops `ours`: the held process reads the end and ends.
    adopt(pid).map_err(NotStarted::NotAdopted)?;
    // SAFETY: one byte of ours, on a socket we own; no signal if the other end has gone.
    while unsafe { libc::send(ours.as_raw_fd(), [RUN].as_ptr().cast(), 1, libc::MSG_NOSIGNAL) } != 1 {
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(NotStarted::Program(e));
        }
    }
    match hear(ours.as_raw_fd(), Instant::now() + BEGUN_WITHIN) {
        // Closed as the program began. Closed too if the held process was killed in the moment between
        // the word and the program, which nothing here can tell apart.
        Ok(None) => Ok(pid),
        Ok(Some((_, errno))) => Err(NotStarted::Program(io::Error::from_raw_os_error(errno))),
        Err(_) => Err(NotStarted::Late),
    }
}

/// A signal's default action as the system takes it (its `struct sigaction`: a handler, flags, a
/// restorer and a mask of 8 bytes): all zero.
const DEFAULT_ACTION: [u64; 4] = [0; 4];

/// The new process, up to the program: forks once more and ends, so that the program is not our
/// child and nothing of ours has to wait for its end.
///
/// # Safety
/// Called in a process just forked, with pointers that end in a null and descriptors of its own,
/// `link` above the three standard ones.
unsafe fn child(path: *const c_char, args: *const *const c_char, env: *const *const c_char, dir: *const c_char, link: RawFd, last_signal: c_int) -> ! {
    unsafe {
        // A session of its own: no terminal of ours, none of its signals. The second process is
        // not its leader, so that it never takes a terminal by opening one.
        libc::setsid();
        // The system's own calls, here and for the signals below, not the C library's: `_Fork` holds a
        // lock of the library's as it copies the process (glibc 2.41), which its `signal` waits for.
        // Taken by another thread at the moment of the first fork, that lock is held in this process
        // for ever.
        match libc::syscall(libc::SYS_clone, libc::SIGCHLD as c_long, 0 as c_long, 0 as c_long, 0 as c_long, 0 as c_long) {
            0 => {}
            -1 => {
                say(link, FAILED, *libc::__errno_location());
                libc::_exit(1)
            }
            _ => libc::_exit(0),
        }
        // The system keeps ignored signals across the program's start (Node ignores SIGPIPE).
        // Two can never be changed (SIGKILL, SIGSTOP) and refuse, which is fine.
        for signal in 1..=last_signal {
            libc::syscall(libc::SYS_rt_sigaction, signal as c_long, DEFAULT_ACTION.as_ptr(), ptr::null_mut::<u64>(), 8 as c_long);
        }
        let mut none = std::mem::zeroed::<libc::sigset_t>();
        libc::sigemptyset(&mut none);
        libc::sigprocmask(libc::SIG_SETMASK, &none, ptr::null_mut());

        let nothing = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
        if nothing < 0 || libc::dup2(nothing, 0) < 0 || libc::chdir(dir) < 0 {
            say(link, FAILED, *libc::__errno_location());
            libc::_exit(1);
        }
        // What it prints goes where ours does (the journal, or a terminal). Node marks both as
        // closed when a program begins: the first files the program opens would then take their
        // numbers, and what it prints would be written into them.
        for output in 1..=2 {
            if libc::fcntl(output, libc::F_SETFD, 0) < 0 {
                libc::dup2(nothing, output);
            }
        }
        // Every descriptor but the three standard ones and this link, which closes as the program
        // begins. Closed now and not then: held here, a connection of ours would stay open, and a
        // name owned with it, if our process ended meanwhile. The program is not run with one that
        // could not be closed.
        let link_number = link as libc::c_uint;
        for (first, last) in [(3, link_number - 1), (link_number + 1, libc::c_uint::MAX)] {
            if first <= last && libc::syscall(libc::SYS_close_range, first, last, 0 as libc::c_uint) < 0 {
                say(link, FAILED, *libc::__errno_location());
                libc::_exit(1);
            }
        }

        say(link, HELD, libc::getpid());
        let mut word = 0u8;
        loop {
            match libc::read(link, (&raw mut word).cast(), 1) {
                1 if word == RUN => break,
                -1 if *libc::__errno_location() == libc::EINTR => {}
                _ => libc::_exit(0),
            }
        }
        libc::execve(path, args, env);
        say(link, FAILED, *libc::__errno_location());
        libc::_exit(127)
    }
}

/// One message to the caller, from the new process.
///
/// # Safety
/// As [`child`]: it makes system calls alone and allocates nothing.
unsafe fn say(link: RawFd, what: u8, number: c_int) {
    let n = number.to_ne_bytes();
    let message = [what, n[0], n[1], n[2], n[3]];
    // Again when a signal came in between: a failure that is not said looks like a program that began.
    unsafe { while libc::send(link, message.as_ptr().cast(), message.len(), libc::MSG_NOSIGNAL) < 0 && *libc::__errno_location() == libc::EINTR {} }
}

/// The new process's next message: what it is and its number; None once it has closed its end.
fn hear(link: RawFd, deadline: Instant) -> io::Result<Option<(u8, c_int)>> {
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let mut poll = libc::pollfd { fd: link, events: libc::POLLIN, revents: 0 };
        // SAFETY: one descriptor of ours, and a structure that lives through the call.
        match unsafe { libc::poll(&mut poll, 1, left.as_millis().min(c_int::MAX as u128) as c_int) } {
            0 => return Err(io::ErrorKind::TimedOut.into()),
            -1 if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => continue,
            -1 => return Err(io::Error::last_os_error()),
            _ => {}
        }
        let mut message = [0u8; 5];
        // SAFETY: the buffer is ours, of the length given.
        return match unsafe { libc::recv(link, message.as_mut_ptr().cast(), message.len(), 0) } {
            0 => Ok(None),
            5 => Ok(Some((message[0], c_int::from_ne_bytes([message[1], message[2], message[3], message[4]])))),
            -1 if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => continue,
            -1 => Err(io::Error::last_os_error()),
            _ => Err(io::ErrorKind::InvalidData.into()),
        };
    }
}

/// Two ends of one link that keeps messages apart, neither passed on to a program. Both above the
/// three standard numbers, which a process started with one of them closed has free: the new process
/// makes those its own.
fn pair() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut ends = [0; 2];
    // SAFETY: the array holds two descriptors, as the call asks.
    if unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0, ends.as_mut_ptr()) } < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: both were just made, and nothing else holds them.
    let (ours, theirs) = unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) };
    let above = |end: &OwnedFd| {
        // SAFETY: `end` is open; the copy is owned just below.
        let copy = unsafe { libc::fcntl(end.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 3) };
        // SAFETY: just made, and nothing else holds it.
        if copy < 0 { Err(io::Error::last_os_error()) } else { Ok(unsafe { OwnedFd::from_raw_fd(copy) }) }
    };
    Ok((above(&ours)?, above(&theirs)?))
}

/// Takes the end of the first process, which comes as soon as it has made the second. One that something
/// holds back is ended at `deadline`, and its end then taken on a thread of its own.
fn reap(first: libc::pid_t, deadline: Instant) {
    let wait = move |options| loop {
        // SAFETY: a child of ours that nothing else waits for (Node waits for its own by number).
        let ended = unsafe { libc::waitpid(first, ptr::null_mut(), options) };
        if ended >= 0 || io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return ended != 0;
        }
    };
    while !wait(libc::WNOHANG) {
        if Instant::now() >= deadline {
            // SAFETY: still a child of ours, for its end has not been taken: the number is its own.
            unsafe { libc::kill(first, libc::SIGKILL) };
            // With no thread to be had it stays on the system's list until this process ends.
            let _ = std::thread::Builder::new().name("kit-start-reap".into()).spawn(move || wait(0));
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The strings' addresses, ended by a null, as the system's call takes them.
fn pointers(strings: &[CString]) -> Vec<*const c_char> {
    strings.iter().map(|s| s.as_ptr()).chain([ptr::null()]).collect()
}
