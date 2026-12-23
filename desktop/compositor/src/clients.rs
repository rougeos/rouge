//! Connections: how a program gets one, and how many descriptors this
//! process may hold for all of them.
//!
//! The socket is taken from by our own source and not by the library's
//! (Smithay's `ListeningSocketSource`): that one gives an accept's error to
//! the event loop, where any error is the loop's end. A wrapper around it
//! could hide the error but not wait: the socket stays readable, and the
//! loop would turn on it. Here a socket that cannot be taken from now is
//! left alone for `PAUSE`, and who connects meanwhile waits in its queue.
//!
//! - **The limit.** The process starts with the session's soft limit on open
//!   descriptors and raises it to its hard limit, `WANTED` at most (`raise`).
//!   What it starts gets the limit it had itself (`limit_in_child`): a
//!   program that uses select() needs the lower one.
//! - **The reserve.** No connection is taken once only `RESERVE` descriptors
//!   are left. They are for what runs already and for the shell's pieces,
//!   whose connections are made by us (shell.rs) and not taken here.
//! - **A process's share.** A process has at most `PER_PROCESS` connections;
//!   one more is closed at once.

use std::{
    cell::Cell,
    collections::HashMap,
    io,
    os::{
        fd::{AsFd, AsRawFd, FromRawFd, OwnedFd, RawFd},
        unix::{net::UnixStream, process::CommandExt},
    },
    process::Command,
    rc::Rc,
    sync::{
        Arc, OnceLock, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use smithay::reexports::{
    calloop::{
        Interest, LoopHandle, Mode, PostAction, RegistrationToken,
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    wayland_server::ListeningSocket,
};

use crate::state::{ClientState, Comp};

/// The soft limit asked for: systemd's own default for the hard one.
const WANTED: libc::rlim_t = 524_288;
/// Descriptors no connection is taken from, or a quarter of a small limit.
const RESERVE: libc::rlim_t = 256;
/// A program has one connection, a few with a process for drawing; toolkits
/// and test suites that open one for each window stay far below this.
const PER_PROCESS: usize = 128;
/// How long the socket is left alone when nothing can be taken from it.
const PAUSE: Duration = Duration::from_secs(1);
/// Connections taken in one turn of the loop; the rest wait for the next.
const A_TURN: usize = 32;

/// The limit this process was started with.
static STARTED_WITH: OnceLock<libc::rlimit> = OnceLock::new();

/// Raises the soft limit on open descriptors and returns the one in effect.
pub fn raise() -> io::Result<libc::rlim_t> {
    let mut was = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: plain calls on a local value.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut was) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let cur = raised(was.rlim_cur, was.rlim_max);
    if cur != was.rlim_cur {
        let new = libc::rlimit { rlim_cur: cur, rlim_max: was.rlim_max };
        // SAFETY: as above.
        if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &new) } != 0 {
            tracing::warn!("the limit on open descriptors stays at {}: {}", was.rlim_cur, io::Error::last_os_error());
            return Ok(was.rlim_cur);
        }
        let _ = STARTED_WITH.set(was);
    }
    Ok(cur)
}

/// The soft limit to have: never lower than it was.
fn raised(soft: libc::rlim_t, hard: libc::rlim_t) -> libc::rlim_t {
    soft.max(hard.min(WANTED))
}

/// The first descriptor number that is not for a new connection.
fn ceiling(limit: libc::rlim_t) -> RawFd {
    (limit - RESERVE.min(limit / 4)).min(RawFd::MAX as libc::rlim_t) as RawFd
}

/// A child gets the limit we were started with.
pub fn limit_in_child(cmd: &mut Command) {
    let Some(was) = STARTED_WITH.get().copied() else { return };
    // SAFETY: setrlimit is async-signal-safe; `was` is a copy.
    unsafe {
        cmd.pre_exec(move || match libc::setrlimit(libc::RLIMIT_NOFILE, &was) {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        });
    }
}

/// A process with connections here. Each of its `ClientState`s holds it, so
/// its holders are its connections.
#[derive(Debug, Default)]
pub struct Peer {
    /// One of its connections was refused, and the log says so.
    told: AtomicBool,
}

/// The processes with connections, by their id.
pub struct Peers {
    ceiling: RawFd,
    by_pid: HashMap<libc::pid_t, Weak<Peer>>,
}

impl Peers {
    pub fn new(limit: libc::rlim_t) -> Self {
        Peers { ceiling: ceiling(limit), by_pid: HashMap::new() }
    }

    /// The process's record for one more connection, or None: it has its share.
    fn one_more(&mut self, pid: libc::pid_t) -> Option<Arc<Peer>> {
        self.by_pid.retain(|_, p| p.strong_count() > 0);
        let Some(peer) = self.by_pid.get(&pid).and_then(Weak::upgrade) else {
            let peer = Arc::new(Peer::default());
            self.by_pid.insert(pid, Arc::downgrade(&peer));
            return Some(peer);
        };
        // (One holder is this function's own.)
        if Arc::strong_count(&peer) <= PER_PROCESS {
            return Some(peer);
        }
        if !peer.told.swap(true, Ordering::Relaxed) {
            tracing::warn!("process {pid} has {PER_PROCESS} connections: no more are taken from it");
        }
        None
    }
}

/// Takes connections from the socket for as long as the loop runs.
pub fn listen(handle: &LoopHandle<'static, Comp>, socket: ListeningSocket) -> io::Result<()> {
    let token: Rc<Cell<Option<RegistrationToken>>> = Rc::default();
    let own = token.clone();
    let t = handle
        .insert_source(Generic::new(socket, Interest::READ, Mode::Level), move |_, socket, state| {
            match take(socket, state) {
                Ok(()) => Ok(PostAction::Continue),
                Err(e) => {
                    tracing::warn!("Wayland socket: {e}; paused for {} s", PAUSE.as_secs());
                    let Some(t) = own.get() else { return Ok(PostAction::Continue) };
                    let resume = state.handle.insert_source(Timer::from_duration(PAUSE), move |_, _, state| {
                        if let Err(e) = state.handle.enable(&t) {
                            tracing::error!("Wayland socket: not listened to again: {e}");
                        }
                        TimeoutAction::Drop
                    });
                    // Without its timer it is not paused: nothing would wake it.
                    Ok(if resume.is_ok() { PostAction::Disable } else { PostAction::Continue })
                }
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    token.set(Some(t));
    Ok(())
}

/// Takes who is waiting, `A_TURN` at most. An error: nobody can be taken now.
fn take(socket: &ListeningSocket, state: &mut Comp) -> io::Result<()> {
    for _ in 0..A_TURN {
        // Asked before the accept, so that who cannot be taken stays in the
        // queue instead of being closed.
        room(socket, state.peers.ceiling)?;
        let stream = match socket.accept() {
            Ok(Some(stream)) => stream,
            Ok(None) => return Ok(()),
            // That one is gone, or a signal came: the next.
            Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionAborted | io::ErrorKind::Interrupted) => continue,
            Err(e) => return Err(e),
        };
        let pid = match pid_of(&stream) {
            Ok(pid) => pid,
            Err(e) => {
                tracing::warn!("client: whose it is cannot be read ({e}): closed");
                continue;
            }
        };
        let Some(peer) = state.peers.one_more(pid) else { continue };
        if let Err(e) = state.dh.insert_client(stream, Arc::new(ClientState { peer: Some(peer), ..ClientState::default() })) {
            tracing::warn!("client: {e}");
        }
    }
    Ok(())
}

/// Whether a connection may take a descriptor. The kernel gives the lowest
/// free number, so a number means that as many as that are in use.
fn room(socket: &ListeningSocket, ceiling: RawFd) -> io::Result<()> {
    // SAFETY: duplicating a descriptor we hold.
    let fd = unsafe { libc::fcntl(socket.as_fd().as_raw_fd(), libc::F_DUPFD_CLOEXEC, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: just given to us, and closed here.
    drop(unsafe { OwnedFd::from_raw_fd(fd) });
    match fd < ceiling {
        true => Ok(()),
        false => Err(io::Error::other(format!("{ceiling} descriptors are open, the rest is kept for the desktop"))),
    }
}

/// The process that connected, as the kernel wrote it down then.
fn pid_of(stream: &UnixStream) -> io::Result<libc::pid_t> {
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: reads one ucred into a value of its size.
    let r = unsafe {
        libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut cred).cast(), &mut len)
    };
    if r == 0 { Ok(cred.pid) } else { Err(io::Error::last_os_error()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_raised_and_never_lowered() {
        assert_eq!(raised(1024, 524_288), 524_288);
        assert_eq!(raised(1024, 4096), 4096);
        assert_eq!(raised(1024, libc::RLIM_INFINITY), WANTED);
        assert_eq!(raised(1_000_000, 1_000_000), 1_000_000);
    }

    #[test]
    fn the_reserve_is_a_quarter_of_a_small_limit() {
        assert_eq!(ceiling(524_288), 524_032);
        assert_eq!(ceiling(256), 192);
        assert_eq!(ceiling(libc::RLIM_INFINITY), RawFd::MAX);
    }

    #[test]
    fn a_process_has_its_share_and_gets_it_back() {
        let mut peers = Peers::new(1024);
        let mut held: Vec<_> = (0..PER_PROCESS).map(|_| peers.one_more(7).unwrap()).collect();
        assert!(peers.one_more(7).is_none());
        assert!(peers.one_more(8).is_some());
        held.pop();
        held.push(peers.one_more(7).unwrap());
        assert!(peers.one_more(7).is_none());
        held.clear();
        assert!(peers.one_more(9).is_some());
        assert!(!peers.by_pid.contains_key(&7));
    }
}
