//! The password check for the lock screen (task T1305): a socket of its own,
//! on which the leader of a session of our sign-in (the PAM service
//! rouge-signin) asks whether a password is right for that session's account.
//! Nothing is opened, mounted, repaired or written by it.
//!
//! The socket is opened to our own sessions alone: root's and the group
//! rouge-lock's, which has no member; the unit of a person's session
//! (rouge-session@.service) holds it.
//!
//! `{"op":"reader","on":B}` says that the screen reader was turned on or off
//! (reader.rs), of the session in front alone.
//!
//! The compositor's words of a change between people also come here
//! (between.rs), and those of the question for an administrator's password
//! (question.rs).
//!
//! On the connection, any number of times: one line `{"op":"check","length":N}`,
//! then the N bytes of the password; one line of answer. The bytes go into one
//! locked block that is zeroed after every request. The one exception is the
//! normalizer's own working space, used only for text that is not in NFC
//! already (form.rs).
//!
//! An admitted connection is told so, once and before anything is read:
//! `{"answer":"ready"}`. Until then a caller may still be in the queue, though
//! its connect succeeded. A refused one is closed without a word.
//!
//! The compositor connects when the session starts and keeps the connection,
//! so it knows before it locks that the check exists.

use crate::between::{Out, Sessions, Who, Word, WRITE};
use crate::form;
use crate::question;
use crate::reader;
use crate::tries::{self, Refused, Said};
use serde_json::{json, Value};
use std::io::{self, Read, Write};
use rouge_peer::session::{self, Peer, Real, Session};
use rouge_peer::SecretMemory;
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const SOCKET: &str = "/run/rouge/accounts-check";
/// The PAM service whose sessions are answered (own/rouge-signin).
const PAM_SERVICE: &str = "rouge-signin";
/// The group that may connect (own/rouge-lock.conf).
const GROUP: &std::ffi::CStr = c"rouge-lock";
/// Connections an account holds at once: one for each of its sessions. (Where one
/// session may hold more, as the sign-in screen's, that many.)
const PER_ACCOUNT: usize = 4;
/// Threads that serve connections at once, on the whole computer. A thread
/// outlives its connection's place while its check is still under way.
const THREADS: usize = 32;
/// How many of them one session has beyond the connections it holds at once,
/// so that one that connects and closes again and again cannot use up all.
const LEFT_BEHIND: usize = 3;
/// The longest a request takes to arrive, from its first byte.
const ARRIVE: Duration = Duration::from_secs(10);
/// The longest request line, its end included (a check's is under 40 bytes).
const LINE_MAX: usize = 64;
/// The same where changes between people are made.
const WORDS_MAX: usize = 256;
/// The first line on an admitted connection. With changes between people:
/// `people`: a compositor may say its words here; `others`: changes are made
/// (between.rs). Without them nothing says that there is such a thing.
const READY: &str = r#"{"answer":"ready"}"#;
const READY_FOR_WORDS: &str = r#"{"answer":"ready","people":2,"others":true}"#;
/// The longest line, without its end, that a compositor takes before version 2 of
/// `people`.
const TAKEN: usize = 256;
/// Beside "wrong": how the password that counts now was set (own.rs, `password_set`).
pub(crate) const PASSWORD_SET: &str = "password_set";

/// What a check came to.
#[derive(Debug, PartialEq)]
pub enum Answer {
    Right,
    /// With the seconds until the next try (tries.rs).
    Wrong(u64),
    /// Nothing was checked: the seconds left of the wait.
    Early(u64),
    Busy,
    /// With one of: memory, image, repair, account, error, request.
    Unavailable(&'static str),
}

impl Answer {
    pub fn said(&self) -> Value {
        match self {
            Answer::Right => json!({"answer": "right"}),
            Answer::Wrong(s) => json!({"answer": "wrong", "seconds": s}),
            Answer::Early(s) => json!({"answer": "early", "seconds": s}),
            Answer::Busy => json!({"answer": "busy"}),
            Answer::Unavailable(why) => json!({"answer": "unavailable", "reason": why}),
        }
    }

    pub fn line(&self) -> String {
        format!("{}\n", self.said())
    }
}

// --- who is calling -------------------------------------------------------------

/// The account and session of a caller that is answered: an account of ours,
/// whose session of our sign-in the caller leads.
pub fn caller(peer: &dyn Peer, account: &dyn Fn(u32) -> Option<String>) -> Option<(String, Session)> {
    let name = account(peer.uid()?)?;
    Some((name, session::leads(peer, PAM_SERVICE)?))
}

/// The connections held, at most one a session, and the threads that serve
/// them.
#[derive(Default)]
pub struct Held(Mutex<HeldNow>);

#[derive(Default)]
struct HeldNow {
    connections: Vec<(u64, String, u32, UnixStream)>,
    /// The threads that live, by the session of the connection each serves.
    threads: Vec<(u64, String)>,
}

/// A held connection and its thread, until it is dropped.
pub struct Place {
    held: Arc<Held>,
    number: u64,
}

impl Held {
    fn all(&self) -> MutexGuard<'_, HeldNow> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `most`: how many of one session's connections are held at once.
    pub fn take(self: &Arc<Self>, session: &Session, stream: &UnixStream, most: usize) -> Option<Place> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let mut all = self.all();
        let HeldNow { connections, threads } = &mut *all;
        // One whose other end is closed holds no place, seen or not yet.
        connections.retain(|(.., s)| !crate::turns::hung_up(s.as_raw_fd()));
        if threads.len() >= THREADS
            || threads.iter().filter(|(_, id)| *id == session.id).count() >= most + LEFT_BEHIND
            || connections.iter().filter(|(_, id, ..)| *id == session.id).count() >= most
            || connections.iter().filter(|(_, _, u, _)| *u == session.uid).count() >= PER_ACCOUNT.max(most)
        {
            return None;
        }
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        connections.push((number, session.id.clone(), session.uid, stream.try_clone().ok()?));
        threads.push((number, session.id.clone()));
        Some(Place { held: self.clone(), number })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut all = self.held.all();
        all.connections.retain(|(n, ..)| *n != self.number);
        all.threads.retain(|(n, _)| *n != self.number);
    }
}

// --- the password -----------------------------------------------------------------

/// One block of memory for a secret: the bytes as they came, then their one
/// form. Zeroed when dropped, and by `wipe` after every request.
pub struct Block(SecretMemory);

impl Block {
    pub fn new() -> io::Result<Block> {
        SecretMemory::new(form::MAX + form::grown(form::MAX)).map(Block)
    }

    /// Where the password goes, and where its form is made.
    pub(crate) fn parts(&mut self) -> (&mut [u8], &mut [u8]) {
        self.0.split_at_mut(form::MAX)
    }

    fn wipe(&mut self) {
        self.0.wipe();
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
    loop {
        // SAFETY: one pollfd; no wait.
        let r = unsafe { libc::poll(&mut p, 1, 0) };
        // An interrupted question is no answer.
        if r >= 0 || io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return r != 0;
        }
    }
}

/// Until there is something to read on `s`, for as long as that takes, or
/// until `end`; None then, and once the process of `leader` has ended, whatever
/// there is to read.
pub(crate) fn awaited(s: RawFd, leader: RawFd, end: Option<Instant>) -> Option<()> {
    let mut p = [s, leader].map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
    loop {
        // Rounded up, so that a wait that is over is over.
        let left = end.map_or(-1, |e| i32::try_from(e.saturating_duration_since(Instant::now()).as_micros().div_ceil(1000)).unwrap_or(i32::MAX));
        // SAFETY: two pollfds.
        let r = unsafe { libc::poll(p.as_mut_ptr(), 2, left) };
        if r > 0 {
            return (p[1].revents == 0).then_some(());
        }
        if r == 0 {
            return None;
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return None;
        }
    }
}

/// What a line asks.
#[derive(Debug, PartialEq)]
enum Request {
    /// The password's bytes follow, this many.
    Check(usize),
    /// The compositor takes words: those of this version of the line.
    People(u64),
    /// Somebody else is to be brought forward: this account, or the greeter.
    Change(Option<String>),
    /// An answer to a word, with the change's number.
    Said(Word, u64),
    /// The bytes of an administrator's password follow, this many: for the question
    /// of this number, the one at this place in its list.
    Approve((u64, u64), usize),
    /// A word about the question of this number.
    Question(u64, question::Word),
    /// The screen reader was turned on or off.
    Reader(bool),
}

impl Request {
    /// A field that is not known is passed over.
    fn of(v: &Value) -> Option<Request> {
        let length = || v["length"].as_u64().filter(|l| (1..=form::MAX as u64).contains(l)).map(|l| l as usize);
        match v["op"].as_str()? {
            "check" => length().map(Request::Check),
            "reader" => v["on"].as_bool().map(Request::Reader),
            "approve" => Some(Request::Approve((v["question"].as_u64()?, v["by"].as_u64()?), length()?)),
            "people" => v["version"].as_u64().filter(|n| *n >= 1 && v["shown"].is_boolean()).map(Request::People),
            "change" => (v["user"].is_null() || v["user"].is_string()).then(|| Request::Change(v["user"].as_str().map(String::from))),
            op => match question::Word::of(v) {
                Some((number, word)) => Some(Request::Question(number, word)),
                None => Some(Request::Said(Word::of(op)?, v["change"].as_u64()?)),
            },
        }
    }
}

/// The next request's line. The connection may be silent
/// for as long as it likes before it, while the leader lives. Read a byte at a
/// time, so that no byte of the password is taken with it. Err(None): the
/// connection is over.
fn read_line(s: &mut UnixStream, leader: RawFd, arrive: Duration, most: usize) -> Result<(Request, Instant), Option<Answer>> {
    let mut line = [0u8; WORDS_MAX];
    awaited(s.as_raw_fd(), leader, None).ok_or(None)?;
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
        if n == most {
            return Err(Some(Answer::Unavailable("request")));
        }
        read_by(s, &mut line[n..n + 1], end).ok_or(None)?;
        n += 1;
    }
    let request = serde_json::from_slice(&line[..n]).ok().and_then(|v| Request::of(&v));
    request.map(|r| (r, end)).ok_or(Some(Answer::Unavailable("request")))
}

/// Tell an admitted connection that it is, before anything is read; nothing
/// once the process of `leader` has ended. False: the connection is over. The
/// stream's write limit holds for it.
pub(crate) fn ready(s: &mut UnixStream, leader: RawFd) -> bool {
    ready_as(s, leader, false)
}

/// The same; `for_words`: this socket takes the words of a change.
pub(crate) fn ready_as(s: &mut UnixStream, leader: RawFd, for_words: bool) -> bool {
    let line = if for_words { READY_FOR_WORDS } else { READY };
    !ended(leader) && s.write_all(format!("{line}\n").as_bytes()).is_ok()
}

/// The sign-in screen's words (greet.rs), on a connection that has nothing else:
/// `first` is the line that it began with. Until it ends, or its leader does.
pub(crate) fn words(s: &mut UnixStream, leader: RawFd, arrive: Duration, sessions: &Arc<Sessions>, session: &str, first: &Value) {
    let Ok(out) = Out::new(s, leader, WRITE).map(Arc::new) else { return };
    let refused = || out.say(Answer::Unavailable("request").line().trim_end());
    let Some(Request::People(version)) = Request::of(first) else {
        refused();
        return;
    };
    sessions.spoke(session, Who::Greeter, version.min(1), &out);
    loop {
        let request = read_line(s, leader, arrive, WORDS_MAX);
        // A line may have come from a process that was handed the connection.
        if ended(leader) {
            break;
        }
        match request {
            Ok((Request::Change(user), _)) => {
                // Not for one whose place another connection has taken.
                let Some(from) = sessions.own(session, &out) else { break };
                sessions.change(from, user.as_deref());
            }
            Ok((Request::Said(word, change), _)) => sessions.heard(session, change, word),
            Ok(_) | Err(Some(_)) => {
                refused();
                break;
            }
            Err(None) => break,
        }
    }
    sessions.gone(&out);
}

/// Answer the requests of an admitted connection, one of `session`'s (its
/// number and its account), until it ends, or the process of `leader` (a
/// pidfd) does. `check` gets the password in its one form, and gives the line of
/// the answer.
pub fn serve(mut s: UnixStream, leader: RawFd, block: &mut Block, arrive: Duration, sessions: &Arc<Sessions>,
             session: (&str, &str), check: &dyn Fn(&UnixStream, &[u8]) -> Value) {
    // Every line goes out through it, a change's words too: those are not to be
    // held up by one that takes nothing.
    let write = if sessions.makes_changes() { WRITE } else { ARRIVE };
    let Ok(out) = Out::new(&s, leader, write).map(Arc::new) else { return };
    requests(&mut s, leader, block, arrive, sessions, session, &out, check);
    sessions.gone(&out);
    if sessions.makes_changes() {
        // Nobody can be asked there any more.
        crate::own::tell_people();
    }
}

#[allow(clippy::too_many_arguments)]
fn requests(s: &mut UnixStream, leader: RawFd, block: &mut Block, arrive: Duration, sessions: &Arc<Sessions>,
            (session, name): (&str, &str), out: &Arc<Out>, check: &dyn Fn(&UnixStream, &[u8]) -> Value) {
    let say = |a: &Answer| out.say(a.line().trim_end());
    // The place is held and the block is locked: a password can be asked.
    let makes_changes = sessions.makes_changes();
    let (first_line, most) = match makes_changes {
        true => (READY_FOR_WORDS, WORDS_MAX),
        false => (READY, LINE_MAX),
    };
    if !out.say(first_line) {
        return;
    }
    // Words of a change are taken only from one that has said `people`, which
    // is the first thing said on a connection, and those of a question only from
    // its version 2 on.
    let (mut people, mut is_first) = (0, true);
    loop {
        let (request, end) = match read_line(s, leader, arrive, most) {
            Ok(l) => l,
            Err(Some(a)) => {
                say(&a);
                return;
            }
            Err(None) => return,
        };
        // A line may have come from a process that was handed the connection.
        if ended(leader) {
            return;
        }
        // Before `first`: `people` may still follow it.
        if let Request::Reader(on) = request {
            let front = session::in_front("seat0").map(|(id, _)| id);
            if !out.say(&reader::said_in(front.as_deref(), session, on).to_string()) {
                return;
            }
            continue;
        }
        let first = std::mem::replace(&mut is_first, false);
        let (length, asked) = match request {
            Request::Check(length) => (length, None),
            Request::Approve(asked, length) if people >= question::VERSION => (length, Some(asked)),
            Request::Question(number, word) if people >= question::VERSION => {
                question::heard(sessions, out, number, word);
                continue;
            }
            Request::People(version) if first && makes_changes => {
                // What both know: ours is the second.
                people = version.min(question::VERSION);
                sessions.spoke(session, Who::Person(name.into()), people, out);
                // Whether an administrator can be asked for this person: from now on, or
                // no more, after a connection that took questions.
                crate::own::tell_people();
                continue;
            }
            Request::Change(user) if people > 0 => {
                // Not for one whose place another connection has taken.
                let Some(from) = sessions.own(session, out) else { return };
                sessions.change(from, user.as_deref());
                continue;
            }
            Request::Said(word, change) if people > 0 => {
                sessions.heard(session, change, word);
                continue;
            }
            _ => {
                say(&Answer::Unavailable("request"));
                return;
            }
        };
        let (raw, form) = block.parts();
        let mut answering = None;
        let answer = read_by(s, &mut raw[..length], end).filter(|()| !ended(leader)).map(|()| {
            // A stop of the service waits for this answer (own.rs, `Requests`),
            // from when its bytes are here: not for a caller that sends none.
            answering = Some(crate::own::under_way());
            let secret = std::str::from_utf8(&raw[..length]).ok().and_then(|t| form::write(t, form)).map(|n| &form[..n]);
            match asked {
                Some(asked) => question::approve(sessions, out, asked, s, secret),
                None => {
                    let said = secret.map_or_else(|| Answer::Unavailable("request").said(), |secret| check(s, secret));
                    fitting(said, people)
                }
            }
        });
        block.wipe();
        let Some(answer) = answer else { return };
        // Nothing is said once the leader has ended.
        if !out.say(&answer) {
            return;
        }
        drop(answering);
    }
}

/// `said` as a line that the compositor takes. Before version 2 of `people` it gives
/// the connection up at one over `TAKEN`, which a very long name can make, and says
/// that no password can be checked: to that one it goes without that field.
fn fitting(mut said: Value, people: u64) -> String {
    let line = said.to_string();
    if people >= question::VERSION || line.len() <= TAKEN {
        return line;
    }
    if let Some(fields) = said.as_object_mut() {
        fields.remove(PASSWORD_SET);
    }
    said.to_string()
}

/// The answer to a password typed at the lock. Beside "wrong", and nothing else, how
/// the password that counts now was set, where `how_set` says it.
fn lock_says(answer: &Answer, how_set: impl FnOnce() -> Option<Value>) -> Value {
    let mut said = answer.said();
    if let Some(set) = matches!(answer, Answer::Wrong(_)).then(how_set).flatten() {
        said[PASSWORD_SET] = set;
    }
    said
}

/// Who may connect to a socket, by its file's owner and mode.
pub(crate) enum Open {
    All,
    /// This user.
    User(u32),
    /// The members of this group, and root.
    Group(u32),
}

/// The socket, in place only once those it is for may connect to it: who is
/// answered is decided for each connection.
pub(crate) fn listen(path: &str, open: Open) -> io::Result<UnixListener> {
    let new = format!("{path}.new");
    let _ = std::fs::remove_file(&new);
    let listener = UnixListener::bind(&new)?;
    let mode = match open {
        Open::All => 0o666,
        Open::User(uid) => {
            std::os::unix::fs::chown(&new, Some(uid), None)?;
            0o600
        }
        Open::Group(gid) => {
            std::os::unix::fs::chown(&new, None, Some(gid))?;
            0o660
        }
    };
    std::fs::set_permissions(&new, std::fs::Permissions::from_mode(mode))?;
    std::fs::rename(&new, path)?;
    Ok(listener)
}

/// The number of the group `name`, as the system knows it.
pub(crate) fn gid_of(name: &std::ffi::CStr) -> Option<u32> {
    let mut entry = std::mem::MaybeUninit::<libc::group>::uninit();
    let mut found = std::ptr::null_mut();
    // The entry's texts: a group of the image's own, with no member.
    let mut texts = [0u8; 4096];
    // SAFETY: a name with its end; a place for the entry and one, with its
    // size, for its texts, all of them this call's own.
    let r = unsafe { libc::getgrnam_r(name.as_ptr(), entry.as_mut_ptr(), texts.as_mut_ptr().cast(), texts.len(), &mut found) };
    // SAFETY: not null: `entry`, filled in.
    (r == 0 && !found.is_null()).then(|| unsafe { (*found).gr_gid })
}

/// Make the socket and answer on it, on threads of its own. `account`: the
/// name of the account with this user ID; `check`: its password check.
pub fn start(account: impl Fn(u32) -> Option<String> + Send + 'static,
             check: fn(&str, &UnixStream, &[u8]) -> Answer, how_set: fn(&str) -> Option<Value>) -> io::Result<()> {
    // Without the group there is no socket: never one that is open to all.
    let gid = gid_of(GROUP).ok_or_else(|| io::Error::other("no group rouge-lock"))?;
    let listener = listen(SOCKET, Open::Group(gid))?;
    let sessions = Sessions::shared().clone();
    std::thread::Builder::new().name("check".into()).spawn(move || {
        let admit = |peer: &Real| caller(peer, &account).map(|(name, s)| ((name, s.id.clone()), s));
        accept(&listener, "password check", 1, &admit, Arc::new(move |(name, session): (String, String), stream, leader: OwnedFd| {
            match Block::new() {
                Ok(mut block) => serve(stream, leader.as_raw_fd(), &mut block, ARRIVE, &sessions, (&session, &name), &|s, pw| {
                    lock_says(&counted(tries::shared(), &name, s, pw, Instant::now() + tries::WAIT, check), || how_set(&name))
                }),
                Err(e) => rouge_peer::log!("password check: no locked memory: {e}"),
            }
        }));
    })?;
    Ok(())
}

/// `check`, made only where the account's count of wrong tries lets it be, and
/// counted before it is answered. `end`: how long another's check of the account
/// is waited for.
pub(crate) fn counted(tries: &tries::Tries, name: &str, caller: &UnixStream, secret: &[u8], end: Instant,
           check: impl Fn(&str, &UnixStream, &[u8]) -> Answer) -> Answer {
    let ticket = match tries.enter(name, secret, end, &|| crate::turns::hung_up(caller.as_raw_fd())) {
        Ok(t) => t,
        Err(Refused::Early(s)) => return Answer::Early(s),
        Err(Refused::Busy) => return Answer::Busy,
    };
    match check(name, caller, secret) {
        Answer::Right => {
            ticket.finish(Said::Right);
            Answer::Right
        }
        Answer::Wrong(_) => Answer::Wrong(ticket.finish(Said::Wrong)),
        other => other,
    }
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
        let (Some((t, place)), Some(leader)) = (admitted, peer.into_pidfd()) else {
            // One line a minute at most, so that no one fills the log.
            refused += 1;
            if said.is_none_or(|at| at.elapsed() >= Duration::from_secs(60)) {
                rouge_peer::log!("{what}: a connection was refused ({refused} so far)");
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
    use std::os::fd::FromRawFd;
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
        let (connections, threads) = { let all = held.all(); (all.connections.len(), all.threads.len()) };
        assert_eq!((connections, threads), (0, 0), "every place given back");
    }

    #[test]
    fn one_session_holds_as_many_as_its_socket_gives_it() {
        // The sign-in screen's: more than an account has otherwise.
        let (held, (a, _b)) = (Arc::new(Held::default()), UnixStream::pair().unwrap());
        let places: Vec<_> = (0..6).map(|_| held.take(&session("1", 1000), &a, 6).unwrap()).collect();
        assert!(held.take(&session("1", 1000), &a, 6).is_none());
        drop(places);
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
    fn the_socket_is_in_place_with_its_mode() {
        let path = std::env::temp_dir().join(format!("check-{}", std::process::id()));
        let path = path.to_str().unwrap();
        std::fs::write(path, "left from before").unwrap();
        let _l = listen(path, Open::All).unwrap();
        assert_eq!(std::fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o666);
        assert!(!std::path::Path::new(&format!("{path}.new")).exists());
        UnixStream::connect(path).unwrap();
        // For a group that is not the test's own: the file is that group's, or
        // the system refuses (no right to give it, or, in a build's sandbox,
        // no such number there). Either way the change of group is seen.
        let other = 65_533;
        match listen(path, Open::Group(other)) {
            Ok(_l) => {
                let m = std::fs::metadata(path).unwrap();
                assert_eq!((m.permissions().mode() & 0o777, std::os::unix::fs::MetadataExt::gid(&m)), (0o660, other));
            }
            Err(e) => assert!(matches!(e.raw_os_error(), Some(libc::EPERM | libc::EINVAL)), "{e}"),
        }
        let _ = std::fs::remove_file(format!("{path}.new"));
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
                serve(far, fd.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &Arc::default(), ("1", "ann"), &|_, pw| {
                    got.send(pw.to_vec()).unwrap();
                    Answer::Right.said()
                });
            });
            told_ready(&near);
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
        serve(far, fd.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &Arc::default(), ("1", "ann"), &|_, _| {
            let l = left.borrow_mut().take().unwrap();
            l.kill().unwrap();
            l.wait().unwrap();
            Answer::Right.said()
        });
        told_ready(&near);
        let mut l = String::new();
        assert!(matches!(BufReader::new(&near).read_line(&mut l), Ok(0)) && l.is_empty(), "{l}");
    }

    /// A connection served by `serve`; what `check` was given, in order.
    fn served(arrive: Duration) -> (UnixStream, std::sync::mpsc::Receiver<Vec<u8>>, std::thread::JoinHandle<Vec<u8>>) {
        let (near, seen, t) = served_among(&Arc::default(), arrive);
        told_ready(&near);
        (near, seen, t)
    }

    /// `served`, among these sessions, its first line not read yet.
    fn served_among(sessions: &Arc<Sessions>, arrive: Duration) -> (UnixStream, std::sync::mpsc::Receiver<Vec<u8>>, std::thread::JoinHandle<Vec<u8>>) {
        let theirs = sessions.clone();
        let (near, far) = UnixStream::pair().unwrap();
        let (got, seen) = std::sync::mpsc::channel();
        let t = std::thread::spawn(move || {
            let mut block = Block::new().unwrap();
            // This process stands for the leader.
            let leader = pidfd(std::process::id());
            serve(far, leader.as_raw_fd(), &mut block, arrive, &theirs, ("1", "ann"), &|_, pw| {
                got.send(pw.to_vec()).unwrap();
                if pw == b"right" { Answer::Right.said() } else { Answer::Wrong(0).said() }
            });
            block.0.to_vec()
        });
        near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        (near, seen, t)
    }

    /// `served` where changes between people are made.
    #[allow(clippy::type_complexity)]
    fn served_with_words() -> ((UnixStream, Arc<Sessions>), std::sync::mpsc::Receiver<Vec<u8>>, std::thread::JoinHandle<Vec<u8>>) {
        let sessions = Sessions::switched_on();
        let (near, seen, t) = served_among(&sessions, ARRIVE);
        told(&near, READY_FOR_WORDS);
        ((near, sessions), seen, t)
    }

    const READY: &[u8] = b"{\"answer\":\"ready\"}\n";
    const READY_FOR_WORDS: &[u8] = b"{\"answer\":\"ready\",\"people\":2,\"others\":true}\n";

    /// The first line of an admitted connection, and nothing beyond it.
    fn told_ready(s: &UnixStream) {
        told(s, READY);
    }

    fn told(mut s: &UnixStream, line: &[u8]) {
        let mut got = vec![0; line.len()];
        s.read_exact(&mut got).unwrap();
        assert_eq!(got, line);
    }

    fn answer(r: &mut BufReader<&UnixStream>) -> String {
        let mut l = String::new();
        r.read_line(&mut l).unwrap();
        l
    }

    fn request(pw: &[u8]) -> Vec<u8> {
        [format!("{{\"op\":\"check\",\"length\":{}}}\n", pw.len()).as_bytes(), pw].concat()
    }

    /// Task T2712: the screen reader's word has its line of answer, is taken only
    /// from the session in front (`served` is in none that is), and `people` may
    /// still be said after it.
    #[test]
    fn the_screen_readers_word_is_answered_and_the_connection_goes_on() {
        let ((mut near, _sessions), seen, t) = served_with_words();
        let mut r = BufReader::new(near.try_clone().unwrap());
        for on in [true, false] {
            near.write_all(format!("{{\"op\":\"reader\",\"on\":{on}}}\n").as_bytes()).unwrap();
            let mut l = String::new();
            r.read_line(&mut l).unwrap();
            assert_eq!(l, "{\"answer\":\"unavailable\",\"reason\":\"screen\"}\n");
        }
        near.write_all(b"{\"op\":\"people\",\"version\":1,\"shown\":true}\n").unwrap();
        near.write_all(&request(b"right")).unwrap();
        assert_eq!(seen.recv_timeout(Duration::from_secs(5)).unwrap(), b"right");
        near.shutdown(std::net::Shutdown::Both).unwrap();
        t.join().unwrap();
    }

    // `served` reads the line from a caller that has sent nothing.
    #[test]
    fn a_caller_that_has_gone_is_told_nothing_and_holds_nothing() {
        let (near, far) = UnixStream::pair().unwrap();
        near.shutdown(std::net::Shutdown::Both).unwrap();
        let leader = pidfd(std::process::id());
        let start = Instant::now();
        serve(far, leader.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &Arc::default(), ("1", "ann"), &|_, _| unreachable!());
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn a_caller_whose_leader_has_ended_is_told_nothing() {
        let (mut near, far) = UnixStream::pair().unwrap();
        let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let leader = pidfd(child.id());
        child.kill().unwrap();
        child.wait().unwrap();
        let start = Instant::now();
        serve(far, leader.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &Arc::default(), ("1", "ann"), &|_, _| unreachable!());
        assert!(start.elapsed() < Duration::from_secs(1));
        let mut got = Vec::new();
        near.read_to_end(&mut got).unwrap();
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn a_caller_that_reads_nothing_is_given_up_at_the_write_limit() {
        let (mut near, mut far) = UnixStream::pair().unwrap();
        // Its buffer full: the line cannot be written.
        far.set_nonblocking(true).unwrap();
        while far.write(&[0; 4096]).is_ok() {}
        far.set_nonblocking(false).unwrap();
        far.set_write_timeout(Some(Duration::from_millis(200))).unwrap();
        let leader = pidfd(std::process::id());
        let start = Instant::now();
        assert!(!ready(&mut far, leader.as_raw_fd()));
        assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());
        near.set_nonblocking(true).unwrap();
        let mut got = Vec::new();
        let _ = near.read_to_end(&mut got);
        assert!(got.iter().all(|b| *b == 0));
    }

    #[test]
    fn a_refused_connection_is_closed_without_a_word() {
        let path = std::env::temp_dir().join(format!("check-refused-{}", std::process::id()));
        let listener = listen(path.to_str().unwrap(), Open::All).unwrap();
        std::thread::spawn(move || {
            accept::<()>(&listener, "test", 1, &|_| None, Arc::new(|(), _, _| unreachable!()));
        });
        let mut s = UnixStream::connect(&path).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut got = Vec::new();
        s.read_to_end(&mut got).unwrap();
        assert!(got.is_empty(), "{got:?}");
        std::fs::remove_file(path).unwrap();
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
            // Before the bytes: the limit runs from the first of them.
            let start = Instant::now();
            (&s).write_all(part).unwrap();
            let block = t.join().unwrap();
            assert!(start.elapsed() >= arrive && start.elapsed() < Duration::from_secs(3), "{:?}", start.elapsed());
            assert!(seen.try_recv().is_err());
            assert!(block.iter().all(|b| *b == 0), "a part of a password stayed");
        }
    }

    #[test]
    fn a_word_said_during_a_check_arrives_whole_and_before_its_answer() {
        let (near, far) = UnixStream::pair().unwrap();
        let sessions = Sessions::switched_on();
        let (began, checking) = std::sync::mpsc::channel();
        let (let_go, held) = std::sync::mpsc::channel::<()>();
        let theirs = sessions.clone();
        let t = std::thread::spawn(move || {
            let leader = pidfd(std::process::id());
            serve(far, leader.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &theirs, ("1", "ann"), &|_, _| {
                began.send(()).unwrap();
                held.recv().unwrap();
                Answer::Right.said()
            });
        });
        near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut r = BufReader::new(&near);
        assert_eq!(answer(&mut r).as_bytes(), READY_FOR_WORDS);
        // Not one that has said `people`: nothing is said to it.
        assert!(!sessions.say("1", "{\"say\":\"lock\",\"change\":1}"));
        (&near).write_all(b"{\"op\":\"people\",\"version\":1,\"shown\":true}\n").unwrap();
        (&near).write_all(&request(b"right")).unwrap();
        checking.recv().unwrap();
        assert!(sessions.say("1", "{\"say\":\"lock\",\"change\":1}"));
        assert!(!sessions.say("2", "{\"say\":\"lock\",\"change\":1}"));
        assert_eq!(answer(&mut r), "{\"say\":\"lock\",\"change\":1}\n");
        let_go.send(()).unwrap();
        assert_eq!(answer(&mut r), "{\"answer\":\"right\"}\n");
        // Nobody is in front, so none may ask; an answer to no change is passed over.
        (&near).write_all(b"{\"op\":\"locked\",\"change\":1}\n{\"op\":\"change\",\"user\":\"tom\"}\n").unwrap();
        assert_eq!(answer(&mut r), Answer::Unavailable("error").line());
        near.shutdown(std::net::Shutdown::Write).unwrap();
        t.join().unwrap();
        assert!(!sessions.say("1", "{}"), "one that is gone");
    }

    /// Whoever set it, with a name of this length.
    fn set_by(name: &str) -> Value {
        json!({"what": "password_by_administrator", "time": 1798459200, "by": {"name": "eve", "display_name": name}})
    }

    #[test]
    fn how_the_password_was_set_is_told_beside_a_wrong_one_alone() {
        let line = crate::first::tests::lines("answer").into_iter().find(|(name, _)| name == "lock-wrong-new-password").unwrap().1;
        assert_eq!(lock_says(&Answer::Wrong(0), || Some(set_by("Eve"))), line);
        assert_eq!(lock_says(&Answer::Wrong(7), || None), json!({"answer": "wrong", "seconds": 7}));
        for other in [Answer::Right, Answer::Early(9), Answer::Busy, Answer::Unavailable("memory"), Answer::Unavailable("repair")] {
            assert_eq!(lock_says(&other, || panic!("nobody asked for it")), other.said());
        }
    }

    /// What a compositor before version 2 makes of a line (its accounts_line.rs and
    /// check.rs): too long without its end, and it gives the connection up; a field
    /// that it does not know it passes over.
    fn by_an_old_one(line: &str) -> Option<u64> {
        #[derive(serde::Deserialize)]
        #[serde(tag = "answer", rename_all = "lowercase")]
        enum Old {
            Wrong { seconds: u64 },
        }
        let Old::Wrong { seconds } = serde_json::from_str(line.strip_suffix('\n').filter(|l| l.len() <= 256)?).ok()?;
        Some(seconds)
    }

    /// A compositor of today ends the connection at a line that is too long for it.
    #[test]
    fn a_line_with_a_very_long_name_goes_only_to_a_compositor_that_takes_it() {
        let bare = json!({"answer": "wrong", "seconds": 60});
        let room = TAKEN - lock_says(&Answer::Wrong(60), || Some(set_by(""))).to_string().len();
        for (version, name, is_told) in [
            (0, "x".repeat(room), true), (0, "x".repeat(room + 1), false), (1, "x".repeat(room), true), (1, "x".repeat(room + 1), false),
            (2, "x".repeat(room + 1), true), (2, "\u{1F600}".repeat(256), true),
        ] {
            let (near, far) = UnixStream::pair().unwrap();
            let said = lock_says(&Answer::Wrong(60), || Some(set_by(&name)));
            let (line, sessions) = (said.clone(), Sessions::switched_on());
            let t = std::thread::spawn(move || {
                let leader = pidfd(std::process::id());
                serve(far, leader.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &sessions, ("1", "ann"), &|_, _| line.clone());
            });
            near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut r = BufReader::new(&near);
            assert_eq!(answer(&mut r).as_bytes(), READY_FOR_WORDS);
            if version > 0 {
                (&near).write_all(format!("{{\"op\":\"people\",\"version\":{version},\"shown\":true}}\n").as_bytes()).unwrap();
            }
            (&near).write_all(&request(b"old")).unwrap();
            let heard = answer(&mut r);
            assert!(heard.len() <= 8192, "{}", heard.len());
            assert!(version == 2 || by_an_old_one(&heard) == Some(60), "{version} {heard}");
            assert_eq!(serde_json::from_str::<Value>(&heard).unwrap(), if is_told { said } else { bare.clone() }, "{version} {}", name.len());
            near.shutdown(std::net::Shutdown::Write).unwrap();
            t.join().unwrap();
        }
    }

    #[test]
    fn the_version_both_know_is_kept_with_the_connection() {
        for (said, kept) in [(1, 1), (2, 2), (7, 2)] {
            let ((s, sessions), _seen, t) = served_with_words();
            (&s).write_all(format!("{{\"op\":\"people\",\"version\":{said},\"shown\":false}}\n").as_bytes()).unwrap();
            let end = Instant::now() + Duration::from_secs(5);
            while sessions.connected("1").is_none() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(10));
            }
            assert_eq!(sessions.connected("1").map(|s| s.version), Some(kept));
            s.shutdown(std::net::Shutdown::Write).unwrap();
            t.join().unwrap();
        }
    }

    #[test]
    fn a_session_that_connects_and_closes_again_and_again_has_few_threads() {
        let held = Arc::new(Held::default());
        let taken: Vec<_> = (0..1 + LEFT_BEHIND)
            .map(|_| {
                let (a, _) = UnixStream::pair().unwrap();
                held.take(&session("1", 1000), &a, 1).expect("a closed one holds no connection")
            })
            .collect();
        let (a, _far) = UnixStream::pair().unwrap();
        assert!(held.take(&session("1", 1000), &a, 1).is_none());
        assert!(held.take(&session("2", 1001), &a, 1).is_some(), "another session");
        drop(taken);
        assert!(held.take(&session("1", 1000), &a, 1).is_some(), "once a thread has ended");
    }

    #[test]
    fn people_is_said_once_and_first() {
        let people = b"{\"op\":\"people\",\"version\":1,\"shown\":false}\n";
        let check = b"{\"op\":\"check\",\"length\":5}\nright";
        for before in [&people[..], &check[..]] {
            let ((mut s, _), _seen, t) = served_with_words();
            s.write_all(before).unwrap();
            s.write_all(people).unwrap();
            let mut said = String::new();
            s.read_to_string(&mut said).unwrap();
            assert!(said.ends_with("{\"answer\":\"unavailable\",\"reason\":\"request\"}\n"), "{said}");
            t.join().unwrap();
        }
    }

    #[test]
    fn nothing_is_done_for_a_leader_that_has_ended_in_the_middle_of_a_request() {
        for cut in [3, b"{\"op\":\"check\",\"length\":5}\nri".len()] {
            let whole = b"{\"op\":\"check\",\"length\":5}\nright";
            let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
            let leader = pidfd(child.id());
            let (near, far) = UnixStream::pair().unwrap();
            let t = std::thread::spawn(move || {
                let mut block = Block::new().unwrap();
                serve(far, leader.as_raw_fd(), &mut block, ARRIVE, &Arc::default(), ("1", "ann"), &|_, _| {
                    panic!("checked for a leader that has ended")
                });
            });
            told_ready(&near);
            (&near).write_all(&whole[..cut]).unwrap();
            std::thread::sleep(Duration::from_millis(200));
            child.kill().unwrap();
            child.wait().unwrap();
            let _ = (&near).write_all(&whole[cut..]);
            t.join().unwrap();
        }
    }

    #[test]
    fn a_word_that_was_begun_before_its_leader_ended_is_not_heard() {
        let sessions = Sessions::switched_on();
        let making = sessions.begin(Some("1")).unwrap();
        let (n, answers) = (making.change, making.heard.clone());
        let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let (leader, theirs) = (pidfd(child.id()), sessions.clone());
        let (near, far) = UnixStream::pair().unwrap();
        let t = std::thread::spawn(move || {
            let mut block = Block::new().unwrap();
            serve(far, leader.as_raw_fd(), &mut block, ARRIVE, &theirs, ("1", "ann"), &|_, _| unreachable!());
        });
        told(&near, READY_FOR_WORDS);
        let word = format!("{{\"op\":\"drawn\",\"change\":{n}}}\n");
        (&near).write_all(format!("{{\"op\":\"people\",\"version\":1,\"shown\":true}}\n{word}{{").as_bytes()).unwrap();
        assert_eq!(answers.next(Instant::now() + ARRIVE), Some(Word::Drawn));
        std::thread::sleep(Duration::from_millis(200));
        child.kill().unwrap();
        child.wait().unwrap();
        let _ = (&near).write_all(word[1..].as_bytes());
        t.join().unwrap();
        assert_eq!(answers.next(Instant::now()), None);
    }

    /// Every byte that a connection got, and the passwords that were checked,
    /// as they were before there were words for a change (task T1940): this
    /// table was run on that service too.
    #[test]
    fn where_no_changes_are_made_a_connection_is_as_it_was_before_there_were_any() {
        const REFUSED: &str = "{\"answer\":\"unavailable\",\"reason\":\"request\"}\n";
        const CHECK: &str = "{\"op\":\"check\",\"length\":5}\nright";
        let long = format!("{{\"op\":\"check\",\"length\":5,\"x\":\"{}\"}}\nright", "x".repeat(40));
        for (sent, said, checked) in [
            ("", "", 0),
            (CHECK, "{\"answer\":\"right\"}\n", 1),
            ("{\"op\":\"people\",\"version\":1,\"shown\":true}\n", REFUSED, 0),
            (&format!("{CHECK}{{\"op\":\"people\",\"version\":1,\"shown\":true}}\n{CHECK}"), &format!("{{\"answer\":\"right\"}}\n{REFUSED}"), 1),
            ("{\"op\":\"change\",\"user\":\"tom\"}\n", REFUSED, 0),
            ("{\"op\":\"change\"}\n", REFUSED, 0),
            ("{\"op\":\"locked\",\"change\":1}\n", REFUSED, 0),
            (&long, REFUSED, 0),
        ] {
            let (near, seen, t) = served_among(&Arc::default(), ARRIVE);
            (&near).write_all(sent.as_bytes()).unwrap();
            told(&near, format!("{{\"answer\":\"ready\"}}\n{said}").as_bytes());
            let _ = near.shutdown(std::net::Shutdown::Write);
            t.join().unwrap();
            // And nothing more; an error where the service had not read all.
            assert_eq!((&near).read(&mut [0; 512]).unwrap_or(0), 0, "{sent:?}");
            assert_eq!(seen.try_iter().count(), checked, "{sent:?}");
        }
    }

    #[test]
    fn only_where_changes_are_made_is_a_line_given_up_after_a_second() {
        for (sessions, is_given_up) in [(Arc::default(), false), (Sessions::switched_on(), true)] {
            let (near, mut far) = UnixStream::pair().unwrap();
            // Its buffer full: the first line cannot be written.
            far.set_nonblocking(true).unwrap();
            while far.write(&[0; 4096]).is_ok() {}
            far.set_nonblocking(false).unwrap();
            let t = std::thread::spawn(move || {
                let leader = pidfd(std::process::id());
                serve(far, leader.as_raw_fd(), &mut Block::new().unwrap(), ARRIVE, &sessions, ("1", "ann"), &|_, _| unreachable!());
            });
            std::thread::sleep(WRITE + Duration::from_secs(1));
            assert_eq!(t.is_finished(), is_given_up);
            drop(near);
            t.join().unwrap();
        }
    }

    #[test]
    fn a_word_of_a_change_from_one_that_has_not_said_people_ends_the_connection() {
        for bad in ["{\"op\":\"change\"}\n", "{\"op\":\"drawn\",\"change\":1}\n", "{\"op\":\"people\",\"shown\":true}\n",
                    "{\"op\":\"drawn\"}\n"] {
            let ((s, _), _seen, t) = served_with_words();
            (&s).write_all(bad.as_bytes()).unwrap();
            assert_eq!(answer(&mut BufReader::new(&s)), Answer::Unavailable("request").line(), "{bad:?}");
            t.join().unwrap();
        }
    }

    #[test]
    fn a_check_too_early_is_not_made() {
        let dir = crate::store::temp_dir("counted");
        let t = tries::Tries::new(&dir.join("tries"), Box::new(|| ("boot".into(), 0)));
        let (caller, _other) = UnixStream::pair().unwrap();
        let end = Instant::now() + tries::WAIT;
        let made = std::cell::Cell::new(0);
        let check = |_: &str, _: &UnixStream, _: &[u8]| {
            made.set(made.get() + 1);
            Answer::Wrong(0)
        };
        let got: Vec<String> = (0..5).map(|_| counted(&t, "u", &caller, b"pw", end, check).line()).collect();
        assert_eq!(made.get(), 3);
        let want = [Answer::Wrong(0), Answer::Wrong(0), Answer::Wrong(60), Answer::Early(60), Answer::Early(60)];
        assert_eq!(got, want.map(|a| a.line()));
        // An answer that says nothing of the password leaves the count.
        let wrong = |_: &str, _: &UnixStream, _: &[u8]| Answer::Wrong(0);
        for _ in 0..2 {
            counted(&t, "v", &caller, b"pw", end, wrong);
        }
        for said in [|| Answer::Busy, || Answer::Unavailable("memory")] {
            assert_eq!(counted(&t, "v", &caller, b"pw", end, |_, _, _| said()), said());
        }
        assert_eq!(counted(&t, "v", &caller, b"pw", end, wrong), Answer::Wrong(60));
    }
}
