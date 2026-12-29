//! What the login service is asked, on its Varlink socket. Whatever cannot
//! be read is a `Fault`, never an empty list.

use crate::messages::{How, Line};
use crate::rule::{clean, is_system, Blockers, Someone, LINES};
use rouge_peer::write_message;
use serde::Deserialize;
use std::io::{self, BufRead, BufReader, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// For the order to stop, which waits for polkit.
const ORDER_TIME: Duration = Duration::from_secs(10);
/// The longest reply that is kept whole.
const REPLY_MAX: usize = 1 << 20;

/// The sign-in screen's user (os/files/session/rouge-greeter.conf).
pub const SIGN_IN_SCREEN: u32 = 849;

/// Why a question has no answer, for the journal.
#[derive(Debug, PartialEq, Eq)]
pub struct Fault {
    pub why: String,
    /// The question was not even sent.
    pub is_unsent: bool,
}

impl Fault {
    pub fn new(why: impl Into<String>) -> Fault {
        Fault { why: why.into(), is_unsent: false }
    }
}

/// Why an order was not taken.
#[derive(Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// A line that was not there a moment ago.
    Held,
    Refused(String),
    /// The login service is busy with another: a stop, or a sleep.
    UnderWay,
    /// No reply: it may still happen.
    MayBe(String),
}

pub struct Login {
    pub socket: PathBuf,
}

/// A reply, but for its parameters: an error has some of its own.
#[derive(Deserialize)]
struct Head {
    error: Option<String>,
    #[serde(default)]
    continues: bool,
}
#[derive(Deserialize)]
struct Reply<T> {
    parameters: Option<T>,
}
/// A reply over REPLY_MAX, read as it comes: `L` names what is wanted of it,
/// and the rest is passed over without being kept.
#[derive(Deserialize)]
struct LongReply<L> {
    error: Option<String>,
    #[serde(default)]
    continues: bool,
    parameters: Option<L>,
}
/// For what has no business being that long: it cannot be read.
#[derive(Deserialize)]
enum Never {}

enum One<'a, T, L> {
    /// With the reply as it came, for what `T` leaves out.
    Whole(T, &'a [u8]),
    Long(L),
}

/// The login service's end of the connection, until `end`.
struct Timed {
    s: UnixStream,
    end: Instant,
}
impl Read for Timed {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.s.set_read_timeout(Some(left(self.end)?))?;
        self.s.read(buf)
    }
}

/// What is left of one message: it ends at the NUL, which is taken too.
struct Rest<'a, R> {
    from: &'a mut R,
    is_over: bool,
}
impl<R: BufRead> Read for Rest<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.is_over {
            return Ok(0);
        }
        let b = self.from.fill_buf()?;
        let nul = b.iter().position(|c| *c == 0);
        let n = nul.unwrap_or(b.len()).min(buf.len());
        buf[..n].copy_from_slice(&b[..n]);
        self.is_over = nul == Some(n);
        self.from.consume(n + usize::from(self.is_over));
        Ok(n)
    }
}

/// The time until `end`; never zero, which would mean "no limit" to the
/// socket calls.
fn left(end: Instant) -> io::Result<Duration> {
    match end.saturating_duration_since(Instant::now()) {
        Duration::ZERO => Err(io::ErrorKind::TimedOut.into()),
        t => Ok(t),
    }
}

/// Connect within `time`. The standard library's connect waits without a
/// limit when the other side has stopped accepting and its queue is full.
pub fn connect(path: &Path, time: Duration) -> io::Result<UnixStream> {
    // SAFETY: a zeroed sockaddr_un is a valid one.
    let mut to: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    to.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let p = path.as_os_str().as_bytes();
    if p.len() >= to.sun_path.len() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    for (to, from) in to.sun_path.iter_mut().zip(p) {
        *to = *from as libc::c_char;
    }
    // SAFETY: a new socket, owned from here on.
    let s = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
    if s < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: as above; nothing else has this number.
    let s = UnixStream::from(unsafe { OwnedFd::from_raw_fd(s) });
    s.set_write_timeout(Some(time))?;
    // SAFETY: an address of ours, with its own size.
    let r = unsafe { libc::connect(s.as_raw_fd(), std::ptr::from_ref(&to).cast(), size_of::<libc::sockaddr_un>() as libc::socklen_t) };
    if r < 0 { Err(io::Error::last_os_error()) } else { Ok(s) }
}

#[derive(Deserialize)]
struct Nothing {}

#[derive(Deserialize)]
struct Seat {
    runtime: SeatNow,
}
#[derive(Deserialize)]
struct SeatNow {
    #[serde(rename = "ActiveSession")]
    active: Option<String>,
}

#[derive(Deserialize)]
struct Session {
    context: SessionIs,
    runtime: SessionNow,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SessionIs {
    #[serde(rename = "UID")]
    uid: u32,
    class: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SessionNow {
    state: String,
}
impl Session {
    /// A person's own session, at the screen or from afar: not the sign-in
    /// screen's, not a service manager's, not a timer's, and not one that
    /// is ending.
    fn is_of_a_person(&self) -> bool {
        self.context.class.starts_with("user") && self.runtime.state != "closing"
    }

    /// One whose program is answered while it is in front: a person's own, or the
    /// sign-in screen's, by its user and its class, both. The setup of a new
    /// computer has a session of that class too, of another user.
    fn is_of_a_caller(&self) -> bool {
        if self.context.uid == SIGN_IN_SCREEN { self.context.class == "greeter" && self.runtime.state != "closing" } else { self.is_of_a_person() }
    }

    /// Does it show that its person is signed in? Their service manager's
    /// does too: while their desktop is started again after a crash they have
    /// no other. A sign-out ends the manager before it closes the folder. The
    /// sign-in screen is there by its own session alone.
    fn is_of_someone_signed_in(&self) -> bool {
        self.is_of_a_caller() || self.context.uid != SIGN_IN_SCREEN && self.context.class.starts_with("manager") && self.runtime.state != "closing"
    }
}

#[derive(Deserialize)]
struct User {
    context: UserIs,
}
#[derive(Deserialize)]
struct UserIs {
    #[serde(rename = "UID")]
    uid: u32,
    #[serde(rename = "Name")]
    name: String,
}

/// All of a line but its two texts, which are the holder's own.
#[derive(Deserialize)]
struct Inhibitor {
    context: Whose,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Whose {
    what: Vec<String>,
    mode: String,
    #[serde(rename = "UID")]
    uid: u32,
}
/// The two texts, looked for in the system's lines alone.
#[derive(Deserialize, Default)]
struct Texts {
    context: TextsAre,
}
#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
struct TextsAre {
    who: Option<String>,
    why: Option<String>,
}

impl Login {
    /// Ask `method` and give each reply to `take`. The end is Ok(None), or
    /// the name of the error the login service answered with.
    ///
    /// A last reply of `{}`, without parameters, is how it says that there
    /// is nothing to list, or that an order is taken (seen with systemd
    /// 261.5; its own description of the interface names an error for the
    /// first).
    fn ask<T, L>(&self, method: &str, parameters: &str, more: bool, end: Instant, mut take: impl FnMut(One<'_, T, L>)) -> Result<Option<String>, Fault>
    where
        T: for<'a> Deserialize<'a>,
        L: for<'a> Deserialize<'a>,
    {
        let fault = |e: String| Fault::new(format!("{method}: {e}"));
        let unsent = |e: io::Error| Fault { is_unsent: true, ..fault(e.to_string()) };
        let mut s = left(end).and_then(|t| connect(&self.socket, t)).map_err(unsent)?;
        let call = format!(r#"{{"method":"{method}","parameters":{parameters},"more":{more}}}"#);
        left(end).and_then(|t| write_message(&mut s, call.as_bytes(), t)).map_err(|e| fault(e.to_string()))?;
        let mut from = BufReader::with_capacity(64 << 10, Timed { s, end });
        loop {
            let mut buf = Vec::new();
            let whole;
            (&mut from).take(REPLY_MAX as u64).read_until(0, &mut buf).map_err(|e| fault(e.to_string()))?;
            let (one, head) = if buf.last() == Some(&0) {
                buf.pop();
                let head: Head = serde_json::from_slice(&buf).map_err(|e| fault(e.to_string()))?;
                if head.error.is_some() {
                    return Ok(head.error);
                }
                let r: Reply<T> = serde_json::from_slice(&buf).map_err(|e| fault(e.to_string()))?;
                whole = buf;
                (r.parameters.map(|t| One::Whole(t, &whole)), head)
            } else if buf.len() == REPLY_MAX {
                let all = buf.chain(Rest { from: &mut from, is_over: false });
                let r: LongReply<L> = serde_json::from_reader(BufReader::new(all)).map_err(|e| fault(format!("a reply over the bound: {e}")))?;
                (r.parameters.map(One::Long), Head { error: r.error, continues: r.continues })
            } else {
                return Err(fault("the connection ended before the reply".into()));
            };
            if head.error.is_some() {
                return Ok(head.error);
            }
            match one {
                Some(one) => take(one),
                None if head.continues => return Err(fault("an empty reply inside a list".into())),
                None => {}
            }
            if !head.continues {
                return Ok(None);
            }
        }
    }

    /// Every reply to `method`; none when the login service says `none`,
    /// the other way to say that there is nothing to list.
    fn list<T: for<'a> Deserialize<'a>>(&self, method: &str, parameters: &str, more: bool, none: &str, end: Instant) -> Result<Vec<T>, Fault> {
        let mut out = Vec::new();
        let last = self.ask(method, parameters, more, end, |one: One<'_, T, Never>| match one {
            One::Whole(t, _) => out.push(t),
            One::Long(never) => match never {},
        })?;
        match last {
            None => Ok(out),
            Some(e) if e == none && out.is_empty() => Ok(out),
            Some(e) => Err(Fault::new(format!("{method}: {e}"))),
        }
    }

    /// The person whose session is the active one at the screen, or
    /// `SIGN_IN_SCREEN` while that is, and the session's name.
    pub fn at_the_screen(&self, end: Instant) -> Result<Option<(u32, String)>, Fault> {
        let seats: Vec<Seat> = self.list("io.systemd.Login.ListSeats", r#"{"Id":"seat0"}"#, false, "io.systemd.Login.NoSuchSeat", end)?;
        let Some(id) = seats.into_iter().next().and_then(|s| s.runtime.active) else { return Ok(None) };
        let which = serde_json::json!({ "Id": id }).to_string();
        let sessions: Vec<Session> = self.list("io.systemd.Login.ListSessions", &which, false, "io.systemd.Login.NoSuchSession", end)?;
        Ok(sessions.iter().find(|s| s.is_of_a_caller() && s.runtime.state == "active").map(|s| (s.context.uid, id)))
    }

    /// The account name of `uid`, who is signed in.
    pub fn name(&self, uid: u32, end: Instant) -> Result<String, Fault> {
        let users: Vec<User> = self.list("io.systemd.Login.ListUsers", &format!(r#"{{"UID":{uid}}}"#), false, "io.systemd.Login.NoSuchUser", end)?;
        users.into_iter().find(|u| u.context.uid == uid).map(|u| u.context.name).ok_or_else(|| Fault::new(format!("no user {uid} is signed in")))
    }

    /// Everyone who is signed in, once each, and the sign-in screen while it is
    /// there. The names are asked for only when one will be said, someone's who is
    /// not `caller`: with nobody else the order comes one question sooner after
    /// the look.
    pub fn signed_in(&self, caller: u32, end: Instant) -> Result<Vec<Someone>, Fault> {
        let sessions: Vec<Session> = self.list("io.systemd.Login.ListSessions", "{}", true, "io.systemd.Login.NoSuchSession", end)?;
        let uids = || sessions.iter().filter(|s| s.is_of_someone_signed_in()).map(|s| s.context.uid);
        let users: Vec<User> = if uids().any(|u| u != caller && !is_system(u)) {
            self.list("io.systemd.Login.ListUsers", "{}", true, "io.systemd.Login.NoSuchUser", end)?
        } else {
            Vec::new()
        };
        let mut all: Vec<Someone> = Vec::new();
        for uid in uids() {
            if all.iter().all(|p| p.uid != uid) {
                // Signed out between the two lists: known by the number.
                let name = users.iter().find(|u| u.context.uid == uid).map_or_else(String::new, |u| clean(&u.context.name));
                all.push(Someone { uid, name });
            }
        }
        Ok(all)
    }

    /// The lines that keep the computer from stopping. Those that only delay
    /// it, or are about sleep, are not among them.
    ///
    /// Of a person's line nothing is kept, and its texts are not looked at.
    /// One of the system's over the bound holds like any other, without its
    /// texts.
    pub fn blockers(&self, end: Instant) -> Result<Blockers, Fault> {
        let mut out = Blockers::default();
        let last = self.ask("io.systemd.Login.ListInhibitors", "{}", true, end, |one: One<'_, Inhibitor, Inhibitor>| {
            let (whose, reply) = match one {
                One::Whole(i, reply) => (i.context, reply),
                One::Long(i) => (i.context, &[][..]),
            };
            // Any mode but `delay` counts, one we do not know too.
            if whose.mode == "delay" || !whose.what.iter().any(|w| w == "shutdown") {
                return;
            }
            if !is_system(whose.uid) {
                out.has_a_persons = true;
            } else if out.systems.len() < LINES {
                let texts = serde_json::from_slice::<Reply<Texts>>(reply).ok().and_then(|r| r.parameters).unwrap_or_default().context;
                let text = |t: Option<String>| clean(&t.unwrap_or_default());
                out.systems.push(Line { who: text(texts.who), why: text(texts.why) });
            }
        })?;
        match last {
            None => Ok(out),
            Some(e) if e == "io.systemd.Login.NoSuchInhibitor" && out == Blockers::default() => Ok(out),
            Some(e) => Err(Fault::new(format!("ListInhibitors: {e}"))),
        }
    }

    /// Restart or shut down. Ok once the login service has taken the order.
    pub fn stop(&self, how: How, past_lines: bool) -> Result<(), NotTaken> {
        let method = match how {
            How::Restart => "io.systemd.Shutdown.Reboot",
            How::ShutDown => "io.systemd.Shutdown.PowerOff",
        };
        let end = Instant::now() + ORDER_TIME;
        match self.ask(method, &format!(r#"{{"skipInhibitors":{past_lines}}}"#), false, end, |_: One<'_, Nothing, Never>| {}) {
            Ok(None) => Ok(()),
            Ok(Some(e)) if e == "io.systemd.Shutdown.BlockedByInhibitor" => Err(NotTaken::Held),
            Ok(Some(e)) if e == "io.systemd.Shutdown.AlreadyInProgress" => Err(NotTaken::UnderWay),
            Ok(Some(e)) => Err(NotTaken::Refused(e)),
            Err(f) if f.is_unsent => Err(NotTaken::Refused(f.why)),
            Err(f) => Err(NotTaken::MayBe(f.why)),
        }
    }
}
