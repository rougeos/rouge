//! Whether the screen reader was last said to be on (task T2712): one yes or no
//! of the computer's own, so that the sign-in screen speaks by itself after a
//! restart. Nothing of who said it, or when, is kept or written to the log.
//!
//! Three say it. The sign-in screen (greet.rs) and the setup of a new computer
//! (first.rs) on their own sockets, as `{"op":"reader","on":B}`, answered
//! `{"answer":"done"}` or `unavailable` with its reason.
//!
//! The compositor of a person's session on a socket of its own,
//! /run/rouge/accounts-reader, so that no word of it stands in front of a
//! password, or behind one. It admits what the password check's socket admits:
//! the leader of a session of our sign-in. It says `{"say":"ready"}` first, then
//! takes `{"op":"reader","on":B,"number":N}`, any number of times, and answers
//! each with its number (reader-examples.jsonl): `done`; `old`, a number not
//! above the last one on this connection, and nothing changes; or `unavailable`
//! with its reason: `session`, one that is ending; `account`, one being signed
//! out, changed or removed; `error`, it is not kept. Any other line ends the
//! connection. Which session is in front is not asked: the word is sent at a
//! press alone, which only the person in front can make, so one that arrives
//! late from a session that has just left the front is still the last press. The
//! last word taken counts, whoever's it is.
//!
//! A session has one connection. A new one takes the old one's place: the whole
//! lines that are there on the old one, up to 16 KiB, are taken (not answered;
//! so are those of a caller that has closed), it is closed,
//! and only then the new one is told `ready`. One thread serves all of it and
//! waits for no caller, so words are taken in one order.
//!
//! It is kept in the machine area as a file that is there for yes, beside the
//! computer's other answers, and written by this service alone. rouge-computer
//! says it again in /run, where the sign-in screen reads it: that one has run
//! before the screen starts, which this service is not known to have done.

use crate::check;
use crate::record::Res;
use crate::store::{self, Area};
use rouge_peer::session::Real;
use serde_json::{json, Value};
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const FILE: &str = "/var/lib/rouge/area/shared/computer/screen-reader";
const ON: &[u8] = b"on\n";
const SOCKET: &str = "/run/rouge/accounts-reader";
/// The group of the password check's socket, which a person's session has.
const GROUP: &std::ffi::CStr = c"rouge-lock";
/// The longest request's line, its end included.
const LINE_MAX: usize = 128;
/// Connections at once, of all sessions.
const MOST: usize = 32;
/// What is read of one connection before the others are looked at again.
const TURN: usize = 512;
/// The most that is taken of a connection that gives way: far above what a
/// compositor's presses leave unread.
const LEFT: usize = 16 << 10;

/// Where the word of the sign-in screen's and the setup's sockets is kept.
#[cfg(not(test))]
pub(crate) fn file() -> &'static Path {
    Path::new(FILE)
}

/// Never the machine's own file under test.
#[cfg(test)]
pub(crate) fn file() -> &'static Path {
    static OWN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    OWN.get_or_init(|| {
        let own = store::temp_dir("reader-said").join("computer/screen-reader");
        assert_ne!(own, Path::new(FILE));
        own
    })
}

/// Keep the word of the caller whose leader is `leader` (a pidfd), and the line
/// that answers it; None, and nothing is written, where the leader has ended.
pub fn said(leader: RawFd, on: bool) -> Option<Value> {
    (!check::ended(leader)).then(|| answer(keep(file(), on)))
}

/// Whether the account `name` of the user `uid` is as its session was opened:
/// there, and with no change of it or its removal under way.
pub fn is_unchanging(area: &Area, uid: u32, name: &str) -> bool {
    matches!(area.read_intent(name), Ok(None)) && matches!(area.read_record(name), Ok(Some(r)) if r.uid == uid)
}

/// An admitted connection. `leader` is its session's leader (a pidfd).
struct Conn {
    stream: UnixStream,
    leader: OwnedFd,
    session: String,
    uid: u32,
    name: String,
    /// What has arrived of a line.
    line: Vec<u8>,
    /// The last number taken.
    last: Option<u64>,
}

impl Conn {
    fn new(stream: UnixStream, leader: OwnedFd, session: String, uid: u32, name: String) -> io::Result<Conn> {
        // Nothing here waits for a caller, to read or to write.
        stream.set_nonblocking(true)?;
        Ok(Conn { stream, leader, session, uid, name, line: Vec::new(), last: None })
    }

    fn say(&self, v: Value) -> bool {
        !check::ended(self.leader.as_raw_fd()) && (&self.stream).write_all(format!("{v}\n").as_bytes()).is_ok()
    }

    /// The next whole line that has arrived, as a word: its number and whether
    /// it says on. Some(None): a line that is no word.
    fn word(&mut self) -> Option<Option<(u64, bool)>> {
        let end = self.line.iter().position(|b| *b == b'\n')?;
        let line: Vec<u8> = self.line.drain(..=end).collect();
        let req: Value = serde_json::from_slice(&line).unwrap_or_default();
        Some(match (line.len() <= LINE_MAX, req["op"].as_str(), req["number"].as_u64(), req["on"].as_bool()) {
            (true, Some("reader"), Some(number), Some(on)) => Some((number, on)),
            _ => None,
        })
    }

    /// Whether `number` is above the last one; it is the last one then.
    fn takes(&mut self, number: u64) -> bool {
        let is_above = self.last.is_none_or(|last| number > last);
        if is_above {
            self.last = Some(number);
        }
        is_above
    }

    /// Read at most `most` of what is there. False: nothing more will come.
    fn read(&mut self, most: usize) -> bool {
        let mut buf = [0u8; TURN];
        let mut left = most;
        while left > 0 {
            match (&self.stream).read(&mut buf[..left.min(TURN)]) {
                Ok(0) => return false,
                Ok(n) => {
                    self.line.extend_from_slice(&buf[..n]);
                    left -= n;
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return e.kind() == ErrorKind::WouldBlock,
            }
        }
        true
    }
}

/// Why nothing is to be written for this connection's session now, if nothing is.
type NotNow<'a> = &'a dyn Fn(&Conn) -> Option<&'static str>;

/// The connections of the socket, and where the word is kept.
struct Reader<'a> {
    conns: Vec<Conn>,
    not_now: NotNow<'a>,
    file: PathBuf,
}

impl Reader<'_> {
    /// Admit `new`, in the place of its session's old one if there is one.
    fn take(&mut self, new: Conn) {
        if let Some(at) = self.conns.iter().position(|c| c.session == new.session) {
            let old = self.conns.remove(at);
            self.give_way(old);
        }
        if self.conns.len() < MOST && new.say(json!({"say": "ready"})) {
            self.conns.push(new);
        }
    }

    /// The last word of the whole lines that are there, and the end of `old`.
    fn give_way(&mut self, mut old: Conn) {
        old.read(LEFT);
        let mut last = None;
        while let Some(Some((number, on))) = old.word() {
            if old.takes(number) {
                last = Some(on);
            }
        }
        if let Some(on) = last.filter(|_| !check::ended(old.leader.as_raw_fd()) && (self.not_now)(&old).is_none()) {
            answer(keep(&self.file, on));
        }
    }

    /// Answer what has arrived on the connection at `at`; it is dropped where it
    /// is over.
    fn hear(&mut self, at: usize) {
        let conn = &mut self.conns[at];
        let mut goes_on = conn.read(TURN);
        let mut is_unheard = false;
        while let Some(word) = conn.word() {
            // A line may have come from a process that was handed the connection.
            let Some((number, on)) = word.filter(|_| !check::ended(conn.leader.as_raw_fd())) else {
                conn.say(json!({"answer": "unavailable", "reason": "request"}));
                goes_on = false;
                break;
            };
            let mut said = if !conn.takes(number) {
                json!({"answer": "old"})
            } else if let Some(reason) = (self.not_now)(conn) {
                json!({"answer": "unavailable", "reason": reason})
            } else {
                answer(keep(&self.file, on))
            };
            said["number"] = number.into();
            if !conn.say(said) {
                is_unheard = true;
                break;
            }
        }
        // A caller that has gone: what it had said is still taken.
        if is_unheard {
            let old = self.conns.remove(at);
            self.give_way(old);
        } else if !goes_on || conn.line.len() >= LINE_MAX {
            self.conns.remove(at);
        }
    }

    /// Serve the socket. `admit`: the connection of a caller that is answered.
    fn serve(mut self, listener: &UnixListener, admit: &dyn Fn(UnixStream) -> Option<Conn>) {
        if let Err(e) = listener.set_nonblocking(true) {
            rouge_peer::log!("screen reader: {e}");
            return;
        }
        let wait = |fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        let (mut refused, mut said) = (0u64, None::<Instant>);
        loop {
            let mut fds = vec![wait(listener.as_raw_fd())];
            for c in &self.conns {
                fds.extend([wait(c.stream.as_raw_fd()), wait(c.leader.as_raw_fd())]);
            }
            // SAFETY: the array and its length.
            if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, -1) } < 0 {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            // From the last, so that the places before stay as they were.
            for (at, two) in fds[1..].chunks(2).enumerate().rev() {
                if two[1].revents != 0 {
                    self.conns.remove(at);
                } else if two[0].revents != 0 {
                    self.hear(at);
                }
            }
            if fds[0].revents == 0 {
                continue;
            }
            match listener.accept() {
                Ok((stream, _)) => match admit(stream) {
                    Some(conn) => self.take(conn),
                    None => {
                        // One line a minute at most, so that no one fills the log.
                        refused += 1;
                        if said.is_none_or(|at| at.elapsed() >= Duration::from_secs(60)) {
                            rouge_peer::log!("screen reader: a connection was refused ({refused} so far)");
                            said = Some(Instant::now());
                        }
                    }
                },
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                // Out of descriptors or memory: wait instead of spinning.
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }
}

/// Make the socket and answer on it, on a thread of its own. `account`: the name
/// of the account with this user ID; `stands`: whether it is signed in and stays
/// so.
pub fn start(account: impl Fn(u32) -> Option<String> + Send + 'static, stands: fn(u32, &str) -> bool) -> io::Result<()> {
    // Without the group there is no socket: never one that is open to all.
    let gid = check::gid_of(GROUP).ok_or_else(|| io::Error::other("no group rouge-lock"))?;
    let listener = check::listen(SOCKET, check::Open::Group(gid))?;
    std::thread::Builder::new().name("screen reader".into()).spawn(move || {
        let admit = |stream: UnixStream| {
            let peer = Real::of(&stream);
            let (name, session) = check::caller(&peer, &account)?;
            Conn::new(stream, peer.into_pidfd()?, session.id, session.uid, name).ok()
        };
        // Asked again at each word: the session may be ending by now.
        let not_now = |c: &Conn| match check::caller(&Real::of(&c.stream), &account) {
            Some((_, now)) if now.id == c.session => (!stands(c.uid, &c.name)).then_some("account"),
            _ => Some("session"),
        };
        Reader { conns: Vec::new(), not_now: &not_now, file: FILE.into() }.serve(&listener, &admit);
    })?;
    Ok(())
}

/// Whether a line about a fault is due: one a minute at most, whatever the
/// fault's words, so that no caller can fill the log.
fn is_due(said: &mut Option<Instant>, now: Instant) -> bool {
    let is_due = said.is_none_or(|at| now.saturating_duration_since(at) >= Duration::from_secs(60));
    if is_due {
        *said = Some(now);
    }
    is_due
}

fn answer(kept: Res<()>) -> Value {
    static SAID: Mutex<Option<Instant>> = Mutex::new(None);
    let Err(e) = kept else {
        return json!({"answer": "done"});
    };
    if is_due(&mut SAID.lock().unwrap_or_else(|e| e.into_inner()), Instant::now()) {
        rouge_peer::log!("the screen reader's word is not kept: {e}");
    }
    json!({"answer": "unavailable", "reason": "error"})
}

/// `on` in the file at `path`. The same word again writes nothing.
fn keep(path: &Path, on: bool) -> Res<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if !on {
        return store::remove_durable(path).map(drop);
    }
    if std::fs::read(path).is_ok_and(|now| now == ON) {
        return Ok(());
    }
    // The folder of the computer's answers, which rouge-computer makes too.
    // Not what is above it: without the area there is nowhere to keep this.
    let folder = path.parent().ok_or("no parent")?;
    match std::fs::DirBuilder::new().mode(0o700).create(folder) {
        Ok(()) => store::fsync_dir(folder.parent().ok_or("no parent")?)?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(e) => return Err(format!("mkdir {}: {e}", folder.display())),
    }
    store::write_atomic(path, ON, 0o600)
}

/// A socket's `serve` whose leader ends between `ready` and the word "off": no
/// answer, and the test's file, which every other test leaves on, stays.
#[cfg(test)]
pub(crate) fn word_after_the_leader_has_ended(serve: impl FnOnce(UnixStream, OwnedFd) + Send + 'static) {
    use std::io::{BufRead, BufReader};
    let mut ends = std::process::Command::new("sleep").arg("60").spawn().unwrap();
    // SAFETY: a system call with two integers; a new descriptor.
    let leader = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, ends.id(), 0) as i32) };
    keep(file(), true).unwrap();
    let (mut near, far) = UnixStream::pair().unwrap();
    near.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    let served = std::thread::spawn(move || serve(far, leader));
    let mut r = BufReader::new(near.try_clone().unwrap());
    let mut said = String::new();
    r.read_line(&mut said).unwrap();
    assert!(said.contains("ready"), "{said}");
    ends.kill().unwrap();
    ends.wait().unwrap();
    near.write_all(b"{\"op\":\"reader\",\"on\":false}\n").unwrap();
    said.clear();
    r.read_line(&mut said).unwrap();
    served.join().unwrap();
    assert_eq!(said, "", "no answer");
    assert!(file().exists(), "nothing is written");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::MetadataExt;

    /// An area with no folder of answers yet.
    fn area(tag: &str) -> std::path::PathBuf {
        let shared = store::temp_dir(tag).join("shared");
        std::fs::create_dir(&shared).unwrap();
        shared.join("computer/screen-reader")
    }

    fn is(path: &Path) -> (u64, i64, i64) {
        let m = std::fs::metadata(path).unwrap();
        (m.ino(), m.mtime(), m.mtime_nsec())
    }

    #[test]
    fn the_last_word_is_kept_and_the_same_one_again_writes_nothing() {
        let file = area("reader-twice");
        let folder = file.parent().unwrap();
        keep(&file, false).unwrap();
        assert!(!folder.exists(), "off on a new computer writes nothing");
        keep(&file, true).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), ON);
        assert_eq!(std::fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
        let (first, of_folder) = (is(&file), is(folder));
        std::thread::sleep(std::time::Duration::from_millis(20));
        keep(&file, true).unwrap();
        assert_eq!((is(&file), is(folder)), (first, of_folder));
        keep(&file, false).unwrap();
        assert!(!file.exists());
        let of_folder = is(folder);
        std::thread::sleep(std::time::Duration::from_millis(20));
        keep(&file, false).unwrap();
        assert_eq!(is(folder), of_folder);
    }

    #[test]
    fn a_damaged_file_is_written_anew_and_without_the_area_nothing_is_made() {
        let file = area("reader-damaged");
        keep(&file, true).unwrap();
        for damage in [&b""[..], b"on", b"off\n", &[0xff; 9000]] {
            std::fs::write(&file, damage).unwrap();
            keep(&file, true).unwrap();
            assert_eq!(std::fs::read(&file).unwrap(), ON);
            std::fs::write(&file, damage).unwrap();
            keep(&file, false).unwrap();
            assert!(!file.exists());
        }
        let nowhere = store::temp_dir("reader-no-area").join("area/shared/computer/screen-reader");
        assert!(keep(&nowhere, true).is_err());
        assert!(!nowhere.parent().unwrap().parent().unwrap().exists());
        assert_eq!(answer(keep(&nowhere, true)), json!({"answer": "unavailable", "reason": "error"}));
        keep(&nowhere, false).unwrap();
    }

    /// This process stands for the leader.
    fn leader() -> OwnedFd {
        // SAFETY: a system call with two integers; a new descriptor.
        unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, std::process::id(), 0) as i32) }
    }

    fn line(r: &mut BufReader<UnixStream>) -> Value {
        let mut l = String::new();
        r.read_line(&mut l).unwrap();
        serde_json::from_str(&l).unwrap_or(Value::Null)
    }

    /// The two ends of a connection of the session `session`, the service's first.
    fn connection(session: &str) -> (Conn, UnixStream, BufReader<UnixStream>) {
        let (near, far) = UnixStream::pair().unwrap();
        near.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        let r = BufReader::new(near.try_clone().unwrap());
        (Conn::new(far, leader(), session.into(), 1000, "ann".into()).unwrap(), near, r)
    }

    fn word(on: bool, number: u64) -> String {
        format!("{{\"op\":\"reader\",\"on\":{on},\"number\":{number}}}\n")
    }

    /// reader-examples.jsonl, in its order, on one connection; `then` with why
    /// nothing is written.
    #[test]
    fn every_example_is_answered_as_written() {
        let file = area("reader-examples");
        let now = std::cell::Cell::new(None);
        let not_now = |_: &Conn| now.get();
        let mut reader = Reader { conns: Vec::new(), not_now: &not_now, file: file.clone() };
        let (conn, mut near, mut r) = connection("3");
        reader.take(conn);
        for row in include_str!("../reader-examples.jsonl").lines() {
            let row: Value = serde_json::from_str(row).unwrap();
            let Some(request) = row.get("request") else {
                assert_eq!(line(&mut r), row["answer"]);
                continue;
            };
            now.set(row["then"].as_str().map(|t| if t == "session" { "session" } else { "account" }));
            let before = std::fs::read(&file).ok();
            near.write_all(format!("{request}\n").as_bytes()).unwrap();
            reader.hear(0);
            assert_eq!(line(&mut r), row["answer"], "{row}");
            match row["answer"]["answer"].as_str().unwrap() {
                "done" => assert_eq!(file.exists(), request["on"] == true, "{row}"),
                _ => assert_eq!(std::fs::read(&file).ok(), before, "{row}"),
            }
        }
        // The last one is no request: the connection is over.
        assert!(reader.conns.is_empty());
        assert_eq!(line(&mut r), Value::Null);
    }

    #[test]
    fn a_new_connection_takes_the_old_ones_place_after_its_whole_lines() {
        for half in [false, true] {
            let file = area("reader-replaced");
            let not_now = |_: &Conn| None;
            let mut reader = Reader { conns: Vec::new(), not_now: &not_now, file: file.clone() };
            let (old, mut old_near, mut old_r) = connection("3");
            reader.take(old);
            assert_eq!(line(&mut old_r), json!({"say": "ready"}));
            // Unread: a whole word, and with `half` the beginning of another.
            old_near.write_all(word(true, 90).as_bytes()).unwrap();
            if half {
                old_near.write_all(&word(false, 91).as_bytes()[..20]).unwrap();
            }
            let (new, mut near, mut r) = connection("3");
            reader.take(new);
            assert_eq!(line(&mut r), json!({"say": "ready"}));
            assert!(file.exists(), "the old one's word, before ready");
            // Closed, with no answer.
            assert_eq!(line(&mut old_r), Value::Null);
            assert_eq!(reader.conns.len(), 1);
            // Its numbers begin anywhere.
            near.write_all(word(false, 1).as_bytes()).unwrap();
            reader.hear(0);
            assert_eq!(line(&mut r), json!({"answer": "done", "number": 1}));
            assert!(!file.exists(), "the new one's stands at the end");
        }
    }

    #[test]
    fn what_a_caller_that_has_closed_had_said_is_taken_beyond_one_turn() {
        let file = area("reader-closed");
        let not_now = |_: &Conn| None;
        let mut reader = Reader { conns: Vec::new(), not_now: &not_now, file: file.clone() };
        let (conn, mut near, r) = connection("3");
        reader.take(conn);
        let words: String = (1..15).map(|n| word(true, n)).chain([word(false, 15)]).collect();
        assert!(words.len() > TURN);
        near.write_all(words.as_bytes()).unwrap();
        drop((near, r));
        reader.hear(0);
        assert!(reader.conns.is_empty());
        assert!(!file.exists(), "the last word counts");
    }

    #[test]
    fn a_fault_is_logged_once_a_minute_whatever_its_words() {
        let (mut said, start) = (None, Instant::now());
        let at = |s| start + Duration::from_secs(s);
        assert!(is_due(&mut said, at(0)));
        assert!(!is_due(&mut said, at(1)));
        assert!(!is_due(&mut said, at(59)));
        assert!(is_due(&mut said, at(60)));
        assert!(!is_due(&mut said, at(61)));
    }

    #[test]
    fn another_sessions_connection_stays_and_the_last_word_counts() {
        let file = area("reader-two");
        let not_now = |_: &Conn| None;
        let mut reader = Reader { conns: Vec::new(), not_now: &not_now, file: file.clone() };
        let (one, mut a, mut a_r) = connection("3");
        let (two, mut b, mut b_r) = connection("4");
        reader.take(one);
        reader.take(two);
        line(&mut a_r);
        line(&mut b_r);
        a.write_all(word(true, 5).as_bytes()).unwrap();
        reader.hear(0);
        b.write_all(word(false, 2).as_bytes()).unwrap();
        reader.hear(1);
        assert_eq!((line(&mut a_r)["answer"].clone(), line(&mut b_r)["answer"].clone()), (json!("done"), json!("done")));
        assert!(!file.exists());
    }

    /// Neither socket waits for the other: the word is answered while a password
    /// is being checked, and a password while the word waits. A caller that sends
    /// half a line holds up nobody.
    #[test]
    fn neither_the_word_nor_a_password_check_waits_for_the_other() {
        let file = area("reader-beside-check");
        let path = file.parent().unwrap().parent().unwrap().join("socket");
        for held_is_the_check in [true, false] {
            let (held, holds) = std::sync::mpsc::channel::<()>();
            let (go, may_go) = std::sync::mpsc::channel::<()>();
            let (held, may_go) = (Mutex::new(held), Mutex::new(may_go));
            let wait = std::sync::Arc::new(move || {
                held.lock().unwrap().send(()).unwrap();
                may_go.lock().unwrap().recv().unwrap();
            });
            // The lock's connection, with its password check.
            let (mut lock, far) = UnixStream::pair().unwrap();
            lock.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
            let theirs = wait.clone();
            let checking = std::thread::spawn(move || {
                let leader = leader();
                check::serve(far, leader.as_raw_fd(), &mut check::Block::new().unwrap(), Duration::from_secs(10), &Default::default(),
                             ("3", "ann"), &|_, _| {
                    if held_is_the_check {
                        theirs();
                    }
                    check::Answer::Right.said()
                });
            });
            let mut checked = BufReader::new(lock.try_clone().unwrap());
            line(&mut checked);
            // The word's socket, with its own thread.
            let _ = std::fs::remove_file(&path);
            let listener = UnixListener::bind(&path).unwrap();
            let (theirs, to) = (wait.clone(), file.clone());
            std::thread::spawn(move || {
                let not_now = |_: &Conn| {
                    if !held_is_the_check {
                        theirs();
                    }
                    None
                };
                let admits = std::cell::Cell::new(0);
                Reader { conns: Vec::new(), not_now: &not_now, file: to }.serve(&listener, &|s| {
                    admits.set(admits.get() + 1);
                    Conn::new(s, leader(), admits.get().to_string(), 1000, "ann".into()).ok()
                });
            });
            let connect = || {
                let s = UnixStream::connect(&path).unwrap();
                s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
                let mut r = BufReader::new(s.try_clone().unwrap());
                assert_eq!(line(&mut r), json!({"say": "ready"}));
                (s, r)
            };
            let (mut stuck, _stuck_r) = connect();
            stuck.write_all(b"{\"op\":").unwrap();
            let (mut near, mut r) = connect();
            let password = b"{\"op\":\"check\",\"length\":5}\nright";
            if held_is_the_check {
                lock.write_all(password).unwrap();
                holds.recv_timeout(Duration::from_secs(20)).unwrap();
                near.write_all(word(true, 1).as_bytes()).unwrap();
                assert_eq!(line(&mut r), json!({"answer": "done", "number": 1}));
                go.send(()).unwrap();
                assert_eq!(line(&mut checked), json!({"answer": "right"}));
            } else {
                near.write_all(word(true, 1).as_bytes()).unwrap();
                holds.recv_timeout(Duration::from_secs(20)).unwrap();
                lock.write_all(password).unwrap();
                assert_eq!(line(&mut checked), json!({"answer": "right"}));
                go.send(()).unwrap();
                assert_eq!(line(&mut r), json!({"answer": "done", "number": 1}));
            }
            lock.shutdown(std::net::Shutdown::Both).unwrap();
            checking.join().unwrap();
        }
    }

    #[test]
    fn nothing_is_written_for_an_account_that_is_changed_removed_or_gone() {
        let area = Area::open(&store::temp_dir("reader-account").join("accounts")).unwrap();
        assert!(!is_unchanging(&area, 1000, "ann"), "no record");
        let ann = crate::record::sample("ann");
        area.write_record(&ann).unwrap();
        assert!(is_unchanging(&area, 1000, "ann"));
        assert!(!is_unchanging(&area, 1001, "ann"), "another user's");
        for intent in [store::Intent::Wipe { uuid: String::new(), vk_check: String::new() },
                       store::Intent::Update { record: ann.clone(), sweep: Vec::new(), entry: None }] {
            area.write_intent("ann", &intent).unwrap();
            assert!(!is_unchanging(&area, 1000, "ann"), "{intent:?}");
            area.remove_intent("ann").unwrap();
        }
        assert!(is_unchanging(&area, 1000, "ann"));
    }
}
