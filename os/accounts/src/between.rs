//! The words between the account service and the compositors of the people who
//! are signed in (spec 26 section 18.4), on the check's socket: what a
//! compositor may say, one way out to each connection, and whose answers count.
//!
//! - Every line to a compositor goes through its [`Out`], whole, from whatever
//!   thread says it.
//! - A connection that has said `people` may be said words to; [`Sessions`]
//!   knows it by its session.
//! - An answer to a change is heard from the session that is brought forward,
//!   under the change's number; any other is dropped.
//!
//! The change between two people who are signed in: the compositor of the one
//! in front says `change`. The other's is told `get_ready`, and once it has
//! drawn, the login service brings it forward; when its first frame is on the
//! screen the one who asked hears `done`. A change that is given up says `lock`
//! to the other and leaves or brings back the one who asked. `lock` is said
//! once, and no `locked` is waited for: a compositor locks as it leaves the
//! front, and with its connection goes all that a word has given it. So one that
//! ends just then stops nothing: the other is taken from the front all the same.
//!
//! The limits ([`Limits`]): 12 s for all that comes before the switch, counted
//! from the asking (not from `changing`), of which `drawn` has 2 s; 3 s from
//! the switch to `setting_up` or `shown`, 10 s from each `setting_up`, and
//! `after`, 60 s, for all of them; `late`, 2 s, in which a change that is given
//! up watches for a switch that is still on its way, and as long again for the
//! switch back; `screen`, 10 s, for the sign-in screen, where the one who asked
//! has no session any more. A word that waits lifts none of them. A line from a
//! compositor may have 256 bytes.
//!
//! Changes are made only where the image switches them on. Where it does not,
//! nothing of this is said or taken: a connection to the check's socket is, to
//! the byte, what it was before. Not yet: a change to the greeter or to one who
//! is not signed in, a change that ends for a sleep, and a sign-out that comes
//! in between.
//!
//! Before an image switches them on, there has to be:
//! - the change to the greeter. `ready` says `"others":true`, for which the
//!   cover shows its sign, and `change` without a name is answered `error`: the
//!   sign would do nothing.
//! - `open` at the sign-in of one who is signed in already. Without it they
//!   give their password twice, to the greeter and to their own locked screen.
//! - with it, the end of the file that gives a session its permission to open
//!   (/run/rouge-session/USER.permit), on both sides, the compositor's too.
//!
//! Known limits:
//! - Until the screen rules ask this service: where the other is signed out in
//!   the seconds after the switch, the sign-in screen comes and is left in front,
//!   though `back` is said. The one who asked finds their desktop as it was,
//!   locked, once they pick themselves there and give their password.
//! - Where this service ends in the seconds after a switch and the other's
//!   desktop hangs before its first frame, the screen stays black: nobody brings
//!   back the one who asked.

use crate::check::ended;
use crate::greet;
use crate::own;
use crate::question;
use crate::turns::hung_up;
use crate::util;
use serde_json::json;
use std::io::{self, Write};
use std::net::Shutdown;
use std::os::fd::{AsRawFd, BorrowedFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// The longest a line waits for its connection to take it, where changes are made.
pub const WRITE: Duration = Duration::from_secs(1);
/// How often a change looks at what nobody tells it.
const LOOK: Duration = Duration::from_millis(100);
/// How often the switch back is asked for, until it has come.
const AGAIN: Duration = Duration::from_millis(500);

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
    /// `leader`: the pidfd of the leader of the connection's session. `write`:
    /// the longest a line waits to be taken.
    pub fn new(stream: &UnixStream, leader: RawFd, write: Duration) -> io::Result<Out> {
        let stream = stream.try_clone()?;
        stream.set_write_timeout(Some(write))?;
        // SAFETY: the caller's descriptor, open for as long as this call.
        let leader = unsafe { BorrowedFd::borrow_raw(leader) }.try_clone_to_owned()?;
        let watched = stream.try_clone()?;
        Ok(Out { stream: Mutex::new(stream), watched, leader })
    }

    /// The other end has closed, or the leader has ended. Waits for no writer.
    pub fn gone(&self) -> bool {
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
/// again and again fills nothing: at most one of each word.
#[derive(Default)]
pub struct Answers {
    waiting: Mutex<VecDeque<Word>>,
    came: Condvar,
}

impl Answers {
    fn waiting(&self) -> MutexGuard<'_, VecDeque<Word>> {
        self.waiting.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn put(&self, word: Word) {
        let mut waiting = self.waiting();
        if !waiting.contains(&word) {
            waiting.push_back(word);
            self.came.notify_all();
        }
    }

    /// The next answer. None once `end` has passed, whatever waits: a compositor
    /// that says one word after the other lifts no limit.
    pub fn next(&self, end: Instant) -> Option<Word> {
        let mut waiting = self.waiting();
        loop {
            let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
            if let Some(answer) = waiting.pop_front() {
                return Some(answer);
            }
            waiting = self.came.wait_timeout(waiting, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

/// Who is in front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Front {
    Session(String),
    /// A terminal with no session on it.
    Nobody,
    /// The question had no answer.
    Unknown,
}

impl Front {
    fn is(&self, session: &str) -> bool {
        matches!(self, Front::Session(s) if s == session)
    }
}

/// What a change asks of the system. Nothing here may take past `end`.
pub trait Screens: Send + Sync {
    fn front(&self, end: Instant) -> Front;
    /// Ask for a session to be brought forward. The switch may come later, and
    /// where that session is in front nothing is asked of anybody.
    fn activate(&self, session: &str, end: Instant) -> bool;
    /// The login session that `user`'s desktop has now: a new one after a crash.
    fn desktop(&self, user: &str, end: Instant) -> Option<String>;
    /// The sign-in screen is started and brought forward, over whatever is there.
    fn sign_in_screen(&self, end: Instant) -> bool;
    /// The account is being signed out.
    fn closing(&self, user: &str) -> bool;
}

/// The login service's seat.
pub struct Seat;

fn ask(prog: &'static str, args: &[&str], end: Instant) -> Option<String> {
    let left = end.saturating_duration_since(Instant::now()).min(Duration::from_secs(5));
    if left.is_zero() {
        return None;
    }
    let o = util::run(prog, args, &[], left).ok()?;
    (o.code == 0).then(|| o.stdout.trim().to_string())
}

/// The login session that `unit`'s main process is in.
fn session_in(unit: &str, end: Instant) -> Option<String> {
    let pid = ask("systemctl", &["show", "-P", "MainPID", unit], end)?;
    let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    greet::session_of(&cgroup).map(String::from)
}

impl Screens for Seat {
    fn front(&self, end: Instant) -> Front {
        match ask("loginctl", &["show-seat", "seat0", "-p", "ActiveSession", "--value"], end) {
            None => Front::Unknown,
            Some(s) if s.is_empty() => Front::Nobody,
            Some(s) => Front::Session(s),
        }
    }

    fn activate(&self, session: &str, end: Instant) -> bool {
        ask("loginctl", &["activate", session], end).is_some()
    }

    fn desktop(&self, user: &str, end: Instant) -> Option<String> {
        session_in(&greet::session_unit(user), end)
    }

    fn sign_in_screen(&self, end: Instant) -> bool {
        ask("systemctl", &["start", "--no-block", greet::GREETER_UNIT], end);
        loop {
            // Once it has something to show.
            if ask("systemctl", &["is-active", greet::GREETER_UNIT], end).is_some()
                && session_in(greet::GREETER_UNIT, end).is_some_and(|s| self.activate(&s, end))
            {
                return true;
            }
            if Instant::now() >= end {
                return false;
            }
            std::thread::sleep(LOOK);
        }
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
    /// given up; and, once it is asked for, the switch back.
    late: Duration,
    /// The sign-in screen, from its start to the front.
    screen: Duration,
}

/// The compositor that asked waits 15 s for the switch.
const LIMITS: Limits = Limits {
    before: Duration::from_secs(12),
    drawn: Duration::from_secs(2),
    brought: Duration::from_secs(3),
    step: Duration::from_secs(10),
    after: Duration::from_secs(60),
    late: Duration::from_secs(2),
    screen: Duration::from_secs(10),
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

/// The change under way: its number, the session it brings forward, and where
/// that one's answers go.
struct Running {
    change: u64,
    to: String,
    heard: Arc<Answers>,
}

#[derive(Default)]
pub struct State {
    spoke: Vec<Spoke>,
    /// The sessions whose `change` is being looked at or made: one each.
    pending: Vec<String>,
    running: Option<Running>,
    /// The highest number given to a change or a question.
    last: u64,
    /// The question for an administrator's password (question.rs): never beside a
    /// change.
    pub asked: question::Asked,
}

impl State {
    pub fn next_number(&mut self) -> u64 {
        self.last = since_start().max(self.last + 1);
        self.last
    }

    pub fn is_changing(&self) -> bool {
        self.running.is_some()
    }

    /// Whether `out` has said `people` and no other connection has its place.
    pub fn is_connected(&self, out: &Arc<Out>) -> bool {
        self.spoke.iter().any(|s| Arc::ptr_eq(&s.out, out))
    }

    /// The connection of `whose` that can be put a question.
    pub fn takes_questions(&self, whose: impl Fn(&Spoke) -> bool) -> Option<Arc<Out>> {
        self.spoke.iter().find(|s| whose(s) && s.version >= question::VERSION && !s.out.gone()).map(|s| s.out.clone())
    }
}

/// The sessions whose compositors can be said words to. Its lock is never held
/// while a line is written.
#[derive(Default)]
pub struct Sessions {
    state: Mutex<State>,
    /// Something is new with the question.
    pub news: Condvar,
    /// None: the image makes no changes between people.
    changes: Option<Changes>,
}

/// A session's one `change`, until this is dropped.
struct Pending(Arc<Sessions>, String);

impl Drop for Pending {
    fn drop(&mut self) {
        self.0.state().pending.retain(|s| *s != self.1);
    }
}

/// The one change's place, until this is dropped: its number, and where the
/// answers come.
pub struct Making<'a> {
    sessions: &'a Sessions,
    pub change: u64,
    pub heard: Arc<Answers>,
}

impl Drop for Making<'_> {
    fn drop(&mut self) {
        self.sessions.state().running = None;
    }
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
        Sessions { state: Default::default(), news: Condvar::new(), changes: Some(Changes { screens: Box::new(screens), limits, turn }) }
    }

    /// The image's own switch: `ROUGE_BETWEEN_PEOPLE=on` in the service's unit.
    pub fn of_the_image() -> Sessions {
        match std::env::var("ROUGE_BETWEEN_PEOPLE").is_ok_and(|v| v == "on") {
            true => Sessions::making_changes(Seat, LIMITS, &greet::ONE_TRY),
            false => Sessions::default(),
        }
    }

    /// The service's own.
    pub fn shared() -> &'static Arc<Sessions> {
        static ALL: OnceLock<Arc<Sessions>> = OnceLock::new();
        ALL.get_or_init(|| Arc::new(Sessions::of_the_image()))
    }

    pub fn makes_changes(&self) -> bool {
        self.changes.is_some()
    }

    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The connection `out` of `session`, the account `name`'s, has said
    /// `people`; it takes the place of an earlier one. Not one whose other end
    /// is gone, whose lines are read only now.
    pub fn spoke(&self, session: &str, name: &str, version: u64, out: &Arc<Out>) {
        let mut state = self.state();
        if !out.gone() {
            state.spoke.retain(|s| s.session != session);
            state.spoke.push(Spoke { session: session.into(), name: name.into(), version, out: out.clone() });
        }
    }

    /// `session`'s connection, once it has said `people`: only if it is `out`.
    pub fn own(&self, session: &str, out: &Arc<Out>) -> Option<Spoke> {
        self.state().spoke.iter().find(|s| s.session == session && Arc::ptr_eq(&s.out, out)).cloned()
    }

    /// Switched on, with nobody in front.
    #[cfg(test)]
    pub fn switched_on() -> Arc<Sessions> {
        Arc::new(Sessions::making_changes(tests::Fake::default(), LIMITS, Box::leak(Box::default())))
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

    /// An answer from `session` for the change `change`. One that nobody waits
    /// for, as a `locked` that comes after the change, is passed over.
    pub fn heard(&self, session: &str, change: u64, word: Word) {
        if let Some(r) = &self.state().running {
            if (r.change, r.to.as_str()) == (change, session) {
                r.heard.put(word);
            }
        }
    }

    /// A word to `session`'s compositor. False: it has said no `people`, or the
    /// word was not said.
    pub fn say(&self, session: &str, line: &str) -> bool {
        let out = self.state().spoke.iter().find(|s| s.session == session).map(|s| s.out.clone());
        out.is_some_and(|o| o.say(line))
    }

    /// A change that brings the session `to` forward begins. None while another
    /// runs. A question that stands ends.
    pub fn begin(&self, to: &str) -> Option<Making<'_>> {
        let mut state = self.state();
        if state.running.is_some() {
            return None;
        }
        let (change, heard) = (state.next_number(), Arc::new(Answers::default()));
        state.running = Some(Running { change, to: to.into(), heard: heard.clone() });
        question::gives_way(state, &self.news);
        Some(Making { sessions: self, change, heard })
    }

    /// The place of `session`'s one `change`. None while it has one.
    fn pends(self: &Arc<Self>, session: &str) -> Option<Pending> {
        let mut state = self.state();
        (!state.pending.iter().any(|s| s == session)).then(|| {
            state.pending.push(session.into());
            Pending(self.clone(), session.into())
        })
    }

    /// The compositor of `from` asks for `user`. Nothing is waited for here,
    /// on the connection's own thread: what it hears beyond a plain refusal
    /// comes from the change's.
    pub fn change(self: &Arc<Self>, from: Spoke, user: Option<&str>) {
        let refused = |reason: &str| {
            from.out.say(&unavailable(reason));
        };
        // The greeter, and one who is not signed in: not made yet.
        let (true, Some(user)) = (self.makes_changes(), user) else { return refused("error") };
        if user == from.name || !util::valid_name(user) {
            return refused("account");
        }
        let Some(pending) = self.pends(&from.session) else {
            from.out.say(BUSY);
            return;
        };
        let (asked, asker, user) = (Instant::now(), from.out.clone(), user.to_string());
        let started = std::thread::Builder::new().name("change".into()).spawn(move || {
            let answer = pending.0.run(&from, &user, asked);
            // Over before the word: a new press is not "busy".
            drop(pending);
            if let Some(answer) = answer {
                from.out.say(&answer);
            }
        });
        if started.is_err() {
            asker.say(&unavailable("error"));
        }
    }

    /// A change, from the question who is in front on: what the one who asked
    /// hears of its end, if anything.
    fn run(&self, from: &Spoke, user: &str, asked: Instant) -> Option<String> {
        let Some(Changes { screens, limits, turn }) = &self.changes else { return None };
        let end = asked + limits.before;
        // Only the one in front may ask, and no other takes the one place.
        if !screens.front(end.min(asked + limits.asking)).is(&from.session) {
            std::thread::sleep((asked + limits.asking).saturating_duration_since(Instant::now()));
            return Some(unavailable("error"));
        }
        if screens.closing(user) {
            return Some(unavailable("closing"));
        }
        // As it is now, after that question: it may have come again meanwhile.
        let Some(to) = self.of_name(user) else { return Some(unavailable("error")) };
        let Some(making) = self.begin(&to.session) else { return Some(BUSY.into()) };
        let Some(_turn) = greet::turn(turn, Duration::ZERO, || false) else { return Some(BUSY.into()) };
        let change = making.change;
        // One who has gone hears nothing, and nobody is told to get ready.
        if !from.out.say(&json!({"step": "changing", "change": change}).to_string()) {
            return None;
        }
        let ready = self.gets_ready(from, &to, &making, end);
        let is_asked_for = ready.is_ok();
        let Err(reason) = ready.and_then(|()| self.shows(&to, &making.heard, end)) else {
            return Some(json!({"answer": "done", "change": change}).to_string());
        };
        // First, so that what `get_ready` gave does not stand while the one who
        // asked comes back. Whether it was heard is not asked: a connection that
        // has ended locks no desktop that is open, and leaving the front does.
        self.say(&to.session, &json!({"say": "lock", "change": change}).to_string());
        if is_asked_for {
            self.bring_back(from, &to);
        }
        rouge_peer::log!("between people: a change was given up: {reason}");
        Some(json!({"answer": "back", "change": change, "reason": reason}).to_string())
    }

    /// `to` was asked for and is not to stay: the one who asked is brought
    /// forward, also where the switch to `to` is still on its way, and waited
    /// for. Both are known by their names: either may have crashed and have a
    /// new session. Where the one who asked has none any more, the sign-in screen
    /// comes. Somebody else who has come forward meanwhile is left there.
    fn bring_back(&self, from: &Spoke, to: &Spoke) {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return };
        let soon = || Instant::now() + limits.asking;
        let is_theirs = |s: &String, who: &Spoke| *s == who.session || screens.desktop(&who.name, soon()).as_ref() == Some(s);
        let mut end = Instant::now() + limits.late;
        let (mut asked, mut is_there): (Option<Instant>, bool) = (None, false);
        while Instant::now() < end {
            let front = screens.front(soon().min(end));
            is_there = matches!(&front, Front::Session(s) if is_theirs(s, from));
            match front {
                Front::Session(_) if is_there => {
                    if asked.is_some() {
                        return;
                    }
                }
                Front::Session(s) if !is_theirs(&s, to) => return,
                // `to`, nobody, or no answer.
                _ => {
                    if asked.is_none_or(|a| a.elapsed() >= AGAIN)
                        && screens.desktop(&from.name, soon()).is_some_and(|s| screens.activate(&s, soon()))
                    {
                        if asked.is_none() {
                            end = Instant::now() + limits.late;
                        }
                        asked = Some(Instant::now());
                    }
                }
            }
            std::thread::sleep(LOOK);
        }
        // The screen rules leave a person's session in front, also one that shows
        // nothing.
        if !is_there && screens.desktop(&from.name, soon()).is_none() && !screens.sign_in_screen(Instant::now() + limits.screen) {
            rouge_peer::log!("between people: nobody to bring back, and the sign-in screen did not come");
        }
    }

    /// Before the switch: `to` gets ready. Err: why the change is given up.
    fn gets_ready(&self, from: &Spoke, to: &Spoke, making: &Making, end: Instant) -> Result<(), &'static str> {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return Err("error") };
        if Instant::now() >= end {
            return Err("silent");
        }
        // To the connection that its session has now.
        if !self.say(&to.session, &json!({"say": "get_ready", "change": making.change, "picked": true}).to_string()) {
            return Err("error");
        }
        let drawn = end.min(Instant::now() + limits.drawn);
        loop {
            match making.heard.next(drawn) {
                Some(Word::Drawn) => break,
                Some(Word::No) => return Err("error"),
                Some(_) => {}
                None => return Err("silent"),
            }
        }
        // Still in front, and then, with no question left to wait for, still
        // there: else nobody is brought forward. Out of time comes first: the
        // question has no answer then.
        let front = screens.front(end);
        if Instant::now() >= end {
            return Err("silent");
        }
        if front.is(&from.session) && !from.out.gone() { Ok(()) } else { Err("error") }
    }

    /// The switch, and until `to` is on the screen. Err: why the change is given
    /// up; `to` was asked for, whatever came of it.
    fn shows(&self, to: &Spoke, heard: &Answers, end: Instant) -> Result<(), &'static str> {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return Err("error") };
        // What it said before it was asked for counts for nothing.
        heard.waiting().clear();
        if !screens.activate(&to.session, end) {
            return Err("error");
        }
        let all = Instant::now() + limits.after;
        let mut next = Instant::now() + limits.brought;
        loop {
            let until = next.min(all);
            match heard.next(until.min(Instant::now() + LOOK)) {
                // Not with somebody else in front, or nobody. A question with no
                // answer sends no one back who is on the screen.
                Some(Word::Shown) => {
                    let front = screens.front(Instant::now() + limits.asking);
                    return if front.is(&to.session) || front == Front::Unknown { Ok(()) } else { Err("error") };
                }
                Some(Word::SettingUp) => next = Instant::now() + limits.step,
                Some(Word::No) => return Err("error"),
                Some(_) => {}
                // It says nothing more, and the one who asked is to be back
                // before the screen rules bring the sign-in screen.
                None if ended(to.out.leader.as_raw_fd()) => return Err("error"),
                None if Instant::now() < until => {}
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
    fn an_answer_counts_from_the_one_that_is_brought_forward_under_the_changes_number() {
        let sessions = Sessions::default();
        // Before any change, and with another's number: nothing to hear it.
        sessions.heard("2", 7, Word::Drawn);
        let making = sessions.begin("2").unwrap();
        let n = making.change;
        assert!(sessions.begin("2").is_none(), "one at a time");
        for (session, change) in [("3", n), ("1", n), ("2", n - 1), ("2", n + 1)] {
            sessions.heard(session, change, Word::Shown);
        }
        sessions.heard("2", n, Word::Drawn);
        assert_eq!(*making.heard.waiting(), [Word::Drawn]);
        drop(making);
        assert!(sessions.begin("2").is_some_and(|m| m.change > n));
    }

    #[test]
    fn a_word_said_again_and_again_fills_nothing() {
        let sessions = Sessions::default();
        let making = sessions.begin("2").unwrap();
        for _ in 0..10_000 {
            sessions.heard("2", making.change, Word::SettingUp);
        }
        sessions.heard("2", making.change, Word::Shown);
        assert_eq!(*making.heard.waiting(), [Word::SettingUp, Word::Shown]);
        // Taken, it counts again: each new try of a screen says it.
        assert_eq!(making.heard.next(Instant::now() + HEARD), Some(Word::SettingUp));
        sessions.heard("2", making.change, Word::SettingUp);
        assert_eq!(*making.heard.waiting(), [Word::Shown, Word::SettingUp]);
        // And lifts no limit: one that is over is over, whatever waits.
        assert_eq!(making.heard.next(Instant::now()), None);
        assert_eq!(making.heard.waiting().len(), 2);
    }

    #[test]
    fn lines_of_two_threads_go_out_whole() {
        let (near, far) = UnixStream::pair().unwrap();
        near.set_read_timeout(Some(HEARD)).unwrap();
        let out = Arc::new(Out::new(&far, pidfd(std::process::id()), HEARD).unwrap());
        // Each longer than the connection takes at once.
        let writers = ["a", "b"].map(|c| {
            let out = out.clone();
            std::thread::spawn(move || (0..8).all(|_| out.say(&c.repeat(1 << 20))))
        });
        let mut lines = BufReader::new(&near).lines();
        for _ in 0..16 {
            let line = lines.next().unwrap().unwrap();
            assert_eq!(line.len(), 1 << 20);
            assert!(line.bytes().all(|b| b == line.as_bytes()[0]), "two lines in one");
        }
        assert!(writers.into_iter().all(|w| w.join().unwrap()));
    }

    // --- the change ------------------------------------------------------------

    use serde_json::Value;
    use std::io::{BufRead, BufReader};

    /// A seat like the login service's: who is in front ("" nobody, "?" the
    /// question has no answer, whoever is asked for), and who was asked for. A
    /// switch comes `late`, asking for the one in front does nothing, the first
    /// `refuses` askings for 1 fail, and each question takes `slow`.
    #[derive(Clone, Default)]
    pub struct Fake {
        seat: Arc<Mutex<(String, Vec<String>)>>,
        /// Who has another session than the one of the start, or none.
        now: Arc<Mutex<Vec<(&'static str, Option<&'static str>)>>>,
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
        fn front(&self, end: Instant) -> Front {
            let left = end.saturating_duration_since(Instant::now());
            std::thread::sleep(self.slow.min(left));
            match self.now().as_str() {
                _ if left <= self.slow => Front::Unknown,
                "?" => Front::Unknown,
                "" => Front::Nobody,
                s => Front::Session(s.into()),
            }
        }
        fn desktop(&self, user: &str, _: Instant) -> Option<String> {
            let now = self.now.lock().unwrap().iter().find(|(name, _)| *name == user).map(|(_, s)| *s);
            now.unwrap_or(match user {
                "mei" => Some("1"),
                "tom" => Some("2"),
                _ => None,
            }).map(String::from)
        }
        fn sign_in_screen(&self, _: Instant) -> bool {
            let mut f = self.seat.lock().unwrap();
            f.1.push("the sign-in screen".into());
            f.0 = "the sign-in screen".into();
            true
        }
        fn activate(&self, session: &str, _: Instant) -> bool {
            let mut f = self.seat.lock().unwrap();
            f.1.push(session.into());
            if session == "1" && f.1.iter().filter(|s| *s == "1").count() <= self.refuses {
                return false;
            }
            if f.0 != session && f.0 != "?" {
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
        screen: Duration::from_secs(60),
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
            let out = Arc::new(Out::new(&far, pidfd(leader), WRITE).unwrap());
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
        // Said once: a connection made anew has nothing left of the change.
        let mut again = Screen::new(&sessions, "2", "tom");
        again.heard_nothing();
        // Its `locked` may come on that one, when nobody waits for it.
        sessions.heard("2", n, Word::Locked);
        again.heard_nothing();
    }

    #[test]
    fn the_other_is_taken_from_the_front_also_where_its_connection_ends_at_the_lock() {
        // Its desktop may be open by then: leaving the front is what locks it.
        let (sessions, seat, mut mei, mut tom) = two_on(Fake::default(), Limits { brought: SHORT, ..AMPLE });
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        tom.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert_eq!((seat.now().as_str(), seat.asked()), ("1", vec!["2".to_string(), "1".to_string()]));
    }

    #[test]
    fn nobody_is_told_to_get_ready_once_the_time_is_over() {
        let (sessions, _, mei, mut tom) = two();
        let making = sessions.begin("2").unwrap();
        making.heard.put(Word::Drawn);
        assert_eq!(sessions.gets_ready(&mei.spoke, &tom.spoke, &making, Instant::now()), Err("silent"));
        tom.heard_nothing();
    }

    #[test]
    fn the_connection_that_the_other_has_now_is_told_to_get_ready() {
        let (sessions, _, mei, tom) = two();
        let making = sessions.begin("2").unwrap();
        // It connects anew after the change has looked for it.
        tom.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        let mut now = Screen::new(&sessions, "2", "tom");
        making.heard.put(Word::Drawn);
        assert_eq!(sessions.gets_ready(&mei.spoke, &tom.spoke, &making, Instant::now() + HEARD), Ok(()));
        assert_eq!(now.hears()["say"], "get_ready");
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
        let asked = seat.asked();
        assert!(asked.len() > 1 && asked[0] == "2" && asked[1..].iter().all(|s| s == "1"), "{asked:?}");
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
        let (sessions, seat, mut mei, _) = two();
        let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let mut tom = Screen::led(&sessions, "2", "tom", child.id());
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        seat.set("");
        child.kill().unwrap();
        child.wait().unwrap();
        // At once: no limit is waited for.
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
        assert_eq!(seat.now(), "1");
    }

    #[test]
    fn a_frame_with_nobody_in_front_is_no_done_and_the_one_who_asked_comes_back() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        // A terminal with no session on it.
        seat.set("");
        sessions.heard("2", n, Word::Shown);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
        assert_eq!((seat.now().as_str(), seat.asked()), ("1", vec!["2".to_string(), "1".to_string()]));
    }

    #[test]
    fn where_it_is_not_known_who_is_in_front_the_one_who_asked_is_asked_for_again_and_again() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        seat.set("?");
        sessions.heard("2", n, Word::No);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
        let asked = seat.asked();
        assert!(asked.len() > 2 && asked[1..].iter().all(|s| s == "1"), "{asked:?}");
    }

    #[test]
    fn one_question_that_takes_too_long_does_not_use_up_the_time_to_come_back() {
        // Longer than the whole watch: it is given up before, and she is asked for.
        let (sessions, seat, mei, tom) = two_on(Fake { slow: AMPLE.late * 2, ..Fake::default() }, AMPLE);
        seat.set("2");
        sessions.bring_back(&mei.spoke, &tom.spoke);
        assert_eq!(seat.now(), "1");
    }

    #[test]
    fn either_is_known_with_the_session_that_a_crash_has_given_them() {
        // The one who asked has a new one, the other has, or both.
        for (hers, his) in [("4", "2"), ("1", "5"), ("4", "5")] {
            let (sessions, seat, mei, tom) = two();
            *seat.now.lock().unwrap() = vec![("mei", Some(hers)), ("tom", Some(his))];
            seat.set(his);
            sessions.bring_back(&mei.spoke, &tom.spoke);
            assert_eq!((seat.now().as_str(), seat.asked()), (hers, vec![hers.to_string()]));
        }
    }

    #[test]
    fn the_sign_in_screen_comes_where_the_one_who_asked_has_no_session_any_more() {
        let (sessions, seat, mei, tom) = two_on(Fake::default(), Limits { late: SHORT, ..AMPLE });
        *seat.now.lock().unwrap() = vec![("mei", None)];
        for (front, comes) in [("2", true), ("", true), ("?", true), ("9", false)] {
            seat.set(front);
            seat.seat.lock().unwrap().1.clear();
            sessions.bring_back(&mei.spoke, &tom.spoke);
            assert_eq!(seat.asked(), if comes { vec!["the sign-in screen"] } else { vec![] }, "{front:?}");
        }
    }

    #[test]
    fn one_that_is_shown_stays_where_the_question_who_is_in_front_has_no_answer() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        seat.set("?");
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
        let (sessions, _, mut mei, mut tom) = two_on(Fake { slow, ..Fake::default() }, Limits { brought: SHORT, asking: AMPLE.before, ..AMPLE });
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
        // With no pause, so that a word waits at every look.
        let is_over = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (theirs, over) = (sessions.clone(), is_over.clone());
        let says = std::thread::spawn(move || {
            while !over.load(std::sync::atomic::Ordering::Relaxed) {
                theirs.heard("2", n, Word::SettingUp);
                theirs.heard("2", n, Word::Locked);
            }
        });
        let began = Instant::now();
        let heard = mei.hears();
        is_over.store(true, std::sync::atomic::Ordering::Relaxed);
        says.join().unwrap();
        assert_eq!(heard, json!({"answer": "back", "change": n, "reason": "silent"}));
        assert!(began.elapsed() < limits.after * 5);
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
        mei.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        sessions.change(mei.spoke.clone(), Some("tom"));
        let end = Instant::now() + HEARD;
        while !sessions.state().pending.is_empty() {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(10));
        }
        tom.heard_nothing();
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
            let asked = Instant::now();
            let n = asks(&sessions, &mut mei, &mut tom);
            if draws {
                sessions.heard("2", n, Word::Drawn);
            }
            // (Also where the question has no answer because the time is over.)
            assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
            assert!(asked.elapsed() < before + slow / 2, "{:?}", asked.elapsed());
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
        let (sessions, _, mut mei, tom) = two_on(Fake { slow: Duration::from_secs(2), ..Fake::default() }, Limits { asking: AMPLE.before, ..AMPLE });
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
        assert_eq!(hears(), json!({"answer": "ready", "people": 2, "others": true}));
        (&near).write_all(b"{\"op\":\"people\",\"version\":1,\"shown\":true}\n{\"op\":\"change\",\"user\":\"tom\"}\n").unwrap();
        let n = hears()["change"].as_u64().unwrap();
        assert_eq!(tom.hears(), json!({"say": "get_ready", "change": n, "picked": true}));
        near.shutdown(Shutdown::Both).unwrap();
        t.join().unwrap();
    }
}
