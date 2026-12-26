//! The accept path of a socket-activated service: the socket systemd
//! passed, and a loop that checks each caller and takes its slot on the
//! accepting thread, before a connection goes to one of a fixed set of
//! threads.

use crate::wire::Slot;
use crate::{Caller, Refused, Slots};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, RawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::panic::AssertUnwindSafe;
use std::sync::mpsc::{self, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The first descriptor systemd passes (`SD_LISTEN_FDS_START`).
const LISTEN_FDS_START: RawFd = 3;

/// The one listening socket systemd passed this process (`Accept=no`, one
/// `ListenStream=`). It is checked to be a listening Unix stream socket,
/// marked close-on-exec (systemd passes it without, and a program a service
/// starts must not inherit it), and `LISTEN_PID`, `LISTEN_FDS` and
/// `LISTEN_FDNAMES` are removed from the environment. Call it first in
/// `main`, before any thread is made (it changes the environment).
pub fn listen_activated() -> io::Result<UnixListener> {
    take_activated(LISTEN_FDS_START)
}

pub(crate) fn take_activated(fd: RawFd) -> io::Result<UnixListener> {
    let ours = std::env::var("LISTEN_PID").ok().and_then(|p| p.parse::<u32>().ok()) == Some(std::process::id());
    let one = std::env::var("LISTEN_FDS").ok().as_deref() == Some("1");
    for v in ["LISTEN_PID", "LISTEN_FDS", "LISTEN_FDNAMES"] {
        std::env::remove_var(v);
    }
    if !(ours && one) {
        return Err(no_socket());
    }
    checked(fd)
}

fn no_socket() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "no socket from systemd: start me through my .socket unit")
}

/// The listening sockets of a service that has more than one, in the order
/// of `names` (each .socket unit's `FileDescriptorName=`). All of them or an
/// error. Call it once, before anything else opens a descriptor.
pub fn listen_activated_named(names: &[&str]) -> io::Result<Vec<UnixListener>> {
    let ours = std::env::var("LISTEN_PID").ok().and_then(|p| p.parse::<u32>().ok()) == Some(std::process::id());
    let count = std::env::var("LISTEN_FDS").ok();
    let given = std::env::var("LISTEN_FDNAMES").unwrap_or_default();
    for v in ["LISTEN_PID", "LISTEN_FDS", "LISTEN_FDNAMES"] {
        std::env::remove_var(v);
    }
    let given: Vec<&str> = given.split(':').collect();
    if !ours || count.and_then(|c| c.parse().ok()) != Some(names.len()) || given.len() != names.len() {
        return Err(no_socket());
    }
    names.iter().map(|name| checked(LISTEN_FDS_START + at(&given, name)? as RawFd)).collect()
}

fn at(given: &[&str], name: &str) -> io::Result<usize> {
    given.iter().position(|g| *g == name).ok_or_else(no_socket)
}

/// A descriptor from systemd, if it is a listening Unix stream socket.
fn checked(fd: RawFd) -> io::Result<UnixListener> {
    let int = |opt| -> io::Result<libc::c_int> {
        let mut v: libc::c_int = 0;
        let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
        // SAFETY: getsockopt fills one int.
        let r = unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, opt, (&mut v as *mut libc::c_int).cast(), &mut len) };
        if r != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(v)
    };
    if int(libc::SO_DOMAIN)? != libc::AF_UNIX || int(libc::SO_TYPE)? != libc::SOCK_STREAM || int(libc::SO_ACCEPTCONN)? != 1 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "a descriptor from systemd is not a listening Unix stream socket"));
    }
    // SAFETY: fcntl on a descriptor checked above.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: systemd passed us this descriptor; from here it is ours.
    Ok(unsafe { UnixListener::from_raw_fd(fd) })
}

/// Accept connections for ever, and serve them on a fixed set of threads.
///
/// At the start, `slots.most()` threads are made (as many as connections
/// can be held at once); with the thread that calls this, that is every
/// thread the service has, whatever callers do, so `TasksMax=` can be
/// exactly one more than that number. If they cannot be made, it returns.
///
/// Then for each connection, on the calling thread: the caller check by its
/// control group, then a slot for the caller. A refused caller is sent
/// `refusal` if its socket takes it at once (otherwise it gets part of it,
/// or nothing: it never holds this thread) and the connection is closed; a
/// caller over its limit is closed at once. Only then does the connection go
/// to a free thread, which makes the check's second half (the caller's
/// mounts; refused the same way), runs `handle` and gives the slot back when
/// it returns (or panics). Refusals are logged sparingly (the first, then one
/// in a hundred, with the count), so a caller cannot fill the log.
///
/// The deadlines of [`crate::read_message`] and [`crate::write_message`]
/// bound what a handler waits for; the check and the slot, on the calling
/// thread, ask nothing of the caller and are not under them.
///
/// Returns only when accepting fails in a way waiting does not mend (the
/// service should then exit and let systemd restart it). Running out of
/// descriptors or memory is waited out, a tenth of a second at a time.
/// There is no orderly stop: on SIGTERM the process ends where it is (a
/// service that needs to finish something first writes that itself).
pub fn serve<H>(listener: &UnixListener, slots: &Slots, refusal: Vec<u8>, handle: H) -> io::Error
where
    H: Fn(UnixStream, Caller) + Send + Sync + 'static,
{
    let handle = confirmed(refusal.clone(), |fd, c| crate::second(fd, c), handle);
    serve_with(listener, slots, refusal, |fd| crate::first(fd), handle, &Counts::default())
}

/// `handle`, behind the second sign. It runs on the thread that has the
/// caller's slot: it reads far more than the first, and on the accepting
/// thread one user's flood would keep everyone waiting for it.
pub(crate) fn confirmed<C, H>(refusal: Vec<u8>, confirm: C, handle: H) -> impl Fn(UnixStream, Caller) + Send + Sync + 'static
where
    C: Fn(BorrowedFd<'_>, &Caller) -> Result<(), Refused> + Send + Sync + 'static,
    H: Fn(UnixStream, Caller) + Send + Sync + 'static,
{
    let frame = framed(refusal);
    let counts = Counts::default();
    move |s, c| match confirm(s.as_fd(), &c) {
        Ok(()) => handle(s, c),
        Err(r) => {
            sparingly(&counts.refused, &counts.logged, |n| format!("uid {}: {r} ({n} refused so far)", c.uid()));
            send_now(s.as_fd(), &frame);
        }
    }
}

/// A message as it goes on the socket.
fn framed(mut message: Vec<u8>) -> Vec<u8> {
    message.push(0);
    message
}

/// What the loop did, for the tests.
#[derive(Default)]
pub(crate) struct Counts {
    /// Threads made.
    pub spawned: AtomicUsize,
    pub waited: AtomicUsize,
    pub refused: AtomicUsize,
    pub over: AtomicUsize,
    /// Lines the accepting thread wrote to the log.
    pub logged: AtomicUsize,
}

/// A line for the first of a kind and one in a hundred after it.
fn sparingly(n: &AtomicUsize, logged: &AtomicUsize, line: impl FnOnce(usize) -> String) {
    let k = n.fetch_add(1, Ordering::Relaxed);
    if k % 100 == 0 {
        logged.fetch_add(1, Ordering::Relaxed);
        eprintln!("{}", line(k + 1));
    }
}

type Job = (UnixStream, Caller, Slot);

pub(crate) fn serve_with<C, H>(listener: &UnixListener, slots: &Slots, refusal: Vec<u8>, check: C, handle: H, counts: &Counts) -> io::Error
where
    C: Fn(BorrowedFd<'_>) -> Result<Caller, Refused>,
    H: Fn(UnixStream, Caller) + Send + Sync + 'static,
{
    let handle = Arc::new(handle);
    let workers = slots.most();
    // Every job holds a slot, so there are never more jobs than workers, and
    // the queue never fills.
    let (tx, rx) = mpsc::sync_channel::<Job>(workers);
    let rx = Arc::new(Mutex::new(rx));
    for _ in 0..workers {
        let (rx, h) = (rx.clone(), handle.clone());
        let made = std::thread::Builder::new().name("serve".into()).spawn(move || loop {
            let job = rx.lock().unwrap_or_else(|e| e.into_inner()).recv();
            let Ok((s, c, slot)) = job else { return };
            let _ = std::panic::catch_unwind(AssertUnwindSafe(|| h(s, c)));
            drop(slot);
        });
        if let Err(e) = made {
            return e;
        }
        counts.spawned.fetch_add(1, Ordering::Relaxed);
    }
    let frame = framed(refusal);
    loop {
        let s = match listener.accept() {
            Ok((s, _)) => s,
            Err(e) => match on_accept_error(&e) {
                Next::Again => continue,
                Next::Wait => {
                    sparingly(&counts.waited, &counts.logged, |n| format!("accepting: {e}; waiting ({n} so far)"));
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
                Next::Stop => return e,
            },
        };
        let c = match check(s.as_fd()) {
            Ok(c) => c,
            Err(r) => {
                sparingly(&counts.refused, &counts.logged, |n| format!("{r} ({n} refused so far)"));
                send_now(s.as_fd(), &frame);
                continue;
            }
        };
        let Some(slot) = slots.take(&c) else {
            sparingly(&counts.over, &counts.logged, |n| format!("uid {} holds too many connections ({n} closed so far)", c.uid()));
            continue;
        };
        match tx.try_send((s, c, slot)) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => eprintln!("no free thread for a connection with a slot; closed"),
            Err(TrySendError::Disconnected(_)) => return io::Error::other("the serving threads are gone"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// This connection is gone; take the next.
    Again,
    /// Out of descriptors, buffers or memory: wait a little.
    Wait,
    /// Something waiting does not mend.
    Stop,
}

pub(crate) fn on_accept_error(e: &io::Error) -> Next {
    match e.raw_os_error() {
        Some(libc::EINTR | libc::ECONNABORTED | libc::EPROTO) => Next::Again,
        // EAGAIN: a listener set non-blocking (NonBlocking= in the .socket
        // unit); waiting keeps it from spinning.
        Some(libc::EMFILE | libc::ENFILE | libc::ENOBUFS | libc::ENOMEM | libc::EAGAIN) => Next::Wait,
        _ => Next::Stop,
    }
}

/// One send that does not wait: whatever the socket takes now, or nothing.
fn send_now(fd: BorrowedFd<'_>, frame: &[u8]) {
    // SAFETY: a send of our own buffer on a connected socket.
    let _ = unsafe { libc::send(fd.as_raw_fd(), frame.as_ptr().cast(), frame.len(), libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL) };
}
