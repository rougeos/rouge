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
//!   the answer. Closed before the session is brought forward, the try is
//!   taken back; from then on it goes on to its end.
//! - `{"op":"people",...}`, only where changes between people are made
//!   (between.rs), which the first line says: the words of a change, for as long
//!   as the connection lasts.
//!
//! Where changes are made, a sign-in is one of them: the desktop is told that it
//! opens. Beside somebody who has a desktop it is refused with `memory`, before
//! the password is looked at and with no try counted, where there is no room for
//! another one (room.rs). In the list only one whose desktop a change can
//! bring is `active`. A folder that is open with no such desktop, as after one
//! that has ended again and again, is `open`: its person signs in as anybody, or
//! there would be no way to them.
//!
//! A try is noted under /run until it has ended one way or the other: a note
//! that stands, at the service's start or at the next try, is undone. What ends
//! a try (the start of the session, the note "signed in", the sign-out of its
//! undoing) is done under the account's lock, after a look at what it acts on.

use crate::between::{Opening, Sessions};
use crate::changed;
use crate::check;
use crate::own;
use crate::room;
use crate::signin::{self, Password};
use crate::terminal;
use crate::tries::{self, Refused, Said};
use crate::turns::hung_up;
use crate::util;
use rouge_peer::session::{self, Real};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

const SOCKET: &str = "/run/rouge/greet";
/// Who is answered: this user's session of this PAM service
/// (rouge-greeter.service).
const GREETER: &str = "rouge-greeter";
pub(crate) const GREETER_UNIT: &str = "rouge-greeter.service";
/// Its connections at once: the list, a sign-in and the words of a change, and
/// as many again for those it has given up and we have not yet seen closed.
const CONNECTIONS: usize = 6;
/// The service's own folder, where a try is noted as try-USER.
const TRIES: &str = "/run/rouge/accounts";
/// There while a change between people is under way. The screen rules
/// (rouge-screen) stop no sign-in screen meanwhile, as beside a try's note.
const CHANGING: &str = "/run/rouge/accounts/changing";
/// The session to be ready (its unit's own limit), then a frame of it to be on
/// the screen.
const READY: Duration = Duration::from_secs(20);
const FRAME: Duration = Duration::from_secs(3);
/// How long the sign-in screen is asked forward again after a try that failed.
const BACK: Duration = Duration::from_secs(5);
/// How long a session that is ending is waited for before another is started.
const ENDING: Duration = Duration::from_secs(20);
/// How long the permission to open holds after it is written: past any start
/// that the try still waits for, and its first frame, when the compositor
/// reads it.
const PERMIT: Duration = READY.saturating_add(FRAME).saturating_add(Duration::from_secs(2));
const LINE_MAX: usize = 256;
/// The longest a request's line takes to arrive.
pub(crate) const ARRIVE: Duration = Duration::from_secs(10);
/// How long a sign-in waits for the one before it: one taken back ends its
/// check and its sign-out first.
pub(crate) const TURN: Duration = Duration::from_secs(5);

/// What a try has done that its undoing has to know of.
#[derive(Debug, Clone, PartialEq)]
pub struct Try {
    pub user: String,
    /// The folder was open before the try: it stays open.
    pub open: bool,
    /// The try went on to start the session's unit.
    pub started: bool,
    /// The account's count of sign-ins when the try opened its folder: once
    /// it has moved, the folder is somebody's who signed in since.
    pub signins: Option<u64>,
}

/// What the sign-in asks of the system.
pub trait World {
    /// Note the try under way.
    fn note(&mut self, t: &Try) -> bool;
    /// No try of this user is left to undo.
    fn forget(&mut self, user: &str) -> bool;
    /// The tries that are noted.
    fn left(&mut self) -> Vec<Try>;
    fn is_open(&mut self, user: &str) -> bool;
    /// There is memory for this person's desktop beside those of others.
    fn has_room(&mut self, user: &str) -> bool;
    /// The folder opened with the password (signin.rs's answer), which is let
    /// go with it.
    fn signin(&mut self, user: &str, password: Password) -> Value;
    /// `f` with the account's lock held: no sign-in, sign-out or wipe of it
    /// comes between. False where the lock was not had in time.
    fn locked(&mut self, user: &str, f: &mut dyn FnMut(&mut dyn World)) -> bool;
    /// The folder is open and not closing. Under the lock.
    fn stands(&mut self, user: &str) -> bool;
    fn signins(&mut self, user: &str) -> Option<u64>;
    /// Under the lock. False where the folder stays open.
    fn signout(&mut self, user: &str) -> bool;
    /// Whether the person's session unit runs or starts, once it is not on its
    /// way out; None if it stays on its way out or nobody can say.
    fn runs(&mut self, user: &str) -> Option<bool>;
    /// Choose the session its terminal.
    fn terminal(&mut self, user: &str) -> bool;
    /// Leave the permission to open for the unit's next start.
    fn permit(&mut self, user: &str) -> bool;
    fn withdraw(&mut self, user: &str) -> bool;
    /// Order the session's unit to start; then wait for it to be ready.
    fn start(&mut self, user: &str) -> bool;
    fn ready(&mut self, user: &str) -> bool;
    /// Tell the desktop that it opens as it comes to the front; and that it does
    /// not after all. (Where that is what the permission is for, nothing.)
    fn opens(&mut self, user: &str);
    fn shuts(&mut self, user: &str);
    /// How many times its compositor has said a frame of it was shown.
    /// None if nobody can say.
    fn shown(&mut self, user: &str) -> Option<u64>;
    /// The login session of their desktop.
    fn session(&mut self, user: &str) -> Option<String>;
    fn activate(&mut self, session: &str) -> bool;
    fn shown_after(&mut self, user: &str, before: u64) -> bool;
    fn stop(&mut self, user: &str) -> bool;
    /// The sign-in screen forward again, unless somebody else than `user` is
    /// in front.
    fn back(&mut self, user: &str);
    /// The session was shown: this person signed in. Under the lock.
    fn signed_in(&mut self, user: &str);
}

/// Take back what a try did, as far as it says. False where something of it
/// could not be undone: its note then stays, for a later go.
fn undo(w: &mut dyn World, t: &Try) -> bool {
    if t.started {
        let withdrawn = w.withdraw(&t.user);
        if !w.stop(&t.user) || !withdrawn {
            return false;
        }
        // Done with: a later go must not stop the next session.
        w.note(&Try { started: false, ..t.clone() });
    }
    let mut closed = t.open;
    if !closed {
        w.locked(&t.user, &mut |w| closed = w.signins(&t.user) != t.signins || w.signout(&t.user));
    }
    closed && w.forget(&t.user)
}

/// Undo the tries that are still noted: those that the service's last run left
/// under way, and those whose folder did not close. Returns what still stands.
fn undo_left(w: &mut dyn World) -> Vec<Try> {
    let mut stand = w.left();
    stand.retain(|t| {
        // Somebody has signed in since: the folder and what runs in it are
        // theirs.
        if w.signins(&t.user) != t.signins {
            return !w.forget(&t.user);
        }
        rouge_peer::log!("greet: a sign-in of {} had not ended; taking it back", t.user);
        !undo(w, t)
    });
    stand
}

/// One sign-in. `gone`: the sign-in screen has closed the connection; `say`:
/// a line to it. The answer is None when the try was taken back.
pub fn attempt(w: &mut dyn World, user: &str, password: Password, gone: &dyn Fn() -> bool, say: &mut dyn FnMut(Value)) -> Option<Value> {
    say(json!({"step": "checking"}));
    // A folder that an earlier try of this user left open is still to close.
    let owed = undo_left(w).iter().any(|t| t.user == user);
    // Before anything is opened or checked, so it counts as no try.
    if !w.has_room(user) {
        return Some(json!({"answer": "unavailable", "reason": "memory"}));
    }
    let mut t = Try { user: user.to_string(), open: !owed && w.is_open(user), started: false, signins: w.signins(user) };
    let error = || Some(json!({"answer": "unavailable", "reason": "error"}));
    if !w.note(&t) {
        return error();
    }
    let reply = w.signin(user, password);
    if reply["answer"] != "done" {
        if !owed {
            w.forget(user);
        }
        let mut v = json!({"answer": reply["answer"].as_str().unwrap_or("unavailable")});
        match reply["answer"].as_str() {
            Some("wrong" | "early") => v["seconds"] = json!(reply["seconds"].as_u64().unwrap_or(0)),
            Some("busy") => {}
            _ => {
                v["answer"] = json!("unavailable");
                v["reason"] = json!(reply["reason"].as_str().unwrap_or("error"));
            }
        }
        if let Some(set) = reply.get("password_set") {
            v["password_set"] = set.clone();
        }
        return Some(v);
    }
    // Only a folder that this try opened is closed again: what the sign-in
    // says of it, noted before anything is waited for.
    t.open = !owed && reply["already"] != false;
    t.signins = reply["signins"].as_u64();
    if !w.note(&t) {
        undo(w, &t);
        return error();
    }
    if gone() {
        undo(w, &t);
        return None;
    }
    say(json!({"step": "starting"}));
    let at = 'try_it: {
        let Some(running) = w.runs(user) else { break 'try_it "start" };
        if !running {
            let mut begun = false;
            w.locked(user, &mut |w| {
                if w.stands(user) {
                    t.started = true;
                    // The permission last: its time runs from here.
                    begun = w.note(&t) && w.terminal(user) && w.permit(user) && w.start(user);
                }
            });
            if !begun {
                break 'try_it "start";
            }
        }
        if !w.ready(user) && !gone() {
            break 'try_it "ready";
        }
        // A unit this try started has shown nothing yet: its first frame
        // counts, whenever it said it.
        let before = if running { w.shown(user) } else { Some(0) };
        // Not where nobody waits any more: it would be told to open for nobody.
        if before.is_some() && !gone() {
            w.opens(user);
        }
        let session = w.session(user);
        // Once more, with nothing slow after it. Given up while the session got
        // ready: nothing has come forward yet.
        if gone() {
            w.shuts(user);
            undo(w, &t);
            return None;
        }
        let Some(before) = before else { break 'try_it "frame" };
        if !session.is_some_and(|s| w.activate(&s)) {
            break 'try_it "front";
        }
        say(json!({"step": "showing"}));
        if !w.shown_after(user, before) {
            break 'try_it "frame";
        }
        // Signed out meanwhile: there is nothing to leave the screen to.
        let mut done = false;
        w.locked(user, &mut |w| {
            if w.stands(user) {
                w.signed_in(user);
                // "done" only with nothing left that could take it back.
                done = w.forget(user) || w.note(&Try { open: true, started: false, ..t.clone() });
            }
        });
        if !done {
            break 'try_it "frame";
        }
        return Some(json!({"answer": "done"}));
    };
    // Not to open any more, whatever comes. Then the sign-in screen: it still runs
    // behind, and the rest takes as long as a session takes to stop.
    w.shuts(user);
    w.back(user);
    undo(w, &t);
    Some(json!({"answer": "failed", "at": at}))
}

// --- the system -------------------------------------------------------------------

pub(crate) fn session_unit(user: &str) -> String {
    format!("rouge-session@{user}.service")
}

fn systemctl(args: &[&str]) -> Option<String> {
    match util::run("systemctl", args, &[], Duration::from_secs(10)) {
        Ok(o) if o.code == 0 => Some(o.stdout.trim().to_string()),
        Ok(o) => {
            rouge_peer::log!("greet: systemctl {args:?}: {}", o.text());
            None
        }
        Err(e) => {
            rouge_peer::log!("greet: systemctl {args:?}: {e}");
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

/// The login session that `unit`'s main process is in.
fn session_in(unit: &str) -> Option<String> {
    let pid = property(unit, "MainPID");
    session_of(&std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?).map(String::from)
}

fn activate(session: &str) -> bool {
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
pub(crate) fn session_of(cgroup: &str) -> Option<&str> {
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

/// `caller`: the connection of a sign-in; none where tries are taken back at
/// the start. `screen`: the unit whose screen asked, which comes forward
/// again after a failed try.
struct System<'a> {
    caller: Option<&'a UnixStream>,
    screen: &'static str,
    /// The sign-in was made with the recovery key.
    by_key: bool,
    sessions: &'a Sessions,
    /// The desktop that was told to open.
    opening: Option<Opening<'a>>,
}

/// Who is signed in, by the account service's `list`: whose folder is open, or is
/// not known to be closed. Not one who is being signed out. None: it gave no
/// answer.
fn signed_in(reply: &Value) -> Option<Vec<&str>> {
    let is_in = |u: &&Value| !matches!(u["state"].as_str(), Some("inactive" | "closing"));
    Some(reply["users"].as_array()?.iter().filter(is_in).filter_map(|u| u["user"].as_str()).collect())
}

/// Whether anybody is, or may be.
pub(crate) fn is_anybody_in(reply: &Value) -> bool {
    signed_in(reply).is_none_or(|users| !users.is_empty())
}

/// Whether a sign-in of `user` is for one more desktop beside another's. Not where
/// their own is there, nor beside people who have none: signed in from afar
/// alone, or with a desktop that has ended for good. On a small computer those
/// would keep its only person from the screen. What is not known (None) makes it
/// one more.
fn is_one_more_desktop(reply: &Value, user: &str, has_desktop: impl Fn(&str) -> Option<bool>) -> bool {
    has_desktop(user) != Some(true)
        && signed_in(reply).is_none_or(|users| users.into_iter().any(|u| u != user && has_desktop(u) != Some(false)))
}

/// Whether a session's unit in this state has a desktop, one that is just ending
/// included. None: the state could not be read.
fn is_desktop(state: Option<&str>) -> Option<bool> {
    state.filter(|s| !s.is_empty()).map(|s| !matches!(s, "inactive" | "failed"))
}

/// A change between people is under way, or is over (`CHANGING`).
pub(crate) fn note_change(is_under_way: bool) {
    static LOCKED: Mutex<Option<std::fs::File>> = Mutex::new(None);
    let mut locked = LOCKED.lock().unwrap_or_else(|e| e.into_inner());
    if !is_under_way {
        remove(CHANGING);
        *locked = None;
    } else {
        *locked = note_locked(CHANGING).map_err(|e| rouge_peer::log!("greet: {CHANGING}: {e}")).ok();
    }
}

/// The file `path`, locked for as long as what this returns lives: the screen
/// rules wait on that lock, which ends with this service however it ends. It
/// is locked before it has its name, so that nobody finds it free.
fn note_locked(path: &str) -> io::Result<std::fs::File> {
    let new = format!("{path}.new");
    let file = std::fs::File::create(&new)?;
    // SAFETY: a system call on a descriptor that is open.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err(io::Error::last_os_error());
    }
    std::fs::rename(&new, path)?;
    Ok(file)
}

impl World for System<'_> {
    fn note(&mut self, t: &Try) -> bool {
        let (new, path) = (format!("{TRIES}/try.new"), format!("{TRIES}/try-{}", t.user));
        let text = json!({"user": t.user, "open": t.open, "started": t.started, "signins": t.signins}).to_string();
        let done = std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, &path));
        done.map_err(|e| rouge_peer::log!("greet: {path}: {e}")).is_ok()
    }

    fn forget(&mut self, user: &str) -> bool {
        remove(&format!("{TRIES}/try-{user}"))
    }

    fn left(&mut self) -> Vec<Try> {
        let mut left = Vec::new();
        for f in std::fs::read_dir(TRIES).into_iter().flatten().flatten() {
            let file = f.file_name();
            let Some(user) = file.to_str().and_then(|n| n.strip_prefix("try-")).filter(|u| util::valid_name(u)) else { continue };
            match std::fs::read_to_string(f.path()).ok().and_then(|n| noted(&n)) {
                Some(t) if t.user == user => left.push(t),
                // All it says for sure is that a try was under way: the folder
                // is closed, unless a session of theirs runs or may.
                _ => {
                    rouge_peer::log!("greet: the note of a sign-in of {user} cannot be read");
                    if self.runs(user) == Some(false) {
                        let signins = self.signins(user);
                        left.push(Try { user: user.to_string(), open: false, started: false, signins });
                    }
                }
            }
        }
        left
    }

    fn is_open(&mut self, user: &str) -> bool {
        // One that is closing is not kept open.
        !matches!(own::state(user), "inactive" | "closing")
    }

    fn has_room(&mut self, user: &str) -> bool {
        let has_desktop = |user: &str| is_desktop(systemctl(&["show", "-P", "ActiveState", &session_unit(user)]).as_deref());
        !self.sessions.makes_changes()
            || !is_one_more_desktop(&own::screen_list(), user, has_desktop)
            || room::enough_for_a_desktop(std::path::Path::new("/"))
    }

    fn signin(&mut self, user: &str, mut password: Password) -> Value {
        // The account's count of wrong tries (tries.rs), with the lock
        // screen's.
        // Said before the password is looked at: it counts as no try.
        if own::is_old_layout(user) {
            return json!({"answer": "unavailable", "reason": "old_layout"});
        }
        let gone = || self.caller.is_some_and(|c| hung_up(c.as_raw_fd()));
        let ticket = match tries::shared().enter(user, password.bytes(), Instant::now() + tries::WAIT, &gone) {
            Ok(t) => t,
            Err(Refused::Early(s)) => return json!({"answer": "early", "seconds": s}),
            Err(Refused::Busy) => return json!({"answer": "busy"}),
        };
        self.by_key = tries::is_recovery_key(password.bytes());
        let mut reply = own::screen_signin(self.caller, user, password);
        match reply["answer"].as_str() {
            Some("done") => {
                ticket.finish(Said::Right);
            }
            Some("wrong") => reply["seconds"] = json!(ticket.finish(Said::Wrong)),
            _ => {}
        }
        reply
    }

    fn locked(&mut self, user: &str, f: &mut dyn FnMut(&mut dyn World)) -> bool {
        own::screen_locked(user, || f(self))
    }

    fn stands(&mut self, user: &str) -> bool {
        own::screen_stands(user)
    }

    fn signins(&mut self, user: &str) -> Option<u64> {
        own::screen_signins(user)
    }

    fn signout(&mut self, user: &str) -> bool {
        own::screen_signout(user)
    }

    fn runs(&mut self, user: &str) -> Option<bool> {
        let unit = session_unit(user);
        let mut state = None;
        until(ENDING, || {
            state = systemctl(&["show", "-P", "ActiveState", &unit]);
            (state.as_deref() != Some("deactivating")).then_some(true)
        });
        state.filter(|s| s != "deactivating").map(|s| matches!(s.as_str(), "active" | "activating" | "reloading" | "refreshing" | "maintenance"))
    }

    fn terminal(&mut self, user: &str) -> bool {
        terminal::give(user)
    }

    fn permit(&mut self, user: &str) -> bool {
        // It is told instead (`opens`): by one of the two, never by both.
        if self.sessions.makes_changes() {
            return true;
        }
        // SAFETY: a zeroed timespec for the kernel to fill.
        let mut t: libc::timespec = unsafe { std::mem::zeroed() };
        if unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) } != 0 {
            return false;
        }
        let until = Duration::new(t.tv_sec as u64, t.tv_nsec as u32) + PERMIT;
        let path = format!("{}/{user}.permit", own::SESSION_RUN);
        std::fs::create_dir_all(own::SESSION_RUN)
            .and_then(|()| std::fs::write(&path, until.as_micros().to_string()))
            .map_err(|e| rouge_peer::log!("greet: {path}: {e}"))
            .is_ok()
    }

    fn withdraw(&mut self, user: &str) -> bool {
        remove(&format!("{}/{user}.permit", own::SESSION_RUN))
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
            // Nobody waits any more, and the next try waits behind this one.
            _ if self.caller.is_some_and(|c| hung_up(c.as_raw_fd())) => Some(false),
            _ => None,
        })
    }

    fn opens(&mut self, user: &str) {
        let caller = self.caller;
        self.opening = self.sessions.opens(user, &|| caller.is_some_and(|c| hung_up(c.as_raw_fd())));
    }

    fn shuts(&mut self, _: &str) {
        if let Some(o) = self.opening.take() {
            o.shuts();
        }
    }

    fn shown(&mut self, user: &str) -> Option<u64> {
        systemctl(&["show", "-P", "StatusText", &session_unit(user)]).map(|s| shown_count(&s))
    }

    fn session(&mut self, user: &str) -> Option<String> {
        session_in(&session_unit(user))
    }

    fn activate(&mut self, session: &str) -> bool {
        if let Some(o) = &self.opening {
            o.comes();
        }
        activate(session)
    }

    fn shown_after(&mut self, user: &str, before: u64) -> bool {
        // One that knows the words says more: that it still sets up its screens.
        if let Some(o) = &self.opening {
            return o.is_shown();
        }
        let unit = session_unit(user);
        until(FRAME, || (shown_count(&property(&unit, "StatusText")) > before).then_some(true))
    }

    fn stop(&mut self, user: &str) -> bool {
        systemctl(&["stop", &session_unit(user)]).is_some()
    }

    fn back(&mut self, user: &str) {
        // Where it does not come forward, the screen rules say what does. A known
        // limit: behind somebody else who has come forward meanwhile it stays, until
        // the rules look next. That costs memory only.
        if may_cover(user, loginctl) && !until(BACK, || session_in(self.screen).is_some_and(|s| activate(&s)).then_some(true)) {
            ask_rules();
        }
    }

    fn signed_in(&mut self, user: &str) {
        own::screen_shown(user, self.by_key);
    }
}

/// Gone, now or before.
fn remove(path: &str) -> bool {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => {
            rouge_peer::log!("greet: {path}: {e}");
            false
        }
        _ => true,
    }
}

/// Take back the tries that the service's last run left under way. Before the
/// service answers anything, so that no request acts on their folders first.
pub fn recover() {
    // A change that the last run did not end.
    let was_changing = std::path::Path::new(CHANGING).exists();
    note_change(false);
    undo_left(&mut System { caller: None, screen: GREETER_UNIT, by_key: false, sessions: Sessions::shared(), opening: None });
    ask_where_the_screen_is(was_changing, || property(GREETER_UNIT, "ActiveState"), ask_rules);
}

/// A try that had already shown its session leaves the sign-in screen behind
/// it, which the screen rules stop: they are asked where that screen's unit
/// runs or starts, and only there. At the start of the computer it does not,
/// and rules run before a graphics card is there would not run again when it
/// comes (rouge-screen.service stays active). Where a change was cut short,
/// the computer has long started, and nobody else asks them for its end.
fn ask_where_the_screen_is(was_changing: bool, state: impl Fn() -> String, ask: impl FnOnce()) {
    if was_changing || runs_or_starts(&state()) {
        ask();
    }
}

fn runs_or_starts(state: &str) -> bool {
    matches!(state, "active" | "activating")
}

/// A try as its note says it.
fn noted(note: &str) -> Option<Try> {
    let v: Value = serde_json::from_str(note).ok()?;
    let user = v["user"].as_str().filter(|u| util::valid_name(u))?;
    Some(Try { user: user.to_string(), open: v["open"] == true, started: v["started"] == true, signins: v["signins"].as_u64() })
}

// --- the socket -------------------------------------------------------------------

/// The accounts as the sign-in screen shows them, from the account service's
/// `list`. `brings`: whether a change can bring this person's desktop.
fn listed(reply: &Value, brings: impl Fn(&str) -> bool) -> Value {
    let state = |u: &Value| match u["state"].as_str() {
        Some("active") if !u["user"].as_str().is_some_and(&brings) => json!("open"),
        _ => u["state"].clone(),
    };
    let users = reply["users"].as_array().map(Vec::as_slice).unwrap_or_default();
    let last = users.iter().filter(|u| u["last_signin"].is_u64()).max_by_key(|u| u["last_signin"].as_u64());
    json!({
        "accounts": users.iter().map(|u| json!({"user": u["user"], "name": u["real_name"], "state": state(u),
                                                "unsaved": u["unsaved"] == true,
                                                "old_layout": u["old_layout"] == true})).collect::<Vec<_>>(),
        "last": last.map_or(Value::Null, |u| u["user"].clone()),
    })
}

pub(crate) fn send(s: &mut impl Write, v: &Value) -> bool {
    s.write_all(format!("{v}\n").as_bytes()).is_ok()
}

/// The list, and each change of it, until the other end closes or its session
/// ends.
fn list(s: &mut UnixStream, leader: &OwnedFd, sessions: &Sessions) {
    tell_list(s, leader, &changed::LIST, || {
        let reply = own::screen_list();
        reply["users"].is_array().then(|| listed(&reply, |user| !sessions.makes_changes() || sessions.can_bring(user)))
    })
}

/// How long the list goes without a look of its own: for what nothing tells of
/// (changed.rs), which is no folder's opening or closing by this service.
const SLOW: Duration = Duration::from_secs(30);
/// The same where a look failed, or an account's folder could not be asked.
const AGAIN: Duration = Duration::from_secs(1);
/// The least time from one look to the next, however fast changes come.
const GATHER: Duration = Duration::from_millis(250);

/// `list` with what it looks at. It looks when `bell` rings or a mount comes
/// or goes.
fn tell_list(s: &mut UnixStream, leader: &OwnedFd, bell: &changed::Bell, mut look: impl FnMut() -> Option<Value>) {
    // Without one it looks each second, as it always can.
    let mut ear = bell.listen().map_err(|e| rouge_peer::log!("greet: the list is looked at each second: {e}")).ok();
    let mut said = Value::Null;
    loop {
        let began = Instant::now();
        let now = look();
        let is_whole = now.as_ref().is_some_and(|now| now["accounts"].as_array().is_some_and(|all| all.iter().all(|a| a["state"] != "unknown")));
        if let Some(now) = now {
            if now != said && (check::ended(leader.as_raw_fd()) || !send(s, &now)) {
                return;
            }
            said = now;
        }
        match &mut ear {
            Some(ear) => ear.wait(s.as_raw_fd(), leader.as_raw_fd(), began + if is_whole { SLOW } else { AGAIN }),
            None => changed::wait_for_leaving(s.as_raw_fd(), leader.as_raw_fd(), began + AGAIN),
        }
        changed::wait_for_leaving(s.as_raw_fd(), leader.as_raw_fd(), began + GATHER);
        if hung_up(s.as_raw_fd()) || check::ended(leader.as_raw_fd()) {
            return;
        }
    }
}

/// One try at a time, whichever screen asks: the tries share their notes.
pub(crate) static ONE_TRY: Mutex<()> = Mutex::new(());

/// The one sign-in's place, waited for `limit` at most and not once the
/// caller has gone.
pub(crate) fn turn(busy: &Mutex<()>, limit: Duration, gone: impl Fn() -> bool) -> Option<MutexGuard<'_, ()>> {
    let end = Instant::now() + limit;
    loop {
        if gone() {
            return None;
        }
        match busy.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() < end => std::thread::sleep(Duration::from_millis(100)),
            Err(TryLockError::WouldBlock) => return None,
        }
    }
}

/// A request's line of at most `MAX` bytes, all of it by `end`: a byte at a time
/// so that none of the password is taken with it.
pub(crate) fn line<const MAX: usize>(s: &mut UnixStream, end: Instant) -> Option<Value> {
    let mut buf = [0u8; MAX];
    for n in 0..MAX {
        check::read_by(s, &mut buf[n..n + 1], end)?;
        if buf[n] == b'\n' {
            return serde_json::from_slice(&buf[..n]).ok();
        }
    }
    None
}

fn serve(mut s: UnixStream, leader: OwnedFd, session: &str, sessions: &Arc<Sessions>) {
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    if !check::ready_as(&mut s, leader.as_raw_fd(), sessions.makes_changes()) {
        return;
    }
    let Some(req) = line::<LINE_MAX>(&mut s, Instant::now() + ARRIVE) else { return };
    match req["op"].as_str() {
        Some("list") => list(&mut s, &leader, sessions),
        Some("people") if sessions.makes_changes() => check::words(&mut s, leader.as_raw_fd(), ARRIVE, sessions, session, &req),
        Some("signin") => {
            let user = req["user"].as_str().unwrap_or_default();
            let length = req["length"].as_u64().and_then(|l| usize::try_from(l).ok()).unwrap_or(0);
            let password = signin::password(&mut s, length);
            let (Some(password), true) = (password, util::valid_name(user)) else {
                send(&mut s, &json!({"answer": "unavailable", "reason": "request"}));
                return;
            };
            let gone = || hung_up(s.as_raw_fd()) || check::ended(leader.as_raw_fd());
            let Some(one) = turn(&ONE_TRY, TURN, gone) else {
                send(&mut (&s), &json!({"answer": "busy"}));
                return;
            };
            // The turn is held until the screen that asked is gone, so that
            // no try after this one acts over the session just shown.
            if answered(&s, leader.as_raw_fd(), GREETER_UNIT, sessions, user, password) {
                close_screen(GREETER_UNIT, user);
            }
            drop(one);
        }
        _ => {
            send(&mut s, &json!({"answer": "unavailable", "reason": "request"}));
        }
    }
}

/// One try for the screen in the unit `screen`, its lines and its answer sent
/// on `s`. True when the person's session is shown: the screen is then to be
/// closed.
pub(crate) fn answered(s: &UnixStream, leader: RawFd, screen: &'static str, sessions: &Sessions, user: &str, password: Password) -> bool {
    let gone = || hung_up(s.as_raw_fd()) || check::ended(leader);
    let mut to = s;
    let mut system = System { caller: Some(s), screen, by_key: false, sessions, opening: None };
    let answer = attempt(&mut system, user, password, &gone, &mut |v| {
        if !check::ended(leader) {
            let _ = to.write_all(format!("{v}\n").as_bytes());
        }
    });
    let Some(answer) = answer else {
        rouge_peer::log!("greet: the try from {screen} was given up: its caller has gone");
        return false;
    };
    if answer["answer"] != "done" {
        rouge_peer::log!("greet: the try from {screen} ended: {} {}", answer["answer"], answer["at"]);
    }
    if !check::ended(leader) {
        send(&mut to, &answer);
    }
    answer["answer"] == "done"
}

/// The screen in the unit `screen` gives way to `user`'s session.
pub(crate) fn close_screen(screen: &str, user: &str) {
    systemctl(&["stop", screen]);
    // The rules once more: a session that has ended since it was shown found
    // the screen still there.
    systemctl(&["restart", "--no-block", &format!("rouge-screen@{user}.service")]);
}

/// The screen rules say again what comes.
pub(crate) fn ask_rules() {
    systemctl(&["restart", "--no-block", "rouge-screen.service"]);
}

/// The same for `user`, or for nobody by name; not waited for.
pub(crate) fn tell_rules(user: Option<&str>) {
    match user {
        Some(user) => {
            systemctl(&["restart", "--no-block", &format!("rouge-screen@{user}.service")]);
        }
        None => ask_rules(),
    }
}

/// The same, and they are waited for, 10 s at most. It may end before they do,
/// where they are asked once more meanwhile: they look again right before they
/// stop a sign-in screen, so what begins then loses none that is in front.
pub(crate) fn wait_for_rules() {
    systemctl(&["restart", "rouge-screen.service"]);
}

/// The screen in the unit `screen` ends with nobody signed in, whatever state
/// the unit is in: the screen rules then say what comes.
pub(crate) fn leave_screen(screen: &str) {
    systemctl(&["stop", screen]);
    ask_rules();
}

/// `leave_screen` only where that screen runs or starts: elsewhere, as on the
/// installer's stick, nothing is done.
pub(crate) fn end_screen(screen: &str) {
    if runs_or_starts(&property(screen, "ActiveState")) {
        leave_screen(screen);
    }
}

/// The number of the user `name`, as the system knows it.
pub(crate) fn uid_of(name: &std::ffi::CStr) -> Option<u32> {
    let mut entry = std::mem::MaybeUninit::<libc::passwd>::uninit();
    let mut found = std::ptr::null_mut();
    // The entry's texts: a user of the image's own.
    let mut texts = [0u8; 4096];
    // SAFETY: a name with its end; a place for the entry and one, with its
    // size, for its texts, all of them this call's own.
    let r = unsafe { libc::getpwnam_r(name.as_ptr(), entry.as_mut_ptr(), texts.as_mut_ptr().cast(), texts.len(), &mut found) };
    if r != 0 {
        rouge_peer::log!("the user {name:?}: {}", io::Error::from_raw_os_error(r));
    }
    // SAFETY: not null: `entry`, filled in.
    (r == 0 && !found.is_null()).then(|| unsafe { (*found).pw_uid })
}

/// Make the socket and answer on it, on threads of their own. Nothing where
/// the image has no user for the sign-in screen.
pub fn start() -> io::Result<()> {
    let Some(uid) = uid_of(c"rouge-greeter") else { return Ok(()) };
    let listener = check::listen(SOCKET, check::Open::User(uid))?;
    std::thread::Builder::new().name("greet".into()).spawn(move || {
        let admit = |peer: &Real| session::leads(peer, GREETER).filter(|s| s.uid == uid).map(|s| (s.id.clone(), s));
        let sessions = Sessions::shared();
        check::accept(&listener, "greet", CONNECTIONS, &admit, Arc::new(move |session: String, stream, leader| serve(stream, leader, &session, sessions)));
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
        /// The notes that stand.
        stored: Vec<Try>,
        /// What another does after this call: signs the account out, or in.
        closes_at: &'static str,
        signs_in_at: &'static str,
        closed: bool,
        others: u64,
        held: bool,
        /// Changes between people are made: the desktop is told.
        has_words: bool,
        /// Set while the session is looked for: nobody waits any more.
        left: Option<std::rc::Rc<std::cell::Cell<bool>>>,
    }

    impl Fake {
        fn does(&mut self, what: &'static str) -> bool {
            self.did.push(what);
            self.after(what);
            self.fails != what
        }
        fn after(&mut self, what: &str) {
            self.closed |= self.closes_at == what;
            self.others += u64::from(self.signs_in_at == what);
        }
    }

    impl World for Fake {
        fn note(&mut self, t: &Try) -> bool {
            self.notes.push(Some(t.clone()));
            self.stored.retain(|s| s.user != t.user);
            self.stored.push(t.clone());
            self.fails != "second note" || self.notes.len() != 2
        }
        fn forget(&mut self, user: &str) -> bool {
            if self.fails == "forget" {
                return false;
            }
            self.notes.push(None);
            self.stored.retain(|s| s.user != user);
            true
        }
        fn left(&mut self) -> Vec<Try> {
            self.stored.clone()
        }
        fn is_open(&mut self, _: &str) -> bool {
            self.was_open
        }
        fn has_room(&mut self, _: &str) -> bool {
            self.fails != "room"
        }
        fn opens(&mut self, _: &str) {
            if self.has_words {
                self.does("opens");
            }
        }
        fn shuts(&mut self, _: &str) {
            if self.has_words {
                self.does("shuts");
            }
        }
        fn signin(&mut self, _: &str, _: Password) -> Value {
            self.after("signin");
            self.reply.clone()
        }
        fn locked(&mut self, _: &str, f: &mut dyn FnMut(&mut dyn World)) -> bool {
            assert!(!self.held);
            self.held = true;
            f(self);
            self.held = false;
            true
        }
        fn stands(&mut self, _: &str) -> bool {
            assert!(self.held);
            !self.closed
        }
        fn signins(&mut self, _: &str) -> Option<u64> {
            Some(1 + self.others)
        }
        fn signout(&mut self, _: &str) -> bool {
            assert!(self.held);
            self.does("signout")
        }
        fn runs(&mut self, _: &str) -> Option<bool> {
            self.running
        }
        fn terminal(&mut self, _: &str) -> bool {
            assert!(self.held);
            self.does("terminal")
        }
        fn permit(&mut self, _: &str) -> bool {
            assert!(self.held);
            self.does("permit")
        }
        fn withdraw(&mut self, _: &str) -> bool {
            self.does("withdraw")
        }
        fn start(&mut self, _: &str) -> bool {
            assert!(self.held);
            // Noted before it is done.
            assert!(self.notes.last().unwrap().as_ref().unwrap().started);
            self.does("start")
        }
        fn ready(&mut self, _: &str) -> bool {
            self.does("ready")
        }
        fn shown(&mut self, _: &str) -> Option<u64> {
            (self.fails != "shown").then_some(1)
        }
        fn session(&mut self, _: &str) -> Option<String> {
            if let Some(left) = &self.left {
                left.set(true);
            }
            Some("5".into())
        }
        fn activate(&mut self, session: &str) -> bool {
            assert_eq!(session, "5");
            self.does("front")
        }
        fn shown_after(&mut self, _: &str, before: u64) -> bool {
            self.counted = before;
            self.does("frame")
        }
        fn stop(&mut self, _: &str) -> bool {
            self.does("stop")
        }
        fn back(&mut self, _: &str) {
            self.does("back");
        }
        fn signed_in(&mut self, _: &str) {
            assert!(self.held);
            self.does("signed in");
        }
    }

    fn done(already: bool) -> Value {
        json!({"ok": true, "answer": "done", "already": already, "signins": 1})
    }

    fn run(mut w: Fake, gone: &dyn Fn() -> bool) -> (Option<Value>, Fake, Vec<String>) {
        let mut steps = Vec::new();
        let (mut a_end, mut b_end) = UnixStream::pair().unwrap();
        a_end.write_all(b"p").unwrap();
        let password = signin::password(&mut b_end, 1).unwrap();
        let a = attempt(&mut w, "u", password, gone, &mut |v| steps.push(v["step"].as_str().unwrap().to_string()));
        // A try leaves no note behind, unless its folder stays open.
        if !["signout", "stop", "forget"].contains(&w.fails) {
            assert!(w.stored.is_empty(), "{:?}", w.stored);
        }
        (a, w, steps)
    }

    fn fake(reply: Value, running: bool, fails: &'static str) -> Fake {
        let was_open = reply["already"] == true;
        Fake { reply, running: Some(running), fails, was_open, ..Fake::default() }
    }

    const HERE: fn() -> bool = || false;

    /// The setup's `signin` says these lines too (first-account.jsonl).
    #[test]
    fn the_setups_file_of_lines_has_every_line_of_a_try() {
        let mut said = std::collections::BTreeSet::new();
        let mut tried = |reply: Value, fails: &'static str| {
            let mut w = fake(reply, false, fails);
            let (mut a_end, mut b_end) = UnixStream::pair().unwrap();
            a_end.write_all(b"p").unwrap();
            let password = signin::password(&mut b_end, 1).unwrap();
            let answer = attempt(&mut w, "u", password, &HERE, &mut |v| {
                said.insert(v.to_string());
            });
            said.insert(answer.unwrap().to_string());
        };
        tried(done(false), "");
        for fails in ["start", "ready", "front", "frame"] {
            tried(done(false), fails);
        }
        tried(json!({"answer": "wrong", "seconds": 3}), "");
        tried(json!({"answer": "wrong", "seconds": 0, "password_set": {"what": "password_by_administrator", "time": 1798459200,
                                                                       "by": {"name": "eve", "display_name": "Eve"}}}), "");
        tried(json!({"answer": "early", "seconds": 9}), "");
        tried(json!({"answer": "busy"}), "");
        for why in ["error", "closing", "space", "memory", "image", "repair", "account"] {
            tried(json!({"answer": "unavailable", "reason": why}), "");
        }
        let file = crate::first::tests::lines("answer").into_iter().filter(|(name, _)| name.starts_with("signin-"));
        assert_eq!(said, file.map(|(_, v)| v.to_string()).collect());
    }

    #[test]
    fn a_sign_in_starts_the_session_and_shows_it() {
        let (a, w, steps) = run(fake(done(false), false, ""), &HERE);
        assert_eq!(a.unwrap()["answer"], "done");
        assert_eq!(w.did, ["terminal", "permit", "start", "ready", "front", "frame", "signed in"]);
        assert_eq!(w.counted, 0, "a unit just started: its first frame counts");
        assert_eq!(steps, ["checking", "starting", "showing"]);
        // Noted before the folder is opened.
        assert_eq!(w.notes[0], Some(Try { user: "u".into(), open: false, started: false, signins: Some(1) }));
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
                let note = |open| Some(Try { user: "u".into(), open, started: false, signins: Some(1) });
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
    }

    #[test]
    fn a_try_given_up_before_its_session_comes_forward_is_taken_back() {
        // There at the first question, gone at every later one.
        let leaves = || {
            let asked = std::cell::Cell::new(0);
            move || asked.replace(asked.get() + 1) > 0
        };
        // While the session got ready, or failed to.
        for fails in ["", "ready"] {
            let (answer, w, steps) = run(fake(done(false), false, fails), &leaves());
            assert_eq!(answer, None, "{fails}");
            assert_eq!(steps, ["checking", "starting"]);
            assert_eq!(w.did, ["terminal", "permit", "start", "ready", "withdraw", "stop", "signout"], "{fails}");
        }
        // A session that ran before the try stays as it is, behind.
        let (answer, w, _) = run(fake(done(true), true, ""), &leaves());
        assert_eq!(answer, None);
        assert_eq!(w.did, ["ready"]);
        // Once it has come forward, the try goes to its end. Until then it is asked
        // three times: after the password, and before and after the desktop is told.
        let asked = std::cell::Cell::new(0);
        let (answer, w, _) = run(fake(done(false), false, ""), &move || asked.replace(asked.get() + 1) > 2);
        assert_eq!(answer.unwrap()["answer"], "done");
        assert_eq!(w.did, ["terminal", "permit", "start", "ready", "front", "frame", "signed in"]);
    }

    #[test]
    fn a_start_of_the_service_asks_the_screen_rules_only_where_the_sign_in_screen_is() {
        for (state, asks) in [("active", true), ("activating", true), ("inactive", false), ("failed", false), ("", false)] {
            let mut asked = false;
            ask_where_the_screen_is(false, || state.to_string(), || asked = true);
            assert_eq!(asked, asks, "{state}");
        }
    }

    #[test]
    fn a_change_that_was_cut_short_has_the_screen_rules_asked() {
        let mut asked = false;
        ask_where_the_screen_is(true, || "inactive".to_string(), || asked = true);
        assert!(asked);
    }

    #[test]
    fn the_note_of_a_change_is_locked_for_as_long_as_it_is_held() {
        let folder = std::env::temp_dir().join(format!("changing-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("changing");
        let path = path.to_str().unwrap();
        let is_free = || {
            let file = std::fs::File::open(path).unwrap();
            // SAFETY: a system call on a descriptor that is open.
            unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_SH | libc::LOCK_NB) == 0 }
        };
        let held = note_locked(path).unwrap();
        assert!(!is_free());
        drop(held);
        assert!(is_free());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_failure_brings_the_screen_back_and_then_undoes_what_the_try_did() {
        for (fails, at, before) in [
            ("terminal", "start", &["terminal"][..]),
            ("permit", "start", &["terminal", "permit"]),
            ("start", "start", &["terminal", "permit", "start"]),
            ("ready", "ready", &["terminal", "permit", "start", "ready"]),
            ("front", "front", &["terminal", "permit", "start", "ready", "front"]),
            ("frame", "frame", &["terminal", "permit", "start", "ready", "front", "frame"]),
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
            (r#"{"user":"u","open":false,"started":true,"signins":1}"#, &["withdraw", "stop", "signout"][..]),
            (r#"{"user":"u","open":false,"started":false,"signins":1}"#, &["signout"]),
            (r#"{"user":"u","open":true,"started":true,"signins":1}"#, &["withdraw", "stop"]),
            // Somebody has signed in since: the folder is theirs.
            (r#"{"user":"u","open":false,"started":false,"signins":0}"#, &[]),
            (r#"{"user":"../x","open":false,"started":true}"#, &[]),
            ("", &[]),
        ] {
            let mut w = Fake::default();
            w.stored.extend(noted(note));
            assert!(undo_left(&mut w).is_empty());
            assert_eq!(w.did, did, "{note}");
            assert!(w.stored.is_empty());
        }
    }

    #[test]
    fn no_session_is_started_in_a_folder_signed_out_since_it_was_opened() {
        let mut w = fake(done(false), false, "");
        w.closes_at = "signin";
        let (a, w, _) = run(w, &HERE);
        assert_eq!(a.unwrap(), json!({"answer": "failed", "at": "start"}));
        assert_eq!(w.did, ["back", "signout"]);
    }

    #[test]
    fn a_sign_out_that_crosses_the_session_keeps_the_sign_in_screen() {
        let mut w = fake(done(false), false, "");
        w.closes_at = "frame";
        let (a, w, _) = run(w, &HERE);
        assert_eq!(a.unwrap(), json!({"answer": "failed", "at": "frame"}));
        assert!(!w.did.contains(&"signed in"), "{:?}", w.did);
    }

    #[test]
    fn a_folder_somebody_else_signed_in_to_stays_open() {
        let mut w = fake(done(false), false, "ready");
        w.signs_in_at = "start";
        let (_, w, _) = run(w, &HERE);
        assert_eq!(w.did, ["terminal", "permit", "start", "ready", "back", "withdraw", "stop"]);
    }

    #[test]
    fn a_folder_that_would_not_close_is_closed_by_a_later_try() {
        let (_, mut w, _) = run(fake(done(false), false, "signout"), &|| true);
        // It closes now, so the sign-in opens the folder again.
        (w.fails, w.was_open, w.reply) = ("ready", false, done(false));
        w.did.clear();
        let (_, w, _) = run(w, &HERE);
        assert_eq!(w.did, ["signout", "terminal", "permit", "start", "ready", "back", "withdraw", "stop", "signout"]);
        // And where it does not close again, this try still owes it.
        let (_, mut w, _) = run(fake(done(false), false, "signout"), &|| true);
        (w.was_open, w.reply) = (true, done(true));
        w.did.clear();
        let (_, w, _) = run(w, &|| true);
        assert_eq!(w.did, ["signout", "signout"]);
        assert!(!w.stored[0].open);
    }

    #[test]
    fn what_could_not_be_undone_keeps_its_note() {
        // A session that does not stop: the folder is left as it is.
        let mut w = fake(done(false), false, "stop");
        w.closed = false;
        let (_, mut w, _) = run(w, &HERE);
        assert!(w.stored.is_empty(), "no session was started to stop");
        w = fake(done(false), false, "stop");
        w.stored = vec![Try { user: "u".into(), open: false, started: true, signins: Some(1) }];
        assert_eq!(undo_left(&mut w).len(), 1);
        assert_eq!(w.did, ["withdraw", "stop"]);
        assert!(w.stored[0].started);
    }

    #[test]
    fn done_is_said_only_with_the_note_gone_or_finished() {
        let (a, w, _) = run(fake(done(false), false, "forget"), &HERE);
        assert_eq!(a.unwrap()["answer"], "done");
        assert_eq!(w.stored, [Try { user: "u".into(), open: true, started: false, signins: Some(1) }]);
    }

    #[test]
    fn a_frame_count_that_cannot_be_read_is_no_frame_seen() {
        let (a, w, _) = run(fake(done(true), true, "shown"), &HERE);
        assert_eq!(a.unwrap(), json!({"answer": "failed", "at": "frame"}));
        // And the session, which ran before, is left.
        assert!(!w.did.contains(&"stop"));
    }

    #[test]
    fn a_caller_that_has_gone_takes_no_free_turn() {
        assert!(turn(&Mutex::new(()), Duration::from_secs(1), || true).is_none());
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
            {"user": "b", "real_name": "B", "state": "closing", "last_signin": 5, "unsaved": true, "old_layout": true},
            {"user": "c", "real_name": "C", "state": "inactive", "last_signin": null, "unsaved": false}]});
        let l = listed(&reply, |_| true);
        assert_eq!(l["last"], "b");
        assert_eq!(l["accounts"][1], json!({"user": "b", "name": "B", "state": "closing", "unsaved": true, "old_layout": true}));
        assert_eq!(listed(&json!({"users": []}), |_| true)["last"], Value::Null);
    }

    #[test]
    fn only_one_whose_desktop_can_be_brought_is_active_in_the_list() {
        let reply = json!({"users": [{"user": "a", "state": "active"}, {"user": "b", "state": "active"},
                                     {"user": "c", "state": "inactive"}, {"user": "d", "state": "closing"}]});
        let l = listed(&reply, |user| user == "a");
        let states: Vec<&Value> = l["accounts"].as_array().unwrap().iter().map(|a| &a["state"]).collect();
        assert_eq!(states, ["active", "open", "inactive", "closing"]);
    }

    #[test]
    fn somebody_is_in_whose_folder_is_open() {
        let with = |state: &str| json!({"users": [{"user": "a", "state": "inactive"}, {"user": "b", "state": state}]});
        assert!(is_anybody_in(&with("active")) && is_anybody_in(&with("opening")) && is_anybody_in(&with("unknown")));
        assert!(!is_anybody_in(&with("closing")) && !is_anybody_in(&with("inactive")));
        // No answer is not "nobody".
        assert!(is_anybody_in(&Value::Null) && !is_anybody_in(&json!({"users": []})));
    }

    #[test]
    fn only_one_more_desktop_beside_another_needs_the_room() {
        // a and b are signed in, c is not, and d is being signed out.
        let reply = json!({"users": [{"user": "a", "state": "active"}, {"user": "b", "state": "active"},
                                     {"user": "c", "state": "inactive"}, {"user": "d", "state": "closing"}]});
        let needs = |user: &str, desktops: &[&str]| is_one_more_desktop(&reply, user, |u| Some(desktops.contains(&u)));
        assert!(needs("c", &["a"]) && needs("b", &["a"]));
        // Those who are signed in have no desktop: from afar, or it has ended.
        assert!(!needs("c", &[]) && !needs("b", &[]));
        // Back to their own, whoever else has one.
        assert!(!needs("a", &["a"]) && !needs("a", &["a", "b"]));
        // One that is just ending.
        assert!(!needs("c", &["d"]));
        // No answer who is signed in.
        assert!(is_one_more_desktop(&Value::Null, "c", |_| Some(false)) && !is_one_more_desktop(&Value::Null, "c", |u| Some(u == "c")));
        // A state that cannot be read: another's desktop counts, one's own does not, and
        // nobody is in their own way.
        assert!(is_one_more_desktop(&reply, "c", |u| (u != "a").then_some(false)));
        assert!(is_one_more_desktop(&reply, "a", |u| (u == "b").then_some(true)));
        assert!(!is_one_more_desktop(&reply, "a", |u| (u != "a").then_some(false)));
        // Whose folder's state is unknown is signed in.
        let reply = json!({"users": [{"user": "a", "state": "unknown"}]});
        assert!(is_one_more_desktop(&reply, "c", |u| Some(u == "a")));
        for (state, is) in [("active", true), ("activating", true), ("reloading", true), ("deactivating", true), ("inactive", false), ("failed", false)] {
            assert_eq!(is_desktop(Some(state)), Some(is), "{state}");
        }
        assert!(is_desktop(None).is_none() && is_desktop(Some("")).is_none());
    }

    #[test]
    fn a_sign_in_with_no_room_for_a_desktop_is_refused_before_anything_is_done() {
        let (a, w, steps) = run(fake(done(false), false, "room"), &HERE);
        assert_eq!(a.unwrap(), json!({"answer": "unavailable", "reason": "memory"}));
        assert!(w.did.is_empty() && w.notes.is_empty());
        assert_eq!(steps, ["checking"]);
    }

    #[test]
    fn the_desktop_is_told_to_open_before_it_comes_and_not_to_where_it_does_not_stay() {
        let words = |fails| Fake { has_words: true, ..fake(done(false), false, fails) };
        let begins = ["terminal", "permit", "start", "ready", "opens"];
        let (a, w, _) = run(words(""), &HERE);
        assert_eq!(a.unwrap()["answer"], "done");
        assert_eq!(w.did, [&begins[..], &["front", "frame", "signed in"]].concat());
        // Before the sign-in screen is back, so that nothing open is behind it.
        for (fails, until) in [("front", &["front"][..]), ("frame", &["front", "frame"])] {
            let (_, w, _) = run(words(fails), &HERE);
            assert_eq!(w.did, [&begins[..], until, &["shuts", "back", "withdraw", "stop", "signout"]].concat());
        }
        // Given up before the desktop is told, which then hears nothing, or meanwhile.
        for (first, told) in [(1, &begins[..4]), (2, &begins[..])] {
            let asked = std::cell::Cell::new(0);
            let (a, w, _) = run(words(""), &move || asked.replace(asked.get() + 1) >= first);
            assert!(a.is_none());
            assert_eq!(w.did, [told, &["shuts", "withdraw", "stop", "signout"]].concat());
        }
        // Or while its session is looked for: it does not come forward.
        let left = std::rc::Rc::new(std::cell::Cell::new(false));
        let (a, w, _) = run(Fake { left: Some(left.clone()), ..words("") }, &move || left.get());
        assert!(a.is_none());
        assert_eq!(w.did, [&begins[..], &["shuts", "withdraw", "stop", "signout"]].concat());
    }

    #[test]
    fn the_sign_in_screens_connection_has_the_words_only_where_changes_are_made() {
        use std::io::{BufRead, BufReader};
        let on = Arc::new(Sessions::making_changes(crate::between::tests::Fake::default(), crate::between::tests::AMPLE, Box::leak(Box::default())));
        for (sessions, first, then) in [
            (Arc::new(Sessions::default()), json!({"answer": "ready"}), json!({"answer": "unavailable", "reason": "request"})),
            (on, json!({"answer": "ready", "people": 2, "others": true}), json!({"say": "get_ready", "picked": false})),
        ] {
            let (near, far) = UnixStream::pair().unwrap();
            near.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
            // SAFETY: a system call with two integers; a new descriptor.
            let leader = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, std::process::id(), 0) as i32) };
            let t = std::thread::spawn(move || serve(far, leader, "7", &sessions));
            let mut lines = BufReader::new(&near);
            let mut hears = || {
                let mut line = String::new();
                lines.read_line(&mut line).unwrap();
                serde_json::from_str::<Value>(&line).unwrap()
            };
            assert_eq!(hears(), first);
            (&near).write_all(b"{\"op\":\"people\",\"version\":1,\"shown\":true}\n").unwrap();
            let mut heard = hears();
            heard.as_object_mut().unwrap().remove("change");
            assert_eq!(heard, then);
            if then["say"].is_string() {
                // A password is never asked for on it.
                (&near).write_all(b"{\"op\":\"check\",\"length\":1}\n").unwrap();
                assert_eq!(hears(), json!({"answer": "unavailable", "reason": "request"}));
            }
            t.join().unwrap();
        }
    }

    /// A list that is being told: its screen, the leader of its session, what
    /// the looks give, and the thread that tells.
    struct Told {
        screen: std::io::BufReader<UnixStream>,
        bell: &'static changed::Bell,
        leader: std::process::Child,
        says: Arc<Mutex<&'static str>>,
        looked: Arc<std::sync::atomic::AtomicU32>,
        tid: i32,
        thread: std::thread::JoinHandle<()>,
    }

    impl Told {
        fn new() -> Told {
            let (near, mut far) = UnixStream::pair().unwrap();
            near.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
            let leader = std::process::Command::new("sleep").arg("60").spawn().unwrap();
            // SAFETY: a system call with two integers; a new descriptor.
            let pidfd = unsafe { <OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, leader.id() as libc::pid_t, 0) as i32) };
            let bell: &'static changed::Bell = Box::leak(Box::default());
            let says = Arc::new(Mutex::new("closed"));
            let looked = Arc::new(std::sync::atomic::AtomicU32::new(0));
            let (looks, count, (say_tid, tid)) = (says.clone(), looked.clone(), std::sync::mpsc::channel());
            let thread = std::thread::spawn(move || {
                // SAFETY: no arguments, and it cannot fail.
                say_tid.send(unsafe { libc::gettid() }).unwrap();
                tell_list(&mut far, &pidfd, bell, || {
                    count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Some(json!({"accounts": [{"state": *looks.lock().unwrap()}]}))
                });
            });
            let mut told = Told { screen: std::io::BufReader::new(near), bell, leader, says, looked, tid: tid.recv().unwrap(), thread };
            assert_eq!(told.hears(), "closed");
            told
        }

        fn hears(&mut self) -> String {
            let mut line = String::new();
            std::io::BufRead::read_line(&mut self.screen, &mut line).unwrap();
            serde_json::from_str::<Value>(&line).unwrap()["accounts"][0]["state"].as_str().unwrap().into()
        }

        /// How often the thread went to sleep.
        fn sleeps(&self) -> u64 {
            let status = std::fs::read_to_string(format!("/proc/self/task/{}/status", self.tid)).unwrap();
            status.lines().find_map(|l| l.strip_prefix("voluntary_ctxt_switches:")).unwrap().trim().parse().unwrap()
        }

        /// The thread ends, at once.
        fn over(self) {
            let began = Instant::now();
            self.thread.join().unwrap();
            assert!(began.elapsed() < Duration::from_millis(500), "{:?}", began.elapsed());
            let mut leader = self.leader;
            let _ = leader.kill();
            let _ = leader.wait();
        }
    }

    #[test]
    fn a_list_that_stands_still_wakes_nobody_and_a_change_is_told_at_once() {
        let mut told = Told::new();
        std::thread::sleep(Duration::from_millis(500));
        let before = told.sleeps();
        std::thread::sleep(Duration::from_secs(10));
        assert_eq!(told.sleeps(), before, "woken with nothing to hear");
        *told.says.lock().unwrap() = "active";
        let began = Instant::now();
        told.bell.ring();
        assert_eq!(told.hears(), "active");
        assert!(began.elapsed() < Duration::from_millis(500), "{:?}", began.elapsed());
        told.screen.get_ref().shutdown(std::net::Shutdown::Both).unwrap();
        told.over();
    }

    #[test]
    fn a_list_ends_at_once_with_its_sessions_leader() {
        let mut told = Told::new();
        std::thread::sleep(Duration::from_millis(300));
        told.leader.kill().unwrap();
        told.over();
    }

    #[test]
    fn one_that_leaves_between_two_looks_costs_no_further_one() {
        let told = Told::new();
        // A ring right after the first look: the next is put off a little.
        told.bell.ring();
        std::thread::sleep(Duration::from_millis(50));
        told.screen.get_ref().shutdown(std::net::Shutdown::Both).unwrap();
        let looked = told.looked.clone();
        told.over();
        assert_eq!(looked.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    /// Needs the right to mount, in a namespace of mounts of its own.
    #[test]
    #[ignore = "needs root"]
    fn a_mount_wakes_the_list() {
        let at = std::env::temp_dir().join(format!("rouge-list-mount-{}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        let path = std::ffi::CString::new(at.to_str().unwrap()).unwrap();
        let mut told = Told::new();
        std::thread::sleep(Duration::from_millis(300));
        for (state, is_mounting) in [("active", true), ("closed", false)] {
            *told.says.lock().unwrap() = state;
            let began = Instant::now();
            // SAFETY: strings with their ends, and no data.
            let r = match is_mounting {
                true => unsafe { libc::mount(c"tmpfs".as_ptr(), path.as_ptr(), c"tmpfs".as_ptr(), 0, std::ptr::null()) },
                false => unsafe { libc::umount(path.as_ptr()) },
            };
            assert_eq!(r, 0, "{}", std::io::Error::last_os_error());
            assert_eq!(told.hears(), state);
            assert!(began.elapsed() < Duration::from_millis(500), "{:?}", began.elapsed());
        }
        let _ = std::fs::remove_dir(&at);
        told.screen.get_ref().shutdown(std::net::Shutdown::Both).unwrap();
        told.over();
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
        let t = std::thread::spawn(move || serve(far, leader, "7", &Arc::default()));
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
