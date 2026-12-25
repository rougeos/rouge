//! The password check for the lock screen (task T1305): a socket of its own,
//! on which the leader of a session of our sign-in (the PAM service
//! rouge-signin) asks whether a password is right for that session's account.
//! Nothing is opened, mounted, repaired or written by it.
//!
//! On the connection, any number of times: one line `{"op":"check","length":N}`,
//! then the N bytes of the password; one line of answer. The bytes go into one
//! locked block that is zeroed after every request. The one exception is the
//! normalizer's own working space, used only for text that is not in NFC
//! already (form.rs).
//!
//! The compositor connects when the session starts and keeps the connection,
//! so it knows before it locks that the check exists.

use crate::form;
use serde_json::{json, Value};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const SOCKET: &str = "/run/rouge/accounts-check";
/// The PAM service whose sessions are answered (own/rouge-signin).
const PAM_SERVICE: &str = "rouge-signin";
/// Connections an account holds at once: one for each of its sessions.
const PER_ACCOUNT: usize = 4;
/// Threads that serve connections at once, on the whole computer. A thread
/// outlives its connection's place while its check is still under way.
const THREADS: usize = 32;
/// The longest a request takes to arrive, from its first byte.
const ARRIVE: Duration = Duration::from_secs(10);
/// The longest request line (a real one is under 40 bytes).
const LINE_MAX: usize = 64;

/// What a check came to.
#[derive(Debug, PartialEq)]
pub enum Answer {
    Right,
    /// With the seconds until the next try (task T1307: none yet).
    Wrong(u64),
    /// Nothing was checked (task T1307: not given yet).
    #[allow(dead_code)]
    Early(u64),
    Busy,
    /// With one of: memory, image, repair, account, error, request.
    Unavailable(&'static str),
}

impl Answer {
    pub fn line(&self) -> String {
        let v = match self {
            Answer::Right => json!({"answer": "right"}),
            Answer::Wrong(s) => json!({"answer": "wrong", "seconds": s}),
            Answer::Early(s) => json!({"answer": "early", "seconds": s}),
            Answer::Busy => json!({"answer": "busy"}),
            Answer::Unavailable(why) => json!({"answer": "unavailable", "reason": why}),
        };
        format!("{v}\n")
    }
}

// --- who is calling -------------------------------------------------------------

/// What the login service says of a session.
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub id: String,
    pub service: String,
    pub uid: u32,
    pub leader: i32,
    /// "active", "online" or "closing".
    pub state: String,
}

/// What the kernel and the login service say of the process at the other end.
pub trait Peer {
    /// The user ID the caller connected with.
    fn uid(&self) -> Option<u32>;
    /// The process's number, from the descriptor the kernel gave for it; None
    /// once it has ended. A number is compared only while this gives it.
    fn pid(&self) -> Option<i32>;
    /// The session whose scope that process is in.
    fn session(&self) -> Option<Session>;
}

/// The account and session of a caller that is answered: an account of ours,
/// whose session of our sign-in the caller leads.
pub fn caller(peer: &dyn Peer, account: &dyn Fn(u32) -> Option<String>) -> Option<(String, Session)> {
    let uid = peer.uid()?;
    let name = account(uid)?;
    Some((name, leader(peer, PAM_SERVICE, uid)?))
}

/// The session of the PAM service `service`, of the user `uid`, that the
/// caller leads.
pub fn leader(peer: &dyn Peer, service: &str, uid: u32) -> Option<Session> {
    if peer.uid()? != uid {
        return None;
    }
    let pid = peer.pid()?;
    let s = peer.session()?;
    let leads = s.service == service && s.uid == uid && s.leader == pid && matches!(s.state.as_str(), "active" | "online");
    // Still the same living process: the number it was compared by was its own.
    (leads && peer.pid() == Some(pid)).then_some(s)
}

/// The connections held, at most one a session, and the threads that serve
/// them.
#[derive(Default)]
pub struct Held(Mutex<(Vec<(u64, String, u32, UnixStream)>, usize)>);

/// A held connection and its thread, until it is dropped.
pub struct Place {
    held: Arc<Held>,
    number: u64,
}

impl Held {
    fn all(&self) -> MutexGuard<'_, (Vec<(u64, String, u32, UnixStream)>, usize)> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `most`: how many of one session's connections are held at once.
    pub fn take(self: &Arc<Self>, session: &Session, stream: &UnixStream, most: usize) -> Option<Place> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let mut all = self.all();
        let (connections, threads) = &mut *all;
        // One whose other end is closed holds no place, seen or not yet.
        connections.retain(|(.., s)| !crate::turns::hung_up(s.as_raw_fd()));
        if *threads >= THREADS
            || connections.iter().filter(|(_, id, ..)| *id == session.id).count() >= most
            || connections.iter().filter(|(_, _, u, _)| *u == session.uid).count() >= PER_ACCOUNT
        {
            return None;
        }
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        connections.push((number, session.id.clone(), session.uid, stream.try_clone().ok()?));
        *threads += 1;
        Some(Place { held: self.clone(), number })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut all = self.held.all();
        all.0.retain(|(n, ..)| *n != self.number);
        all.1 -= 1;
    }
}

/// The peer of an accepted connection, asked of the kernel and libsystemd.
pub(crate) struct Real {
    uid: Option<u32>,
    pidfd: Option<OwnedFd>,
}

const SO_PEERPIDFD: libc::c_int = 77;

fn peer_option<T>(s: &UnixStream, option: libc::c_int, into: &mut T) -> bool {
    let mut len = std::mem::size_of::<T>() as libc::socklen_t;
    // SAFETY: getsockopt fills at most `len` bytes of `into`.
    let r = unsafe { libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, option, (into as *mut T).cast(), &mut len) };
    r == 0 && len as usize == std::mem::size_of::<T>()
}

impl Real {
    pub(crate) fn of(s: &UnixStream) -> Real {
        // SAFETY: an all-zero ucred is valid.
        let mut c: libc::ucred = unsafe { std::mem::zeroed() };
        let uid = peer_option(s, libc::SO_PEERCRED, &mut c).then_some(c.uid);
        let mut fd: RawFd = -1;
        let pidfd = (peer_option(s, SO_PEERPIDFD, &mut fd) && fd >= 0)
            // SAFETY: a new descriptor that we own.
            .then(|| unsafe { OwnedFd::from_raw_fd(fd) });
        Real { uid, pidfd }
    }
}

impl Peer for Real {
    fn uid(&self) -> Option<u32> {
        self.uid
    }

    fn pid(&self) -> Option<i32> {
        let fd = self.pidfd.as_ref()?.as_raw_fd();
        let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{fd}")).ok()?;
        info.lines().find_map(|l| l.strip_prefix("Pid:"))?.trim().parse().ok().filter(|p| *p > 0)
    }

    fn session(&self) -> Option<Session> {
        logind()?.session(self.pidfd.as_ref()?.as_raw_fd())
    }
}

/// libsystemd's calls about login sessions, loaded at run time as
/// libcryptsetup is (luks.rs).
struct Logind {
    of_pidfd: unsafe extern "C" fn(libc::c_int, *mut *mut libc::c_char) -> libc::c_int,
    service: unsafe extern "C" fn(*const libc::c_char, *mut *mut libc::c_char) -> libc::c_int,
    uid: unsafe extern "C" fn(*const libc::c_char, *mut libc::uid_t) -> libc::c_int,
    leader: unsafe extern "C" fn(*const libc::c_char, *mut libc::pid_t) -> libc::c_int,
    state: unsafe extern "C" fn(*const libc::c_char, *mut *mut libc::c_char) -> libc::c_int,
}

fn logind() -> Option<&'static Logind> {
    static L: std::sync::OnceLock<Option<Logind>> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        let l = load_logind();
        if l.is_none() {
            eprintln!("password check: libsystemd's session calls cannot be loaded; every caller is refused");
        }
        l
    })
    .as_ref()
}

fn load_logind() -> Option<Logind> {
    // SAFETY: a library name; the symbols have the types of sd-login.h.
    unsafe {
        let h = libc::dlopen(c"libsystemd.so.0".as_ptr(), libc::RTLD_NOW);
        if h.is_null() {
            return None;
        }
        let sym = |name: &std::ffi::CStr| Some(libc::dlsym(h, name.as_ptr())).filter(|p| !p.is_null());
        Some(Logind {
            of_pidfd: std::mem::transmute::<*mut libc::c_void, _>(sym(c"sd_pidfd_get_session")?),
            service: std::mem::transmute::<*mut libc::c_void, _>(sym(c"sd_session_get_service")?),
            uid: std::mem::transmute::<*mut libc::c_void, _>(sym(c"sd_session_get_uid")?),
            leader: std::mem::transmute::<*mut libc::c_void, _>(sym(c"sd_session_get_leader")?),
            state: std::mem::transmute::<*mut libc::c_void, _>(sym(c"sd_session_get_state")?),
        })
    }
}

/// A string that sd-login allocated.
///
/// # Safety
/// `p` is null or from malloc, ended by a NUL, and owned by the caller.
unsafe fn taken(p: *mut libc::c_char) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let s = std::ffi::CStr::from_ptr(p).to_str().ok().map(String::from);
    libc::free(p.cast());
    s
}

impl Logind {
    fn session(&self, pidfd: RawFd) -> Option<Session> {
        let mut id = std::ptr::null_mut();
        // SAFETY: each call writes only its output, on success.
        unsafe {
            if (self.of_pidfd)(pidfd, &mut id) < 0 {
                return None;
            }
            let id = taken(id)?;
            let c = std::ffi::CString::new(id.as_str()).ok()?;
            let (mut service, mut uid, mut leader) = (std::ptr::null_mut(), 0, 0);
            if (self.service)(c.as_ptr(), &mut service) < 0 {
                return None;
            }
            let service = taken(service)?;
            if (self.uid)(c.as_ptr(), &mut uid) < 0 || (self.leader)(c.as_ptr(), &mut leader) < 0 {
                return None;
            }
            let mut state = std::ptr::null_mut();
            if (self.state)(c.as_ptr(), &mut state) < 0 {
                return None;
            }
            let state = taken(state)?;
            Some(Session { id, service, uid, leader, state })
        }
    }
}

// --- the password -----------------------------------------------------------------

/// One block, locked in memory: the bytes as they came, then their one form.
/// Zeroed when dropped, and by `wipe` after every request.
pub struct Block {
    at: *mut u8,
}

const BLOCK: usize = form::MAX + form::grown(form::MAX);

impl Block {
    pub fn new() -> io::Result<Block> {
        // SAFETY: a new private mapping of our own.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), BLOCK, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0) };
        if at == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let b = Block { at: at.cast() };
        // SAFETY: the mapping just made.
        if unsafe { libc::mlock(at, BLOCK) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // In no core dump, and empty in a child.
        for advice in [libc::MADV_DONTDUMP, libc::MADV_WIPEONFORK] {
            // SAFETY: the mapping just made.
            if unsafe { libc::madvise(at, BLOCK, advice) } != 0 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(b)
    }

    fn all(&mut self) -> &mut [u8] {
        // SAFETY: BLOCK bytes, mapped as long as self, reached only through it.
        unsafe { std::slice::from_raw_parts_mut(self.at, BLOCK) }
    }

    /// Where the password goes, and where its form is made.
    pub(crate) fn parts(&mut self) -> (&mut [u8], &mut [u8]) {
        self.all().split_at_mut(form::MAX)
    }

    fn wipe(&mut self) {
        crate::util::zero_bytes(self.all());
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        self.wipe();
        // SAFETY: the mapping of `new`, not used after this.
        unsafe { libc::munmap(self.at.cast(), BLOCK) };
    }
}

// --- the connection ---------------------------------------------------------------

/// Fill `to`, all of it by `end`.
pub(crate) fn read_by(s: &mut UnixStream, to: &mut [u8], end: Instant) -> Option<()> {
    let mut n = 0;
    while n < to.len() {
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        s.set_read_timeout(Some(left)).ok()?;
        match s.read(&mut to[n..]) {
            Ok(0) => return None,
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    Some(())
}

/// Whether the process of `pidfd` has ended (its descriptor is readable
/// then).
pub(crate) fn ended(pidfd: RawFd) -> bool {
    let mut p = libc::pollfd { fd: pidfd, events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd; no wait.
    unsafe { libc::poll(&mut p, 1, 0) != 0 }
}

/// Until there is something to read on `s`, for as long as that takes; None
/// once the session's leader has ended, whatever there is to read.
fn awaited(s: RawFd, leader: RawFd) -> Option<()> {
    let mut p = [s, leader].map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
    loop {
        // SAFETY: two pollfds.
        let r = unsafe { libc::poll(p.as_mut_ptr(), 2, -1) };
        if r > 0 {
            return (p[1].revents == 0).then_some(());
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return None;
        }
    }
}

/// The next request's line: the length it gives. The connection may be silent
/// for as long as it likes before it, while the leader lives. Read a byte at a
/// time, so that no byte of the password is taken with it. Err(None): the
/// connection is over.
fn read_line(s: &mut UnixStream, leader: RawFd, arrive: Duration) -> Result<(usize, Instant), Option<Answer>> {
    let mut line = [0u8; LINE_MAX];
    awaited(s.as_raw_fd(), leader).ok_or(None)?;
    loop {
        match s.read(&mut line[..1]) {
            Ok(0) => return Err(None),
            Ok(_) => break,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return Err(None),
        }
    }
    let end = Instant::now() + arrive;
    let mut n = 1;
    while line[n - 1] != b'\n' {
        if n == LINE_MAX {
            return Err(Some(Answer::Unavailable("request")));
        }
        read_by(s, &mut line[n..n + 1], end).ok_or(None)?;
        n += 1;
    }
    let v: Value = serde_json::from_slice(&line[..n]).map_err(|_| Some(Answer::Unavailable("request")))?;
    match v["length"].as_u64() {
        Some(l) if v["op"] == "check" && (1..=form::MAX as u64).contains(&l) => Ok((l as usize, end)),
        _ => Err(Some(Answer::Unavailable("request"))),
    }
}

/// Answer the requests of an admitted connection until it ends, or the
/// process of `leader` (a pidfd) does. `check` gets the password in its one
/// form.
pub fn serve(mut s: UnixStream, leader: RawFd, block: &mut Block, arrive: Duration, check: &dyn Fn(&UnixStream, &[u8]) -> Answer) {
    let _ = s.set_write_timeout(Some(ARRIVE));
    loop {
        let (length, end) = match read_line(&mut s, leader, arrive) {
            Ok(l) => l,
            Err(Some(a)) => {
                let _ = s.write_all(a.line().as_bytes());
                return;
            }
            Err(None) => return,
        };
        let (raw, out) = block.parts();
        let answer = read_by(&mut s, &mut raw[..length], end).map(|()| {
            match std::str::from_utf8(&raw[..length]).ok().and_then(|t| form::write(t, out)) {
                Some(n) => check(&s, &out[..n]),
                None => Answer::Unavailable("request"),
            }
        });
        block.wipe();
        let Some(answer) = answer else { return };
        // Nothing is said once the leader has ended.
        if ended(leader) || s.write_all(answer.line().as_bytes()).is_err() {
            return;
        }
    }
}

/// The socket, in place only once those it is for may connect to it: who is
/// answered is decided for each connection. `owner`: its one user, where it is
/// not everyone's.
pub(crate) fn listen(path: &str, owner: Option<u32>) -> io::Result<UnixListener> {
    let new = format!("{path}.new");
    let _ = std::fs::remove_file(&new);
    let listener = UnixListener::bind(&new)?;
    let mode = if let Some(uid) = owner {
        std::os::unix::fs::chown(&new, Some(uid), None)?;
        0o600
    } else {
        0o666
    };
    std::fs::set_permissions(&new, std::fs::Permissions::from_mode(mode))?;
    std::fs::rename(&new, path)?;
    Ok(listener)
}

/// Make the socket and answer on it, on threads of its own. `account`: the
/// name of the account with this user ID; `check`: its password check.
pub fn start(account: impl Fn(u32) -> Option<String> + Send + 'static,
             check: fn(&str, &UnixStream, &[u8]) -> Answer) -> io::Result<()> {
    let listener = listen(SOCKET, None)?;
    std::thread::Builder::new().name("check".into()).spawn(move || {
        let admit = |peer: &Real| caller(peer, &account);
        accept(&listener, "password check", 1, &admit, Arc::new(move |name: String, stream, leader: OwnedFd| {
            match Block::new() {
                Ok(mut block) => serve(stream, leader.as_raw_fd(), &mut block, ARRIVE, &|s, pw| check(&name, s, pw)),
                Err(e) => eprintln!("password check: no locked memory: {e}"),
            }
        }));
    })?;
    Ok(())
}

/// Who is answered is decided here, on the accepting thread, before a byte is
/// read: a connection that is refused costs a few small reads and no thread.
/// An admitted one has a thread, a place (`most` to a session) and its
/// session's leader as a descriptor.
pub(crate) fn accept<T: Send + 'static>(listener: &UnixListener, what: &str, most: usize,
                                        admit: &dyn Fn(&Real) -> Option<(T, Session)>,
                                        serve: Arc<dyn Fn(T, UnixStream, OwnedFd) + Send + Sync>) {
    let held = Arc::new(Held::default());
    let (mut refused, mut said) = (0u64, None::<Instant>);
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            // Out of descriptors or memory: wait instead of spinning.
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let peer = Real::of(&stream);
        let admitted = admit(&peer).and_then(|(t, session)| Some((t, held.take(&session, &stream, most)?)));
        let (Some((t, place)), Some(leader)) = (admitted, peer.pidfd) else {
            // One line a minute at most, so that no one fills the log.
            refused += 1;
            if said.is_none_or(|at| at.elapsed() >= Duration::from_secs(60)) {
                eprintln!("{what}: a connection was refused ({refused} so far)");
                said = Some(Instant::now());
            }
            continue;
        };
        let serve = serve.clone();
        let _ = std::thread::Builder::new().spawn(move || {
            let _place = place;
            serve(t, stream, leader);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};

    struct Fake {
        uid: Option<u32>,
        pid: Vec<i32>,
        asked: std::cell::Cell<usize>,
        session: Option<Session>,
    }

    impl Peer for Fake {
        fn uid(&self) -> Option<u32> {
            self.uid
        }
        fn pid(&self) -> Option<i32> {
            let i = self.asked.replace(self.asked.get() + 1);
            self.pid.get(i).copied()
        }
        fn session(&self) -> Option<Session> {
            self.session.clone()
        }
    }

    fn session(id: &str, uid: u32) -> Session {
        Session { id: id.into(), service: PAM_SERVICE.into(), uid, leader: 40, state: "active".into() }
    }

    fn leader() -> Fake {
        Fake { uid: Some(1000), pid: vec![40, 40], asked: Default::default(), session: Some(session("3", 1000)) }
    }

    fn ann(uid: u32) -> Option<String> {
        (uid == 1000).then(|| "ann".into())
    }

    #[test]
    fn only_the_leader_of_a_session_of_our_sign_in_is_answered() {
        assert_eq!(caller(&leader(), &ann), Some(("ann".into(), session("3", 1000))));
        let with = |change: fn(&mut Fake)| {
            let mut f = leader();
            change(&mut f);
            caller(&f, &ann)
        };
        // Each rule, broken alone.
        assert_eq!(with(|f| f.uid = None), None, "no user ID");
        assert_eq!(with(|f| {
            f.uid = Some(0);
            f.session.as_mut().unwrap().uid = 0;
        }), None, "root leading a session of its own: no account of ours");
        assert_eq!(with(|f| f.pid = vec![]), None, "no descriptor, or ended");
        assert_eq!(with(|f| f.pid = vec![41, 41]), None, "a child of the leader");
        assert_eq!(with(|f| f.pid = vec![40]), None, "ended while it was asked about");
        assert_eq!(with(|f| f.session = None), None, "in no session's scope");
        assert_eq!(with(|f| f.session.as_mut().unwrap().service = "systemd-user".into()), None, "another PAM service");
        assert_eq!(with(|f| f.session.as_mut().unwrap().uid = 1001), None, "another account's session");
        assert_eq!(with(|f| f.session.as_mut().unwrap().state = "closing".into()), None, "a session that is ending");
        assert!(with(|f| f.session.as_mut().unwrap().state = "online".into()).is_some());
    }

    #[test]
    fn a_session_holds_one_connection_and_an_account_four() {
        let held = Arc::new(Held::default());
        let pair = || UnixStream::pair().unwrap();
        let (a, a_far) = pair();
        let first = held.take(&session("1", 1000), &a, 1).unwrap();
        assert!(held.take(&session("1", 1000), &a, 1).is_none(), "a second of one session");
        let others: Vec<_> = (2..=4).map(|i| {
            let (s, far) = pair();
            (held.take(&session(&i.to_string(), 1000), &s, 1).unwrap(), far)
        }).collect();
        assert!(held.take(&session("5", 1000), &a, 1).is_none(), "a fifth of one account");
        let (b, _b_far) = pair();
        assert!(held.take(&session("6", 1001), &b, 1).is_some(), "another account");
        // Its other end closed, before its thread has seen it. Shut down, not
        // only dropped: a program another test starts holds it for a moment.
        a_far.shutdown(std::net::Shutdown::Both).unwrap();
        let (c, _c_far) = pair();
        let again = held.take(&session("1", 1000), &c, 1).unwrap();
        // The old thread's end does not take the new place away.
        drop(first);
        assert!(held.take(&session("1", 1000), &c, 1).is_none());
        drop((again, others));
        let (connections, threads) = { let all = held.all(); (all.0.len(), all.1) };
        assert_eq!((connections, threads), (0, 0), "every place given back");
    }

    #[test]
    fn the_threads_have_a_bound() {
        let held = Arc::new(Held::default());
        // Each caller has gone, so none holds a connection's place; their
        // threads are still there.
        let mut places: Vec<_> = (0..THREADS).map(|i| {
            let (s, _) = UnixStream::pair().unwrap();
            held.take(&session(&i.to_string(), 1000 + i as u32), &s, 1).unwrap()
        }).collect();
        let (s, _far) = UnixStream::pair().unwrap();
        assert!(held.take(&session("more", 2000), &s, 1).is_none());
        places.pop();
        assert!(held.take(&session("more", 2000), &s, 1).is_some());
    }

    #[test]
    fn the_block_is_locked_in_no_dump_and_empty_in_a_child() {
        let mut block = Block::new().unwrap();
        let at = format!("{:x}-", block.all().as_ptr() as usize);
        let maps = std::fs::read_to_string("/proc/self/smaps").unwrap();
        let flags = maps.lines().skip_while(|l| !l.starts_with(&at)).find(|l| l.starts_with("VmFlags:")).unwrap();
        let flags: Vec<_> = flags.split_whitespace().collect();
        for f in ["lo", "dd", "wf"] {
            assert!(flags.contains(&f), "{f} in {flags:?}");
        }
    }

    #[test]
    fn the_socket_is_in_place_with_its_mode() {
        let path = std::env::temp_dir().join(format!("check-{}", std::process::id()));
        let path = path.to_str().unwrap();
        std::fs::write(path, "left from before").unwrap();
        let _l = listen(path, None).unwrap();
        assert_eq!(std::fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o666);
        assert!(!std::path::Path::new(&format!("{path}.new")).exists());
        UnixStream::connect(path).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    fn pidfd(pid: u32) -> OwnedFd {
        // SAFETY: a system call with two integers; a new descriptor.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0) };
        assert!(fd >= 0);
        // SAFETY: as above.
        unsafe { OwnedFd::from_raw_fd(fd as RawFd) }
    }

    #[test]
    fn the_connection_ends_with_its_leader() {
        for pending in [false, true] {
            let mut leader = std::process::Command::new("sleep").arg("60").spawn().unwrap();
            let fd = pidfd(leader.id());
            let (near, far) = UnixStream::pair().unwrap();
            near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let (got, seen) = std::sync::mpsc::channel();
            let held = near.try_clone().unwrap();
            let t = std::thread::spawn(move || {
                serve(far, fd.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &|_, pw| {
                    got.send(pw.to_vec()).unwrap();
                    Answer::Right
                });
            });
            if pending {
                // A request that waits when the leader is found gone.
                leader.kill().unwrap();
                leader.wait().unwrap();
                let _ = (&held).write_all(&request(b"right"));
            } else {
                std::thread::sleep(Duration::from_millis(200));
                assert!(!t.is_finished(), "a silent connection was closed");
                leader.kill().unwrap();
                leader.wait().unwrap();
            }
            let mut r = BufReader::new(&near);
            let mut l = String::new();
            assert!(matches!(r.read_line(&mut l), Ok(0) | Err(_)) && l.is_empty(), "{l}");
            t.join().unwrap();
            assert!(seen.try_recv().is_err());
        }
    }

    #[test]
    fn a_check_that_outlives_its_leader_is_not_told() {
        let mut leader = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let fd = pidfd(leader.id());
        let (near, far) = UnixStream::pair().unwrap();
        near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        (&near).write_all(&request(b"right")).unwrap();
        let mut left = Some(&mut leader);
        let left = std::cell::RefCell::new(&mut left);
        serve(far, fd.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &|_, _| {
            let l = left.borrow_mut().take().unwrap();
            l.kill().unwrap();
            l.wait().unwrap();
            Answer::Right
        });
        let mut l = String::new();
        assert!(matches!(BufReader::new(&near).read_line(&mut l), Ok(0)) && l.is_empty(), "{l}");
    }

    /// A connection served by `serve`; what `check` was given, in order.
    fn served(arrive: Duration) -> (UnixStream, std::sync::mpsc::Receiver<Vec<u8>>, std::thread::JoinHandle<Vec<u8>>) {
        let (near, far) = UnixStream::pair().unwrap();
        let (got, seen) = std::sync::mpsc::channel();
        let t = std::thread::spawn(move || {
            let mut block = Block::new().unwrap();
            // This process stands for the leader.
            let leader = pidfd(std::process::id());
            serve(far, leader.as_raw_fd(), &mut block, arrive, &|_, pw| {
                got.send(pw.to_vec()).unwrap();
                if pw == b"right" { Answer::Right } else { Answer::Wrong(0) }
            });
            block.all().to_vec()
        });
        near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        (near, seen, t)
    }

    fn answer(r: &mut BufReader<&UnixStream>) -> String {
        let mut l = String::new();
        r.read_line(&mut l).unwrap();
        l
    }

    fn request(pw: &[u8]) -> Vec<u8> {
        [format!("{{\"op\":\"check\",\"length\":{}}}\n", pw.len()).as_bytes(), pw].concat()
    }

    #[test]
    fn requests_on_one_connection_are_answered_in_order_and_leave_nothing() {
        let (s, seen, t) = served(ARRIVE);
        let mut r = BufReader::new(&s);
        // Two at once, a newline and a NUL being bytes like any other, and the
        // one form made on the way.
        (&s).write_all(&[request(b"right"), request("no\ne\u{301}\0\u{a0}".as_bytes())].concat()).unwrap();
        assert_eq!(answer(&mut r), "{\"answer\":\"right\"}\n");
        assert_eq!(answer(&mut r), "{\"answer\":\"wrong\",\"seconds\":0}\n");
        assert_eq!(seen.recv().unwrap(), b"right");
        assert_eq!(seen.recv().unwrap(), "no\n\u{e9}\0 ".as_bytes());
        // The longest.
        (&s).write_all(&request(&[b'x'; form::MAX])).unwrap();
        assert!(answer(&mut r).contains("wrong"));
        // Not text: no check.
        (&s).write_all(&request(&[0xff])).unwrap();
        assert_eq!(answer(&mut r), Answer::Unavailable("request").line());
        s.shutdown(std::net::Shutdown::Write).unwrap();
        let block = t.join().unwrap();
        assert!(block.iter().all(|b| *b == 0), "the block is zeroed after every request");
    }

    #[test]
    fn a_line_that_cannot_be_read_ends_the_connection_with_no_check() {
        for bad in ["{\"op\":\"check\",\"length\":0}\n", "{\"op\":\"check\",\"length\":1025}\n",
                    "{\"op\":\"signin\",\"length\":1}\n", "{\"length\":1}\n", "check 1\n", &"x".repeat(LINE_MAX)] {
            let (s, seen, t) = served(ARRIVE);
            (&s).write_all(bad.as_bytes()).unwrap();
            assert_eq!(answer(&mut BufReader::new(&s)), Answer::Unavailable("request").line(), "{bad:?}");
            t.join().unwrap();
            assert!(seen.try_recv().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn silence_is_let_be_but_a_request_that_stalls_is_not() {
        let arrive = Duration::from_millis(200);
        for part in [&b"{\"op\""[..], b"{\"op\":\"check\",\"length\":5}\nrig"] {
            let (s, seen, t) = served(arrive);
            std::thread::sleep(arrive * 2);
            assert!(!t.is_finished(), "a silent connection was closed");
            (&s).write_all(part).unwrap();
            let start = Instant::now();
            let block = t.join().unwrap();
            assert!(start.elapsed() >= arrive && start.elapsed() < Duration::from_secs(3), "{:?}", start.elapsed());
            assert!(seen.try_recv().is_err());
            assert!(block.iter().all(|b| *b == 0), "a part of a password stayed");
        }
    }
}
