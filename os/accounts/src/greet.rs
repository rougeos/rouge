//! The sign-in screen's helper (task T1306): `rouge-accounts greet`, a
//! process of its own on /run/rouge/greet. It answers the sign-in screen's
//! compositor alone (the leader of the session rouge-greeter.service opens),
//! on two connections of its own making:
//!
//! - `{"op":"list"}`: the accounts and whose sign-in was the last, one line
//!   now and one at each change.
//! - `{"op":"signin","user":U,"length":N}`, then the password's N bytes: the
//!   folder is opened by the account service, the person's session started
//!   behind the sign-in screen, brought forward, and only once it has shown a
//!   frame is the sign-in screen stopped. A line for each step
//!   (`checking`, `starting`, `showing`), then the answer. Closed before
//!   `starting`, the try is taken back; from then on it goes on to its end.
//!
//! It opens no folder and holds no capability: it asks the account service,
//! systemd and the login service.

use crate::check::{self, Real};
use crate::signin::{self, Password};
use crate::turns::hung_up;
use crate::util;
use serde_json::{json, Value};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

/// Who is answered: this user's session of this PAM service
/// (rouge-greeter.service).
const GREETER: &str = "rouge-greeter";
const GREETER_UNIT: &str = "rouge-greeter.service";
const PERMITS: &str = "/run/rouge-session";
/// The session to be ready, then a frame of it to be on the screen.
const READY: Duration = Duration::from_secs(10);
const FRAME: Duration = Duration::from_secs(3);
/// How long the permission to open holds after it is written.
const PERMIT: Duration = Duration::from_secs(15);
/// The account service's answer to a sign-in: it may repair a folder first.
const SIGNIN: Duration = Duration::from_secs(120);
const LINE_MAX: usize = 256;
/// How long a sign-in waits for the one before it: one taken back ends its
/// check and its sign-out first.
const TURN: Duration = Duration::from_secs(5);

/// What the sign-in asks of the system.
pub trait World {
    /// The account service's framed `signin`: its answer. The password is
    /// let go with it.
    fn signin(&mut self, user: &str, password: Password) -> Value;
    fn signout(&mut self, user: &str);
    /// Whether the person's session unit runs already.
    fn runs(&mut self, user: &str) -> bool;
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
    /// The sign-in screen forward again.
    fn back(&mut self);
}

/// One sign-in. `gone`: the sign-in screen has closed the connection; `say`:
/// a line to it. The answer is None when the try was taken back.
pub fn attempt(w: &mut dyn World, user: &str, password: Password, gone: &dyn Fn() -> bool, say: &mut dyn FnMut(Value)) -> Option<Value> {
    say(json!({"step": "checking"}));
    let reply = w.signin(user, password);
    if reply["answer"] != "done" {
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
    // Only a folder that this try opened is closed again.
    let opened = reply["already"] == false;
    if gone() {
        if opened {
            w.signout(user);
        }
        return None;
    }
    say(json!({"step": "starting"}));
    let running = w.runs(user);
    let at = 'try_it: {
        if !running {
            if !w.permit(user) || !w.start(user) {
                break 'try_it "start";
            }
            if !w.ready(user) {
                break 'try_it "ready";
            }
        }
        let before = w.shown(user);
        if !w.activate(user) {
            break 'try_it "front";
        }
        say(json!({"step": "showing"}));
        if !w.shown_after(user, before) {
            break 'try_it "frame";
        }
        return Some(json!({"answer": "done"}));
    };
    // The sign-in screen first: it still runs behind, and the rest takes as
    // long as a session takes to stop.
    w.back();
    if !running {
        w.withdraw(user);
        w.stop(user);
    }
    if opened {
        w.signout(user);
    }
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

/// Bring forward the login session that `unit`'s main process is in.
fn activate_unit(unit: &str) -> bool {
    let pid = property(unit, "MainPID");
    let Ok(cgroup) = std::fs::read_to_string(format!("/proc/{pid}/cgroup")) else { return false };
    let Some(session) = session_of(&cgroup) else { return false };
    matches!(util::run("loginctl", &["activate", session], &[], Duration::from_secs(5)), Ok(o) if o.code == 0)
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

/// One line to the account service and its line of answer.
fn accounts(request: &Value, bytes: &[u8]) -> io::Result<Value> {
    let mut s = UnixStream::connect(util::SOCKET)?;
    s.set_read_timeout(Some(SIGNIN))?;
    s.write_all(format!("{request}\n").as_bytes())?;
    s.write_all(bytes)?;
    let mut reply = Vec::new();
    s.take(1 << 20).read_to_end(&mut reply)?;
    Ok(serde_json::from_slice(&reply)?)
}

struct System;

impl World for System {
    fn signin(&mut self, user: &str, mut password: Password) -> Value {
        let bytes = password.bytes();
        accounts(&json!({"op": "signin", "user": user, "length": bytes.len()}), bytes).unwrap_or_else(|e| {
            eprintln!("greet: the account service: {e}");
            json!({"answer": "unavailable", "reason": "error"})
        })
    }

    fn signout(&mut self, user: &str) {
        match accounts(&json!({"op": "signout", "user": user}), b"") {
            Ok(v) if v["ok"] == true => {}
            Ok(v) => eprintln!("greet: the sign-out of {user} after a sign-in that did not end: {}", v["error"]),
            Err(e) => eprintln!("greet: the sign-out of {user} after a sign-in that did not end: {e}"),
        }
    }

    fn runs(&mut self, user: &str) -> bool {
        property(&session_unit(user), "ActiveState") == "active"
    }

    fn permit(&mut self, user: &str) -> bool {
        // SAFETY: a zeroed timespec for the kernel to fill.
        let mut t: libc::timespec = unsafe { std::mem::zeroed() };
        if unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) } != 0 {
            return false;
        }
        let until = Duration::new(t.tv_sec as u64, t.tv_nsec as u32) + PERMIT;
        let path = format!("{PERMITS}/{user}.permit");
        std::fs::write(&path, until.as_micros().to_string()).map_err(|e| eprintln!("greet: {path}: {e}")).is_ok()
    }

    fn withdraw(&mut self, user: &str) {
        let _ = std::fs::remove_file(format!("{PERMITS}/{user}.permit"));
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

    fn back(&mut self) {
        activate_unit(GREETER_UNIT);
    }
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

/// Whether the list can change by itself: any account that is not closed. A
/// sign-out brings the sign-in screen forward before the account reads
/// "closing", and what it could not save is known only at its end.
fn moving(list: &Value) -> bool {
    list["accounts"].as_array().is_some_and(|a| a.iter().any(|u| u["state"] != "inactive"))
}

fn send(s: &mut UnixStream, v: &Value) -> bool {
    s.write_all(format!("{v}\n").as_bytes()).is_ok()
}

/// The list, and each change of it, until the other end closes. `busy`: a
/// sign-in is under way, which changes it.
fn list(s: &mut UnixStream, busy: &Mutex<()>) {
    let mut said = Value::Null;
    let mut was_busy = true;
    loop {
        let under_way = matches!(busy.try_lock(), Err(TryLockError::WouldBlock));
        // Once more after a sign-in's end.
        if said.is_null() || under_way || was_busy || moving(&said) {
            match accounts(&json!({"op": "list"}), b"") {
                Ok(reply) if reply["ok"] == true => {
                    let now = listed(&reply);
                    if now != said && !send(s, &now) {
                        return;
                    }
                    said = now;
                }
                Ok(reply) => eprintln!("greet: list: {}", reply["error"]),
                Err(e) => eprintln!("greet: list: {e}"),
            }
        }
        was_busy = under_way;
        std::thread::sleep(Duration::from_secs(1));
        if hung_up(s.as_raw_fd()) {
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

fn serve(mut s: UnixStream, busy: &Mutex<()>) {
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    let Some(req) = line(&mut s) else { return };
    match req["op"].as_str() {
        Some("list") => list(&mut s, busy),
        Some("signin") => {
            let user = req["user"].as_str().unwrap_or_default();
            let length = req["length"].as_u64().and_then(|l| usize::try_from(l).ok()).unwrap_or(0);
            let password = signin::password(&mut s, length, &mut []);
            let (Some(password), true) = (password, util::valid_name(user)) else {
                send(&mut s, &json!({"answer": "unavailable", "reason": "request"}));
                return;
            };
            let Some(one) = turn(busy, TURN, || hung_up(s.as_raw_fd())) else {
                send(&mut s, &json!({"answer": "busy"}));
                return;
            };
            let fd: RawFd = s.as_raw_fd();
            let mut to = &s;
            let answer = attempt(&mut System, user, password, &|| hung_up(fd), &mut |v| {
                let _ = to.write_all(format!("{v}\n").as_bytes());
            });
            drop(one);
            if let Some(answer) = answer {
                send(&mut s, &answer);
                // Once answered: it is the sign-in screen that asked.
                if answer["answer"] == "done" {
                    systemctl(&["stop", "--no-block", GREETER_UNIT]);
                }
            }
        }
        _ => {
            send(&mut s, &json!({"answer": "unavailable", "reason": "request"}));
        }
    }
}

/// The socket systemd listens on (rouge-greet.socket).
fn listener() -> Option<UnixListener> {
    let ours = std::env::var("LISTEN_PID").ok()?.parse::<u32>().ok()? == std::process::id();
    (ours && std::env::var("LISTEN_FDS").ok()? == "1").then(|| {
        // SAFETY: systemd's first descriptor, ours alone (sd_listen_fds(3)).
        let l = unsafe { UnixListener::from_raw_fd(3) };
        // Not for the programs this one runs.
        unsafe { libc::fcntl(3, libc::F_SETFD, libc::FD_CLOEXEC) };
        l
    })
}

fn uid_of(user: &str) -> Option<u32> {
    let passwd = util::run("getent", &["passwd", user], &[], Duration::from_secs(5)).ok()?;
    passwd.stdout.split(':').nth(2)?.parse().ok()
}

pub fn run() -> i32 {
    // It holds passwords: no core dump, no ptrace by others.
    // SAFETY: prctl with integer arguments.
    unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) };
    let Some(listener) = listener() else {
        eprintln!("greet: no socket from systemd (rouge-greet.socket)");
        return 1;
    };
    let busy = Arc::new(Mutex::new(()));
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let Some(uid) = uid_of(GREETER) else { continue };
        if check::leader(&Real::of(&stream), GREETER, uid).is_none() {
            eprintln!("greet: a connection was refused");
            continue;
        }
        let busy = busy.clone();
        let _ = std::thread::Builder::new().spawn(move || serve(stream, &busy));
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        reply: Value,
        running: bool,
        fails: &'static str,
        did: Vec<&'static str>,
    }

    impl Fake {
        fn does(&mut self, what: &'static str) -> bool {
            self.did.push(what);
            self.fails != what
        }
    }

    impl World for Fake {
        fn signin(&mut self, _: &str, _: Password) -> Value {
            self.reply.clone()
        }
        fn signout(&mut self, _: &str) {
            self.does("signout");
        }
        fn runs(&mut self, _: &str) -> bool {
            self.running
        }
        fn permit(&mut self, _: &str) -> bool {
            self.does("permit")
        }
        fn withdraw(&mut self, _: &str) {
            self.does("withdraw");
        }
        fn start(&mut self, _: &str) -> bool {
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
            assert_eq!(before, 1);
            self.does("frame")
        }
        fn stop(&mut self, _: &str) {
            self.does("stop");
        }
        fn back(&mut self) {
            self.does("back");
        }
    }

    fn done(already: bool) -> Value {
        json!({"ok": true, "answer": "done", "already": already})
    }

    fn run(mut w: Fake, gone: bool) -> (Option<Value>, Vec<&'static str>, Vec<String>) {
        let mut steps = Vec::new();
        let (mut a_end, mut b_end) = UnixStream::pair().unwrap();
        a_end.write_all(b"p").unwrap();
        let password = signin::password(&mut b_end, 1, &mut []).unwrap();
        let a = attempt(&mut w, "u", password, &|| gone, &mut |v| steps.push(v["step"].as_str().unwrap().to_string()));
        (a, w.did, steps)
    }

    fn fake(reply: Value, running: bool, fails: &'static str) -> Fake {
        Fake { reply, running, fails, did: Vec::new() }
    }

    #[test]
    fn a_sign_in_starts_the_session_and_shows_it() {
        let (a, did, steps) = run(fake(done(false), false, ""), false);
        assert_eq!(a.unwrap()["answer"], "done");
        assert_eq!(did, ["permit", "start", "ready", "front", "frame"]);
        assert_eq!(steps, ["checking", "starting", "showing"]);
    }

    #[test]
    fn a_session_that_runs_gets_no_permission_and_is_brought_forward() {
        let (a, did, _) = run(fake(done(true), true, ""), false);
        assert_eq!(a.unwrap()["answer"], "done");
        assert_eq!(did, ["front", "frame"]);
    }

    #[test]
    fn a_refusal_is_passed_on_and_nothing_is_done() {
        let of = |reply| run(fake(reply, false, ""), false);
        let (a, did, steps) = of(json!({"ok": false, "answer": "wrong", "seconds": 3, "error": "BadPassword: x"}));
        assert_eq!(a.unwrap(), json!({"answer": "wrong", "seconds": 3}));
        assert!(did.is_empty());
        assert_eq!(steps, ["checking"]);
        let (a, ..) = of(json!({"ok": false, "answer": "unavailable", "reason": "space", "error": "x"}));
        assert_eq!(a.unwrap(), json!({"answer": "unavailable", "reason": "space"}));
        // A service that answers in no known form.
        let (a, ..) = of(json!({"ok": false, "error": "x"}));
        assert_eq!(a.unwrap(), json!({"answer": "unavailable", "reason": "error"}));
    }

    #[test]
    fn a_try_taken_back_closes_only_what_it_opened() {
        let (a, did, steps) = run(fake(done(false), false, ""), true);
        assert!(a.is_none());
        assert_eq!(did, ["signout"]);
        assert_eq!(steps, ["checking"]);
        let (_, did, _) = run(fake(done(true), false, ""), true);
        assert!(did.is_empty());
    }

    #[test]
    fn a_failure_undoes_what_the_try_did_and_brings_the_screen_back() {
        for (fails, at, before) in [
            ("permit", "start", &["permit"][..]),
            ("start", "start", &["permit", "start"]),
            ("ready", "ready", &["permit", "start", "ready"]),
            ("front", "front", &["permit", "start", "ready", "front"]),
            ("frame", "frame", &["permit", "start", "ready", "front", "frame"]),
        ] {
            let (a, did, _) = run(fake(done(false), false, fails), false);
            assert_eq!(a.unwrap(), json!({"answer": "failed", "at": at}), "{fails}");
            assert_eq!(did, [before, &["back", "withdraw", "stop", "signout"]].concat(), "{fails}");
        }
        // A folder that was open before the try stays open.
        let (_, did, _) = run(fake(done(true), false, "ready"), false);
        assert!(!did.contains(&"signout"));
        // And a session that ran before it is not stopped.
        let (_, did, _) = run(fake(done(true), true, "frame"), false);
        assert_eq!(did, ["front", "frame", "back"]);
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
        assert!(moving(&l));
        assert!(moving(&listed(&json!({"users": [{"user": "a", "state": "active"}]}))));
        assert!(!moving(&listed(&json!({"users": [{"user": "a", "state": "inactive"}]}))));
        assert_eq!(listed(&json!({"users": []}))["last"], Value::Null);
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
