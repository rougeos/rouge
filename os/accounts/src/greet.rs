//! The sign-in screen's requests (task T1306): a socket of the account
//! service's, /run/rouge/greet, the user rouge-greeter's alone. It answers that
//! user's compositor (the leader of the session rouge-greeter.service opens),
//! on connections of its own making. An admitted one is told
//! `{"answer":"ready"}` before anything is read, as on the check's socket; a
//! refused one is closed without a word. On each, one of:
//!
//! - `{"op":"list"}`: the accounts and whose sign-in was the last, one line
//!   now and one at each change.
//! - `{"op":"signin","user":U,"length":N}`, then the password's N bytes: the
//!   folder is opened, the person's session started behind the sign-in screen,
//!   brought forward, and only once it has shown a frame is the sign-in screen
//!   stopped. A line for each step (`checking`, `starting`, `showing`), then
//!   the answer. Closed before `starting`, the try is taken back; from then on
//!   it goes on to its end.
//!
//! A try is noted under /run until it has ended one way or the other: the
//! service that finds such a note at its start undoes the try.

use crate::check;
use crate::own;
use crate::signin::{self, Password};
use crate::turns::hung_up;
use crate::util;
use rouge_peer::session::{self, Real};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

const SOCKET: &str = "/run/rouge/greet";
/// Who is answered: this user's session of this PAM service
/// (rouge-greeter.service).
const GREETER: &str = "rouge-greeter";
const GREETER_UNIT: &str = "rouge-greeter.service";
/// Its connections at once: the list and a sign-in, and as many again for
/// those it has given up and we have not yet seen closed.
const CONNECTIONS: usize = 4;
/// The try under way, in the service's own folder.
const TRY: &str = "/run/rouge/accounts/try";
/// The session to be ready (its unit's own limit), then a frame of it to be on
/// the screen.
const READY: Duration = Duration::from_secs(20);
const FRAME: Duration = Duration::from_secs(3);
/// How long a session that is ending is waited for before another is started.
const ENDING: Duration = Duration::from_secs(20);
/// How long the permission to open holds after it is written: past any start
/// that the try still waits for, and its first frame, when the compositor
/// reads it.
const PERMIT: Duration = READY.saturating_add(FRAME).saturating_add(Duration::from_secs(2));
const LINE_MAX: usize = 256;
/// How long a sign-in waits for the one before it: one taken back ends its
/// check and its sign-out first.
const TURN: Duration = Duration::from_secs(5);

/// What a try has done that its undoing has to know of.
#[derive(Debug, Clone, PartialEq)]
pub struct Try {
    pub user: String,
    /// The folder was open before the try: it stays open.
    pub open: bool,
    /// The try went on to start the session's unit.
    pub started: bool,
}

/// What the sign-in asks of the system.
pub trait World {
    /// Note the try, or that there is none under way any more.
    fn note(&mut self, t: Option<&Try>) -> bool;
    fn is_open(&mut self, user: &str) -> bool;
    /// The folder opened with the password (signin.rs's answer), which is let
    /// go with it.
    fn signin(&mut self, user: &str, password: Password) -> Value;
    fn signout(&mut self, user: &str);
    /// Whether the person's session unit runs or starts, once it is not on its
    /// way out; None if it stays on its way out.
    fn runs(&mut self, user: &str) -> Option<bool>;
    /// Leave the permission to open for the unit's next start.
    fn permit(&mut self, user: &str) -> bool;
    fn withdraw(&mut self, user: &str);
    /// Order the session's unit to start; then wait for it to be ready.
    fn start(&mut self, user: &str) -> bool;
    fn ready(&mut self, user: &str) -> bool;
    /// How many times its compositor has said a frame of it was shown.
    fn shown(&mut self, user: &str) -> u64;
    fn activate(&mut self, user: &str) -> bool;
    fn shown_after(&mut self, user: &str, before: u64) -> bool;
    fn stop(&mut self, user: &str);
    /// The sign-in screen forward again, unless somebody else than `user` is
    /// in front.
    fn back(&mut self, user: &str);
    /// The session was shown: this person signed in.
    fn signed_in(&mut self, user: &str);
}

/// Take back what a try did, as far as it says.
fn undo(w: &mut dyn World, t: &Try) {
    if t.started {
        w.withdraw(&t.user);
        w.stop(&t.user);
    }
    if !t.open {
        w.signout(&t.user);
    }
    w.note(None);
}

/// One sign-in. `gone`: the sign-in screen has closed the connection; `say`:
/// a line to it. The answer is None when the try was taken back.
pub fn attempt(w: &mut dyn World, user: &str, password: Password, gone: &dyn Fn() -> bool, say: &mut dyn FnMut(Value)) -> Option<Value> {
    say(json!({"step": "checking"}));
    let mut t = Try { user: user.to_string(), open: w.is_open(user), started: false };
    if !w.note(Some(&t)) {
        return Some(json!({"answer": "unavailable", "reason": "error"}));
    }
    let reply = w.signin(user, password);
    if reply["answer"] != "done" {
        w.note(None);
        let mut v = json!({"answer": reply["answer"].as_str().unwrap_or("unavailable")});
        match reply["answer"].as_str() {
            Some("wrong" | "early") => v["seconds"] = json!(reply["seconds"].as_u64().unwrap_or(0)),
            Some("busy") => {}
            _ => {
                v["answer"] = json!("unavailable");
                v["reason"] = json!(reply["reason"].as_str().unwrap_or("error"));
            }
        }
        return Some(v);
    }
    // Only a folder that this try opened is closed again: what the sign-in
    // says of it, noted before anything is waited for.
    t.open = reply["already"] != false;
    if !w.note(Some(&t)) {
        undo(w, &t);
        return Some(json!({"answer": "unavailable", "reason": "error"}));
    }
    if gone() {
        undo(w, &t);
        return None;
    }
    say(json!({"step": "starting"}));
    let at = 'try_it: {
        let Some(running) = w.runs(user) else { break 'try_it "start" };
        if !running {
            t.started = true;
            if !w.note(Some(&t)) || !w.permit(user) || !w.start(user) {
                break 'try_it "start";
            }
        }
        if !w.ready(user) {
            break 'try_it "ready";
        }
        // A unit this try started has shown nothing yet: its first frame
        // counts, whenever it said it.
        let before = if running { w.shown(user) } else { 0 };
        if !w.activate(user) {
            break 'try_it "front";
        }
        say(json!({"step": "showing"}));
        if !w.shown_after(user, before) {
            break 'try_it "frame";
        }
        w.signed_in(user);
        w.note(None);
        return Some(json!({"answer": "done"}));
    };
    // The sign-in screen first: it still runs behind, and the rest takes as
    // long as a session takes to stop.
    w.back(user);
    undo(w, &t);
    Some(json!({"answer": "failed", "at": at}))
}

// --- the system -------------------------------------------------------------------

fn session_unit(user: &str) -> String {
    format!("rouge-session@{user}.service")
}

fn systemctl(args: &[&str]) -> Option<String> {
    match util::run("systemctl", args, &[], Duration::from_secs(10)) {
        Ok(o) if o.code == 0 => Some(o.stdout.trim().to_string()),
        Ok(o) => {
            eprintln!("greet: systemctl {args:?}: {}", o.text());
            None
        }
        Err(e) => {
            eprintln!("greet: systemctl {args:?}: {e}");
            None
        }
    }
}

fn property(unit: &str, name: &str) -> String {
    systemctl(&["show", "-P", name, unit]).unwrap_or_default()
}

fn loginctl(args: &[&str]) -> Option<String> {
    let o = util::run("loginctl", args, &[], Duration::from_secs(5)).ok()?;
    (o.code == 0).then(|| o.stdout.trim().to_string())
}

/// Bring forward the login session that `unit`'s main process is in.
fn activate_unit(unit: &str) -> bool {
    let pid = property(unit, "MainPID");
    let Ok(cgroup) = std::fs::read_to_string(format!("/proc/{pid}/cgroup")) else { return false };
    let Some(session) = session_of(&cgroup) else { return false };
    loginctl(&["activate", session]).is_some()
}

/// Whether the sign-in screen may come over what is in front: no session, one
/// that is no person's, or `user`'s own. What the login service cannot say
/// (`ask` fails, or a session's property comes empty) is somebody's.
fn may_cover(user: &str, ask: impl Fn(&[&str]) -> Option<String>) -> bool {
    let Some(front) = ask(&["show-seat", "seat0", "-p", "ActiveSession", "--value"]) else { return false };
    if front.is_empty() {
        return true;
    }
    let of = |name: &str| ask(&["show-session", &front, "-p", name, "--value"]).filter(|v| !v.is_empty());
    match (of("Class"), of("Name")) {
        (Some(class), Some(name)) => !class.starts_with("user") || name == user,
        _ => false,
    }
}

/// The session's number in a `/proc/PID/cgroup` of a process in its scope.
fn session_of(cgroup: &str) -> Option<&str> {
    let scope = cgroup.lines().find_map(|l| l.strip_prefix("0::/user.slice/user-"))?;
    scope.split_once("/session-")?.1.strip_suffix(".scope").filter(|s| s.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// N of the status `shown N` (the compositor's word for a frame on the screen
/// after it came to the front); 0 for any other status.
fn shown_count(status: &str) -> u64 {
    status.strip_prefix("shown ").and_then(|n| n.parse().ok()).unwrap_or(0)
}

fn until(limit: Duration, mut done: impl FnMut() -> Option<bool>) -> bool {
    let end = Instant::now() + limit;
    loop {
        if let Some(r) = done() {
            return r;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

struct System<'a> {
    caller: &'a UnixStream,
}

impl World for System<'_> {
    fn note(&mut self, t: Option<&Try>) -> bool {
        let done = match t {
            Some(t) => {
                let new = format!("{TRY}.new");
                let text = json!({"user": t.user, "open": t.open, "started": t.started}).to_string();
                std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, TRY))
            }
            None => std::fs::remove_file(TRY),
        };
        done.map_err(|e| eprintln!("greet: {TRY}: {e}")).is_ok()
    }

    fn is_open(&mut self, user: &str) -> bool {
        own::state(user) != "inactive"
    }

    fn signin(&mut self, user: &str, password: Password) -> Value {
        own::screen_signin(self.caller, user, password)
    }

    fn signout(&mut self, user: &str) {
        own::screen_signout(user);
    }

    fn runs(&mut self, user: &str) -> Option<bool> {
        let unit = session_unit(user);
        let mut state = String::new();
        until(ENDING, || {
            state = property(&unit, "ActiveState");
            (state != "deactivating").then_some(true)
        })
        .then(|| matches!(state.as_str(), "active" | "activating" | "reloading"))
    }

    fn permit(&mut self, user: &str) -> bool {
        // SAFETY: a zeroed timespec for the kernel to fill.
        let mut t: libc::timespec = unsafe { std::mem::zeroed() };
        if unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) } != 0 {
            return false;
        }
        let until = Duration::new(t.tv_sec as u64, t.tv_nsec as u32) + PERMIT;
        let path = format!("{}/{user}.permit", own::SESSION_RUN);
        std::fs::create_dir_all(own::SESSION_RUN)
            .and_then(|()| std::fs::write(&path, until.as_micros().to_string()))
            .map_err(|e| eprintln!("greet: {path}: {e}"))
            .is_ok()
    }

    fn withdraw(&mut self, user: &str) {
        let _ = std::fs::remove_file(format!("{}/{user}.permit", own::SESSION_RUN));
    }

    fn start(&mut self, user: &str) -> bool {
        let unit = session_unit(user);
        // A unit that reached its start limit before would refuse.
        let _ = util::run("systemctl", &["reset-failed", &unit], &[], Duration::from_secs(10));
        systemctl(&["start", "--no-block", &unit]).is_some()
    }

    fn ready(&mut self, user: &str) -> bool {
        let unit = session_unit(user);
        until(READY, || match property(&unit, "ActiveState").as_str() {
            "active" => Some(true),
            "failed" => Some(false),
            _ => None,
        })
    }

    fn shown(&mut self, user: &str) -> u64 {
        shown_count(&property(&session_unit(user), "StatusText"))
    }

    fn activate(&mut self, user: &str) -> bool {
        activate_unit(&session_unit(user))
    }

    fn shown_after(&mut self, user: &str, before: u64) -> bool {
        let unit = session_unit(user);
        until(FRAME, || (shown_count(&property(&unit, "StatusText")) > before).then_some(true))
    }

    fn stop(&mut self, user: &str) {
        systemctl(&["stop", &session_unit(user)]);
    }

    fn back(&mut self, user: &str) {
        if may_cover(user, loginctl) {
            activate_unit(GREETER_UNIT);
        }
    }

    fn signed_in(&mut self, user: &str) {
        own::screen_shown(user);
    }
}

/// Undo the try that the service's last run left under way.
fn recover(w: &mut dyn World, note: &str) {
    let Ok(v) = serde_json::from_str::<Value>(note) else { return };
    let Some(user) = v["user"].as_str().filter(|u| util::valid_name(u)) else { return };
    eprintln!("greet: a sign-in of {user} was under way when the service ended; undone");
    undo(w, &Try { user: user.to_string(), open: v["open"] == true, started: v["started"] == true });
}

// --- the socket -------------------------------------------------------------------

/// The accounts as the sign-in screen shows them, from the account service's
/// `list`.
fn listed(reply: &Value) -> Value {
    let users = reply["users"].as_array().map(Vec::as_slice).unwrap_or_default();
    let last = users.iter().filter(|u| u["last_signin"].is_u64()).max_by_key(|u| u["last_signin"].as_u64());
    json!({
        "accounts": users.iter().map(|u| json!({"user": u["user"], "name": u["real_name"], "state": u["state"],
                                                "unsaved": u["unsaved"] == true})).collect::<Vec<_>>(),
        "last": last.map_or(Value::Null, |u| u["user"].clone()),
    })
}

fn send(s: &mut impl Write, v: &Value) -> bool {
    s.write_all(format!("{v}\n").as_bytes()).is_ok()
}

/// The list, and each change of it, until the other end closes or its session
/// ends.
fn list(s: &mut UnixStream, leader: &OwnedFd) {
    let mut said = Value::Null;
    loop {
        let reply = own::screen_list();
        if reply["users"].is_array() {
            let now = listed(&reply);
            if now != said && (check::ended(leader.as_raw_fd()) || !send(s, &now)) {
                return;
            }
            said = now;
        }
        std::thread::sleep(Duration::from_secs(1));
        if hung_up(s.as_raw_fd()) || check::ended(leader.as_raw_fd()) {
            return;
        }
    }
}

/// The one sign-in's place, waited for `limit` at most and not once the
/// caller has gone.
fn turn(busy: &Mutex<()>, limit: Duration, gone: impl Fn() -> bool) -> Option<MutexGuard<'_, ()>> {
    let end = Instant::now() + limit;
    loop {
        match busy.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() < end && !gone() => std::thread::sleep(Duration::from_millis(100)),
            Err(TryLockError::WouldBlock) => return None,
        }
    }
}

/// The request's line, a byte at a time so that none of the password is taken
/// with it.
fn line(s: &mut UnixStream) -> Option<Value> {
    let mut buf = [0u8; LINE_MAX];
    let end = Instant::now() + Duration::from_secs(10);
    for n in 0..LINE_MAX {
        check::read_by(s, &mut buf[n..n + 1], end)?;
        if buf[n] == b'\n' {
            return serde_json::from_slice(&buf[..n]).ok();
        }
    }
    None
}

fn serve(mut s: UnixStream, leader: OwnedFd, busy: &Mutex<()>) {
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    if !check::ready(&mut s, leader.as_raw_fd()) {
        return;
    }
    let Some(req) = line(&mut s) else { return };
    match req["op"].as_str() {
        Some("list") => list(&mut s, &leader),
        Some("signin") => {
            let user = req["user"].as_str().unwrap_or_default();
            let length = req["length"].as_u64().and_then(|l| usize::try_from(l).ok()).unwrap_or(0);
            let password = signin::password(&mut s, length);
            let (Some(password), true) = (password, util::valid_name(user)) else {
                send(&mut s, &json!({"answer": "unavailable", "reason": "request"}));
                return;
            };
            let gone = || hung_up(s.as_raw_fd()) || check::ended(leader.as_raw_fd());
            let Some(one) = turn(busy, TURN, gone) else {
                send(&mut (&s), &json!({"answer": "busy"}));
                return;
            };
            let mut to = &s;
            let answer = attempt(&mut System { caller: &s }, user, password, &gone, &mut |v| {
                if !check::ended(leader.as_raw_fd()) {
                    let _ = to.write_all(format!("{v}\n").as_bytes());
                }
            });
            if let Some(answer) = answer {
                if !check::ended(leader.as_raw_fd()) {
                    send(&mut (&s), &answer);
                }
                // Once answered: it is the sign-in screen that asked. The
                // place is held until it is gone, so that no try after this
                // one acts over the session just shown.
                if answer["answer"] == "done" {
                    systemctl(&["stop", GREETER_UNIT]);
                }
            }
            drop(one);
        }
        _ => {
            send(&mut s, &json!({"answer": "unavailable", "reason": "request"}));
        }
    }
}

/// The number of the user `name`, as the system knows it.
fn uid_of(name: &std::ffi::CStr) -> Option<u32> {
    // SAFETY: a name with its end; the result is read at once, and no other
    // thread of the service calls getpwnam.
    let p = unsafe { libc::getpwnam(name.as_ptr()) };
    // SAFETY: not null: an entry of libc's.
    (!p.is_null()).then(|| unsafe { (*p).pw_uid })
}

/// Make the socket and answer on it, on threads of their own, after what the
/// last run left under way is undone. Nothing where the image has no user for
/// the sign-in screen.
pub fn start() -> io::Result<()> {
    let left = std::fs::read_to_string(TRY).ok();
    let Some(uid) = uid_of(c"rouge-greeter") else { return Ok(()) };
    let listener = check::listen(SOCKET, Some(uid))?;
    std::thread::Builder::new().name("greet".into()).spawn(move || {
        if let Some(note) = left {
            let (near, _far) = match UnixStream::pair() {
                Ok(p) => p,
                Err(e) => return eprintln!("greet: {e}"),
            };
            recover(&mut System { caller: &near }, &note);
        }
        let busy = Arc::new(Mutex::new(()));
        let admit = |peer: &Real| session::leads(peer, GREETER).filter(|s| s.uid == uid).map(|s| ((), s));
        check::accept(&listener, "greet", CONNECTIONS, &admit, Arc::new(move |(), stream, leader| serve(stream, leader, &busy)));
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        reply: Value,
        running: Option<bool>,
        fails: &'static str,
        did: Vec<&'static str>,
        notes: Vec<Option<Try>>,
        counted: u64,
        /// What the folder was when the try began.
        was_open: bool,
    }

    impl Fake {
        fn does(&mut self, what: &'static str) -> bool {
            self.did.push(what);
            self.fails != what
        }
    }

    impl World for Fake {
        fn note(&mut self, t: Option<&Try>) -> bool {
            self.notes.push(t.cloned());
            self.fails != "second note" || self.notes.len() != 2
        }
        fn is_open(&mut self, _: &str) -> bool {
            self.was_open
        }
        fn signin(&mut self, _: &str, _: Password) -> Value {
            self.reply.clone()
        }
        fn signout(&mut self, _: &str) {
            self.does("signout");
        }
        fn runs(&mut self, _: &str) -> Option<bool> {
            self.running
        }
        fn permit(&mut self, _: &str) -> bool {
            self.does("permit")
        }
        fn withdraw(&mut self, _: &str) {
            self.does("withdraw");
        }
        fn start(&mut self, _: &str) -> bool {
            // Noted before it is done.
            assert!(self.notes.last().unwrap().as_ref().unwrap().started);
            self.does("start")
        }
        fn ready(&mut self, _: &str) -> bool {
            self.does("ready")
        }
        fn shown(&mut self, _: &str) -> u64 {
            1
        }
        fn activate(&mut self, _: &str) -> bool {
            self.does("front")
        }
        fn shown_after(&mut self, _: &str, before: u64) -> bool {
            self.counted = before;
            self.does("frame")
        }
        fn stop(&mut self, _: &str) {
            self.does("stop");
        }
        fn back(&mut self, _: &str) {
            self.does("back");
        }
        fn signed_in(&mut self, _: &str) {
            self.does("signed in");
        }
    }

    fn done(already: bool) -> Value {
        json!({"ok": true, "answer": "done", "already": already})
    }

    fn run(mut w: Fake, gone: &dyn Fn() -> bool) -> (Option<Value>, Fake, Vec<String>) {
        let mut steps = Vec::new();
        let (mut a_end, mut b_end) = UnixStream::pair().unwrap();
        a_end.write_all(b"p").unwrap();
        let password = signin::password(&mut b_end, 1).unwrap();
        let a = attempt(&mut w, "u", password, gone, &mut |v| steps.push(v["step"].as_str().unwrap().to_string()));
        // Every try leaves no note behind.
        assert_eq!(w.notes.last(), Some(&None));
        (a, w, steps)
    }

    fn fake(reply: Value, running: bool, fails: &'static str) -> Fake {
        let was_open = reply["already"] == true;
        Fake { reply, running: Some(running), fails, was_open, ..Fake::default() }
    }

    const HERE: fn() -> bool = || false;

    #[test]
    fn a_sign_in_starts_the_session_and_shows_it() {
        let (a, w, steps) = run(fake(done(false), false, ""), &HERE);
        assert_eq!(a.unwrap()["answer"], "done");
        assert_eq!(w.did, ["permit", "start", "ready", "front", "frame", "signed in"]);
        assert_eq!(w.counted, 0, "a unit just started: its first frame counts");
        assert_eq!(steps, ["checking", "starting", "showing"]);
        // Noted before the folder is opened.
        assert_eq!(w.notes[0], Some(Try { user: "u".into(), open: false, started: false }));
    }

    #[test]
    fn a_session_that_runs_or_starts_gets_no_permission_and_is_brought_forward() {
        let (a, w, _) = run(fake(done(true), true, ""), &HERE);
        assert_eq!(a.unwrap()["answer"], "done");
        assert_eq!(w.did, ["ready", "front", "frame", "signed in"]);
        assert_eq!(w.counted, 1, "a frame after those it has shown");
    }

    #[test]
    fn a_refusal_is_passed_on_and_nothing_is_done() {
        let of = |reply| run(fake(reply, false, ""), &HERE);
        let (a, w, steps) = of(json!({"answer": "wrong", "seconds": 3, "error": "BadPassword: x"}));
        assert_eq!(a.unwrap(), json!({"answer": "wrong", "seconds": 3}));
        assert!(w.did.is_empty());
        assert_eq!(steps, ["checking"]);
        let (a, ..) = of(json!({"answer": "early", "seconds": 9}));
        assert_eq!(a.unwrap(), json!({"answer": "early", "seconds": 9}));
        let (a, ..) = of(json!({"answer": "busy", "error": "x"}));
        assert_eq!(a.unwrap(), json!({"answer": "busy"}));
        let (a, ..) = of(json!({"answer": "unavailable", "reason": "space", "error": "x"}));
        assert_eq!(a.unwrap(), json!({"answer": "unavailable", "reason": "space"}));
        // An answer of no known form.
        let (a, ..) = of(json!({"error": "x"}));
        assert_eq!(a.unwrap(), json!({"answer": "unavailable", "reason": "error"}));
    }

    #[test]
    fn the_note_takes_what_the_sign_in_says_of_the_folder() {
        // Closed, or opened, between the first look and the sign-in. Noted
        // before the try looks whether its caller is still there, and before
        // it asks after the session.
        for already in [false, true] {
            for (running, gone) in [(Some(true), false), (None, false), (Some(true), true)] {
                let mut w = fake(done(already), true, "");
                (w.was_open, w.running) = (!already, running);
                let (_, w, _) = run(w, &|| gone);
                let note = |open| Some(Try { user: "u".into(), open, started: false });
                assert_eq!(w.notes, [note(!already), note(already), None], "{running:?} {gone}");
                assert_eq!(w.did.contains(&"signout"), !already && (running.is_none() || gone));
            }
        }
    }

    #[test]
    fn a_note_that_cannot_be_rewritten_ends_the_try() {
        let (a, w, steps) = run(fake(done(false), false, "second note"), &HERE);
        assert_eq!(a.unwrap(), json!({"answer": "unavailable", "reason": "error"}));
        assert_eq!(w.did, ["signout"]);
        assert_eq!(steps, ["checking"]);
    }

    #[test]
    fn a_try_taken_back_closes_only_what_it_opened() {
        let (a, w, steps) = run(fake(done(false), false, ""), &|| true);
        assert!(a.is_none());
        assert_eq!(w.did, ["signout"]);
        assert_eq!(steps, ["checking"]);
        let (_, w, _) = run(fake(done(true), false, ""), &|| true);
        assert!(w.did.is_empty());
        // Once the session is being started, a caller that goes changes nothing.
        let asked = std::cell::Cell::new(0);
        let (a, w, _) = run(fake(done(false), false, ""), &|| asked.replace(asked.get() + 1) > 0);
        assert_eq!(a.unwrap()["answer"], "done");
        assert!(!w.did.contains(&"signout"));
    }

    #[test]
    fn a_failure_brings_the_screen_back_and_then_undoes_what_the_try_did() {
        for (fails, at, before) in [
            ("permit", "start", &["permit"][..]),
            ("start", "start", &["permit", "start"]),
            ("ready", "ready", &["permit", "start", "ready"]),
            ("front", "front", &["permit", "start", "ready", "front"]),
            ("frame", "frame", &["permit", "start", "ready", "front", "frame"]),
        ] {
            let (a, w, _) = run(fake(done(false), false, fails), &HERE);
            assert_eq!(a.unwrap(), json!({"answer": "failed", "at": at}), "{fails}");
            assert_eq!(w.did, [before, &["back", "withdraw", "stop", "signout"]].concat(), "{fails}");
        }
        // A folder that was open before the try stays open.
        let (_, w, _) = run(fake(done(true), false, "ready"), &HERE);
        assert!(!w.did.contains(&"signout"));
        // And a session that ran before it is not stopped.
        let (_, w, _) = run(fake(done(true), true, "frame"), &HERE);
        assert_eq!(w.did, ["ready", "front", "frame", "back"]);
        // One that does not end is left alone.
        let mut stuck = fake(done(false), false, "");
        stuck.running = None;
        let (a, w, _) = run(stuck, &HERE);
        assert_eq!(a.unwrap(), json!({"answer": "failed", "at": "start"}));
        assert_eq!(w.did, ["back", "signout"]);
    }

    #[test]
    fn a_try_left_by_an_ended_service_is_undone_as_far_as_it_went() {
        for (note, did) in [
            (r#"{"user":"u","open":false,"started":true}"#, &["withdraw", "stop", "signout"][..]),
            (r#"{"user":"u","open":false,"started":false}"#, &["signout"]),
            (r#"{"user":"u","open":true,"started":true}"#, &["withdraw", "stop"]),
            (r#"{"user":"../x","open":false,"started":true}"#, &[]),
            ("", &[]),
        ] {
            let mut w = Fake::default();
            recover(&mut w, note);
            assert_eq!(w.did, did, "{note}");
        }
    }

    #[test]
    fn the_screen_covers_nobody_else() {
        // What loginctl answers: the seat's session, its class, its name.
        let ask = |front: Option<&'static str>, class: Option<&'static str>, name: Option<&'static str>| {
            may_cover("u", |args: &[&str]| {
                let of = |v: Option<&str>| v.map(str::to_string);
                match args {
                    ["show-seat", ..] => of(front),
                    [_, _, _, "Class", _] => of(class),
                    [_, _, _, "Name", _] => of(name),
                    _ => panic!("{args:?}"),
                }
            })
        };
        assert!(ask(Some(""), None, None));
        assert!(ask(Some("c1"), Some("greeter"), Some("rouge-greeter")));
        assert!(ask(Some("c1"), Some("user"), Some("u")));
        assert!(!ask(Some("c1"), Some("user"), Some("other")));
        assert!(!ask(Some("c1"), Some("user-early"), Some("root")));
        assert!(!ask(None, None, None));
        assert!(!ask(Some("c1"), None, Some("u")));
        assert!(!ask(Some("c1"), Some(""), Some("u")));
        assert!(!ask(Some("c1"), Some("greeter"), None));
        assert!(!ask(Some("c1"), Some("greeter"), Some("")));
    }

    #[test]
    fn the_list_names_the_last_sign_in() {
        let reply = json!({"ok": true, "users": [
            {"user": "a", "real_name": "A", "state": "inactive", "last_signin": 2, "unsaved": false},
            {"user": "b", "real_name": "B", "state": "closing", "last_signin": 5, "unsaved": true},
            {"user": "c", "real_name": "C", "state": "inactive", "last_signin": null, "unsaved": false}]});
        let l = listed(&reply);
        assert_eq!(l["last"], "b");
        assert_eq!(l["accounts"][1], json!({"user": "b", "name": "B", "state": "closing", "unsaved": true}));
        assert_eq!(listed(&json!({"users": []}))["last"], Value::Null);
    }

    #[test]
    fn an_admitted_connection_is_told_before_it_asks() {
        use std::io::Read;
        let (mut near, far) = UnixStream::pair().unwrap();
        // This process stands for the leader.
        // SAFETY: a system call with two integers; a new descriptor.
        let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, std::process::id() as libc::pid_t, 0) };
        assert!(fd >= 0);
        // SAFETY: as above.
        let leader = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(fd as i32) };
        let t = std::thread::spawn(move || serve(far, leader, &Mutex::new(())));
        near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut got = [0; 19];
        near.read_exact(&mut got).unwrap();
        assert_eq!(&got, b"{\"answer\":\"ready\"}\n");
        assert!(!t.is_finished(), "it waits for the request");
        near.write_all(b"{\"op\":\"other\"}\n").unwrap();
        let mut rest = String::new();
        near.read_to_string(&mut rest).unwrap();
        assert_eq!(rest, "{\"answer\":\"unavailable\",\"reason\":\"request\"}\n");
        t.join().unwrap();
    }

    #[test]
    fn a_second_sign_in_waits_for_the_first() {
        let busy = Mutex::new(());
        let held = busy.lock().unwrap();
        assert!(turn(&busy, Duration::from_millis(150), || false).is_none());
        let t = Instant::now();
        assert!(turn(&busy, Duration::from_secs(5), || true).is_none(), "its caller has gone");
        assert!(t.elapsed() < Duration::from_secs(1));
        std::thread::scope(|sc| {
            let second = sc.spawn(|| turn(&busy, Duration::from_secs(5), || false).is_some());
            std::thread::sleep(Duration::from_millis(200));
            drop(held);
            assert!(second.join().unwrap());
        });
    }

    #[test]
    fn the_session_and_the_count_are_read() {
        assert_eq!(session_of("0::/user.slice/user-1000.slice/session-c12.scope\n"), Some("c12"));
        assert_eq!(session_of("0::/system.slice/x.service\n"), None);
        assert_eq!(session_of("0::/user.slice/user-1000.slice/user@1000.service\n"), None);
        assert_eq!(shown_count("shown 3"), 3);
        assert_eq!(shown_count("listening on wayland-1"), 0);
    }
}
