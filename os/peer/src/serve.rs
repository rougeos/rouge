//! The accept path of a socket-activated service: the socket systemd
//! passed, and a loop that checks each caller and takes its slot on the
//! accepting thread, before any thread is made for it.

use crate::{Caller, Refused, Slots};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, RawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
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
        return Err(io::Error::new(io::ErrorKind::NotFound, "no socket from systemd: start me through my .socket unit"));
    }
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
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "descriptor 3 is not a listening Unix stream socket"));
    }
    // SAFETY: fcntl on a descriptor checked above.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: systemd passed us this descriptor; from here it is ours.
    Ok(unsafe { UnixListener::from_raw_fd(fd) })
}

/// Accept connections for ever. For each one, on this thread: the caller
/// check ([`crate::caller`]), then a slot for the caller; a refused caller
/// is sent `refusal` (without waiting: if the caller does not read, it is
/// lost) and the connection closed; a caller over its limit is closed at
/// once. Only then is a thread made (the default stack), which runs
/// `handle` and gives the slot back when it returns. So the threads in
/// use are never more than the slots, whatever callers do.
///
/// Returns only when accepting fails in a way waiting does not mend (the
/// service should then exit and let systemd restart it). Running out of
/// descriptors or memory is waited out, a tenth of a second at a time.
pub fn serve<H>(listener: &UnixListener, slots: &Slots, refusal: Vec<u8>, handle: H) -> io::Error
where
    H: Fn(UnixStream, Caller) + Send + Sync + 'static,
{
    serve_with(listener, slots, refusal, |fd| crate::caller(fd), handle, &Counts::default())
}

/// What the loop did, for the tests.
#[derive(Default)]
pub(crate) struct Counts {
    pub spawned: AtomicUsize,
    pub waited: AtomicUsize,
}

pub(crate) fn serve_with<C, H>(listener: &UnixListener, slots: &Slots, refusal: Vec<u8>, check: C, handle: H, counts: &Counts) -> io::Error
where
    C: Fn(BorrowedFd<'_>) -> Result<Caller, Refused>,
    H: Fn(UnixStream, Caller) + Send + Sync + 'static,
{
    let handle = Arc::new(handle);
    loop {
        let s = match listener.accept() {
            Ok((s, _)) => s,
            Err(e) => match on_accept_error(&e) {
                Next::Again => continue,
                Next::Wait => {
                    if counts.waited.fetch_add(1, Ordering::Relaxed) % 100 == 0 {
                        eprintln!("accepting: {e}; waiting");
                    }
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
                Next::Stop => return e,
            },
        };
        let c = match check(s.as_fd()) {
            Ok(c) => c,
            Err(r) => {
                eprintln!("{r}");
                send_now(s.as_fd(), &refusal);
                continue;
            }
        };
        let Some(slot) = slots.take(&c) else {
            eprintln!("uid {} holds too many connections", c.uid());
            continue;
        };
        let h = handle.clone();
        match std::thread::Builder::new().spawn(move || {
            let _slot = slot;
            h(s, c)
        }) {
            Ok(_) => {
                counts.spawned.fetch_add(1, Ordering::Relaxed);
            }
            Err(e) => eprintln!("no thread for a connection ({e}); closed"),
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
fn send_now(fd: BorrowedFd<'_>, msg: &[u8]) {
    let mut buf = msg.to_vec();
    buf.push(0);
    // SAFETY: a send of our own buffer on a connected socket.
    let _ = unsafe { libc::send(fd.as_raw_fd(), buf.as_ptr().cast(), buf.len(), libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL) };
}
