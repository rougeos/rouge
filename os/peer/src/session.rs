//! Whether the caller leads a login session of one PAM service, for a system
//! service that answers a session's own leader and no other process of the
//! person (the account service's password check, task T1305; the memory
//! guard, task T1308). A leader hands the connection on, where it does, only
//! to what it starts for that.
//!
//! The process is the one of the descriptor the kernel gave for the peer
//! (`SO_PEERPIDFD`), and its number counts only while that descriptor still
//! gives it. libsystemd is loaded at run time, so that a service that never
//! asks does not link it.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd, RawFd};

/// What the login service says of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// once it has ended.
    fn pid(&self) -> Option<i32>;
    /// The session whose scope that process is in.
    fn session(&self) -> Option<Session>;
}

/// The session of the PAM service `service` that the caller leads: its own
/// user's, and not on its way out. None for everyone else, and when anything
/// cannot be read.
pub fn leads(peer: &dyn Peer, service: &str) -> Option<Session> {
    let uid = peer.uid()?;
    let pid = peer.pid()?;
    let s = peer.session()?;
    let leads = s.service == service && s.uid == uid && s.leader == pid && matches!(s.state.as_str(), "active" | "online");
    // Still the same living process: the number it was compared by was its own.
    (leads && peer.pid() == Some(pid)).then_some(s)
}

/// The peer of a connected Unix socket, asked of the kernel and libsystemd.
pub struct Real {
    uid: Option<u32>,
    pidfd: Option<OwnedFd>,
}

impl Real {
    pub fn of(sock: &impl AsFd) -> Real {
        Real { uid: crate::sys::peer_cred(sock.as_fd()).ok().map(|c| c.uid), pidfd: crate::sys::peer_pidfd(sock.as_fd()).ok() }
    }

    /// The kernel's descriptor of the peer's process.
    pub fn pidfd(&self) -> Option<BorrowedFd<'_>> {
        self.pidfd.as_ref().map(|f| f.as_fd())
    }

    pub fn into_pidfd(self) -> Option<OwnedFd> {
        self.pidfd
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

/// The user whose session is in front on a seat; None where it is not known.
pub fn front(seat: &str) -> Option<u32> {
    in_front(seat).map(|(_, uid)| uid)
}

/// That session's number too.
pub fn in_front(seat: &str) -> Option<(String, u32)> {
    let logind = logind()?;
    let seat = std::ffi::CString::new(seat).ok()?;
    let (mut session, mut uid): (*mut c_char, libc::uid_t) = (std::ptr::null_mut(), 0);
    // SAFETY: the symbol has the type of sd-login.h; the string it gives is
    // ours to free.
    unsafe {
        let r = (logind.active)(seat.as_ptr(), &mut session, &mut uid);
        let id = (r >= 0 && !session.is_null()).then(|| CStr::from_ptr(session).to_str().map(String::from));
        libc::free(session.cast());
        Some((id?.ok()?, uid))
    }
}

/// Load libsystemd now, not at the first caller: for a service that locks its
/// memory, or that would say at its start that it cannot answer anyone.
pub fn load() -> bool {
    logind().is_some()
}

struct Logind {
    of_pidfd: unsafe extern "C" fn(c_int, *mut *mut c_char) -> c_int,
    service: unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> c_int,
    uid: unsafe extern "C" fn(*const c_char, *mut libc::uid_t) -> c_int,
    leader: unsafe extern "C" fn(*const c_char, *mut libc::pid_t) -> c_int,
    state: unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> c_int,
    active: unsafe extern "C" fn(*const c_char, *mut *mut c_char, *mut libc::uid_t) -> c_int,
}

fn logind() -> Option<&'static Logind> {
    static L: std::sync::OnceLock<Option<Logind>> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        let l = load_logind();
        if l.is_none() {
            log!("libsystemd's session calls cannot be loaded: every caller that must lead a session is refused");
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
        let sym = |name: &CStr| Some(libc::dlsym(h, name.as_ptr())).filter(|p| !p.is_null());
        Some(Logind {
            of_pidfd: std::mem::transmute::<*mut c_void, _>(sym(c"sd_pidfd_get_session")?),
            service: std::mem::transmute::<*mut c_void, _>(sym(c"sd_session_get_service")?),
            uid: std::mem::transmute::<*mut c_void, _>(sym(c"sd_session_get_uid")?),
            leader: std::mem::transmute::<*mut c_void, _>(sym(c"sd_session_get_leader")?),
            state: std::mem::transmute::<*mut c_void, _>(sym(c"sd_session_get_state")?),
            active: std::mem::transmute::<*mut c_void, _>(sym(c"sd_seat_get_active")?),
        })
    }
}

/// A string that sd-login allocated.
///
/// # Safety
/// `p` is null or from malloc, ended by a NUL, and owned by the caller.
unsafe fn taken(p: *mut c_char) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let s = CStr::from_ptr(p).to_str().ok().map(String::from);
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
            let c = CString::new(id.as_str()).ok()?;
            let (mut service, mut state) = (std::ptr::null_mut(), std::ptr::null_mut());
            let (mut uid, mut leader) = (0, 0);
            if (self.service)(c.as_ptr(), &mut service) < 0 {
                return None;
            }
            let service = taken(service)?;
            if (self.uid)(c.as_ptr(), &mut uid) < 0 || (self.leader)(c.as_ptr(), &mut leader) < 0 || (self.state)(c.as_ptr(), &mut state) < 0 {
                return None;
            }
            let state = taken(state)?;
            Some(Session { id, service, uid, leader, state })
        }
    }
}
