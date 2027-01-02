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
//!   long as the client keeps it, or a surface shows it; and so is one it has
//!   asked for and not read yet. No number of them
//!   is refused in ordinary use. Only when the reserve is reached, the
//!   process or the app that holds the most is disconnected (`relieve`), if
//!   that is a lot (`A_LOT`).

use std::{
    any::Any,
    cell::Cell,
    collections::{HashMap, HashSet},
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
        Arc, Mutex, OnceLock, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use smithay::reexports::{
    calloop::{
        self, Interest, LoopHandle, Mode, PostAction, RegistrationToken,
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    wayland_protocols::wp::linux_dmabuf::zv1::server::zwp_linux_dmabuf_v1,
    wayland_server::{
        Client, ListeningSocket, Resource,
        backend::{ClientId, DisconnectReason, ObjectId},
        protocol::{wl_buffer::WlBuffer, wl_seat},
    },
};
use smithay::wayland::{dmabuf::get_dmabuf, shm::with_buffer_contents};

use crate::{
    awake,
    launched::Process,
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
/// Descriptors that wait for a client that does not read, at most, of those
/// that others may have us send it (`takes_another`).
const UNREAD: u32 = 64;
/// How long the socket is left alone when nothing can be taken from it.
const PAUSE: Duration = Duration::from_secs(1);
/// What a process's objects hold at the least for it to be disconnected when
/// the reserve is reached; a sixteenth of what there is, if that is more.
const A_LOT: usize = 1024;
/// wl_display's error of that name, for a client that is disconnected.
const NO_MEMORY: u32 = 2;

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

/// The first descriptor number that is not for a new connection. (Of a limit
/// above `WANTED` no more is used: the mappings would run out first.)
fn ceiling(limit: libc::rlim_t) -> RawFd {
    let limit = limit.min(WANTED);
    (limit - RESERVE.min(limit / 4)) as RawFd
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

/// What is counted as one, for a share of anything.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// A program of the person's, by its process. Below zero: one whose
    /// number cannot be told from here, each connection on its own.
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

    fn share(&self) -> usize {
        match self {
            Key::Process(_) => PER_PROCESS,
            Key::App(..) | Key::Context(_) => PER_APP,
        }
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Key::Process(pid) => write!(f, "process {pid}"),
            Key::App(Some(engine), id) => write!(f, "app {id:?} of {engine:?}"),
            Key::App(None, id) => write!(f, "app {id:?} of a sandbox with no name"),
            Key::Context(n) => write!(f, "an app with no id (sandbox {n})"),
        }
    }
}

/// Someone with connections here. Each of their `ClientState`s holds it, so
/// its holders are their connections.
#[derive(Debug)]
pub struct Peer {
    key: Key,
    /// Its number for the shell's piece that shows the apps, never given again
    /// (apps.rs).
    pub number: u64,
    /// The kernel's descriptor of the process whose connection was its first;
    /// none for who came through a sandbox, whatever that says of it.
    pub process: Option<OwnedFd>,
    /// One of its connections was refused, and the log says so.
    told: AtomicBool,
    /// The buffers it destroyed that may still be held here.
    kept: Mutex<Kept>,
    /// What it has here, and may have (shares.rs).
    pub share: Arc<crate::shares::Share>,
    /// `Peers::left`, set when a connection of its goes.
    pub left: Arc<AtomicBool>,
}

impl std::fmt::Display for Peer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.key.fmt(f)
    }
}

/// What a buffer holds of ours.
#[derive(Clone, Copy, Debug)]
enum Holds {
    /// Its pool's one descriptor, which all the pool's buffers share: where
    /// the pool is in our memory, which no other pool is.
    Pool(usize),
    /// One for each plane.
    Planes(usize),
}

impl Holds {
    fn of(buffer: &WlBuffer) -> Option<Self> {
        match get_dmabuf(buffer) {
            Ok(d) => Some(Holds::Planes(d.num_planes())),
            Err(_) => with_buffer_contents(buffer, |at, _, _| Holds::Pool(at as usize)).ok(),
        }
    }
}

/// Destroyed buffers: a surface keeps what it was given until it is given
/// another, and the buffer's data keeps the descriptors, whether or not the
/// client still has the buffer. The data is not held from here, only known.
#[derive(Debug, Default)]
struct Kept {
    buffers: Vec<(Weak<dyn Any + Send + Sync>, Holds)>,
    /// How many there may be before those let go of are forgotten.
    room: usize,
}

impl Kept {
    fn add(&mut self, data: &Arc<dyn Any + Send + Sync>, holds: Holds) {
        if self.buffers.len() >= self.room {
            self.forget();
            self.room = 64 + 2 * self.buffers.len();
        }
        self.buffers.push((Arc::downgrade(data), holds));
    }

    fn forget(&mut self) {
        self.buffers.retain(|(data, _)| data.strong_count() > 0);
    }
}

/// A client destroyed this buffer.
pub fn buffer_destroyed(buffer: &WlBuffer) {
    let Some(client) = buffer.client() else { return };
    let Some(peer) = client.get_data::<ClientState>().and_then(|c| c.peer.as_ref()) else { return };
    if let (Some(data), Some(holds)) = (buffer.object_data(), Holds::of(buffer)) {
        peer.kept.lock().unwrap().add(data, holds);
    }
}

/// What a client is counted as, for a share of anything: its process, or
/// its app with all its processes and sandboxes. A key may be kept after its
/// client has gone: an app's is never another's, a process number may be used
/// again. None for one of the shell's pieces: they have no share. (Of a
/// `Client`: `client.get_data::<ClientState>().and_then(key_of)`.)
pub fn key_of(client: &ClientState) -> Option<Key> {
    Some(client.peer.as_ref()?.key.clone())
}

/// Whether two connections are one program's: one process, by the kernel's word,
/// in one app (`Key`), never by what either says of itself. Two processes of an
/// app are two: it may be a second copy of it, whose window asks as any other's.
/// An app with no id, a process with no number and a piece of the shell are one
/// with nobody by this: each connection is its own.
pub fn is_one(a: &ClientState, b: &ClientState) -> bool {
    let pid = |c: &ClientState| c.process.and_then(Process::pid);
    // (The record and not the key: a process's number may be used again.)
    matches!((&a.peer, &b.peer), (Some(x), Some(y)) if Arc::ptr_eq(x, y) && !matches!(x.key, Key::Context(_))) && pid(a).is_some() && pid(a) == pid(b)
}

/// Whether the client is a program outside any sandbox that is the process `number`, and that process
/// still runs: a connection can outlive the process that made it, and its number then be another's. No
/// where the kernel gave no descriptor of the process. It does not wait, and reads no file.
pub fn is_process(client: &ClientState, number: u32) -> bool {
    let has_number = |peer: &Peer| matches!(peer.key, Key::Process(pid) if pid > 0 && u32::try_from(pid) == Ok(number));
    client.app.is_none()
        && client.peer.as_ref().is_some_and(|peer| has_number(peer) && peer.process.as_ref().is_some_and(awake::still_runs))
}

/// The app a client is, if it came through a sandbox's socket (sandbox.rs):
/// as that sandbox named it, its instance too.
pub fn app_of(client: &Client) -> Option<&App> {
    client.get_data::<ClientState>()?.app.as_deref()
}

/// Everyone with connections.
pub struct Peers {
    ceiling: RawFd,
    known: HashMap<Key, Weak<Peer>>,
    /// The last number given to a process that has none.
    unknown: libc::pid_t,
    /// The last `Peer::number`.
    last: u64,
    /// A client that has gone already, kept ready for `clear_away`.
    ghost: Option<UnixStream>,
    /// A connection went since this was last asked (`clients_left`).
    pub left: Arc<AtomicBool>,
}

impl Peers {
    pub fn new(limit: libc::rlim_t) -> Self {
        Peers { ceiling: ceiling(limit), known: HashMap::new(), unknown: 0, last: 0, ghost: ghost().ok(), left: Arc::default() }
    }

    /// The key of a process. One of another namespace has no number here
    /// (0): two of them are not one.
    fn process(&mut self, pid: libc::pid_t) -> Key {
        if pid > 0 {
            return Key::Process(pid);
        }
        self.unknown = self.unknown.checked_sub(1).unwrap_or(-1);
        Key::Process(self.unknown)
    }

    /// Everyone there is.
    pub fn all(&self) -> Vec<Arc<Peer>> {
        self.known.values().filter_map(Weak::upgrade).collect()
    }

    /// Their record for one more connection, or None: they have their share.
    /// `process`: who connects, asked for only with the first.
    fn one_more(&mut self, key: Key, process: impl FnOnce() -> Option<OwnedFd>) -> Option<Arc<Peer>> {
        self.known.retain(|_, p| p.strong_count() > 0);
        let share = key.share();
        // A process that has ended may have left its connections to another, and
        // its number may be a third one's since: who comes now is not it.
        let is_it = |p: &Arc<Peer>| p.process.as_ref().is_none_or(awake::still_runs);
        let Some(peer) = self.known.get(&key).and_then(Weak::upgrade).filter(is_it) else {
            self.last += 1;
            let process = if matches!(key, Key::Process(_)) { process() } else { None };
            let peer = Arc::new(Peer { key: key.clone(), number: self.last, process, told: AtomicBool::new(false), kept: Mutex::default(), share: Arc::default(), left: self.left.clone() });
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
    /// Connections taken in one turn of the loop; the rest wait for the next.
    const A_TURN: usize;
    /// The next one waiting; None: nobody is.
    fn next(&self) -> io::Result<Option<UnixStream>>;
}

/// Ours, that nobody else has.
impl Listening for ListeningSocket {
    const A_TURN: usize = 32;
    fn next(&self) -> io::Result<Option<UnixStream>> {
        self.accept()
    }
}

/// A sandbox's. Who made it has it too, and can make it block again: it is
/// set not to before each accept, and an accept is only made when somebody
/// waits. (Blocked it would be only if in between the two the maker made it
/// block and took who waited.)
impl Listening for UnixListener {
    const A_TURN: usize = 1;
    fn next(&self) -> io::Result<Option<UnixStream>> {
        self.set_nonblocking(true)?;
        match self.accept() {
            Ok((stream, _)) => Ok(Some(stream)),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock && !is_shut_down(self) => Ok(None),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Err(io::Error::from_raw_os_error(libc::EINVAL)),
            Err(e) => Err(e),
        }
    }
}

/// Whether nobody can come through a socket any more. An accept that does not
/// block says of such a one only that nobody waits, and it is readable for
/// ever: left with the loop, the loop would turn on it.
fn is_shut_down(socket: &UnixListener) -> bool {
    let mut ask = libc::pollfd { fd: socket.as_raw_fd(), events: libc::POLLRDHUP, revents: 0 };
    // SAFETY: one pollfd of ours, and no wait.
    unsafe { libc::poll(&mut ask, 1, 0) == 1 }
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
                // It was shut down by who made it: nobody can come any more.
                Err(e) if e.raw_os_error() == Some(libc::EINVAL) && app.is_some() => {
                    tracing::warn!("a sandbox's socket is not listened to any more: {e}");
                    Ok(PostAction::Remove)
                }
                Err(e) => {
                    tracing::warn!("Wayland socket: {e}; paused for {} s", PAUSE.as_secs());
                    let Some(t) = own.get() else { return Ok(PostAction::Continue) };
                    let resume = state.handle.insert_source(Timer::from_duration(PAUSE), move |_, _, state| {
                        match state.handle.enable(&t) {
                            // (No such source: a sandbox ended meanwhile.)
                            Ok(()) | Err(calloop::Error::InvalidToken) => TimeoutAction::Drop,
                            Err(e) => {
                                tracing::warn!("Wayland socket: it stays paused: {e}");
                                TimeoutAction::ToDuration(PAUSE)
                            }
                        }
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

/// Takes who is waiting, a turn's at most. An error: nobody can be taken now.
fn take<S: Listening>(socket: &S, app: Option<&Arc<App>>, state: &mut Comp) -> io::Result<()> {
    for _ in 0..S::A_TURN {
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
        let pid = pid_of(&stream);
        let key = match app {
            Some(app) => Key::of_app(app),
            None => match pid {
                Ok(pid) => state.peers.process(pid),
                Err(e) => {
                    tracing::warn!("client: whose it is cannot be read ({e}): closed");
                    continue;
                }
            },
        };
        let Some(peer) = state.peers.one_more(key, || awake::process_of(&stream)) else { continue };
        let pid = pid.ok();
        let group = pid.and_then(|pid| awake::group_as_it_comes(&stream, pid, &state.awake.places));
        let app_by_unit = group.as_deref().filter(|_| app.is_none()).and_then(|group| awake::app_by_unit(group, &state.awake.places));
        let unit = group.as_deref().and_then(crate::paused::unit_of).map(str::to_owned);
        // Who it is, by what the kernel says of the connection and never by what it says of itself. A
        // program outside any sandbox is the person (D183, D413): one that takes the unit's place is
        // not guarded against.
        let is_portal = app.is_none() && group.as_deref().is_some_and(awake::is_portal_unit);
        let copy_unit = awake::copy_unit(app.map(Arc::as_ref), unit.as_deref());
        let start = copy_unit.as_deref().and_then(|unit| awake::start_of(unit, &state.awake.places));
        // The process itself, in a sandbox or not: who started it is outside.
        let process = pid.map(Process::connected_now);
        let asked = process.and_then(|p| state.started_for(p));
        let raised = crate::app_scale::Raised::read(state.scale_switch.as_deref());
        let socket = Some(stream.as_raw_fd());
        let data = ClientState { socket, peer: Some(peer), came: crate::apps::now(), app: app.cloned(), app_by_unit, is_portal, copy_unit, start, unit, process, asked, raised, ..ClientState::default() };
        state.comes(stream, data);
    }
    Ok(())
}

impl Comp {
    /// It is a client from now on.
    pub fn let_in(&mut self, stream: UnixStream, data: ClientState) {
        let data = Arc::new(data);
        match self.dh.insert_client(stream, data.clone()) {
            Ok(_) => {
                self.paused_came(&data);
                self.app_came(&data);
            }
            Err(e) => tracing::warn!("client: {e}"),
        }
    }

    /// The connections of one process or app.
    pub fn connections_of(&self, peer: &Arc<Peer>) -> Vec<ClientId> {
        let handle = self.dh.backend_handle();
        let mut ids = Vec::new();
        handle.with_all_clients(|id| ids.push(id));
        let is_its = |id: &ClientId| handle.get_client_data(id.clone()).is_ok_and(|d| d.downcast_ref::<ClientState>().and_then(|c| c.peer.as_ref()).is_some_and(|p| Arc::ptr_eq(p, peer)));
        ids.retain(is_its);
        ids
    }

    /// Everyone with a connection that is not ended yet, and which those are: one pass over them for all.
    pub fn everyone(&self) -> Vec<(Arc<Peer>, Vec<ClientId>)> {
        let handle = self.dh.backend_handle();
        let mut ids = Vec::new();
        handle.with_all_clients(|id| ids.push(id));
        let mut of: HashMap<u64, Vec<ClientId>> = HashMap::new();
        for id in ids {
            let data = handle.get_client_data(id.clone()).ok();
            if let Some(peer) = data.as_ref().and_then(|d| d.downcast_ref::<ClientState>()?.peer.as_ref()) {
                of.entry(peer.number).or_default().push(id);
            }
        }
        // (The library names none that it has disconnected, though what that one had goes a little later.)
        self.peers.all().into_iter().filter_map(|p| of.remove(&p.number).map(|ids| (p, ids))).collect()
    }

    /// Ends a connection whose program is not waited for: cleared away, with its windows, at the end
    /// of this turn.
    pub fn cut_off(&mut self, client: ClientId) {
        self.dh.backend_handle().kill_client(client, DisconnectReason::ConnectionClosed);
        self.peers.left.store(true, Ordering::Relaxed);
    }

    /// Whether programs went: looked at after each turn of theirs.
    pub fn clients_left(&mut self) {
        // What one of them was holding goes with it, though nothing is drawn (ready.rs).
        self.let_go_of_the_gone();
        if self.peers.left.swap(false, Ordering::Relaxed) {
            self.awake_left();
            self.game_left();
            self.apps_left();
        }
    }

    /// At the end of a turn: one that the library disconnected, as what it did not read was too much,
    /// is cleared away with its windows now, and not when another client speaks.
    pub fn clients_cut_off(&mut self) {
        if self.peers.left.load(Ordering::Relaxed) {
            clear_away(self);
        }
    }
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

/// What one process or app holds here.
#[derive(Default)]
struct Held {
    /// Pools that are still the client's.
    pools: usize,
    /// Pools its buffers are from.
    of_buffers: HashSet<usize>,
    others: usize,
    displays: Vec<ObjectId>,
}

impl Held {
    fn add(&mut self, holds: Holds) {
        match holds {
            Holds::Pool(at) => _ = self.of_buffers.insert(at),
            Holds::Planes(n) => self.others += n,
        }
    }

    /// A pool that is the client's and one a buffer is from may be the same
    /// one: the larger number of the two, so never more than there are.
    fn descriptors(&self) -> usize {
        self.pools.max(self.of_buffers.len()) + self.others
    }
}

/// Disconnects the process or the app whose objects hold the most
/// descriptors, if they hold a lot, and says whether it did. The shell's
/// pieces are ours and are not counted.
fn relieve(state: &mut Comp) -> bool {
    let mut handle = state.dh.backend_handle();
    let mut ids = Vec::new();
    handle.with_all_clients(|id| ids.push(id));
    let mut held: HashMap<Key, Held> = HashMap::new();
    for id in ids {
        let Ok(data) = handle.get_client_data(id.clone()) else { continue };
        let Some(client) = data.downcast_ref::<ClientState>() else { continue };
        let (Some(key), Some(peer)) = (key_of(client), &client.peer) else { continue };
        let of = held.entry(key).or_insert_with(|| {
            let mut kept = peer.kept.lock().unwrap();
            kept.forget();
            let mut held = Held::default();
            kept.buffers.iter().for_each(|(_, holds)| held.add(*holds));
            held
        });
        // What it was answered with and has not read.
        let unread = client.unread.load(Ordering::Relaxed);
        if unread > 0 && handle.flush(Some(id.clone())).is_err() {
            of.others += unread as usize;
        }
        let mut buffers = Vec::new();
        let _ = handle.with_all_objects_for(id, |o| match o.interface().name {
            "wl_display" => of.displays.push(o),
            "wl_shm_pool" => of.pools += 1,
            // It has from none to all four of its planes.
            "zwp_linux_buffer_params_v1" => of.others += 4,
            // Its two, until it is committed.
            "wp_security_context_v1" => of.others += 2,
            "wl_buffer" => buffers.push(o),
            _ => {}
        });
        let buffers = buffers.into_iter().filter_map(|o| WlBuffer::from_id(&state.dh, o).ok());
        buffers.filter_map(|b| Holds::of(&b)).for_each(|holds| of.add(holds));
    }
    let held = held.into_iter().map(|(key, of)| (key, of.descriptors(), of.displays));
    let Some((key, n, displays)) = held.max_by_key(|(_, n, _)| *n) else { return false };
    if n < A_LOT.max(state.peers.ceiling as usize / 16) {
        return false;
    }
    tracing::warn!("{key}: it holds up to {n} descriptors, with {} in use in all: disconnected", state.peers.ceiling);
    let why = CString::new(format!("it holds up to {n} descriptors")).unwrap_or_default();
    for display in displays {
        handle.post_error(display, NO_MEMORY, why.clone());
    }
    true
}

/// Whether a request is answered with a descriptor, which is ours until the
/// client has read it.
pub fn is_answered_with_a_descriptor(request: &dyn Any) -> bool {
    matches!(request.downcast_ref(), Some(wl_seat::Request::GetKeyboard { .. }))
        || matches!(
            request.downcast_ref(),
            Some(zwp_linux_dmabuf_v1::Request::GetDefaultFeedback { .. } | zwp_linux_dmabuf_v1::Request::GetSurfaceFeedback { .. })
        )
}

/// After such a request, or one for what the client copied: with its socket
/// full the descriptor stays ours, and is counted with what its process or app holds (`relieve`).
pub fn after_answer(state: &mut Comp, client: &Client) {
    let Some(data) = client.get_data::<ClientState>() else { return };
    if state.dh.backend_handle().flush(Some(client.id())).is_ok() {
        data.unread.store(0, Ordering::Relaxed);
        return;
    }
    data.unread.fetch_add(1, Ordering::Relaxed);
    after_request(state);
}

/// Whether a client may be sent one more descriptor that another asks it to
/// fill, for `after_answer` after it.
pub fn takes_another(state: &mut Comp, client: &Client) -> bool {
    let Some(data) = client.get_data::<ClientState>() else { return false };
    if data.unread.load(Ordering::Relaxed) < UNREAD {
        return true;
    }
    let has_room = state.dh.backend_handle().flush(Some(client.id())).is_ok();
    if has_room {
        data.unread.store(0, Ordering::Relaxed);
    }
    has_room
}

/// Disconnects one client, for what it has us hold.
pub fn end(state: &Comp, client: &ClientId, why: &str) {
    let mut display = None;
    let handle = state.dh.backend_handle();
    let _ = handle.with_all_objects_for(client.clone(), |o| {
        if o.interface().name == "wl_display" {
            display = Some(o);
        }
    });
    if let Some(display) = display {
        handle.post_error(display, NO_MEMORY, CString::new(why).unwrap_or_default());
    }
}

/// The library clears a disconnected client away, with what it held, when
/// it next hears from any client. After a request it does so at once; from
/// here it could be long, so a client that has gone already makes it hear.
/// That one is made beforehand, as there may be no descriptor left now, and
/// the next only after this turn of the loop: one is enough for a turn, for
/// however many sockets.
fn clear_away(state: &mut Comp) {
    let Some(ghost) = state.peers.ghost.take() else { return };
    if let Err(e) = state.dh.insert_client(ghost, Arc::new(ClientState::default())) {
        tracing::warn!("the disconnected client is cleared away when another asks something: {e}");
    }
    another_ghost(state);
}

fn another_ghost(state: &mut Comp) {
    let next = Timer::from_duration(Duration::from_millis(1));
    let _ = state.handle.insert_source(next, |_, _, state| {
        state.peers.ghost = ghost().ok();
        match state.peers.ghost {
            Some(_) => TimeoutAction::Drop,
            None => TimeoutAction::ToDuration(PAUSE),
        }
    });
}

/// A connection whose other end has closed.
fn ghost() -> io::Result<UnixStream> {
    UnixStream::pair().map(|(ours, _)| ours)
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
        assert_eq!(ceiling(libc::RLIM_INFINITY), 32_512);
    }

    #[test]
    fn a_process_has_its_share_and_gets_it_back() {
        let mut peers = Peers::new(1024);
        let mut held: Vec<_> = (0..PER_PROCESS).map(|_| peers.one_more(Key::Process(7), || None).unwrap()).collect();
        assert!(peers.one_more(Key::Process(7), || None).is_none());
        assert!(peers.one_more(Key::Process(8), || None).is_some());
        held.pop();
        held.push(peers.one_more(Key::Process(7), || None).unwrap());
        assert!(peers.one_more(Key::Process(7), || None).is_none());
        held.clear();
        assert!(peers.one_more(Key::Process(9), || None).is_some());
        assert!(!peers.known.contains_key(&Key::Process(7)));
    }

    #[test]
    fn a_number_used_again_is_another_process() {
        use std::os::fd::FromRawFd;
        let mut child = Command::new("sleep").arg("60").spawn().unwrap();
        // SAFETY: the number of a child not waited for yet; a new descriptor, given to us.
        let process = unsafe { OwnedFd::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, child.id(), 0) as libc::c_int) };
        let mut peers = Peers::new(1024);
        let first = peers.one_more(Key::Process(7), || Some(process)).unwrap();
        assert_eq!(peers.one_more(Key::Process(7), || None).unwrap().number, first.number);
        child.kill().unwrap();
        child.wait().unwrap();
        let second = peers.one_more(Key::Process(7), || None).unwrap();
        assert_ne!(second.number, first.number);
        assert_eq!(peers.one_more(Key::Process(7), || None).unwrap().number, second.number);
    }

    #[test]
    fn a_process_that_has_ended_is_nobodys_by_its_number() {
        use std::os::fd::FromRawFd;
        let mut child = Command::new("sleep").arg("60").spawn().unwrap();
        // SAFETY: the number of a child not waited for yet; a new descriptor, given to us.
        let process = unsafe { OwnedFd::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, child.id(), 0) as libc::c_int) };
        let (mut peers, number) = (Peers::new(1024), child.id());
        let key = Key::Process(libc::pid_t::try_from(number).unwrap());
        let of = |peer| ClientState { peer, ..ClientState::default() };
        let running = of(peers.one_more(key.clone(), || Some(process)));
        assert!(is_process(&running, number) && !is_process(&running, number + 1));
        // No descriptor of it: not known.
        assert!(!is_process(&of(Peers::new(1024).one_more(key, || None)), number));
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(!is_process(&running, number), "its connection is still there");
    }

    #[test]
    fn two_connections_are_one_only_where_it_is_known_to_be_one_process_of_one_app() {
        let mut peers = Peers::new(1024);
        let mut of = |key: Key, pid: libc::pid_t| ClientState { peer: peers.one_more(key, || None), process: Some(Process::connected_now(pid)), ..ClientState::default() };
        let app = |id: Option<&str>| Key::of_app(&App { engine: Some("s".into()), id: id.map(str::to_string), instance: None, context: 1 });
        let pairs = [
            ((Key::Process(7), 7), (Key::Process(7), 7)),
            ((Key::Process(7), 7), (Key::Process(8), 8)),
            ((app(Some("a")), 7), (app(Some("a")), 7)),
            ((app(Some("a")), 7), (app(Some("a")), 8)),
            ((app(Some("a")), 7), (app(Some("b")), 7)),
            ((app(Some("a")), 0), (app(Some("a")), 0)),
            ((app(None), 7), (app(None), 7)),
            // Two with no number, as `Peers::process` keys them.
            ((Key::Process(-1), 0), (Key::Process(-2), 0)),
        ];
        let told = pairs.map(|((a, m), (b, n))| {
            let (a, b) = (of(a, m), of(b, n));
            is_one(&a, &b)
        });
        assert_eq!(told, [true, false, true, false, false, false, false, false]);
        assert!(!is_one(&ClientState::default(), &ClientState::default()));
    }

    #[test]
    fn who_comes_through_a_sandbox_is_no_process_to_end() {
        let mut peers = Peers::new(1024);
        for id in [None, Some("org.example.Film")] {
            let app = App { engine: Some("s".into()), id: id.map(str::to_string), instance: None, context: 1 };
            let peer = peers.one_more(Key::of_app(&app), || panic!("its process is asked for: {id:?}")).unwrap();
            assert!(peer.process.is_none());
        }
    }

    #[test]
    fn a_process_with_no_number_is_one_of_its_own() {
        let mut peers = Peers::new(1024);
        let keys = [7, 0, 0, 7, -1].map(|pid| peers.process(pid));
        assert_eq!(keys, [7, -1, -2, 7, -3].map(Key::Process));
    }

    #[test]
    fn a_destroyed_buffer_is_known_for_as_long_as_it_is_held() {
        let mut kept = Kept::default();
        let shown: Arc<dyn Any + Send + Sync> = Arc::new(());
        kept.add(&shown, Holds::Planes(2));
        for _ in 0..1000 {
            kept.add(&(Arc::new(()) as Arc<dyn Any + Send + Sync>), Holds::Pool(1));
        }
        assert!(kept.buffers.len() < 100);
        kept.forget();
        assert_eq!(kept.buffers.len(), 1);
        drop(shown);
        kept.forget();
        assert!(kept.buffers.is_empty());
    }

    #[test]
    fn a_pool_counts_once_for_all_its_buffers() {
        let mut held = Held { pools: 1, ..Held::default() };
        (0..2500).for_each(|_| held.add(Holds::Pool(4096)));
        assert_eq!(held.descriptors(), 1);
        // Two more whose pools were destroyed, and one of three planes.
        [Holds::Pool(8192), Holds::Pool(12288), Holds::Planes(3)].into_iter().for_each(|h| held.add(h));
        assert_eq!(held.descriptors(), 6);
    }

    #[test]
    fn an_apps_share_is_the_apps_and_not_its_contexts() {
        let mut context = 0;
        let mut app = |engine: &str, id: Option<&str>| {
            context += 1;
            Key::of_app(&App { engine: Some(engine.into()), id: id.map(str::to_string), instance: None, context })
        };
        let mut peers = Peers::new(1024);
        // Two contexts of one app, turn about: its share is one.
        let two = [app("s", Some("a")), app("s", Some("a"))];
        let _held: Vec<_> = (0..PER_APP).map(|i| peers.one_more(two[i % 2].clone(), || None).unwrap()).collect();
        assert!(peers.one_more(two[0].clone(), || None).is_none());
        assert!(peers.one_more(two[1].clone(), || None).is_none());
        assert!(peers.one_more(app("s", Some("b")), || None).is_some());
        assert!(peers.one_more(app("t", Some("a")), || None).is_some());
        // With no id, each context is one of its own.
        let (c, d) = (app("s", None), app("s", None));
        let _held: Vec<_> = (0..PER_APP).map(|_| peers.one_more(c.clone(), || None).unwrap()).collect();
        assert!(peers.one_more(c, || None).is_none());
        assert!(peers.one_more(d, || None).is_some());
    }
}
