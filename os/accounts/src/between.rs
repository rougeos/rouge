//! The words between the account service and the compositors of the people who
//! are signed in (spec 26 section 18.4), on the check's socket: what a
//! compositor may say, one way out to each connection, and whose answers count.
//!
//! - Every line to a compositor goes through its [`Out`], whole, from whatever
//!   thread says it.
//! - A connection that has said `people` may be said words to; [`Sessions`]
//!   knows it by its session.
//! - An answer to a change is heard from the two sessions the change is
//!   between, under its number; any other is dropped.
//!
//! The change between two people who are signed in: the compositor of the one
//! in front says `change`. The other's is told `get_ready`, and once it has
//! drawn, the login service brings it forward; when its first frame is on the
//! screen the one who asked hears `done`. A change that is given up leaves or
//! brings back the one who asked, and locks the other (a `lock` that is owed
//! until `locked`, and said again to a new connection).
//!
//! The limits ([`Limits`]): 12 s for all that comes before the switch, counted
//! from the asking (not from `changing`), of which `drawn` has 2 s; 3 s from
//! the switch to `setting_up` or `shown`, 10 s from each `setting_up`, and
//! `after`, 60 s, for all of them; `late`, 2 s, in which a change that is given
//! up watches for a switch that is still on its way, and as long again for the
//! switch back. A line from a compositor may have 256 bytes.
//!
//! Changes are made only where the image switches them on; else `change` is
//! answered `unavailable`. Not yet: a change to the greeter or to one who is
//! not signed in, a sleep, and a sign-out that comes in between.

use crate::check::ended;
use crate::greet;
use crate::own;
use crate::turns::hung_up;
use crate::util;
use serde_json::json;
use std::io::{self, Write};
use std::net::Shutdown;
use std::os::fd::{AsRawFd, BorrowedFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The longest a line waits for its connection to take it.
const WRITE: Duration = Duration::from_secs(1);

/// What a compositor says of a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
    Drawn,
    WillOpen,
    Locked,
    SettingUp,
    Shown,
    No,
}

impl Word {
    pub fn of(op: &str) -> Option<Word> {
        Some(match op {
            "drawn" => Word::Drawn,
            "will_open" => Word::WillOpen,
            "locked" => Word::Locked,
            "setting_up" => Word::SettingUp,
            "shown" => Word::Shown,
            "no" => Word::No,
            _ => return None,
        })
    }
}

/// The way out of one connection.
pub struct Out {
    stream: Mutex<UnixStream>,
    watched: UnixStream,
    leader: OwnedFd,
}

impl Out {
    /// `leader`: the pidfd of the leader of the connection's session.
    pub fn new(stream: &UnixStream, leader: RawFd) -> io::Result<Out> {
        let stream = stream.try_clone()?;
        stream.set_write_timeout(Some(WRITE))?;
        // SAFETY: the caller's descriptor, open for as long as this call.
        let leader = unsafe { BorrowedFd::borrow_raw(leader) }.try_clone_to_owned()?;
        let watched = stream.try_clone()?;
        Ok(Out { stream: Mutex::new(stream), watched, leader })
    }

    /// The other end has closed, or the leader has ended. Waits for no writer.
    fn gone(&self) -> bool {
        ended(self.leader.as_raw_fd()) || hung_up(self.watched.as_raw_fd())
    }

    /// `line` and its end, whole. Nothing once the leader has ended. A line that
    /// is not taken ends the connection, so that nothing follows a part of one.
    /// False: it was not said.
    pub fn say(&self, line: &str) -> bool {
        let mut stream = self.stream.lock().unwrap_or_else(|e| e.into_inner());
        if ended(self.leader.as_raw_fd()) {
            return false;
        }
        let said = stream.write_all(format!("{line}\n").as_bytes()).is_ok();
        if !said {
            let _ = stream.shutdown(Shutdown::Both);
        }
        said
    }
}

/// The answers to a change that wait to be taken, in the order they came. A
/// word that waits already is not taken twice, so a compositor that says one
/// again and again fills nothing: at most one of each word from each session.
#[derive(Default)]
pub struct Answers {
    waiting: Mutex<VecDeque<(String, Word)>>,
    came: Condvar,
}

impl Answers {
    fn waiting(&self) -> MutexGuard<'_, VecDeque<(String, Word)>> {
        self.waiting.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn put(&self, session: &str, word: Word) {
        let mut waiting = self.waiting();
        if !waiting.iter().any(|(s, w)| s == session && *w == word) {
            waiting.push_back((session.into(), word));
            self.came.notify_all();
        }
    }

    /// What `session` has said and nobody has taken.
    fn forget(&self, session: &str) {
        self.waiting().retain(|(s, _)| s != session);
    }

    /// The next word of `session`; those of others are passed over.
    fn from(&self, session: &str, end: Instant) -> Option<Word> {
        loop {
            let (id, word) = self.next(end)?;
            if id == session {
                return Some(word);
            }
        }
    }

    /// The next answer: its session and word. None once `end` has passed.
    pub fn next(&self, end: Instant) -> Option<(String, Word)> {
        let mut waiting = self.waiting();
        loop {
            if let Some(answer) = waiting.pop_front() {
                return Some(answer);
            }
            let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
            waiting = self.came.wait_timeout(waiting, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

/// What a change asks of the system. Nothing here may take past `end`.
pub trait Screens: Send + Sync {
    /// The login session that is in front.
    fn front(&self, end: Instant) -> Option<String>;
    /// Ask for a session to be brought forward. The switch may come later, and
    /// where that session is in front nothing is asked of anybody.
    fn activate(&self, session: &str, end: Instant) -> bool;
    /// The account is being signed out.
    fn closing(&self, user: &str) -> bool;
}

/// The login service's seat.
pub struct Seat;

fn loginctl(args: &[&str], end: Instant) -> Option<String> {
    let left = end.saturating_duration_since(Instant::now()).min(Duration::from_secs(5));
    if left.is_zero() {
        return None;
    }
    let o = util::run("loginctl", args, &[], left).ok()?;
    (o.code == 0).then(|| o.stdout.trim().to_string())
}

impl Screens for Seat {
    fn front(&self, end: Instant) -> Option<String> {
        loginctl(&["show-seat", "seat0", "-p", "ActiveSession", "--value"], end).filter(|s| !s.is_empty())
    }

    fn activate(&self, session: &str, end: Instant) -> bool {
        loginctl(&["activate", session], end).is_some()
    }

    fn closing(&self, user: &str) -> bool {
        own::state(user) == "closing"
    }
}

/// How long each step of a change may take.
#[derive(Clone, Copy)]
pub struct Limits {
    /// All that comes before the switch, from the `change` on.
    before: Duration,
    /// `get_ready` to `drawn`.
    drawn: Duration,
    /// Brought forward to `setting_up` or `shown`.
    brought: Duration,
    /// One `setting_up` to the next word.
    step: Duration,
    /// Brought forward to `shown`, all of it.
    after: Duration,
    /// Asking who is in front before the change has its place; one that was not
    /// is refused only when this is over, so that asking again and again costs
    /// little.
    asking: Duration,
    /// How long a switch that was asked for is watched for after a change is
    /// given up; and how much longer the switch back is.
    late: Duration,
}

/// The compositor that asked waits 15 s for the switch.
const LIMITS: Limits = Limits {
    before: Duration::from_secs(12),
    drawn: Duration::from_secs(2),
    brought: Duration::from_secs(3),
    step: Duration::from_secs(10),
    after: Duration::from_secs(60),
    late: Duration::from_secs(2),
    asking: Duration::from_secs(1),
};

struct Changes {
    screens: Box<dyn Screens>,
    limits: Limits,
    /// One turn with the sign-ins, which change the screen too.
    turn: &'static Mutex<()>,
}

/// A connection that has said `people`.
#[derive(Clone)]
pub struct Spoke {
    pub session: String,
    /// The account whose session it is.
    pub name: String,
    /// The version of the line that this connection and the service both know:
    /// a word of a later one is never said to it.
    pub version: u64,
    pub out: Arc<Out>,
}

/// The change under way: its number, the sessions it is between, and where
/// their answers go.
struct Running {
    change: u64,
    sessions: [String; 2],
    heard: Arc<Answers>,
}

/// A `lock` that `session` has not answered; `leader` says when it has ended.
struct Owed {
    session: String,
    change: u64,
    leader: Option<OwnedFd>,
}

impl State {
    /// A session that has ended owes nothing.
    fn forget_ended(&mut self) {
        self.owed.retain(|o| !o.leader.as_ref().is_some_and(|l| ended(l.as_raw_fd())));
    }
}

#[derive(Default)]
struct State {
    spoke: Vec<Spoke>,
    /// The sessions that were told `lock` and have not said `locked`.
    owed: Vec<Owed>,
    /// The sessions whose `change` is being looked at or made: one each.
    pending: Vec<String>,
    running: Option<Running>,
    /// The highest number given to a change.
    last: u64,
}

/// The sessions whose compositors can be said words to. Its lock is never held
/// while a line is written.
#[derive(Default)]
pub struct Sessions {
    state: Mutex<State>,
    /// None: the image makes no changes between people.
    changes: Option<Changes>,
}

/// A session's one `change`, until this is dropped.
struct Pending<'a>(&'a Sessions, String);

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        self.0.state().pending.retain(|s| *s != self.1);
    }
}

/// The one change's place, until this is dropped.
struct Making<'a>(&'a Sessions);

impl Drop for Making<'_> {
    fn drop(&mut self) {
        self.0.end();
    }
}

fn lock_line(change: u64) -> String {
    json!({"say": "lock", "change": change}).to_string()
}

/// The microseconds since the computer's start.
fn since_start() -> u64 {
    // SAFETY: a zeroed timespec for the kernel to fill.
    let mut t: libc::timespec = unsafe { std::mem::zeroed() };
    // SAFETY: the clock and the place for its answer.
    unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32).as_micros() as u64
}

impl Sessions {
    /// Where changes between people are made.
    pub fn making_changes(screens: impl Screens + 'static, limits: Limits, turn: &'static Mutex<()>) -> Sessions {
        Sessions { state: Default::default(), changes: Some(Changes { screens: Box::new(screens), limits, turn }) }
    }

    /// The image's own switch: `ROUGE_BETWEEN_PEOPLE=on` in the service's unit.
    pub fn of_the_image() -> Sessions {
        match std::env::var("ROUGE_BETWEEN_PEOPLE").is_ok_and(|v| v == "on") {
            true => Sessions::making_changes(Seat, LIMITS, &greet::ONE_TRY),
            false => Sessions::default(),
        }
    }

    pub fn makes_changes(&self) -> bool {
        self.changes.is_some()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The connection `out` of `session`, the account `name`'s, has said
    /// `people`; it takes the place of an earlier one, and hears what it owes.
    /// Not one whose other end is gone, whose lines are read only now.
    pub fn spoke(&self, session: &str, name: &str, version: u64, out: &Arc<Out>) {
        let owed = {
            let mut state = self.state();
            if out.gone() {
                return;
            }
            state.spoke.retain(|s| s.session != session);
            state.spoke.push(Spoke { session: session.into(), name: name.into(), version, out: out.clone() });
            state.forget_ended();
            state.owed.iter().find(|o| o.session == session).map(|o| o.change)
        };
        if let Some(change) = owed {
            out.say(&lock_line(change));
        }
    }

    /// `session`'s connection, once it has said `people`: only if it is `out`.
    pub fn own(&self, session: &str, out: &Arc<Out>) -> Option<Spoke> {
        self.state().spoke.iter().find(|s| s.session == session && Arc::ptr_eq(&s.out, out)).cloned()
    }

    #[cfg(test)]
    pub fn connected(&self, session: &str) -> Option<Spoke> {
        self.state().spoke.iter().find(|s| s.session == session).cloned()
    }

    /// The connection of the account `name` that is still there.
    fn of_name(&self, name: &str) -> Option<Spoke> {
        self.state().spoke.iter().find(|s| s.name == name && !s.out.gone()).cloned()
    }

    /// The connection `out` is over.
    pub fn gone(&self, out: &Arc<Out>) {
        self.state().spoke.retain(|s| !Arc::ptr_eq(&s.out, out));
    }

    /// An answer from `session` for the change `change`.
    pub fn heard(&self, session: &str, change: u64, word: Word) {
        let mut state = self.state();
        if word == Word::Locked {
            state.owed.retain(|o| (o.session.as_str(), o.change) != (session, change));
        }
        if let Some(r) = &state.running {
            if r.change == change && r.sessions.iter().any(|s| s == session) {
                r.heard.put(session, word);
            }
        }
    }

    /// A word to `session`'s compositor. False: it has said no `people`, or the
    /// word was not said.
    pub fn say(&self, session: &str, line: &str) -> bool {
        let out = self.state().spoke.iter().find(|s| s.session == session).map(|s| s.out.clone());
        out.is_some_and(|o| o.say(line))
    }

    /// `to`'s session is to be locked: said now, and again to each new
    /// connection of its until it says `locked`.
    fn lock(&self, to: &Spoke, change: u64) {
        {
            let mut state = self.state();
            state.forget_ended();
            state.owed.retain(|o| o.session != to.session);
            let leader = to.out.leader.try_clone().ok();
            state.owed.push(Owed { session: to.session.clone(), change, leader });
        }
        self.say(&to.session, &lock_line(change));
    }

    /// A change between these two sessions begins: its number, and where their
    /// answers go. None while another runs.
    pub fn begin(&self, sessions: [&str; 2]) -> Option<(u64, Arc<Answers>)> {
        let mut state = self.state();
        if state.running.is_some() {
            return None;
        }
        state.last = since_start().max(state.last + 1);
        let (change, heard) = (state.last, Arc::new(Answers::default()));
        state.running = Some(Running { change, sessions: sessions.map(String::from), heard: heard.clone() });
        Some((change, heard))
    }

    fn end(&self) {
        self.state().running = None;
    }

    /// The compositor of `from` asks for `user`. Nothing is waited for here,
    /// on the connection's own thread: what it hears beyond a plain refusal
    /// comes from the change's.
    pub fn change(self: &Arc<Self>, from: Spoke, user: Option<&str>) {
        let refused = |reason: &str| {
            from.out.say(&unavailable(reason));
        };
        // The greeter, and one who is not signed in: not made yet.
        let (Some(changes), Some(user)) = (&self.changes, user) else { return refused("error") };
        if user == from.name || !util::valid_name(user) {
            return refused("account");
        }
        let asked = Instant::now();
        let limits = changes.limits;
        {
            let mut state = self.state();
            if state.pending.contains(&from.session) {
                drop(state);
                from.out.say(BUSY);
                return;
            }
            state.pending.push(from.session.clone());
        }
        let (sessions, asker, session, user) = (self.clone(), from.out.clone(), from.session.clone(), user.to_string());
        let started = std::thread::Builder::new().name("change".into()).spawn(move || {
            let pending = Pending(&sessions, from.session.clone());
            let answer = sessions.run(&from, &user, asked, limits);
            // Over before the word: a new press is not "busy".
            drop(pending);
            if let Some(answer) = answer {
                from.out.say(&answer);
            }
        });
        if started.is_err() {
            self.state().pending.retain(|s| *s != session);
            asker.say(&unavailable("error"));
        }
    }

    /// A change, from the question who is in front on: what the one who asked
    /// hears of its end, if anything.
    fn run(&self, from: &Spoke, user: &str, asked: Instant, limits: Limits) -> Option<String> {
        let Some(Changes { screens, turn, .. }) = &self.changes else { return None };
        let end = asked + limits.before;
        // Only the one in front may ask, and no other takes the one place.
        if screens.front(end.min(asked + limits.asking)).as_deref() != Some(&from.session) {
            std::thread::sleep((asked + limits.asking).saturating_duration_since(Instant::now()));
            return Some(unavailable("error"));
        }
        let Some((change, heard)) = self.begin([&from.session, ""]) else { return Some(BUSY.into()) };
        let _making = Making(self);
        let Some(_turn) = greet::turn(turn, Duration::ZERO, || false) else { return Some(BUSY.into()) };
        if screens.closing(user) {
            return Some(unavailable("closing"));
        }
        if self.of_name(user).is_none() {
            return Some(unavailable("error"));
        }
        // One who has gone hears nothing, and nobody is told to get ready.
        if !from.out.say(&json!({"step": "changing", "change": change}).to_string()) {
            return None;
        }
        let back = |reason: &str| Some(json!({"answer": "back", "change": change, "reason": reason}).to_string());
        // As it is now: it may have come again meanwhile.
        let Some(to) = self.of_name(user) else { return back("error") };
        if let Some(r) = self.state().running.as_mut() {
            r.sessions[1] = to.session.clone();
        }
        let mut switched = false;
        match self.made(from, &to, change, &heard, end, &mut switched) {
            Ok(()) => Some(json!({"answer": "done", "change": change}).to_string()),
            Err(reason) => {
                // First, so that what `get_ready` gave does not stand while the
                // one who asked comes back.
                self.lock(&to, change);
                if switched {
                    self.bring_back(&from.session, &to);
                }
                rouge_peer::log!("between people: a change was given up: {reason}");
                back(reason)
            }
        }
    }

    /// `to` was asked for and is not to stay: `from` is brought forward, also
    /// where the switch to `to` is still on its way, and waited for. Somebody
    /// else who has come forward meanwhile is left there.
    fn bring_back(&self, from: &str, to: &Spoke) {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return };
        let end = Instant::now() + limits.late;
        // Room for the questions themselves, and for the switch back.
        let asking = end + limits.late;
        let mut asked = false;
        loop {
            match screens.front(asking) {
                Some(f) if f == from => {
                    if asked {
                        return;
                    }
                }
                Some(f) if f != to.session => return,
                // `to`, or nobody where `to` has ended.
                f => {
                    if !asked && (f.is_some() || ended(to.out.leader.as_raw_fd())) {
                        asked = screens.activate(from, asking);
                    }
                }
            }
            let until = if asked { asking } else { end };
            if Instant::now() >= until {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// The steps of a change. Err: why it is given up. `switched`: the other was
    /// asked to be brought forward, whatever came of it.
    fn made(&self, from: &Spoke, to: &Spoke, change: u64, heard: &Answers, end: Instant, switched: &mut bool) -> Result<(), &'static str> {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return Err("error") };
        // What `get_ready` gives takes the place of an owed lock.
        self.state().owed.retain(|o| o.session != to.session);
        if !to.out.say(&json!({"say": "get_ready", "change": change, "picked": true}).to_string()) {
            return Err("error");
        }
        let drawn = end.min(Instant::now() + limits.drawn);
        loop {
            match heard.from(&to.session, drawn) {
                Some(Word::Drawn) => break,
                Some(Word::No) => return Err("error"),
                Some(_) => {}
                None => return Err("silent"),
            }
        }
        // Still in front, and then, with no question left to wait for, still
        // there: else nobody is brought forward.
        if screens.front(end).as_deref() != Some(&from.session) || from.out.gone() {
            return Err("error");
        }
        if Instant::now() >= end {
            return Err("silent");
        }
        // What it said before it was asked for counts for nothing.
        heard.forget(&to.session);
        *switched = true;
        if !screens.activate(&to.session, end) {
            return Err("error");
        }
        let all = Instant::now() + limits.after;
        let mut next = Instant::now() + limits.brought;
        loop {
            match heard.from(&to.session, next.min(all)) {
                // Not with somebody else in front. A question with no answer names
                // nobody, and sends no one back who is on the screen.
                Some(Word::Shown) => {
                    let front = screens.front(Instant::now() + limits.asking);
                    return if front.is_none_or(|f| f == to.session) { Ok(()) } else { Err("error") };
                }
                Some(Word::SettingUp) => next = Instant::now() + limits.step,
                Some(Word::No) => return Err("error"),
                Some(_) => {}
                None => return Err("silent"),
            }
        }
    }
}

const BUSY: &str = r#"{"answer":"busy"}"#;

fn unavailable(reason: &str) -> String {
    json!({"answer": "unavailable", "reason": reason}).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_counts_from_the_changes_own_two_sessions_under_its_number() {
        let sessions = Sessions::default();
        // Before any change, and with another's number: nothing to hear it.
        sessions.heard("1", 7, Word::Drawn);
        let (n, answers) = sessions.begin(["1", "2"]).unwrap();
        assert!(sessions.begin(["1", "2"]).is_none(), "one at a time");
        sessions.heard("3", n, Word::Drawn);
        sessions.heard("1", n - 1, Word::Locked);
        sessions.heard("1", n + 1, Word::Locked);
        sessions.heard("2", n, Word::Drawn);
        sessions.heard("1", n, Word::Locked);
        let now = Instant::now();
        assert_eq!(std::iter::from_fn(|| answers.next(now)).collect::<Vec<_>>(), [("2".into(), Word::Drawn), ("1".into(), Word::Locked)]);
    }

    #[test]
    fn a_word_said_again_and_again_fills_nothing_and_keeps_no_other_out() {
        let sessions = Sessions::default();
        let (n, answers) = sessions.begin(["1", "2"]).unwrap();
        for _ in 0..10_000 {
            sessions.heard("1", n, Word::SettingUp);
        }
        sessions.heard("2", n, Word::Drawn);
        assert_eq!(answers.waiting().len(), 2);
        let now = Instant::now();
        assert_eq!(answers.next(now), Some(("1".into(), Word::SettingUp)));
        assert_eq!(answers.next(now), Some(("2".into(), Word::Drawn)));
        assert_eq!(answers.next(now), None);
        // Taken, it counts again: each new try of a screen says it.
        sessions.heard("1", n, Word::SettingUp);
        assert_eq!(answers.next(now), Some(("1".into(), Word::SettingUp)));
    }

    // --- the change ------------------------------------------------------------

    use serde_json::Value;
    use std::io::{BufRead, BufReader};

    /// A seat like the login service's: who is in front, and who was asked for.
    /// A switch comes `late`, asking for the one in front does nothing, the
    /// first `refuses` askings for 1 fail, and each question takes `slow`.
    #[derive(Clone, Default)]
    struct Fake {
        seat: Arc<Mutex<(String, Vec<String>)>>,
        late: Duration,
        slow: Duration,
        refuses: usize,
    }

    impl Fake {
        fn now(&self) -> String {
            self.seat.lock().unwrap().0.clone()
        }
        fn asked(&self) -> Vec<String> {
            self.seat.lock().unwrap().1.clone()
        }
        fn set(&self, session: &str) {
            self.seat.lock().unwrap().0 = session.into();
        }
        fn waits_for(&self, session: &str) {
            let end = Instant::now() + HEARD;
            while !self.asked().iter().any(|s| s == session) {
                assert!(Instant::now() < end, "never asked for {session}");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    impl Screens for Fake {
        fn front(&self, _: Instant) -> Option<String> {
            std::thread::sleep(self.slow);
            Some(self.now()).filter(|s| !s.is_empty())
        }
        fn activate(&self, session: &str, _: Instant) -> bool {
            let mut f = self.seat.lock().unwrap();
            f.1.push(session.into());
            if session == "1" && f.1.iter().filter(|s| *s == "1").count() <= self.refuses {
                return false;
            }
            if f.0 != session {
                if self.late.is_zero() {
                    f.0 = session.into();
                } else {
                    let (me, to) = (self.clone(), session.to_string());
                    std::thread::spawn(move || {
                        std::thread::sleep(me.late);
                        me.set(&to);
                    });
                }
            }
            true
        }
        fn closing(&self, user: &str) -> bool {
            user == "gone"
        }
    }

    /// Longer than a busy machine needs, and than a test waits for a line
    /// (`HEARD`): the test of a limit makes that one short.
    const AMPLE: Limits = Limits {
        before: Duration::from_secs(60),
        drawn: Duration::from_secs(60),
        brought: Duration::from_secs(60),
        step: Duration::from_secs(60),
        after: Duration::from_secs(120),
        late: Duration::from_secs(3),
        asking: Duration::from_millis(200),
    };
    const HEARD: Duration = Duration::from_secs(20);
    const SHORT: Duration = Duration::from_millis(300);

    fn pidfd(pid: u32) -> RawFd {
        // SAFETY: a system call with two integers; a new descriptor, left open.
        unsafe { libc::syscall(libc::SYS_pidfd_open, pid as libc::pid_t, 0) as RawFd }
    }

    /// One compositor's end of its connection.
    struct Screen {
        spoke: Spoke,
        lines: BufReader<UnixStream>,
    }

    impl Screen {
        fn new(sessions: &Sessions, session: &str, name: &str) -> Screen {
            // This process stands for the leader.
            Screen::led(sessions, session, name, std::process::id())
        }

        /// `new`, with the process `leader` as its session's.
        fn led(sessions: &Sessions, session: &str, name: &str, leader: u32) -> Screen {
            let (near, far) = UnixStream::pair().unwrap();
            near.set_read_timeout(Some(HEARD)).unwrap();
            let out = Arc::new(Out::new(&far, pidfd(leader)).unwrap());
            sessions.spoke(session, name, 1, &out);
            Screen { spoke: sessions.own(session, &out).unwrap(), lines: BufReader::new(near) }
        }

        /// Nothing was said to it: a line said now is the next one it reads.
        fn heard_nothing(&mut self) {
            assert!(self.spoke.out.say("{}"));
            assert_eq!(self.hears(), json!({}));
        }

        fn hears(&mut self) -> Value {
            let mut line = String::new();
            self.lines.read_line(&mut line).unwrap();
            serde_json::from_str(&line).unwrap()
        }
    }

    /// Mei in front, on the session 1; Tom behind, on 2.
    fn two() -> (Arc<Sessions>, Fake, Screen, Screen) {
        two_on(Fake::default(), AMPLE)
    }

    fn two_on(seat: Fake, limits: Limits) -> (Arc<Sessions>, Fake, Screen, Screen) {
        seat.set("1");
        // A turn of its own: other tests sign in meanwhile.
        let turn = Box::leak(Box::default());
        let sessions = Arc::new(Sessions::making_changes(seat.clone(), limits, turn));
        let (mei, tom) = (Screen::new(&sessions, "1", "mei"), Screen::new(&sessions, "2", "tom"));
        (sessions, seat, mei, tom)
    }

    /// Mei asks for Tom: the number, once both have heard their first word.
    fn asks(sessions: &Arc<Sessions>, mei: &mut Screen, tom: &mut Screen) -> u64 {
        sessions.change(mei.spoke.clone(), Some("tom"));
        let n = mei.hears()["change"].as_u64().unwrap();
        assert_eq!(tom.hears(), json!({"say": "get_ready", "change": n, "picked": true}));
        n
    }

    #[test]
    fn the_other_is_brought_forward_once_drawn_and_screens_may_take_their_time() {
        let step = Duration::from_secs(2);
        let (sessions, seat, mut mei, mut tom) = two_on(Fake::default(), Limits { brought: step, step, ..AMPLE });
        let n = asks(&sessions, &mut mei, &mut tom);
        assert!(seat.asked().is_empty(), "nothing before drawn");
        // A second pick meanwhile.
        sessions.change(mei.spoke.clone(), Some("tom"));
        assert_eq!(mei.hears(), json!({"answer": "busy"}));
        sessions.heard("2", n, Word::Drawn);
        // Longer in all than any one step: each word of it is in time.
        for _ in 0..4 {
            std::thread::sleep(step * 3 / 10);
            sessions.heard("2", n, Word::SettingUp);
        }
        sessions.heard("2", n, Word::Shown);
        assert_eq!(mei.hears(), json!({"answer": "done", "change": n}));
        assert_eq!(seat.asked(), ["2"]);
    }

    #[test]
    fn one_that_does_not_draw_is_not_brought_forward_and_is_locked() {
        let (sessions, seat, mut mei, mut tom) = two_on(Fake::default(), Limits { drawn: SHORT, ..AMPLE });
        let n = asks(&sessions, &mut mei, &mut tom);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert!(seat.asked().is_empty());
        assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
        // A connection made anew hears it again, until it says `locked`.
        let mut again = Screen::new(&sessions, "2", "tom");
        assert_eq!(again.hears(), json!({"say": "lock", "change": n}));
        sessions.heard("2", n, Word::Locked);
        assert!(sessions.state().owed.is_empty());
    }

    #[test]
    fn one_that_shows_no_frame_once_forward_gives_way_to_the_one_who_asked() {
        // It says nothing at all, or that it sets up a screen, and then no more.
        for (limits, sets_up) in [(Limits { brought: SHORT, ..AMPLE }, false), (Limits { step: SHORT, ..AMPLE }, true)] {
            let (sessions, seat, mut mei, mut tom) = two_on(Fake::default(), limits);
            let n = asks(&sessions, &mut mei, &mut tom);
            sessions.heard("2", n, Word::Drawn);
            seat.waits_for("2");
            if sets_up {
                sessions.heard("2", n, Word::SettingUp);
            }
            assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
            assert_eq!(seat.asked(), ["2", "1"]);
            assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
        }
    }

    #[test]
    fn nobody_is_brought_forward_for_one_who_has_gone_or_is_no_longer_in_front() {
        for gone in [true, false] {
            let (sessions, seat, mut mei, mut tom) = two();
            let n = asks(&sessions, &mut mei, &mut tom);
            if gone {
                mei.lines.get_ref().shutdown(Shutdown::Both).unwrap();
            } else {
                seat.set("9");
            }
            sessions.heard("2", n, Word::Drawn);
            assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
            assert!(seat.asked().is_empty());
        }
    }

    #[test]
    fn a_change_is_refused_with_its_reason_and_nobody_is_told_to_get_ready() {
        let (sessions, seat, mut mei, mut tom) = two();
        for (user, reason) in [(Some("mei"), "account"), (Some("../x"), "account"), (Some("gone"), "closing"),
                               (Some("sam"), "error"), (None, "error")] {
            sessions.change(mei.spoke.clone(), user);
            assert_eq!(mei.hears(), json!({"answer": "unavailable", "reason": reason}), "{user:?}");
        }
        tom.heard_nothing();
        // Not from one that is behind, and not at once.
        let asked = Instant::now();
        sessions.change(tom.spoke.clone(), Some("mei"));
        assert_eq!(tom.hears(), json!({"answer": "unavailable", "reason": "error"}));
        assert!(asked.elapsed() >= AMPLE.asking);
        mei.heard_nothing();
        assert!(sessions.state().running.is_none() && seat.asked().is_empty());
        // Where the image makes no change.
        Arc::new(Sessions::default()).change(mei.spoke.clone(), Some("tom"));
        assert_eq!(mei.hears(), json!({"answer": "unavailable", "reason": "error"}));
    }

    #[test]
    fn a_switch_still_on_its_way_when_a_change_is_given_up_is_undone() {
        // The one back comes when the watch for the first is over.
        let late = AMPLE.late * 7 / 10;
        let (sessions, seat, mut mei, mut tom) = two_on(Fake { late, ..Fake::default() }, AMPLE);
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        sessions.heard("2", n, Word::No);
        // Locked at once, before the one who asked comes back.
        assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
        assert_eq!(seat.asked(), ["2"]);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
        // Said only once they are in front.
        assert_eq!(seat.now(), "1");
        assert_eq!(seat.asked(), ["2", "1"]);
    }

    #[test]
    fn a_refused_coming_back_is_asked_again() {
        let limits = Limits { brought: SHORT, ..AMPLE };
        let (sessions, seat, mut mei, mut tom) = two_on(Fake { refuses: 2, ..Fake::default() }, limits);
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert_eq!(seat.now(), "1");
        assert_eq!(seat.asked(), ["2", "1", "1", "1"]);
    }

    #[test]
    fn one_who_asked_comes_back_where_the_other_has_ended_and_nobody_is_in_front() {
        let limits = Limits { brought: Duration::from_secs(2), ..AMPLE };
        let (sessions, seat, mut mei, _) = two_on(Fake::default(), limits);
        let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let mut tom = Screen::led(&sessions, "2", "tom", child.id());
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        child.kill().unwrap();
        child.wait().unwrap();
        seat.set("");
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert_eq!(seat.now(), "1");
    }

    #[test]
    fn where_nobody_is_in_front_and_the_other_has_not_ended_nothing_is_asked_for() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        // A terminal with no session on it.
        seat.set("");
        sessions.heard("2", n, Word::No);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
        assert_eq!((seat.now().as_str(), seat.asked()), ("", vec!["2".to_string()]));
    }

    #[test]
    fn one_that_is_shown_stays_where_the_question_who_is_in_front_has_no_answer() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        seat.set("");
        sessions.heard("2", n, Word::Shown);
        assert_eq!(mei.hears(), json!({"answer": "done", "change": n}));
        tom.heard_nothing();
    }

    #[test]
    fn a_third_one_in_front_is_left_there_and_the_others_frame_is_no_done() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        seat.set("9");
        sessions.heard("2", n, Word::Shown);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
        assert_eq!((seat.now().as_str(), seat.asked()), ("9", vec!["2".to_string()]));
    }

    #[test]
    fn a_frame_said_before_the_other_was_asked_for_counts_for_nothing() {
        let slow = Duration::from_millis(500);
        let (sessions, _, mut mei, mut tom) = two_on(Fake { slow, ..Fake::default() }, Limits { brought: SHORT, ..AMPLE });
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        sessions.heard("2", n, Word::Shown);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
    }

    #[test]
    fn setting_up_again_and_again_ends_with_the_time_after_the_switch() {
        let limits = Limits { after: Duration::from_secs(1), ..AMPLE };
        let (sessions, seat, mut mei, mut tom) = two_on(Fake::default(), limits);
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        let began = Instant::now();
        for _ in 0..12 {
            sessions.heard("2", n, Word::SettingUp);
            std::thread::sleep(Duration::from_millis(150));
        }
        sessions.heard("2", n, Word::Shown);
        assert!(began.elapsed() > limits.after);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
    }

    #[test]
    fn a_change_is_busy_while_a_sign_in_has_the_turn() {
        let seat = Fake::default();
        seat.set("1");
        let turn: &'static Mutex<()> = Box::leak(Box::default());
        let sessions = Arc::new(Sessions::making_changes(seat.clone(), AMPLE, turn));
        let (mut mei, mut tom) = (Screen::new(&sessions, "1", "mei"), Screen::new(&sessions, "2", "tom"));
        let signing_in = turn.lock().unwrap();
        sessions.change(mei.spoke.clone(), Some("tom"));
        assert_eq!(mei.hears(), json!({"answer": "busy"}));
        tom.heard_nothing();
        drop(signing_in);
        asks(&sessions, &mut mei, &mut tom);
    }

    #[test]
    fn the_change_goes_on_without_the_one_who_asked_and_a_new_connection_hears_nothing_of_it() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        mei.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        let mut again = Screen::new(&sessions, "1", "mei");
        sessions.heard("2", n, Word::Shown);
        let end = Instant::now() + HEARD;
        while !sessions.state().pending.is_empty() {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(seat.now(), "2");
        again.heard_nothing();
        tom.heard_nothing();
    }

    #[test]
    fn nothing_is_begun_for_one_who_cannot_be_told_that_it_is() {
        let (sessions, _, mei, mut tom) = two();
        sessions.lock(&tom.spoke, 5);
        assert_eq!(tom.hears(), json!({"say": "lock", "change": 5}));
        mei.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        sessions.change(mei.spoke.clone(), Some("tom"));
        let end = Instant::now() + HEARD;
        while !sessions.state().pending.is_empty() {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(10));
        }
        tom.heard_nothing();
        assert_eq!(sessions.state().owed.len(), 1);
        assert!(sessions.state().running.is_none());
    }

    #[test]
    fn a_connection_that_is_gone_takes_no_place_of_the_one_that_came_after() {
        let (sessions, _, old, _) = two();
        old.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        let new = Screen::new(&sessions, "1", "mei");
        // Its `people` is read only now.
        sessions.spoke("1", "mei", 1, &old.spoke.out);
        assert!(sessions.own("1", &new.spoke.out).is_some());
        assert!(sessions.own("1", &old.spoke.out).is_none(), "nothing is begun for its change");
    }

    #[test]
    fn the_switch_has_one_limit_from_the_asking_on() {
        // Each question who is in front takes most of it: with `drawn` said at
        // once the second is over too late, and without it nothing is left.
        let (slow, before) = (Duration::from_millis(1500), Duration::from_secs(2));
        for draws in [true, false] {
            let limits = Limits { before, asking: AMPLE.before, ..AMPLE };
            let (sessions, seat, mut mei, mut tom) = two_on(Fake { slow, ..Fake::default() }, limits);
            let n = asks(&sessions, &mut mei, &mut tom);
            if draws {
                sessions.heard("2", n, Word::Drawn);
            }
            assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
            assert!(seat.asked().is_empty());
        }
    }

    #[test]
    fn one_behind_that_asks_takes_the_place_of_nobody_and_has_one_question_at_a_time() {
        let limits = Limits { asking: Duration::from_secs(5), ..AMPLE };
        let (sessions, _, mut mei, mut tom) = two_on(Fake { slow: Duration::from_secs(1), ..Fake::default() }, limits);
        sessions.change(tom.spoke.clone(), Some("mei"));
        sessions.change(tom.spoke.clone(), Some("mei"));
        assert_eq!(tom.hears(), json!({"answer": "busy"}));
        std::thread::sleep(SHORT);
        // While that one is still looked at.
        asks(&sessions, &mut mei, &mut tom);
    }

    #[test]
    fn the_other_is_who_has_a_connection_when_it_is_told() {
        // A session of before has ended, and its thread has not seen it.
        let (sessions, _, mut mei, tom) = two();
        tom.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        let mut now = Screen::new(&sessions, "3", "tom");
        asks(&sessions, &mut mei, &mut now);
        // It connects anew while it is asked who is in front.
        let (sessions, _, mut mei, tom) = two_on(Fake { slow: Duration::from_secs(2), ..Fake::default() }, AMPLE);
        sessions.change(mei.spoke.clone(), Some("tom"));
        std::thread::sleep(SHORT);
        tom.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        let mut now = Screen::new(&sessions, "2", "tom");
        assert_eq!(mei.hears()["step"], "changing");
        assert_eq!(now.hears()["say"], "get_ready");
    }

    #[test]
    fn a_change_is_asked_for_on_the_checks_connection_which_says_that_it_can_be() {
        let (sessions, _, _mei, mut tom) = two();
        let (near, far) = UnixStream::pair().unwrap();
        near.set_read_timeout(Some(HEARD)).unwrap();
        let theirs = sessions.clone();
        let t = std::thread::spawn(move || {
            let mut block = crate::check::Block::new().unwrap();
            crate::check::serve(far, pidfd(std::process::id()), &mut block, HEARD, &theirs, ("1", "mei"), &|_, _| unreachable!());
        });
        let mut lines = BufReader::new(&near);
        let mut hears = || {
            let mut line = String::new();
            lines.read_line(&mut line).unwrap();
            serde_json::from_str::<Value>(&line).unwrap()
        };
        assert_eq!(hears(), json!({"answer": "ready", "people": 1, "others": true}));
        (&near).write_all(b"{\"op\":\"people\",\"version\":1,\"shown\":true}\n{\"op\":\"change\",\"user\":\"tom\"}\n").unwrap();
        let n = hears()["change"].as_u64().unwrap();
        assert_eq!(tom.hears(), json!({"say": "get_ready", "change": n, "picked": true}));
        near.shutdown(Shutdown::Both).unwrap();
        t.join().unwrap();
    }

    #[test]
    fn a_session_that_has_ended_owes_no_lock() {
        let (sessions, ..) = two();
        let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let sam = Screen::led(&sessions, "3", "sam", child.id());
        sessions.lock(&sam.spoke, 5);
        assert_eq!(sessions.state().owed.len(), 1);
        child.kill().unwrap();
        child.wait().unwrap();
        sessions.gone(&sam.spoke.out);
        let mut again = Screen::new(&sessions, "3", "sam");
        assert!(sessions.state().owed.is_empty());
        // Nothing was said to it before this.
        sessions.say("3", "{}");
        assert_eq!(again.hears(), json!({}));
    }
}
