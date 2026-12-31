//! Who is on the other end of a Unix socket, for a service on Rouge
//! (os/docs/service.md, "Who is calling").
//!
//! ```no_run
//! // A socket-activated service: the check, then a slot, then a thread.
//! let listener = rouge_peer::listen_activated().unwrap();
//! let slots = rouge_peer::Slots::new(4, 32);
//! let refusal = br#"{"error":"org.example.NotAllowed","parameters":{}}"#.to_vec();
//! let e = rouge_peer::serve(&listener, &slots, refusal, |mut conn, caller| {
//!     // Only a checked caller holding a slot gets here, on its own thread.
//!     let _ = rouge_peer::read_message(&mut conn, 4096, std::time::Duration::from_secs(10));
//!     let _ = caller;
//! });
//! rouge_peer::log!("accepting failed: {e}"); // then exit, and let systemd restart
//! ```
//!
//! Or the check alone, for a loop of a service's own:
//! `rouge_peer::caller(conn.as_fd())`, first, before anything is read from
//! the connection or a thread is made for it.
//!
//! # What it tells
//!
//! - The caller's user ID, from the socket (`SO_PEERCRED`, the credentials
//!   the kernel recorded when the caller connected).
//! - Where the caller runs, from its control group, read through a pidfd
//!   that the kernel gave for the peer (`SO_PEERPIDFD`): root, a system
//!   unit, a user's own process, or a process of a Flatpak sandbox of that
//!   user (and then the app's id).
//! - Whether its mounts say the same (`/proc/PID/mountinfo`): inside a
//!   Flatpak sandbox `/.flatpak-info` is a mount, and an app can neither
//!   make nor remove one. A caller with one sign and not the other is
//!   refused. The file itself is not read: `/proc/PID/root` is closed to a
//!   service with a user of its own, and to a user unit hardened as the
//!   skeleton's (measured, T807); the mount list is open to both. One
//!   exception: [`process`] reads it, for an app's bus proxy, from a root in
//!   memory and only where nothing is mounted over it.
//! - Whether that person is an administrator at this moment
//!   ([`Caller::is_administrator`]), from the user database and not from the
//!   groups of the process, which are those of its sign-in.
//!
//! # What it cannot tell
//!
//! - **One unsandboxed process of a user from another of the same user.**
//!   A user's processes outside a sandbox may move themselves into any
//!   control group of their own service manager (the subtree is delegated to
//!   the user): into `session.slice`, or into a scope named after any app.
//!   Measured on our image on 2026-12-19 (T213). And without Yama they may
//!   read and write each other's memory. So the desktop, a terminal, an
//!   agent's unsandboxed process and an app run outside a sandbox are all
//!   [`Kind::User`] with [`Sandbox::None`], and nothing here names them.
//! - **So a sandbox is a restriction, never a grant.** A service may refuse a
//!   Flatpak app what the user's own processes may do. It must never give an
//!   app id something it refuses the user's unsandboxed processes: any of
//!   them can make a scope with that app's name. This crate has no call that
//!   would let it. [`is_in_user_unit`] names a unit, and tells no more of
//!   these apart: it keeps a sandboxed app out, and nobody else.
//! - Where the caller was when it connected: the control group is read at
//!   the check. A process in a sandbox cannot move; one outside can.
//! - A connection handed to another process: the answer is about the
//!   process that connected.
//! - Anything about root: root can be anywhere and claim anything.
//! - A process that `flatpak-spawn --host` started outside its sandbox runs
//!   as the user's own, and is one.
//! - **An app's id is known only from its scope's name.** Flatpak puts an
//!   app in its scope through the user's service manager. Our Flatpak does
//!   not start an app that got none (T686; upstream's runs it in the control
//!   group of whoever started it, seen on 2026-12-19, T213). A sandbox
//!   without a scope is refused, whoever made it: its mounts say sandbox and
//!   its control group does not. That is `flatpak build`, or a Flatpak the
//!   person brought themselves.
//! - A person's rootless container into which a service's socket is shared
//!   runs as that person (its user namespace maps them to themselves) and
//!   is [`Sandbox::None`]; a process of a subordinate ID is refused (no slice
//!   of its own). Rootless containers live under the user's own manager,
//!   not `machine.slice`.
//!
//! # The failure rule
//!
//! Every path that cannot tell returns [`Refused`]. There is no "nobody", no
//! partial answer, and no process number in the result: a number can name
//! another process by the time it is used.

/// `eprintln!` that drops a line it cannot write. Whoever reads our log can be
/// gone before us, and `eprintln!` panics then, which ends a program that is
/// built to stop at a panic.
#[macro_export]
macro_rules! log {
    ($($line:tt)*) => {{
        use ::std::io::Write as _;
        // One write, so that two threads' lines do not mix.
        let mut text = ::std::format!($($line)*);
        text.push('\n');
        let _ = ::std::io::stderr().write_all(text.as_bytes());
    }};
}

mod administrator;
mod image_app;
mod left;
mod people;
mod rule;
mod secret;
mod serve;
mod sys;
mod text;
mod user_unit;
mod wire;

pub mod folder;
pub mod screen;
pub mod session;
pub mod state;

pub use image_app::{is_image_app, is_under, mounts_of, read_list, reserved_ids, IMAGE_APPS, RESERVED_IDS};
pub use left::{has_left, has_left_within};
pub use people::{may_call, person_at, Who, PEOPLE, SETUP};
pub use rule::{clean, valid_app_id};
pub use secret::{read_secret, Secret, SecretMemory};
pub use serve::{listen_activated, listen_activated_named, serve};
pub use text::one_line;
pub use user_unit::is_in_user_unit;
pub use wire::{read_message, write_message, ReadError, Slot, Slots};

use std::fmt;
use std::io;
use std::os::fd::BorrowedFd;

/// The longest `/proc/PID/cgroup` read; a real one is a few hundred bytes.
pub const CGROUP_MAX: usize = 4096;

/// The longest `/proc/PID/mountinfo` read; a real one is 10 to 20 KB.
pub const MOUNTS_MAX: usize = 1 << 20;
/// The most of an app's `.flatpak-info` that is read.
const INFO_MAX: usize = 64 * 1024;

/// A checked caller. Made only by [`caller`]: a service cannot make one
/// from a number it read somewhere else, so it cannot take a [`Slot`] for a
/// connection it has not checked (review row 6, os/docs/service.md):
///
/// ```compile_fail
/// let c = rouge_peer::Caller { uid: 1000, kind: rouge_peer::Kind::Root };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    uid: u32,
    kind: Kind,
}

impl Caller {
    /// The user ID the caller connected with.
    pub fn uid(&self) -> u32 {
        self.uid
    }

    /// Where it runs.
    pub fn kind(&self) -> &Kind {
        &self.kind
    }

    /// A process of a user's own outside any sandbox: the user, for every
    /// purpose (see "What it cannot tell").
    pub fn is_user_unsandboxed(&self) -> bool {
        matches!(self.kind, Kind::User { sandbox: Sandbox::None })
    }

    /// In a sandbox (a restriction only).
    pub fn is_sandboxed(&self) -> bool {
        matches!(self.kind, Kind::User { sandbox: Sandbox::Flatpak { .. } })
    }

    /// A short word for logs and replies: root, system, user or sandbox.
    pub fn class(&self) -> &'static str {
        match self.kind {
            Kind::Root => "root",
            Kind::System { .. } => "system",
            Kind::User { sandbox: Sandbox::None } => "user",
            Kind::User { .. } => "sandbox",
        }
    }
}

/// Where a caller runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// User ID 0, in a system unit, in `init.scope` or in a login session.
    Root,
    /// A system unit that does not run as root; `unit` is its name.
    System { unit: String },
    /// A process in the slice of the user it runs as.
    User { sandbox: Sandbox },
}

/// Whether a user's process runs in a sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sandbox {
    None,
    /// A Flatpak app's scope (`app-flatpak-ID-N.scope`).
    Flatpak { app_id: String },
}

impl Sandbox {
    /// Whether this is exactly the app `id` (the whole id, compared as is).
    pub fn is_app(&self, id: &str) -> bool {
        matches!(self, Sandbox::Flatpak { app_id } if app_id == id)
    }
}

/// The caller was refused. The reason is for the service's log; a reply to
/// the caller says only that it was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused(String);

impl Refused {
    pub fn reason(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "caller refused: {}", self.0)
    }
}

impl std::error::Error for Refused {}

pub(crate) fn refuse(why: impl Into<String>) -> Refused {
    Refused(why.into())
}

/// Check the peer of a connected Unix socket. Call it first on accept,
/// before reading anything from the connection or taking a slot for it.
pub fn caller(sock: BorrowedFd<'_>) -> Result<Caller, Refused> {
    let c = first(sock)?;
    second(sock, &c)?;
    Ok(c)
}

/// The same two signs for a process of which another part of the system has
/// told the number (polkit's `polkit.caller-pid`): there is no connection from
/// it here. The number is turned into a descriptor first, and everything is read
/// while that descriptor still names the same process. The one who told the
/// number is what says that it is this process.
///
/// One more is taken than by [`caller`]: what polkit names for a sandboxed
/// app's call is the app's bus proxy. It is in the app's scope, and Flatpak
/// gives it `/.flatpak-info` as a file in its root and not as a mount. So in an
/// app's scope, with no mount, that file is read and has to name the same app.
/// This needs a caller that may look into the process (root with
/// `CAP_SYS_PTRACE`).
pub fn process(pid: u32) -> Result<Caller, Refused> {
    let pidfd = sys::pidfd_open(pid).map_err(|e| refuse(format!("the process has ended or cannot be seen ({e})")))?;
    of_pidfd(&sys::Real, pidfd.try_clone(), Ok(pidfd))
}

pub(crate) fn of_pidfd<K: Kernel>(k: &K, pidfd: io::Result<K::Pidfd>, again: io::Result<K::Pidfd>) -> Result<Caller, Refused> {
    let pidfd = pidfd.map_err(|e| refuse(format!("no descriptor of the process ({e})")))?;
    let a = k.info(&pidfd).map_err(|e| refuse(format!("the process has ended or cannot be seen ({e})")))?;
    let c = decide(k, Ok(Cred { uid: a.euid, pid: a.pid }), Ok(pidfd))?;
    confirm_as(k, again, &c, true)?;
    Ok(c)
}

/// A caller as the rule tells it from a control group alone, for the tests of a
/// service that judges one. Not in the image's programs.
#[cfg(feature = "tests")]
pub fn caller_for_tests(path: &str, uid: u32) -> Result<Caller, Refused> {
    Ok(Caller { uid, kind: rule::classify(path, uid)? })
}

/// The first sign alone (a few small reads): what [`serve`] asks on its
/// accepting thread, to know whose slot a connection takes.
pub(crate) fn first(sock: BorrowedFd<'_>) -> Result<Caller, Refused> {
    decide(&sys::Real, sys::peer_cred(sock), sys::peer_pidfd(sock))
}

/// The second: the whole mount list, about half a millisecond.
pub(crate) fn second(sock: BorrowedFd<'_>, c: &Caller) -> Result<(), Refused> {
    confirm(&sys::Real, sys::peer_pidfd(sock), c)
}

/// The user ID that connected, as the socket has it (`SO_PEERCRED`), and
/// nothing of where that process runs; None where it cannot be read, and
/// where the socket has none recorded (not connected, not a Unix socket).
///
/// Not a caller check. It is for a socket that must take callers [`caller`]
/// refuses (a user database that every program asks), where the number only
/// counts connections, and for a request that its socket's mode already
/// keeps to root, where the number is asked once more. A service that
/// answers by who calls uses [`caller`] or [`serve`].
///
/// Its number is not the number of a checked caller, and does not pass for
/// one where a `u32` is asked:
///
/// ```compile_fail
/// use std::os::fd::AsFd;
/// fn decides(_uid: u32) {}
/// let (a, _b) = std::os::unix::net::UnixStream::pair().unwrap();
/// decides(rouge_peer::peer_uid(a.as_fd()).unwrap());
/// ```
///
/// Whoever means it says so:
///
/// ```
/// use std::os::fd::AsFd;
/// fn counts(_uid: u32) {}
/// let (a, _b) = std::os::unix::net::UnixStream::pair().unwrap();
/// counts(rouge_peer::peer_uid(a.as_fd()).unwrap().number());
/// ```
pub fn peer_uid(sock: BorrowedFd<'_>) -> Option<UncheckedUid> {
    // u32::MAX is how the kernel says "no user": it answers so, without an
    // error, for a socket that has no peer recorded.
    sys::peer_cred(sock).ok().filter(|c| c.uid != u32::MAX).map(|c| UncheckedUid(c.uid))
}

/// A user ID that nothing but the socket vouches for ([`peer_uid`]). A type
/// of its own, so that it cannot stand where [`Caller::uid`] is meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UncheckedUid(u32);

impl UncheckedUid {
    /// The number. Asking for it says that no caller check is wanted.
    pub fn number(self) -> u32 {
        self.0
    }
}

/// What the kernel says about a process, through its pidfd.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Info {
    pub pid: i32,
    pub euid: u32,
    pub cgroup_id: u64,
}

/// The peer's credentials as `SO_PEERCRED` gives them. The PID is never
/// used: it is here so that a test can show that it is not.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cred {
    pub uid: u32,
    #[allow(dead_code)]
    pub pid: i32,
}

/// The kernel, as the check uses it; a fake in the tests.
pub(crate) trait Kernel {
    type Pidfd;
    /// `PIDFD_GET_INFO`: an error once the process has ended.
    fn info(&self, pidfd: &Self::Pidfd) -> io::Result<Info>;
    /// `/proc/PID/cgroup`, at most `max` bytes (an error if longer).
    fn read_cgroup(&self, pid: i32, max: usize) -> io::Result<Vec<u8>>;
    /// `/proc/PID/mountinfo`, at most `max` bytes (an error if longer).
    fn read_mounts(&self, pid: i32, max: usize) -> io::Result<Vec<u8>>;
    /// `/proc/PID/root/.flatpak-info`, at most `max` bytes: a file and no link or
    /// mount, in a root held in memory.
    fn read_info(&self, _pid: i32, _max: usize) -> io::Result<Vec<u8>> {
        Err(io::ErrorKind::Unsupported.into())
    }
    /// The ID of the control group at `path` (its inode in cgroupfs).
    fn cgroup_id(&self, path: &str) -> io::Result<u64>;
}

/// The kernel's overflow user, `nobody` (/proc/sys/kernel/overflowuid).
const OVERFLOW: u32 = 65534;

pub(crate) fn decide<K: Kernel>(k: &K, cred: io::Result<Cred>, pidfd: io::Result<K::Pidfd>) -> Result<Caller, Refused> {
    let cred = cred.map_err(|e| refuse(format!("no peer credentials ({e})")))?;
    // The kernel's "no user" (not recorded), and the overflow user: in a user
    // namespace, every account that the namespace does not know, root among
    // them, has that one number. Neither says who it is.
    if matches!(cred.uid, u32::MAX | OVERFLOW) {
        return Err(refuse("the peer has no user ID"));
    }
    // No pidfd, no answer: a process number alone may name another process.
    let pidfd = pidfd.map_err(|e| refuse(format!("the kernel gave no pidfd for the peer ({e})")))?;
    let a = k.info(&pidfd).map_err(|e| refuse(format!("the caller has ended or cannot be seen ({e})")))?;
    if a.pid <= 0 {
        return Err(refuse("the caller is in another PID namespace"));
    }
    if a.euid != cred.uid {
        return Err(refuse("the caller's user ID changed after it connected"));
    }
    let path = group_of(k, &pidfd, a)?;
    let kind = rule::classify(&path, cred.uid)?;
    Ok(Caller { uid: cred.uid, kind })
}

/// The control group of the process that the pidfd said `a` of: read by its
/// number, and counted only while the pidfd says the same after it.
fn group_of<K: Kernel>(k: &K, pidfd: &K::Pidfd, a: Info) -> Result<String, Refused> {
    let text = k.read_cgroup(a.pid, CGROUP_MAX).map_err(|e| refuse(format!("the caller's control group could not be read ({e})")))?;
    let path = rule::cgroup_path(&text).ok_or_else(|| refuse("the caller's control group could not be parsed"))?;
    // The path read by number must be the group the pidfd's process is in...
    let id = k.cgroup_id(path).map_err(|e| refuse(format!("the caller's control group could not be looked up ({e})")))?;
    if id != a.cgroup_id {
        return Err(refuse("the caller's control group changed while it was read"));
    }
    // ...and that process must still be the same, in the same group.
    let b = k.info(pidfd).map_err(|e| refuse(format!("could not repeat the caller check ({e})")))?;
    if b != a {
        return Err(refuse("the caller changed while it was checked"));
    }
    Ok(path.to_string())
}

/// The second sign: the caller's mounts must agree with its control group.
/// In an app's scope and in a sandbox is the app; in neither is what the
/// first check found; one without the other is refused. The pidfd is asked
/// for again (it is of the process that connected, whenever it is asked).
pub(crate) fn confirm<K: Kernel>(k: &K, pidfd: io::Result<K::Pidfd>, c: &Caller) -> Result<(), Refused> {
    confirm_as(k, pidfd, c, false)
}

/// Whether `list`, a `.flatpak-info`, is the app `id`'s: the `name` of its
/// `[Application]` part.
fn names_app(list: &[u8], id: &str) -> bool {
    let Ok(text) = std::str::from_utf8(list) else { return false };
    let mut lines = text.lines().skip_while(|l| *l != "[Application]").skip(1).take_while(|l| !l.starts_with('['));
    lines.find_map(|l| l.strip_prefix("name=")) == Some(id)
}

/// [`confirm`]; with `may_be_proxy`, also the bus proxy of an app (see [`process`]).
fn confirm_as<K: Kernel>(k: &K, pidfd: io::Result<K::Pidfd>, c: &Caller, may_be_proxy: bool) -> Result<(), Refused> {
    let pidfd = pidfd.map_err(|e| refuse(format!("the kernel gave no pidfd for the peer ({e})")))?;
    let a = k.info(&pidfd).map_err(|e| refuse(format!("the caller has ended or cannot be seen ({e})")))?;
    if a.pid <= 0 || a.euid != c.uid {
        return Err(refuse("the caller changed after its first check"));
    }
    let list = k.read_mounts(a.pid, MOUNTS_MAX).map_err(|e| refuse(format!("the caller's mounts could not be read ({e})")))?;
    let mark = rule::has_flatpak_mark(&list).ok_or_else(|| refuse("the caller's mounts could not be parsed"))?;
    // The list was read by number: the process must still be the same.
    let b = k.info(&pidfd).map_err(|e| refuse(format!("could not repeat the caller check ({e})")))?;
    if (b.pid, b.euid) != (a.pid, a.euid) {
        return Err(refuse("the caller changed while it was checked"));
    }
    let is_proxy = || match &c.kind {
        Kind::User { sandbox: Sandbox::Flatpak { app_id } } if may_be_proxy => {
            let named = k.read_info(a.pid, INFO_MAX).is_ok_and(|text| names_app(&text, app_id));
            // Read by number too.
            named && k.info(&pidfd).is_ok_and(|b| (b.pid, b.euid) == (a.pid, a.euid))
        }
        _ => false,
    };
    match (c.is_sandboxed(), mark) {
        (true, false) if is_proxy() => Ok(()),
        (true, false) => Err(refuse("in an app's scope and in no app's sandbox")),
        (false, true) => Err(refuse("in an app's sandbox and in no app's scope")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
