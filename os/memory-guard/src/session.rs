//! Who is answered: the leader of a session that our sign-in opened, which
//! hands the connection to the compositor; and the account service, which
//! says that a person is signing out. Nobody else, root's other programs
//! included. The leader's check is the account service's for a password
//! (os/accounts/src/check.rs, task T1305); it moves into os/peer, for both,
//! once that is on main.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;

/// The PAM service whose sessions are answered (os/accounts/own/rouge-signin).
const PAM_SERVICE: &str = "rouge-signin";
/// The account service's control group.
const ACCOUNTS: &str = "0::/system.slice/rouge-accounts.service";
const SO_PEERPIDFD: c_int = 77;

/// What the login service says of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: String,
    pub service: String,
    pub uid: u32,
    pub leader: i32,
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
    /// `/proc/PID/cgroup` of that process.
    fn control_group(&self, pid: i32) -> Option<String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    /// May only say that a person is signing out.
    Accounts,
    /// A person's session, by its leader.
    Person { uid: u32, session: String },
}

pub fn caller(peer: &dyn Peer) -> Option<Who> {
    let uid = peer.uid()?;
    let pid = peer.pid()?;
    if uid == 0 {
        let is_accounts = peer.control_group(pid)?.trim_end() == ACCOUNTS;
        return (is_accounts && peer.pid() == Some(pid)).then_some(Who::Accounts);
    }
    if !(1000..=60000).contains(&uid) {
        return None;
    }
    let s = peer.session()?;
    let leads = s.service == PAM_SERVICE && s.uid == uid && s.leader == pid;
    // Still the same living process: the number it was compared by was its own.
    (leads && peer.pid() == Some(pid)).then_some(Who::Person { uid, session: s.id })
}

/// The peer of an accepted connection.
pub struct Real {
    uid: Option<u32>,
    pidfd: Option<OwnedFd>,
}

fn peer_option<T>(s: &UnixStream, option: c_int, into: &mut T) -> bool {
    let mut len = std::mem::size_of::<T>() as libc::socklen_t;
    // SAFETY: getsockopt fills at most `len` bytes of `into`.
    let r = unsafe { libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, option, (into as *mut T).cast(), &mut len) };
    r == 0 && len as usize == std::mem::size_of::<T>()
}

impl Real {
    pub fn of(s: &UnixStream) -> Real {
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

    fn control_group(&self, pid: i32) -> Option<String> {
        std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()
    }
}

/// libsystemd's calls about login sessions, loaded at run time.
struct Logind {
    of_pidfd: unsafe extern "C" fn(c_int, *mut *mut c_char) -> c_int,
    service: unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> c_int,
    uid: unsafe extern "C" fn(*const c_char, *mut libc::uid_t) -> c_int,
    leader: unsafe extern "C" fn(*const c_char, *mut libc::pid_t) -> c_int,
}

fn logind() -> Option<&'static Logind> {
    static L: std::sync::OnceLock<Option<Logind>> = std::sync::OnceLock::new();
    L.get_or_init(|| {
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
            })
        }
    })
    .as_ref()
}

/// Load the library now, not at the first caller: its pages are then there
/// to be locked.
pub fn load() {
    logind();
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
            let (mut service, mut uid, mut leader) = (std::ptr::null_mut(), 0, 0);
            if (self.service)(c.as_ptr(), &mut service) < 0 {
                return None;
            }
            let service = taken(service)?;
            if (self.uid)(c.as_ptr(), &mut uid) < 0 || (self.leader)(c.as_ptr(), &mut leader) < 0 {
                return None;
            }
            Some(Session { id, service, uid, leader })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Fake {
        uid: u32,
        pids: Cell<u32>,
        session: Session,
        group: &'static str,
    }

    impl Peer for Fake {
        fn uid(&self) -> Option<u32> {
            Some(self.uid)
        }
        fn pid(&self) -> Option<i32> {
            let n = self.pids.get();
            self.pids.set(n.saturating_sub(1));
            (n > 0).then_some(42)
        }
        fn session(&self) -> Option<Session> {
            Some(self.session.clone())
        }
        fn control_group(&self, _: i32) -> Option<String> {
            Some(format!("{}\n", self.group))
        }
    }

    fn leader() -> Fake {
        Fake { uid: 1000, pids: Cell::new(2), session: Session { id: "3".into(), service: "rouge-signin".into(), uid: 1000, leader: 42 }, group: "0::/x" }
    }

    #[test]
    fn only_the_leader_of_our_sign_in_and_the_account_service() {
        assert_eq!(caller(&leader()), Some(Who::Person { uid: 1000, session: "3".into() }));
        let mut other = leader();
        other.session.leader = 41;
        assert_eq!(caller(&other), None, "another process of the session");
        let mut other = leader();
        other.session.service = "sshd".into();
        assert_eq!(caller(&other), None);
        let mut other = leader();
        other.session.uid = 1001;
        assert_eq!(caller(&other), None);
        let ended = leader();
        ended.pids.set(1);
        assert_eq!(caller(&ended), None, "ended while it was checked");
        let mut system = leader();
        system.uid = 990;
        system.session.uid = 990;
        assert_eq!(caller(&system), None);
        let mut root = leader();
        root.uid = 0;
        assert_eq!(caller(&root), None, "another program of root's");
        root.pids.set(2);
        root.group = "0::/system.slice/rouge-accounts.service";
        assert_eq!(caller(&root), Some(Who::Accounts));
    }
}
