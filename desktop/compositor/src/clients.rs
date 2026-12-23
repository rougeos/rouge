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
//! - **A share each.** A process has at most `PER_PROCESS` connections, and
//!   an app in a sandbox `PER_APP`, whatever number of processes or of
//!   sandboxes it starts; one more is closed at once.
//! - **What clients leave with us.** Each pool of shared memory and each
//!   plane of a buffer from the graphics card is a descriptor of ours for as
//!   long as the client keeps it. No number of them is refused in ordinary
//!   use. Only when the reserve is reached, the process whose objects hold
//!   the most is disconnected (`relieve`), if that is a lot (`A_LOT`).

use std::{
    cell::Cell,
    collections::HashMap,
    ffi::CString,
    io,
    os::{
        fd::{AsFd, AsRawFd, FromRawFd, OwnedFd, RawFd},
        unix::{
            net::{UnixListener, UnixStream},
            process::CommandExt,
        },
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
    wayland_server::{
        Client, ListeningSocket, Resource,
        backend::ObjectId, protocol::wl_buffer::WlBuffer,
    },
};
use smithay::wayland::dmabuf::get_dmabuf;

use crate::{
    sandbox::App,
    state::{ClientState, Comp},
};

/// The soft limit asked for. A hundred apps with a hundred each are a third
/// of it, and it is half of the 65,530 mappings a process may have by the
/// kernel's default: each pool is a mapping too.
const WANTED: libc::rlim_t = 32_768;
/// Descriptors no connection is taken from, or a quarter of a small limit.
const RESERVE: libc::rlim_t = 256;
/// A program has one connection, a few with a process for drawing; toolkits
/// and test suites that open one for each window stay far below this.
const PER_PROCESS: usize = 128;
/// The same for all of an app's processes: some start one for each tab.
const PER_APP: usize = 512;
/// How long the socket is left alone when nothing can be taken from it.
const PAUSE: Duration = Duration::from_secs(1);
/// What a process's objects hold at the least for it to be disconnected when
/// the reserve is reached; a sixteenth of what there is, if that is more.
const A_LOT: usize = 1024;
/// wl_display's error of that name, for a client that is disconnected.
const NO_MEMORY: u32 = 2;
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

/// Who a connection from a socket belongs to.
#[derive(Clone, Debug)]
enum Who {
    /// A program of the person's: its process.
    Process(libc::pid_t),
    /// An app in a sandbox, whichever of its processes it is.
    App(Arc<App>),
}

/// What is counted as one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Process(libc::pid_t),
    /// An app its sandbox gave an id: the sandbox's name and the id. Two
    /// instances of it, or one it started through its sandbox, are one.
    App(Option<String>, String),
    /// An app with no id: its context's number.
    Context(u64),
}

impl Key {
    pub fn of_app(app: &App) -> Self {
        match &app.id {
            Some(id) => Key::App(app.engine.clone(), id.clone()),
            None => Key::Context(app.context),
        }
    }
}

impl Who {
    fn key(&self) -> Key {
        match self {
            Who::Process(pid) => Key::Process(*pid),
            Who::App(app) => Key::of_app(app),
        }
    }

    fn share(&self) -> usize {
        match self {
            Who::Process(_) => PER_PROCESS,
            Who::App(_) => PER_APP,
        }
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Key::Process(pid) => write!(f, "process {pid}"),
            Key::App(_, id) => write!(f, "app {id:?}"),
            Key::Context(n) => write!(f, "an app with no id, of sandbox {n},"),
        }
    }
}

/// Someone with connections here. Each of their `ClientState`s holds it, so
/// its holders are their connections.
#[derive(Debug)]
pub struct Peer {
    who: Who,
    /// One of its connections was refused, and the log says so.
    told: AtomicBool,
}

/// What a client is counted as, for a share of anything: its process, or
/// its app with all its processes and sandboxes. A key may be kept after its
/// client has gone: an app's is never another's, a process number may be used
/// again. None for one of the shell's pieces: they have no share. (Of a
/// `Client`: `client.get_data::<ClientState>().and_then(key_of)`.)
pub fn key_of(client: &ClientState) -> Option<Key> {
    Some(client.peer.as_ref()?.who.key())
}

/// The app a client is, if it came through a sandbox's socket (sandbox.rs).
pub fn app_of(client: &Client) -> Option<&App> {
    match &client.get_data::<ClientState>()?.peer.as_ref()?.who {
        Who::App(app) => Some(app),
        Who::Process(_) => None,
    }
}

/// Everyone with connections.
pub struct Peers {
    ceiling: RawFd,
    known: HashMap<Key, Weak<Peer>>,
}

impl Peers {
    pub fn new(limit: libc::rlim_t) -> Self {
        Peers { ceiling: ceiling(limit), known: HashMap::new() }
    }

    /// Their record for one more connection, or None: they have their share.
    fn one_more(&mut self, who: Who) -> Option<Arc<Peer>> {
        self.known.retain(|_, p| p.strong_count() > 0);
        let (key, share) = (who.key(), who.share());
        let Some(peer) = self.known.get(&key).and_then(Weak::upgrade) else {
            let peer = Arc::new(Peer { who, told: AtomicBool::new(false) });
            self.known.insert(key, Arc::downgrade(&peer));
            return Some(peer);
        };
        // (One holder is this function's own.)
        if Arc::strong_count(&peer) <= share {
            return Some(peer);
        }
        if !peer.told.swap(true, Ordering::Relaxed) {
            tracing::warn!("{key} has {share} connections: no more are taken from it");
        }
        None
    }
}

/// A socket that listens and does not block.
pub trait Listening: AsFd + 'static {
    /// The next one waiting; None: nobody is.
    fn next(&self) -> io::Result<Option<UnixStream>>;
}

impl Listening for ListeningSocket {
    fn next(&self) -> io::Result<Option<UnixStream>> {
        self.accept()
    }
}

impl Listening for UnixListener {
    fn next(&self) -> io::Result<Option<UnixStream>> {
        match self.accept() {
            Ok((stream, _)) => Ok(Some(stream)),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(e),
        }
    }
}

/// Takes connections from the socket until its source is removed. Whoever
/// connects is `app`; None, on the ordinary socket: a program of the person's.
pub fn listen(handle: &LoopHandle<'static, Comp>, socket: impl Listening, app: Option<Arc<App>>) -> io::Result<RegistrationToken> {
    let token: Rc<Cell<Option<RegistrationToken>>> = Rc::default();
    let own = token.clone();
    let t = handle
        .insert_source(Generic::new(socket, Interest::READ, Mode::Level), move |_, socket, state| {
            match take(&**socket, app.as_ref(), state) {
                Ok(()) => Ok(PostAction::Continue),
                Err(e) => {
                    tracing::warn!("Wayland socket: {e}; paused for {} s", PAUSE.as_secs());
                    let Some(t) = own.get() else { return Ok(PostAction::Continue) };
                    let resume = state.handle.insert_source(Timer::from_duration(PAUSE), move |_, _, state| {
                        // (An error: a sandbox closed its socket meanwhile.)
                        let _ = state.handle.enable(&t);
                        TimeoutAction::Drop
                    });
                    // Without its timer it is not paused: nothing would wake it.
                    Ok(if resume.is_ok() { PostAction::Disable } else { PostAction::Continue })
                }
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    token.set(Some(t));
    Ok(t)
}

/// Takes who is waiting, `A_TURN` at most. An error: nobody can be taken now.
fn take(socket: &impl Listening, app: Option<&Arc<App>>, state: &mut Comp) -> io::Result<()> {
    for _ in 0..A_TURN {
        // Asked before the accept, so that who cannot be taken stays in the
        // queue instead of being closed.
        if let Err(e) = room(state.peers.ceiling) {
            if relieve(state) {
                clear_away(state);
            }
            return Err(e);
        }
        let stream = match socket.next() {
            Ok(Some(stream)) => stream,
            Ok(None) => return Ok(()),
            // That one is gone, or a signal came: the next.
            Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionAborted | io::ErrorKind::Interrupted) => continue,
            Err(e) => return Err(e),
        };
        let who = match app {
            Some(app) => Who::App(app.clone()),
            None => match pid_of(&stream) {
                Ok(pid) => Who::Process(pid),
                Err(e) => {
                    tracing::warn!("client: whose it is cannot be read ({e}): closed");
                    continue;
                }
            },
        };
        let Some(peer) = state.peers.one_more(who) else { continue };
        if let Err(e) = state.dh.insert_client(stream, Arc::new(ClientState { peer: Some(peer), ..ClientState::default() })) {
            tracing::warn!("client: {e}");
        }
    }
    Ok(())
}

/// Whether a request of this interface can leave us a descriptor.
pub fn leaves_descriptors(interface: &str) -> bool {
    matches!(interface, "wl_shm" | "zwp_linux_buffer_params_v1" | "wp_security_context_manager_v1")
}

/// After such a request: with the reserve reached, room is made.
pub fn after_request(state: &mut Comp) {
    if room(state.peers.ceiling).is_err() {
        relieve(state);
    }
}

/// Disconnects the process or the app whose objects hold the most descriptors, if they
/// hold a lot, and says whether it did. The shell's pieces are ours and are
/// not counted.
fn relieve(state: &mut Comp) -> bool {
    let handle = state.dh.backend_handle();
    let mut ids = Vec::new();
    handle.with_all_clients(|id| ids.push(id));
    let mut held: HashMap<Key, (usize, Vec<ObjectId>)> = HashMap::new();
    for id in ids {
        let Ok(data) = handle.get_client_data(id.clone()) else { continue };
        let Some(key) = data.downcast_ref::<ClientState>().and_then(key_of) else { continue };
        let (mut n, mut buffers, mut display) = (0, Vec::new(), None);
        let _ = handle.with_all_objects_for(id, |o| match o.interface().name {
            "wl_display" => display = Some(o),
            "wl_shm_pool" => n += 1,
            // It has from none to all four of its planes.
            "zwp_linux_buffer_params_v1" => n += 4,
            // Its two, until it is committed.
            "wp_security_context_v1" => n += 2,
            "wl_buffer" => buffers.push(o),
            _ => {}
        });
        // A buffer from a pool keeps the pool's, whether the pool's own
        // object is still there or not: one at the most.
        let planes = |o| WlBuffer::from_id(&state.dh, o).ok().and_then(|b| get_dmabuf(&b).ok().map(|d| d.num_planes()));
        n += buffers.into_iter().map(|o| planes(o).unwrap_or(1)).sum::<usize>();
        let of = held.entry(key).or_default();
        of.0 += n;
        of.1.extend(display);
    }
    let Some((key, (n, displays))) = held.into_iter().max_by_key(|(_, (n, _))| *n) else { return false };
    if n < A_LOT.max(state.peers.ceiling as usize / 16) {
        return false;
    }
    tracing::warn!("{key}: its buffers hold up to {n} descriptors, with {} in use in all: disconnected", state.peers.ceiling);
    let why = CString::new(format!("its buffers hold up to {n} descriptors")).unwrap_or_default();
    for display in displays {
        handle.post_error(display, NO_MEMORY, why.clone());
    }
    true
}

/// The library clears a disconnected client away, with what it held, when
/// it next hears from any client. After a request it does so at once; from
/// here it could be long, so a client that has gone already makes it hear.
fn clear_away(state: &mut Comp) {
    let pair = UnixStream::pair().and_then(|(ours, _)| state.dh.insert_client(ours, Arc::new(ClientState::default())));
    if let Err(e) = pair {
        tracing::warn!("the disconnected client is cleared away when another asks something: {e}");
    }
}

/// Whether a connection may take a descriptor. The kernel gives the lowest
/// free number, so a number means that as many as that are in use.
fn room(ceiling: RawFd) -> io::Result<()> {
    // SAFETY: makes a new descriptor, the cheapest there is.
    let fd = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC) };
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
        assert_eq!(raised(1024, 524_288), WANTED);
        assert_eq!(raised(1024, 4096), 4096);
        assert_eq!(raised(1024, libc::RLIM_INFINITY), WANTED);
        assert_eq!(raised(1_000_000, 1_000_000), 1_000_000);
    }

    #[test]
    fn the_reserve_is_a_quarter_of_a_small_limit() {
        assert_eq!(ceiling(WANTED), 32_512);
        assert_eq!(ceiling(256), 192);
        assert_eq!(ceiling(libc::RLIM_INFINITY), RawFd::MAX);
    }

    #[test]
    fn a_process_has_its_share_and_gets_it_back() {
        let mut peers = Peers::new(1024);
        let mut held: Vec<_> = (0..PER_PROCESS).map(|_| peers.one_more(Who::Process(7)).unwrap()).collect();
        assert!(peers.one_more(Who::Process(7)).is_none());
        assert!(peers.one_more(Who::Process(8)).is_some());
        held.pop();
        held.push(peers.one_more(Who::Process(7)).unwrap());
        assert!(peers.one_more(Who::Process(7)).is_none());
        held.clear();
        assert!(peers.one_more(Who::Process(9)).is_some());
        assert!(!peers.known.contains_key(&Key::Process(7)));
    }

    #[test]
    fn an_apps_share_is_the_apps_and_not_its_contexts() {
        let mut context = 0;
        let mut app = |engine: &str, id: Option<&str>| {
            context += 1;
            Who::App(Arc::new(App { engine: Some(engine.into()), id: id.map(str::to_string), instance: None, context }))
        };
        let mut peers = Peers::new(1024);
        // Two contexts of one app, turn about: its share is one.
        let two = [app("s", Some("a")), app("s", Some("a"))];
        let _held: Vec<_> = (0..PER_APP).map(|i| peers.one_more(two[i % 2].clone()).unwrap()).collect();
        assert!(peers.one_more(two[0].clone()).is_none());
        assert!(peers.one_more(two[1].clone()).is_none());
        assert!(peers.one_more(app("s", Some("b"))).is_some());
        assert!(peers.one_more(app("t", Some("a"))).is_some());
        // With no id, each context is one of its own.
        let (c, d) = (app("s", None), app("s", None));
        let _held: Vec<_> = (0..PER_APP).map(|_| peers.one_more(c.clone()).unwrap()).collect();
        assert!(peers.one_more(c).is_none());
        assert!(peers.one_more(d).is_some());
    }
}
