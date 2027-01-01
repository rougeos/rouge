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
//! The sign-in screen is one of the two sides as well (greet.rs has its socket):
//! - Asked for with no name, or for one who has no desktop, it is started if it
//!   does not run, and has `start`, 10 s, to its `drawn`. It is told who was
//!   picked, if anybody, and never who asked.
//! - Asked for by it, somebody's locked screen comes, and it is stopped.
//! - Where it is left behind a change that was given up it is stopped too: it
//!   holds much memory, and its plain cover is there at once the next time.
//! - It takes no key until it is told whether it was picked: at its first
//!   `people`, by the change that brings it or else by [`Sessions::spoke`].
//!
//! A sign-in there has the change's turn, and its desktop hears `open`
//! ([`Sessions::opens`]): it opens as it comes to the front, in place of the file
//! that gave a session its permission to open (/run/rouge-session/USER.permit).
//! That file is still written where changes are not switched on.
//!
//! Changes are made only where the image switches them on. Where it does not,
//! nothing of this is said or taken: a connection to the check's socket is, to
//! the byte, what it was before.
//!
//! A sleep ends a change (sleep.rs): `lock` to the other, the one who asked
//! brought back where the switch was asked for, and `back`, `sleep`, said before
//! the computer is let sleep. After a wake nobody is brought forward over a
//! locked screen. A sleep does not take a sign-in back, only what `open` gave.
//!
//! A sign-out in between: before the switch nobody is brought forward, whichever
//! of the two it is; after it the change goes on where it is the one who asked,
//! and where it is the other, that one comes back. The screen rules bring no
//! screen for an ended session while a change stands (its note), 20 s at most.
//!
//! Known limit:
//! - Where this service ends in the seconds after a switch and the other's
//!   desktop hangs before its first frame, the screen stays black: nobody brings
//!   back the one who asked.

use crate::check::ended;
use crate::greet;
use crate::own;
use crate::question;
use crate::sleep::{self, Mark, Sleeps};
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
/// How often a compositor is looked for that has not said `people` yet.
const SOON: Duration = Duration::from_millis(20);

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
    /// The longest a line, all of it, waits to be taken.
    write: Duration,
}

impl Out {
    /// `leader`: the pidfd of the leader of the connection's session. `write`:
    /// the longest a line waits to be taken.
    pub fn new(stream: &UnixStream, leader: RawFd, write: Duration) -> io::Result<Out> {
        let stream = stream.try_clone()?;
        // SAFETY: the caller's descriptor, open for as long as this call.
        let leader = unsafe { BorrowedFd::borrow_raw(leader) }.try_clone_to_owned()?;
        let watched = stream.try_clone()?;
        Ok(Out { stream: Mutex::new(stream), watched, leader, write })
    }

    /// The other end has closed, or the leader has ended. Waits for no writer.
    pub fn gone(&self) -> bool {
        ended(self.leader.as_raw_fd()) || hung_up(self.watched.as_raw_fd())
    }

    /// `line` and its end, whole. Nothing once the leader has ended. A line that
    /// is not taken ends the connection, so that nothing follows a part of one.
    /// False: it was not said.
    pub fn say(&self, line: &str) -> bool {
        self.say_by(line, Instant::now() + self.write)
    }

    /// The same, done by `end`. What can be taken at once is said even past it.
    fn say_by(&self, line: &str, end: Instant) -> bool {
        let end = end.min(Instant::now() + self.write);
        let stream = self.stream.lock().unwrap_or_else(|e| e.into_inner());
        if ended(self.leader.as_raw_fd()) {
            return false;
        }
        let said = send_by(stream.as_raw_fd(), format!("{line}\n").as_bytes(), end);
        if !said {
            let _ = stream.shutdown(Shutdown::Both);
        }
        said
    }
}

/// All of `bytes` on the socket by `end`, however little is taken at a time.
/// (The socket stays a blocking one: its reader shares it.)
fn send_by(socket: RawFd, mut bytes: &[u8], end: Instant) -> bool {
    while !bytes.is_empty() {
        // SAFETY: the bytes and their length.
        let sent = unsafe { libc::send(socket, bytes.as_ptr().cast(), bytes.len(), libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL) };
        if let Ok(sent) = usize::try_from(sent) {
            bytes = &bytes[sent..];
        } else if !matches!(io::Error::last_os_error().kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) {
            return false;
        }
        if !bytes.is_empty() {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            let mut room = libc::pollfd { fd: socket, events: libc::POLLOUT, revents: 0 };
            // SAFETY: one pollfd.
            unsafe { libc::poll(&mut room, 1, left.as_millis().max(1) as libc::c_int) };
        }
    }
    true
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
    /// It is started, behind whatever is there.
    fn start_sign_in_screen(&self, end: Instant);
    /// The login session that it has now.
    fn greeter(&self, end: Instant) -> Option<String>;
    /// The screen rules have a look, which is waited for: a sign-in screen that is
    /// behind a person's desktop is stopped. Not beside the word of `changing`.
    fn ask_rules(&self);
    /// The rules are asked, for `user` if one is named; not waited for.
    fn tell_rules(&self, user: Option<&str>);
    /// Until the word is taken back, the screen rules leave a sign-in screen
    /// that is behind as it is.
    fn changing(&self, is_under_way: bool);
    /// The account's state (own.rs). None: there is no such account.
    fn state(&self, user: &str) -> Option<&'static str>;
    /// Whether anybody is signed in.
    fn is_anybody_in(&self) -> bool;
    /// What is known of the computer's sleep.
    fn sleeps(&self) -> &Arc<Sleeps>;
}

/// The login session that `who` has now.
fn session_now(screens: &dyn Screens, who: &Who, end: Instant) -> Option<String> {
    match who {
        Who::Person(user) => screens.desktop(user, end),
        Who::Greeter => screens.greeter(end),
    }
}

/// The login service's seat, and what it says of sleep.
#[derive(Default)]
pub struct Seat {
    sleeps: Arc<Sleeps>,
}

/// Whether a sign-in screen in this state is to have its count of starts begun
/// anew. One that is stopped after each change would reach the limit by changes
/// alone. One that ends again and again keeps its count: whether that has run out
/// is for the screen rules to see.
fn counts_anew(state: Option<&str>) -> bool {
    state == Some("inactive")
}

fn ask(prog: &'static str, args: &[&str], end: Instant) -> Option<String> {
    // No one question outlasts what a sleep allows a change (sleep.rs).
    let left = end.saturating_duration_since(Instant::now()).min(sleep::ENDS);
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
        self.start_sign_in_screen(end);
        loop {
            // A sleep that comes meanwhile brings the end nearer.
            let end = self.sleeps.ends(end);
            // Once it has something to show.
            if ask("systemctl", &["is-active", greet::GREETER_UNIT], end).is_some()
                && self.greeter(end).is_some_and(|s| self.activate(&s, end))
            {
                return true;
            }
            if Instant::now() >= end {
                return false;
            }
            std::thread::sleep(LOOK);
        }
    }

    fn start_sign_in_screen(&self, end: Instant) {
        let state = ask("systemctl", &["show", "-P", "ActiveState", greet::GREETER_UNIT], end);
        if counts_anew(state.as_deref()) {
            ask("systemctl", &["reset-failed", greet::GREETER_UNIT], end);
        }
        ask("systemctl", &["start", "--no-block", greet::GREETER_UNIT], end);
    }

    fn greeter(&self, end: Instant) -> Option<String> {
        session_in(greet::GREETER_UNIT, end)
    }

    fn ask_rules(&self) {
        greet::wait_for_rules();
    }

    fn tell_rules(&self, user: Option<&str>) {
        greet::tell_rules(user);
    }

    fn changing(&self, is_under_way: bool) {
        greet::note_change(is_under_way);
    }

    fn state(&self, user: &str) -> Option<&'static str> {
        own::is_account(user).then(|| own::state(user))
    }

    fn is_anybody_in(&self) -> bool {
        greet::is_anybody_in(&own::screen_list())
    }

    fn sleeps(&self) -> &Arc<Sleeps> {
        &self.sleeps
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
    /// The same, to its `drawn`.
    start: Duration,
    /// After a sign-in: a desktop that is ready, to its `people`.
    speaks: Duration,
    /// `open` to `will_open`.
    opens: Duration,
    /// Brought forward to `shown`, all of it, for the desktop of a sign-in: the
    /// sign-in screen waits 63 s from `showing` on, and what follows a desktop
    /// that did not come has 40 of them (its greet.rs, `Step::limit`).
    signs_in: Duration,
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
    start: Duration::from_secs(10),
    speaks: Duration::from_secs(2),
    opens: Duration::from_secs(1),
    signs_in: Duration::from_secs(20),
};

struct Changes {
    screens: Box<dyn Screens>,
    limits: Limits,
    /// One turn with the sign-ins, which change the screen too.
    turn: &'static Mutex<()>,
}

/// Whose compositor it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who {
    /// The account of this name.
    Person(String),
    /// The sign-in screen.
    Greeter,
}

/// A connection that has said `people`.
#[derive(Clone)]
pub struct Spoke {
    pub session: String,
    pub who: Who,
    /// The version of the line that this connection and the service both know:
    /// a word of a later one is never said to it.
    pub version: u64,
    pub out: Arc<Out>,
}

/// The change under way: its number, the session it brings forward, and where
/// that one's answers go. No session yet: the sign-in screen's, which has not
/// said `people`.
struct Running {
    change: u64,
    to: Option<String>,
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
    /// The sign-in screen's session that was told whether it was picked, or is
    /// being told, and with which number.
    greeted: Option<(String, u64)>,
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
        self.spoke.iter().rev().find(|s| whose(s) && s.version >= question::VERSION && !s.out.gone()).map(|s| s.out.clone())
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

impl Making<'_> {
    /// The answers are this session's from now on.
    fn brings(&self, session: &str) {
        if let Some(r) = &mut self.sessions.state().running {
            r.to = Some(session.into());
        }
    }
}

impl Drop for Making<'_> {
    fn drop(&mut self) {
        self.sessions.state().running = None;
    }
}

/// The screen rules' word that a change is under way, until this is dropped.
struct Noted<'a>(&'a dyn Screens);

impl Noted<'_> {
    fn new(screens: &dyn Screens) -> Noted<'_> {
        screens.changing(true);
        Noted(screens)
    }
}

impl Drop for Noted<'_> {
    fn drop(&mut self) {
        self.0.changing(false);
    }
}

/// What came of a change: the answer to the one who asked, if there is one, and
/// what is still held where the screen rules are to look at a sign-in screen.
#[derive(Default)]
struct End<'a> {
    answer: Option<String>,
    held: Option<Held<'a>>,
    /// What a sleep waits for, until the answer is said.
    awake: Option<sleep::Hold>,
    /// A change was made: whom of the two is being signed out, or nobody, for
    /// the screen rules to be told.
    rules: Vec<Option<String>>,
}

impl End<'_> {
    fn of(answer: String) -> Self {
        End { answer: Some(answer), ..End::default() }
    }
}

/// What a change holds until that sign-in screen is gone, so that nothing that
/// comes after acts on it. Given back in this order: whoever has the turn next
/// finds the change's place free.
struct Held<'a> {
    screens: &'a dyn Screens,
    _making: Making<'a>,
    _turn: MutexGuard<'static, ()>,
}

/// A desktop that opens as it comes to the front, after a sign-in: its place as
/// the one change, until this is dropped.
pub struct Opening<'a> {
    making: Making<'a>,
    to: Spoke,
    slept: Mark,
    /// A sleep waits for it, until the desktop is shown or has its `lock`.
    awake: std::cell::RefCell<Option<sleep::Hold>>,
}

impl Opening<'_> {
    /// Right before it is brought forward: what it said until now is not of that.
    pub fn comes(&self) {
        self.making.heard.waiting().clear();
        self.locks_for_a_sleep();
    }

    /// What `open` gave does not last over a sleep.
    fn locks_for_a_sleep(&self) {
        let sleeps = self.making.sessions.changes.as_ref().map(|c| c.screens.sleeps());
        if sleeps.is_some_and(|s| s.has_come(self.slept)) && self.awake.borrow().is_some() {
            self.shuts_it();
            self.awake.take();
        }
    }

    fn shuts_it(&self) {
        self.making.sessions.say(&self.to.session, &json!({"say": "lock", "change": self.making.change}).to_string());
    }

    /// It was brought forward: whether its first frame is on the screen in time.
    pub fn is_shown(&self) -> bool {
        let Some(changes) = &self.making.sessions.changes else { return false };
        let looks = || self.locks_for_a_sleep();
        let shown = self.making.sessions.is_shown(&self.to, &self.making.heard, changes.limits.signs_in, None, &looks);
        looks();
        shown.map_err(|why| rouge_peer::log!("greet: the desktop of a sign-in was not shown: {why}")).is_ok()
    }

    /// It is not to open after all.
    pub fn shuts(self) {
        self.shuts_it();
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
            true => {
                let seat = Seat::default();
                seat.sleeps.watch();
                Sessions::making_changes(seat, LIMITS, &greet::ONE_TRY)
            }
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

    /// The connection `out` of `session`, which is `who`'s, has said `people`; it
    /// takes the place of an earlier one. Not one whose other end is gone, whose
    /// lines are read only now.
    pub fn spoke(&self, session: &str, who: Who, version: u64, out: &Arc<Out>) {
        let mut state = self.state();
        if out.gone() {
            return;
        }
        let is_greeter = who == Who::Greeter;
        state.spoke.retain(|s| s.session != session);
        state.spoke.push(Spoke { session: session.into(), who, version, out: out.clone() });
        drop(state);
        crate::changed::ring();
        if is_greeter {
            self.tells_whether_picked();
        }
    }

    /// The sign-in screen that is connected hears `get_ready` once, whoever started
    /// it: it takes keys at once only if nobody is signed in. Else somebody may be
    /// typing for the screen that was there before it. Where a change brings it,
    /// that change says it, or leaves it to this when it ends without.
    fn tells_whether_picked(&self) {
        loop {
            let mut state = self.state();
            // The last that spoke: one before it may still be ending.
            let Some(to) = state.spoke.iter().rev().find(|s| s.who == Who::Greeter && !s.out.gone()).cloned() else { return };
            let is_brought = state.running.as_ref().is_some_and(|r| r.to.as_ref().is_none_or(|session| *session == to.session));
            if is_brought || state.greeted.as_ref().is_some_and(|(session, _)| *session == to.session) {
                return;
            }
            let change = state.next_number();
            // Before the lock goes: it may speak on another connection meanwhile.
            let told = Some((to.session.clone(), change));
            state.greeted = told.clone();
            drop(state);
            let is_picked = !self.changes.as_ref().is_some_and(|c| c.screens.is_anybody_in());
            if to.out.say(&get_ready(change, is_picked, None)) {
                return;
            }
            // Not said: then on the connection that it has by now, if any.
            self.gone(&to.out);
            let mut state = self.state();
            if state.greeted == told {
                state.greeted = None;
            }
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

    /// The connection of `who` that is still there.
    fn of(&self, who: &Who) -> Option<Spoke> {
        // The last that spoke: one before it may still be ending.
        self.state().spoke.iter().rev().find(|s| s.who == *who && !s.out.gone()).cloned()
    }

    /// Whether `user` has a desktop that a change can bring.
    pub fn can_bring(&self, user: &str) -> bool {
        self.of(&Who::Person(user.into())).is_some()
    }

    /// The connection `out` is over.
    pub fn gone(&self, out: &Arc<Out>) {
        self.state().spoke.retain(|s| !Arc::ptr_eq(&s.out, out));
        crate::changed::ring();
    }

    /// An answer from `session` for the change `change`. One that nobody waits
    /// for, as a `locked` that comes after the change, is passed over.
    pub fn heard(&self, session: &str, change: u64, word: Word) {
        if let Some(r) = &self.state().running {
            if (r.change, r.to.as_deref()) == (change, Some(session)) {
                r.heard.put(word);
            }
        }
    }

    /// A word to `session`'s compositor. False: it has said no `people`, or the
    /// word was not said.
    pub fn say(&self, session: &str, line: &str) -> bool {
        let out = self.state().spoke.iter().find(|s| s.session == session).map(|s| s.out.clone());
        out.is_some_and(|o| self.said_by(&o, line))
    }

    /// `line` on `out`, by the end that a sleep near sets.
    fn said_by(&self, out: &Out, line: &str) -> bool {
        let end = Instant::now() + out.write;
        out.say_by(line, self.changes.as_ref().map_or(end, |c| c.screens.sleeps().ends(end)))
    }

    /// A change that brings the session `to` forward begins, or with none the
    /// sign-in screen. None while another runs. A question that stands ends.
    pub fn begin(&self, to: Option<&str>) -> Option<Making<'_>> {
        let mut state = self.state();
        if state.running.is_some() {
            return None;
        }
        let (change, heard) = (state.next_number(), Arc::new(Answers::default()));
        state.running = Some(Running { change, to: to.map(String::from), heard: heard.clone() });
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

    /// The compositor of `from` asks for `user`, or for the sign-in screen.
    /// Nothing is waited for here, on the connection's own thread: what it hears
    /// beyond a plain refusal comes from the change's.
    pub fn change(self: &Arc<Self>, from: Spoke, user: Option<&str>) {
        let refused = |reason: &str| {
            from.out.say(&unavailable(reason));
        };
        match user {
            _ if !self.makes_changes() => return refused("error"),
            Some(u) if !util::valid_name(u) || from.who == Who::Person(u.into()) => return refused("account"),
            // It is there.
            None if from.who == Who::Greeter => return refused("error"),
            _ => {}
        }
        let Some(pending) = self.pends(&from.session) else {
            from.out.say(BUSY);
            return;
        };
        let (asked, asker, user) = (Instant::now(), from.out.clone(), user.map(String::from));
        let Some(sleeps) = self.changes.as_ref().map(|c| c.screens.sleeps().clone()) else { return };
        let slept = sleeps.mark();
        let sessions = self.clone();
        let started = std::thread::Builder::new().name("change".into()).spawn(move || {
            let End { answer, held, awake, rules } = sessions.run(&from, user.as_deref(), asked, slept);
            // Over before the word: a new press is not "busy".
            drop(pending);
            if let Some(answer) = answer {
                sessions.said_by(&from.out, &answer);
            }
            // Only now may the computer sleep.
            drop(awake);
            // After the word: nobody waits for a sign-in screen to end. Every
            // change ends here: what the rules left to it (rouge-screen NAME,
            // while it ran) is theirs again.
            if let Some(changes) = &sessions.changes {
                // (With a sign-in screen to look at, they are asked below.)
                for user in rules.into_iter().filter(|u| u.is_some() || held.is_none()) {
                    changes.screens.tell_rules(user.as_deref());
                }
            }
            if let Some(held) = held {
                held.screens.ask_rules();
            }
            // Its place is free now. Whom it was to tell and did not is told.
            sessions.tells_whether_picked();
        });
        if started.is_err() {
            asker.say(&unavailable("error"));
        }
    }

    /// A change, from the question who is in front on: what the one who asked
    /// hears of its end, if anything.
    fn run(&self, from: &Spoke, user: Option<&str>, asked: Instant, slept: Mark) -> End<'_> {
        let Some(Changes { screens, limits, turn }) = &self.changes else { return End::default() };
        let screens = screens.as_ref();
        let end = asked + limits.before;
        // Only the one in front may ask, and no other takes the one place.
        if !screens.front(end.min(asked + limits.asking)).is(&from.session) {
            std::thread::sleep((asked + limits.asking).saturating_duration_since(Instant::now()));
            return End::of(unavailable("error"));
        }
        // Only for the one in front is a sleep held up, and not with one near.
        let Some(awake) = screens.sleeps().hold().filter(|_| !screens.sleeps().has_come(slept)) else {
            return End::of(unavailable("sleep"));
        };
        // Whom, as it is now, after that question: a connection may have come
        // again meanwhile. None: the sign-in screen, also for one who has no
        // desktop to bring, who signs in there.
        let to = match user {
            None => None,
            Some(user) => match (screens.state(user), self.of(&Who::Person(user.into()))) {
                (None, _) => return End::of(unavailable("account")),
                (Some("closing"), _) => return End::of(unavailable("closing")),
                (_, None) if from.who == Who::Greeter => return End::of(unavailable("error")),
                (_, to) => to,
            },
        };
        // First, so that a sign-in that has it finds the change's place free.
        let Some(turn) = greet::turn(turn, Duration::ZERO, || false) else { return End::of(BUSY.into()) };
        let Some(making) = self.begin(to.as_ref().map(|t| t.session.as_str())) else { return End::of(BUSY.into()) };
        let change = making.change;
        // One who has gone hears nothing, and nobody is told to get ready.
        if !from.out.say(&json!({"step": "changing", "change": change}).to_string()) {
            return End::default();
        }
        let noted = Noted::new(screens);
        let is_to_greeter = to.is_none();
        let (to, ready) = match to {
            Some(to) => {
                let ready = self.gets_ready(from, &to, &making, None, None, slept, end);
                (Some(to), ready)
            }
            None => match self.greeter(from, &making, slept, end) {
                Ok((to, started)) => {
                    let ready = self.gets_ready(from, &to, &making, user, started, slept, end);
                    (Some(to), ready)
                }
                Err(why) => (None, Err(why)),
            },
        };
        let is_asked_for = ready.is_ok();
        let came = ready.and_then(|()| to.as_ref().map_or(Err("error"), |to| self.shows(to, &making.heard, slept, end)));
        let answer = match came {
            Ok(()) => json!({"answer": "done", "change": change}),
            Err(reason) => {
                // First, so that what `get_ready` gave does not stand while the one who
                // asked comes back. Whether it was heard is not asked: a connection that
                // has ended locks no desktop that is open, and leaving the front does.
                if let Some(to) = &to {
                    self.say(&to.session, &json!({"say": "lock", "change": change}).to_string());
                    if is_asked_for {
                        self.bring_back(from, to, slept);
                    }
                }
                // Whatever was seen of it first: a compositor lets go of its
                // connection before a sleep, by itself.
                let reason = if screens.sleeps().has_come(slept) { "sleep" } else { reason };
                rouge_peer::log!("between people: a change was given up: {reason}");
                json!({"answer": "back", "change": change, "reason": reason})
            }
        };
        // First: beside it the rules leave a sign-in screen as it is.
        drop(noted);
        let mut rules: Vec<Option<String>> = [Some(from), to.as_ref()]
            .into_iter()
            .flatten()
            .filter(|s| is_leaving(screens, s))
            .filter_map(|s| match &s.who {
                Who::Person(user) => Some(Some(user.clone())),
                Who::Greeter => None,
            })
            .collect();
        if rules.is_empty() {
            rules.push(None);
        }
        let held = Held { screens, _making: making, _turn: turn };
        // A sign-in screen had a part in it, and is not what the change has brought.
        let is_left = from.who == Who::Greeter || is_to_greeter && came.is_err();
        End { answer: Some(answer.to_string()), held: is_left.then_some(held), awake: Some(awake), rules }
    }

    /// The sign-in screen's connection: the one it has, or once it is started.
    /// With the second goes when it has to have drawn. Err: why the change is
    /// given up.
    fn greeter(&self, from: &Spoke, making: &Making, slept: Mark, end: Instant)
               -> Result<(Spoke, Option<Instant>), &'static str> {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return Err("error") };
        let mut started = None;
        loop {
            if let Some(to) = self.of(&Who::Greeter) {
                making.brings(&to.session);
                return Ok((to, started));
            }
            if from.out.gone() || is_leaving(screens.as_ref(), from) {
                return Err("error");
            }
            // With nothing between this and the start.
            if screens.sleeps().has_come(slept) {
                return Err("sleep");
            }
            let until = *started.get_or_insert_with(|| {
                let until = end.min(Instant::now() + limits.start);
                screens.start_sign_in_screen(until);
                until
            });
            if Instant::now() >= until {
                return Err("start");
            }
            std::thread::sleep(SOON);
        }
    }

    /// The desktop of `user`, who has given their password at a sign-in screen
    /// and has the turn, is told that it opens as it comes to the front. None: it
    /// cannot be told, and asks for the password once more; or whoever signed in
    /// has `gone`.
    pub fn opens(&self, user: &str, gone: &dyn Fn() -> bool) -> Option<Opening<'_>> {
        let Changes { screens, limits, .. } = self.changes.as_ref()?;
        let slept = screens.sleeps().mark();
        let until = Instant::now() + limits.speaks;
        let to = loop {
            // First: to a desktop that nobody waits for nothing is said.
            if gone() {
                return None;
            }
            if let Some(to) = self.of(&Who::Person(user.into())) {
                break to;
            }
            if Instant::now() >= until {
                return None;
            }
            std::thread::sleep(SOON);
        };
        let making = self.begin(Some(&to.session))?;
        // With a sleep near it would be `no`: the password is asked once more.
        let awake = screens.sleeps().hold()?;
        if !self.say(&to.session, &json!({"say": "open", "change": making.change}).to_string()) {
            return None;
        }
        // It is brought forward whatever it says: at worst it asks once more.
        let until = Instant::now() + limits.opens;
        while !matches!(making.heard.next(until), None | Some(Word::WillOpen | Word::No)) {}
        Some(Opening { making, to, slept, awake: Some(awake).into() })
    }

    /// `to` was asked for and is not to stay: the one who asked is brought
    /// forward, also where the switch to `to` is still on its way, and waited
    /// for. Both are known by their names: either may have crashed and have a
    /// new session. Where the one who asked does not come back, the sign-in
    /// screen comes. Somebody else who has come forward meanwhile is left there.
    /// With a sleep near, all of it ends when `Sleeps::ends` says.
    fn bring_back(&self, from: &Spoke, to: &Spoke, slept: Mark) {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return };
        let screens = screens.as_ref();
        let sleeps = screens.sleeps();
        let soon = || sleeps.ends(Instant::now() + limits.asking);
        let is_theirs = |s: &String, of: &Spoke| *s == of.session || session_now(screens, &of.who, soon()).as_ref() == Some(s);
        let mut end = Instant::now() + limits.late;
        let (mut asked, mut is_there): (Option<Instant>, bool) = (None, false);
        let mut is_unanswered = false;
        // Of what a sleep allows, a part is kept for the sign-in screen.
        while Instant::now() < end && Instant::now() + FOR_SCREEN < sleeps.ends(end + FOR_SCREEN) {
            let front = screens.front(soon().min(end));
            is_there = matches!(&front, Front::Session(s) if is_theirs(s, from));
            is_unanswered = front == Front::Unknown;
            match front {
                Front::Session(_) if is_there => {
                    if asked.is_some() {
                        return;
                    }
                }
                Front::Session(s) if !is_theirs(&s, to) => return,
                // After a wake nobody is brought forward over a screen that is
                // there, locked: a press does that.
                Front::Session(s) if sleeps.has_slept(slept) && session_now(screens, &to.who, soon()).as_ref() == Some(&s) => return,
                // `to`, nobody, or no answer.
                _ => {
                    if asked.is_none_or(|a| a.elapsed() >= AGAIN)
                        // Nor anybody who is being signed out.
                        && !is_leaving(screens, from)
                        && session_now(screens, &from.who, soon())
                            // Right before the switch, whoever is in front.
                            .is_some_and(|s| !sleeps.has_slept(slept) && screens.activate(&s, soon()))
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
        // nothing. The sign-in screen is nobody's desktop, and may also come
        // after a wake.
        // No answer to who is in front, the switch back taken, and nothing
        // that says they are gone: they are taken to be there.
        is_there |= is_unanswered && asked.is_some() && !is_leaving(screens, from) && session_now(screens, &from.who, soon()).is_some();
        if !is_there && !screens.sign_in_screen(sleeps.ends(Instant::now() + limits.screen)) {
            rouge_peer::log!("between people: nobody to bring back, and the sign-in screen did not come");
        }
    }

    /// Before the switch: `to` gets ready. `picked`: to the sign-in screen, whose
    /// name was. `started`: it has just been started, and has until then. Err: why
    /// the change is given up.
    fn gets_ready(&self, from: &Spoke, to: &Spoke, making: &Making, picked: Option<&str>, started: Option<Instant>,
                  slept: Mark, end: Instant) -> Result<(), &'static str> {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return Err("error") };
        if Instant::now() >= end {
            return Err("silent");
        }
        // To the connection that its session has now.
        if !self.say(&to.session, &get_ready(making.change, true, picked)) {
            return Err("error");
        }
        if to.who == Who::Greeter {
            self.state().greeted = Some((to.session.clone(), making.change));
        }
        let drawn = end.min(started.unwrap_or_else(|| Instant::now() + limits.drawn));
        let screens = screens.as_ref();
        loop {
            if screens.sleeps().has_come(slept) {
                return Err("sleep");
            }
            // Signed out: nothing more comes from the one, and the other is not
            // to have somebody brought forward.
            if ended(to.out.leader.as_raw_fd()) || ended(from.out.leader.as_raw_fd()) || is_leaving(screens, from) {
                return Err("error");
            }
            if is_leaving(screens, to) {
                return Err("closing");
            }
            match making.heard.next(drawn.min(Instant::now() + LOOK)) {
                Some(Word::Drawn) => break,
                Some(Word::No) => return Err("error"),
                Some(_) => {}
                None if Instant::now() < drawn => {}
                None => return Err(if started.is_some() { "start" } else { "silent" }),
            }
        }
        // Still in front, and then, with no question left to wait for, still
        // there: else nobody is brought forward. Out of time comes first: the
        // question has no answer then.
        let front = screens.front(screens.sleeps().ends(end));
        if Instant::now() >= end {
            return Err("silent");
        }
        if !front.is(&from.session) || from.out.gone() || is_leaving(screens, from) {
            return Err("error");
        }
        if is_leaving(screens, to) {
            return Err("closing");
        }
        // With nothing slow after it but the switch.
        if screens.sleeps().has_come(slept) { Err("sleep") } else { Ok(()) }
    }

    /// The switch, and until `to` is on the screen. Err: why the change is given
    /// up; `to` was asked for, whatever came of it.
    fn shows(&self, to: &Spoke, heard: &Answers, slept: Mark, end: Instant) -> Result<(), &'static str> {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return Err("error") };
        // What it said before it was asked for counts for nothing.
        heard.waiting().clear();
        if screens.sleeps().has_come(slept) {
            return Err("sleep");
        }
        if !screens.activate(&to.session, screens.sleeps().ends(end)) {
            return Err("error");
        }
        self.is_shown(to, heard, limits.after, Some(slept), &|| {})
    }

    /// `to` was brought forward: until its first frame is on the screen, `after`
    /// at most. Err: why it is not to stay.
    ///
    /// `change`: it is a change, which a sleep and a sign-out end; where it was
    /// when that one began. A sign-in is not ended for either: `looks`, run
    /// again and again, sees to its sleep.
    fn is_shown(&self, to: &Spoke, heard: &Answers, after: Duration, change: Option<Mark>, looks: &dyn Fn()) -> Result<(), &'static str> {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return Err("error") };
        let all = Instant::now() + after;
        let mut next = Instant::now() + limits.brought;
        loop {
            looks();
            if change.is_some_and(|slept| screens.sleeps().has_come(slept)) {
                return Err("sleep");
            }
            // Also while it says nothing.
            if change.is_some() && is_leaving(screens.as_ref(), to) {
                return Err("closing");
            }
            let until = next.min(all);
            match heard.next(until.min(Instant::now() + LOOK)) {
                // Not with somebody else in front, or nobody. A question with no
                // answer sends no one back who is on the screen.
                Some(Word::Shown) => {
                    if change.is_some() && is_leaving(screens.as_ref(), to) {
                        return Err("closing");
                    }
                    let front = screens.front(screens.sleeps().ends(Instant::now() + limits.asking));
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

/// Of the time a sleep leaves a change, what the sign-in screen is left.
const FOR_SCREEN: Duration = Duration::from_secs(1);

/// The account of this compositor's person is being signed out, or has been.
fn is_leaving(screens: &dyn Screens, of: &Spoke) -> bool {
    matches!(&of.who, Who::Person(user) if matches!(screens.state(user), None | Some("closing" | "inactive")))
}

const BUSY: &str = r#"{"answer":"busy"}"#;

/// `picked`: keys count right after its first frame. `user`, to the sign-in
/// screen: who was picked. Nothing says who asked.
fn get_ready(change: u64, is_picked: bool, user: Option<&str>) -> String {
    let mut line = json!({"say": "get_ready", "change": change, "picked": is_picked});
    if let Some(user) = user {
        line["user"] = json!(user);
    }
    line.to_string()
}

fn unavailable(reason: &str) -> String {
    json!({"answer": "unavailable", "reason": reason}).to_string()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn an_answer_counts_from_the_one_that_is_brought_forward_under_the_changes_number() {
        let sessions = Sessions::default();
        // Before any change, and with another's number: nothing to hear it.
        sessions.heard("2", 7, Word::Drawn);
        let making = sessions.begin(Some("2")).unwrap();
        let n = making.change;
        assert!(sessions.begin(Some("2")).is_none(), "one at a time");
        for (session, change) in [("3", n), ("1", n), ("2", n - 1), ("2", n + 1)] {
            sessions.heard(session, change, Word::Shown);
        }
        sessions.heard("2", n, Word::Drawn);
        assert_eq!(*making.heard.waiting(), [Word::Drawn]);
        drop(making);
        assert!(sessions.begin(Some("2")).is_some_and(|m| m.change > n));
    }

    #[test]
    fn a_word_said_again_and_again_fills_nothing() {
        let sessions = Sessions::default();
        let making = sessions.begin(Some("2")).unwrap();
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
        greeter: Arc<Mutex<Unit>>,
        /// Nobody is signed in.
        is_empty: bool,
        rules_take: Duration,
        sleeps: Arc<Sleeps>,
        /// Whose account is in another state than at the start.
        states: Arc<Mutex<Vec<(&'static str, &'static str)>>>,
        /// The switch to 2 is refused, as the computer is about to sleep.
        is_refused_for_sleep: bool,
        /// The word of a sleep comes as a change writes the rules' note.
        is_sleeping_at_note: bool,
        /// Whom the rules were told of, after a change.
        told: Arc<Mutex<Vec<Option<String>>>>,
        /// The ends of what was asked for.
        ends: Arc<Mutex<Vec<Instant>>>,
    }

    /// The sign-in screen's.
    #[derive(Default)]
    struct Unit {
        session: Option<&'static str>,
        did: Vec<String>,
        /// The rules' note is there.
        is_noted: bool,
    }

    impl Fake {
        fn unit(&self) -> Vec<String> {
            self.greeter.lock().unwrap().did.clone()
        }
        fn is_noted(&self) -> bool {
            self.greeter.lock().unwrap().is_noted
        }
        fn waits_for_unit(&self, what: &str) {
            let end = Instant::now() + HEARD;
            while !self.unit().iter().any(|s| s == what) {
                assert!(Instant::now() < end, "never: {what}");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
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
        fn sign_in_screen(&self, end: Instant) -> bool {
            self.ends.lock().unwrap().push(end);
            let mut f = self.seat.lock().unwrap();
            f.1.push("the sign-in screen".into());
            f.0 = "the sign-in screen".into();
            true
        }
        fn activate(&self, session: &str, end: Instant) -> bool {
            self.ends.lock().unwrap().push(end);
            let mut f = self.seat.lock().unwrap();
            f.1.push(session.into());
            if session == "2" && self.is_refused_for_sleep {
                self.sleeps.comes();
                return false;
            }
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
        fn start_sign_in_screen(&self, _: Instant) {
            self.greeter.lock().unwrap().did.push("start".into());
        }
        fn greeter(&self, _: Instant) -> Option<String> {
            self.greeter.lock().unwrap().session.map(String::from)
        }
        fn ask_rules(&self) {
            assert!(!self.is_noted(), "beside their note they leave it as it is");
            let front = self.now();
            self.greeter.lock().unwrap().did.push(rules(&front));
            std::thread::sleep(self.rules_take);
        }
        fn tell_rules(&self, user: Option<&str>) {
            assert!(!self.is_noted(), "beside their note they leave it as it is");
            self.told.lock().unwrap().push(user.map(String::from));
        }
        fn changing(&self, is_under_way: bool) {
            if is_under_way && self.is_sleeping_at_note {
                self.sleeps.comes();
            }
            self.greeter.lock().unwrap().is_noted = is_under_way;
        }
        fn sleeps(&self) -> &Arc<Sleeps> {
            &self.sleeps
        }
        fn state(&self, user: &str) -> Option<&'static str> {
            if let Some((_, state)) = self.states.lock().unwrap().iter().find(|(name, _)| *name == user) {
                return Some(state);
            }
            match user {
                "mei" | "tom" => Some("active"),
                "gone" => Some("closing"),
                "sam" => Some("inactive"),
                _ => None,
            }
        }
        fn is_anybody_in(&self) -> bool {
            std::thread::sleep(self.slow);
            !self.is_empty
        }
    }

    /// As of now, on a computer that has not slept.
    fn seat_mark() -> Mark {
        Sleeps::default().mark()
    }

    /// Longer than a busy machine needs, and than a test waits for a line
    /// (`HEARD`): the test of a limit makes that one short.
    pub const AMPLE: Limits = Limits {
        before: Duration::from_secs(60),
        drawn: Duration::from_secs(60),
        brought: Duration::from_secs(60),
        step: Duration::from_secs(60),
        after: Duration::from_secs(120),
        late: Duration::from_secs(3),
        screen: Duration::from_secs(60),
        asking: Duration::from_secs(2),
        start: Duration::from_secs(60),
        speaks: Duration::from_secs(60),
        opens: Duration::from_secs(60),
        signs_in: Duration::from_secs(60),
    };
    const HEARD: Duration = Duration::from_secs(20);
    const SHORT: Duration = Duration::from_millis(300);

    /// They stop a sign-in screen only behind a person's session.
    fn rules(front: &str) -> String {
        format!("the rules look, with {front} in front")
    }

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
            let who = if name == "the sign-in screen" { Who::Greeter } else { Who::Person(name.into()) };
            sessions.spoke(session, who, 1, &out);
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
        let making = sessions.begin(Some("2")).unwrap();
        making.heard.put(Word::Drawn);
        assert_eq!(sessions.gets_ready(&mei.spoke, &tom.spoke, &making, None, None, seat_mark(), Instant::now()), Err("silent"));
        tom.heard_nothing();
    }

    #[test]
    fn the_connection_that_the_other_has_now_is_told_to_get_ready() {
        let (sessions, _, mei, tom) = two();
        let making = sessions.begin(Some("2")).unwrap();
        // It connects anew after the change has looked for it.
        tom.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        let mut now = Screen::new(&sessions, "2", "tom");
        making.heard.put(Word::Drawn);
        assert_eq!(sessions.gets_ready(&mei.spoke, &tom.spoke, &making, None, None, seat_mark(), Instant::now() + HEARD), Ok(()));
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
                               (Some("nobody"), "account")] {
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
        sessions.bring_back(&mei.spoke, &tom.spoke, seat.sleeps.mark());
        assert_eq!(seat.now(), "1");
    }

    #[test]
    fn either_is_known_with_the_session_that_a_crash_has_given_them() {
        // The one who asked has a new one, the other has, or both.
        for (hers, his) in [("4", "2"), ("1", "5"), ("4", "5")] {
            let (sessions, seat, mei, tom) = two();
            *seat.now.lock().unwrap() = vec![("mei", Some(hers)), ("tom", Some(his))];
            seat.set(his);
            sessions.bring_back(&mei.spoke, &tom.spoke, seat.sleeps.mark());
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
            sessions.bring_back(&mei.spoke, &tom.spoke, seat.sleeps.mark());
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

    /// Which desktops can be brought is in the sign-in screen's list.
    #[test]
    fn a_desktop_that_connects_or_leaves_rings_the_list() {
        use crate::changed::tests::rings;
        let (sessions, _, old, _) = two();
        assert_eq!(rings(|| sessions.spoke("1", Who::Person("mei".into()), 1, &old.spoke.out)), 1);
        assert_eq!(rings(|| sessions.gone(&old.spoke.out)), 1);
    }

    #[test]
    fn a_connection_that_is_gone_takes_no_place_of_the_one_that_came_after() {
        let (sessions, _, old, _) = two();
        old.lines.get_ref().shutdown(Shutdown::Both).unwrap();
        let new = Screen::new(&sessions, "1", "mei");
        // Its `people` is read only now.
        sessions.spoke("1", Who::Person("mei".into()), 1, &old.spoke.out);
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

    /// The sign-in screen has the session 7.
    /// Where a change stands as a sleep or a sign-out comes into it.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum At {
        BeforeSwitch,
        Switched,
        SettingUp,
    }

    /// Mei asks for Tom, and the change stands there: its number.
    fn stands_at(at: At, sessions: &Arc<Sessions>, seat: &Fake, mei: &mut Screen, tom: &mut Screen) -> u64 {
        let n = asks(sessions, mei, tom);
        if at != At::BeforeSwitch {
            sessions.heard("2", n, Word::Drawn);
            seat.waits_for("2");
        }
        if at == At::SettingUp {
            sessions.heard("2", n, Word::SettingUp);
        }
        n
    }

    #[test]
    fn a_sleep_ends_a_change_wherever_it_stands() {
        for at in [At::BeforeSwitch, At::Switched, At::SettingUp] {
            // Announced, or only seen by the clock.
            for is_announced in [true, false] {
                let (sessions, seat, mut mei, mut tom) = two();
                let n = stands_at(at, &sessions, &seat, &mut mei, &mut tom);
                match is_announced {
                    true => seat.sleeps.comes(),
                    false => seat.sleeps.has_slept_unannounced(),
                }
                assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "sleep"}), "{at:?}");
                assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
                // The one who asked is in front again. Where the computer has slept
                // already, nobody is brought forward: the other's screen is locked.
                let is_left = !is_announced && at != At::BeforeSwitch;
                assert_eq!(seat.now(), if is_left { "2" } else { "1" }, "{at:?} {is_announced}");
                let asked: &[&str] = match at {
                    At::BeforeSwitch => &[],
                    _ if is_left => &["2"],
                    _ => &["2", "1"],
                };
                assert_eq!(seat.asked(), asked, "{at:?} {is_announced}");
                is_over(&sessions);
            }
        }
    }

    #[test]
    fn a_change_that_fails_as_a_sleep_comes_is_given_up_for_the_sleep() {
        let seat = Fake { is_refused_for_sleep: true, ..Fake::default() };
        let (sessions, seat, mut mei, mut tom) = two_on(seat, Limits { late: SHORT, ..AMPLE });
        let n = stands_at(At::Switched, &sessions, &seat, &mut mei, &mut tom);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "sleep"}));
    }

    #[test]
    fn nothing_begins_as_the_computer_is_about_to_sleep() {
        let (sessions, seat, mut mei, mut tom) = two();
        seat.sleeps.comes();
        sessions.change(mei.spoke.clone(), Some("tom"));
        assert_eq!(mei.hears(), json!({"answer": "unavailable", "reason": "sleep"}));
        tom.heard_nothing();
        // After the wake it does, by a new press.
        is_over(&sessions);
        seat.sleeps.is_over();
        asks(&sessions, &mut mei, &mut tom);
    }

    #[test]
    fn a_sleep_waits_until_the_one_who_asked_has_heard_that_the_change_is_over() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = stands_at(At::BeforeSwitch, &sessions, &seat, &mut mei, &mut tom);
        let began = Instant::now();
        // It waits while the change runs.
        seat.sleeps.wait_free(SHORT);
        assert!(began.elapsed() >= SHORT);
        seat.sleeps.comes();
        seat.sleeps.wait_free(HEARD);
        assert!(began.elapsed() < HEARD);
        // Said already: it is there to be read at once.
        mei.lines.get_ref().set_nonblocking(true).unwrap();
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "sleep"}));
    }

    #[test]
    fn once_a_sleep_is_near_all_of_coming_back_has_one_end() {
        // The switch back is refused again and again, and the time to come back
        // and the sign-in screen's are long.
        let seat = Fake { refuses: usize::MAX, ..Fake::default() };
        let (sessions, seat, mei, tom) = two_on(seat, Limits { late: AMPLE.before, ..AMPLE });
        seat.set("2");
        let slept = seat.sleeps.mark();
        seat.sleeps.comes();
        let began = Instant::now();
        sessions.bring_back(&mei.spoke, &tom.spoke, slept);
        assert!(began.elapsed() < sleep::ENDS, "{:?}", began.elapsed());
        assert_eq!(seat.asked().last().map(String::as_str), Some("the sign-in screen"));
        let ends = seat.ends.lock().unwrap().clone();
        assert!(ends.iter().all(|e| *e <= began + sleep::ENDS), "{ends:?}");
        // With time left for the sign-in screen.
        assert!(*ends.last().unwrap() > Instant::now());
    }

    #[test]
    fn nothing_is_started_or_switched_once_a_sleep_has_come() {
        let (sessions, seat, mei, tom) = two();
        let making = sessions.begin(Some("2")).unwrap();
        let slept = seat.sleeps.mark();
        seat.sleeps.comes();
        let end = Instant::now() + HEARD;
        assert_eq!(sessions.shows(&tom.spoke, &making.heard, slept, end), Err("sleep"));
        assert!(seat.asked().is_empty());
        assert_eq!(sessions.greeter(&mei.spoke, &making, slept, end).err(), Some("sleep"));
        assert!(seat.unit().is_empty());
    }

    #[test]
    fn a_change_whose_one_in_front_is_not_asked_for_holds_no_sleep_up() {
        // Long, so that a busy machine does not end the refusal before the look.
        let asking = Duration::from_secs(5);
        let (sessions, seat, _mei, mut tom) = two_on(Fake::default(), Limits { asking, ..AMPLE });
        sessions.change(tom.spoke.clone(), Some("mei"));
        let began = Instant::now();
        std::thread::sleep(asking / 4);
        seat.sleeps.wait_free(HEARD);
        assert!(began.elapsed() < asking / 2);
        assert_eq!(tom.hears(), json!({"answer": "unavailable", "reason": "error"}));
    }

    #[test]
    fn the_sign_in_screen_comes_where_the_one_who_asked_is_not_switched_back_to() {
        let seat = Fake { refuses: usize::MAX, ..Fake::default() };
        let (sessions, seat, mei, tom) = two_on(seat, Limits { late: SHORT, ..AMPLE });
        seat.set("2");
        sessions.bring_back(&mei.spoke, &tom.spoke, seat.sleeps.mark());
        assert_eq!(seat.now(), "the sign-in screen");
    }

    #[test]
    fn a_sign_out_ends_a_change_that_waits_without_a_word_of_the_other() {
        // Waiting for `drawn`, and for the first frame: a minute each here.
        for (at, user, reason) in [(At::BeforeSwitch, "mei", "error"), (At::BeforeSwitch, "tom", "closing"), (At::Switched, "tom", "closing")] {
            let (sessions, seat, mut mei, mut tom) = two();
            let n = stands_at(at, &sessions, &seat, &mut mei, &mut tom);
            seat.states.lock().unwrap().push((user, "closing"));
            assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": reason}), "{at:?} {user}");
            is_over(&sessions);
            // The rules are told of who leaves, after the change.
            let end = Instant::now() + HEARD;
            while seat.told.lock().unwrap().is_empty() {
                assert!(Instant::now() < end, "the rules were not told");
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(*seat.told.lock().unwrap(), [Some(user.to_string())], "{at:?}");
        }
    }

    #[test]
    fn one_who_is_being_signed_out_is_not_switched_back_to() {
        let (sessions, seat, mei, tom) = two_on(Fake::default(), Limits { late: SHORT, ..AMPLE });
        seat.set("2");
        seat.states.lock().unwrap().push(("mei", "closing"));
        sessions.bring_back(&mei.spoke, &tom.spoke, seat.sleeps.mark());
        assert_eq!(seat.asked(), ["the sign-in screen"]);
    }

    #[test]
    fn a_sign_out_ends_the_wait_for_the_sign_in_screen() {
        let (sessions, seat, mei, _tom) = two();
        let making = sessions.begin(None).unwrap();
        seat.states.lock().unwrap().push(("mei", "closing"));
        let went = sessions.greeter(&mei.spoke, &making, seat.sleeps.mark(), Instant::now() + SHORT);
        assert_eq!(went.err(), Some("error"));
    }

    #[test]
    fn the_end_of_every_change_is_told_to_the_screen_rules() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = stands_at(At::Switched, &sessions, &seat, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Shown);
        assert_eq!(mei.hears(), json!({"answer": "done", "change": n}));
        let end = Instant::now() + HEARD;
        while seat.told.lock().unwrap().is_empty() {
            assert!(Instant::now() < end, "the rules were not told");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(*seat.told.lock().unwrap(), [None]);
    }

    #[test]
    fn a_sleep_waits_for_a_sign_ins_desktop_which_is_locked_where_one_comes_before_it_is_shown() {
        let (sessions, seat, _mei, _tom) = two();
        let mut sam = Screen::new(&sessions, "3", "sam");
        let theirs = sessions.clone();
        let told = std::thread::spawn(move || {
            let n = sam.hears()["change"].as_u64().unwrap();
            theirs.heard("3", n, Word::WillOpen);
            (sam, n)
        });
        let opening = sessions.opens("sam", &|| false).unwrap();
        let (mut sam, n) = told.join().unwrap();
        opening.comes();
        let began = Instant::now();
        // It is held up while the desktop has no first frame.
        seat.sleeps.wait_free(SHORT);
        assert!(began.elapsed() >= SHORT);
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(SHORT);
                seat.sleeps.has_slept_unannounced();
                assert_eq!(sam.hears(), json!({"say": "lock", "change": n}));
                sessions.heard("3", n, Word::Shown);
            });
            seat.set("3");
            assert!(opening.is_shown());
        });
        seat.sleeps.wait_free(HEARD);
        assert!(began.elapsed() < HEARD);
    }

    #[test]
    fn a_line_that_is_taken_a_little_at_a_time_has_one_end() {
        let (near, far) = UnixStream::pair().unwrap();
        let write = Duration::from_millis(400);
        let out = Out::new(&far, pidfd(std::process::id()), write).unwrap();
        let reads = std::thread::spawn(move || {
            let (mut near, mut some) = (near, vec![0; 65536]);
            while matches!(std::io::Read::read(&mut near, &mut some), Ok(n) if n > 0) {
                std::thread::sleep(write / 4);
            }
        });
        let began = Instant::now();
        assert!(!out.say(&"x".repeat(16 << 20)));
        assert!(began.elapsed() < write * 3, "{:?}", began.elapsed());
        reads.join().unwrap();
    }

    #[test]
    fn the_newest_connection_is_the_one_of_a_person() {
        let (sessions, _, _mei, tom) = two();
        let newer = Screen::new(&sessions, "9", "tom");
        assert_eq!(sessions.of(&Who::Person("tom".into())).unwrap().session, "9");
        // The same for a question, which a later version of the line can be put.
        let who = || Who::Person("tom".into());
        sessions.spoke("2", who(), question::VERSION, &tom.spoke.out);
        sessions.spoke("9", who(), question::VERSION, &newer.spoke.out);
        sessions.spoke("2", who(), question::VERSION, &tom.spoke.out);
        let taken = sessions.state().takes_questions(|s| s.who == who()).unwrap();
        assert!(Arc::ptr_eq(&taken, &tom.spoke.out));
    }

    #[test]
    fn after_a_wake_the_others_locked_screen_is_left_where_it_is() {
        let (sessions, seat, mei, tom) = two();
        let slept = seat.sleeps.mark();
        seat.sleeps.has_slept_unannounced();
        seat.set("2");
        sessions.bring_back(&mei.spoke, &tom.spoke, slept);
        assert_eq!((seat.now().as_str(), seat.asked().len()), ("2", 0));
        // Where nobody is there, the sign-in screen, which is nobody's desktop.
        for front in ["", "?"] {
            seat.seat.lock().unwrap().1.clear();
            seat.set(front);
            sessions.bring_back(&mei.spoke, &tom.spoke, slept);
            assert_eq!(seat.asked(), ["the sign-in screen"], "{front:?}");
        }
    }

    /// A process that stands for a session's leader, until it is ended.
    fn leader() -> std::process::Child {
        std::process::Command::new("sleep").arg("60").spawn().unwrap()
    }

    fn end(mut leader: std::process::Child) {
        leader.kill().unwrap();
        leader.wait().unwrap();
    }

    /// `two`, each with a leader of their own that can be ended.
    fn two_led() -> (Arc<Sessions>, Fake, Screen, Screen, std::process::Child, std::process::Child) {
        let (sessions, seat, _, _) = two();
        let (hers, his) = (leader(), leader());
        let (mei, tom) = (Screen::led(&sessions, "1", "mei", hers.id()), Screen::led(&sessions, "2", "tom", his.id()));
        (sessions, seat, mei, tom, hers, his)
    }

    #[test]
    fn nobody_is_brought_forward_where_either_is_signed_out_before_the_switch() {
        // The one who asked, the other, both; their session has ended.
        for (is_hers, is_his) in [(true, false), (false, true), (true, true)] {
            let (sessions, seat, mut mei, mut tom, hers, his) = two_led();
            let n = stands_at(At::BeforeSwitch, &sessions, &seat, &mut mei, &mut tom);
            let began = Instant::now();
            let hers = if is_hers { end(hers); None } else { Some(hers) };
            let his = if is_his { end(his); None } else { Some(his) };
            // At once: `drawn`'s limit is a minute here.
            is_over(&sessions);
            assert!(began.elapsed() < AMPLE.drawn / 2);
            assert!(seat.asked().is_empty());
            if !is_hers {
                assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
            }
            if !is_his {
                assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
            }
            hers.into_iter().chain(his).for_each(end);
        }
    }

    #[test]
    fn nobody_is_brought_forward_once_a_sign_out_of_either_has_begun() {
        // Their programs still run, and `drawn` comes all the same.
        for (user, reason) in [("mei", "error"), ("tom", "closing")] {
            let (sessions, seat, mut mei, mut tom) = two();
            let n = stands_at(At::BeforeSwitch, &sessions, &seat, &mut mei, &mut tom);
            seat.states.lock().unwrap().push((user, "closing"));
            sessions.heard("2", n, Word::Drawn);
            assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": reason}), "{user}");
            assert!(seat.asked().is_empty());
        }
    }

    #[test]
    fn the_one_who_asked_comes_back_where_the_others_sign_out_has_begun_at_their_first_frame() {
        let (sessions, seat, mut mei, mut tom) = two();
        let n = stands_at(At::Switched, &sessions, &seat, &mut mei, &mut tom);
        seat.states.lock().unwrap().push(("tom", "closing"));
        sessions.heard("2", n, Word::Shown);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "closing"}));
        assert_eq!(seat.now(), "1");
    }

    #[test]
    fn a_change_goes_on_where_the_one_who_asked_is_signed_out_after_the_switch() {
        let (sessions, seat, mut mei, mut tom, hers, his) = two_led();
        let n = stands_at(At::Switched, &sessions, &seat, &mut mei, &mut tom);
        end(hers);
        sessions.heard("2", n, Word::Shown);
        is_over(&sessions);
        assert_eq!((seat.now().as_str(), seat.asked()), ("2", vec!["2".to_string()]));
        tom.heard_nothing();
        end(his);
    }

    #[test]
    fn the_sign_in_screen_comes_where_both_are_signed_out_after_the_switch() {
        let (sessions, seat, mut mei, mut tom, hers, his) = two_led();
        stands_at(At::Switched, &sessions, &seat, &mut mei, &mut tom);
        *seat.now.lock().unwrap() = vec![("mei", None), ("tom", None)];
        end(hers);
        seat.set("");
        end(his);
        seat.waits_for("the sign-in screen");
        is_over(&sessions);
        assert_eq!(seat.now(), "the sign-in screen");
    }

    #[test]
    fn the_sign_in_screen_stays_where_the_one_it_asked_for_is_signed_out_after_the_switch() {
        let (sessions, seat, _mei, mut tom, hers, his) = two_led();
        let mut g = greeter_in_front(&sessions, &seat);
        sessions.change(g.spoke.clone(), Some("tom"));
        let n = g.hears()["change"].as_u64().unwrap();
        assert_eq!(tom.hears(), json!({"say": "get_ready", "change": n, "picked": true}));
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        end(his);
        assert_eq!(g.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
        assert_eq!(seat.now(), "7");
        end(hers);
    }

    #[test]
    fn a_desktop_is_not_told_to_open_over_a_sleep() {
        let (sessions, seat, _mei, _tom) = two();
        let mut sam = Screen::new(&sessions, "3", "sam");
        // Announced: it is not told.
        seat.sleeps.comes();
        assert!(sessions.opens("sam", &|| false).is_none());
        sam.heard_nothing();
        seat.sleeps.is_over();
        // Told, and the computer sleeps before it comes: what that gave is taken back.
        let theirs = sessions.clone();
        let told = std::thread::spawn(move || {
            let n = sam.hears()["change"].as_u64().unwrap();
            theirs.heard("3", n, Word::WillOpen);
            (sam, n)
        });
        let opening = sessions.opens("sam", &|| false).unwrap();
        let (mut sam, n) = told.join().unwrap();
        seat.sleeps.has_slept_unannounced();
        opening.comes();
        assert_eq!(sam.hears(), json!({"say": "lock", "change": n}));
    }

    fn greeter(sessions: &Sessions, seat: &Fake) -> Screen {
        seat.greeter.lock().unwrap().session = Some("7");
        Screen::new(sessions, "7", "the sign-in screen")
    }

    /// The same, in front, with what it hears first read.
    fn greeter_in_front(sessions: &Sessions, seat: &Fake) -> Screen {
        let mut g = greeter(sessions, seat);
        assert_eq!(g.hears()["say"], "get_ready");
        seat.set("7");
        g
    }

    /// Mei asks for the sign-in screen, which runs: the number, once it has heard of
    /// the change. Before that no word of its counts.
    fn asks_for_the_screen(sessions: &Arc<Sessions>, mei: &mut Screen, g: &mut Screen) -> u64 {
        assert_eq!(g.hears()["picked"], false);
        sessions.change(mei.spoke.clone(), None);
        let n = mei.hears()["change"].as_u64().unwrap();
        assert_eq!(g.hears(), json!({"say": "get_ready", "change": n, "picked": true}));
        n
    }

    fn is_over(sessions: &Sessions) {
        let end = Instant::now() + HEARD;
        while sessions.state().running.is_some() || !sessions.state().pending.is_empty() {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn the_sign_in_screen_comes_for_no_name_and_for_one_who_has_no_desktop() {
        for user in [None, Some("sam")] {
            let (sessions, seat, mut mei, mut tom) = two();
            sessions.change(mei.spoke.clone(), user);
            let n = mei.hears()["change"].as_u64().unwrap();
            seat.waits_for_unit("start");
            assert!(seat.is_noted());
            // Its first word on this socket: only the change's, with whom was
            // picked and nothing of who asked.
            let mut g = greeter(&sessions, &seat);
            let mut line = json!({"say": "get_ready", "change": n, "picked": true});
            if let Some(user) = user {
                line["user"] = json!(user);
            }
            assert_eq!(g.hears(), line);
            assert!(seat.asked().is_empty(), "nothing before drawn");
            sessions.heard("7", n, Word::Drawn);
            seat.waits_for("7");
            sessions.heard("7", n, Word::Shown);
            assert_eq!(mei.hears(), json!({"answer": "done", "change": n}));
            is_over(&sessions);
            assert_eq!((seat.unit(), seat.is_noted()), (vec!["start".to_string()], false), "it stays, in front");
            g.heard_nothing();
            tom.heard_nothing();
            // It has been told, also on a connection that it makes anew.
            greeter(&sessions, &seat).heard_nothing();
        }
    }

    #[test]
    fn a_sign_in_screen_that_a_change_was_to_tell_is_told_once_that_is_over() {
        // It speaks only when the change has been given up and holds its place still.
        let limits = Limits { start: SHORT, ..AMPLE };
        let (sessions, seat, mut mei, _tom) = two_on(Fake { rules_take: Duration::from_secs(3), ..Fake::default() }, limits);
        sessions.change(mei.spoke.clone(), None);
        mei.hears();
        assert_eq!(mei.hears()["reason"], "start");
        seat.waits_for_unit(&rules("1"));
        let mut g = greeter(&sessions, &seat);
        assert!(sessions.state().running.is_some() && sessions.state().greeted.is_none(), "not while the place is held");
        let first = g.hears();
        assert_eq!((&first["say"], &first["picked"]), (&json!("get_ready"), &json!(false)));
        g.heard_nothing();
        // Or it has spoken before the change is given up, which has chosen it or not.
        for is_chosen in [false, true] {
            let (sessions, seat, mut mei, _tom) = two();
            let making = sessions.begin(None).unwrap();
            if is_chosen {
                making.brings("7");
            }
            let mut g = greeter(&sessions, &seat);
            g.heard_nothing();
            drop(making);
            // As at the end of every change, here of one that comes to nothing.
            sessions.change(mei.spoke.clone(), Some("nobody"));
            assert_eq!(mei.hears()["reason"], "account");
            assert_eq!(g.hears()["picked"], false);
            g.heard_nothing();
        }
    }

    #[test]
    fn a_sign_in_screen_that_speaks_twice_at_once_is_told_once() {
        // The first connection stays, or ends before the line is said on it.
        for stays in [true, false] {
            let (sessions, seat, _mei, _tom) = two_on(Fake { slow: Duration::from_secs(1), ..Fake::default() }, AMPLE);
            seat.greeter.lock().unwrap().session = Some("7");
            let (near, far) = UnixStream::pair().unwrap();
            near.set_read_timeout(Some(HEARD)).unwrap();
            let out = Arc::new(Out::new(&far, pidfd(std::process::id()), WRITE).unwrap());
            let theirs = sessions.clone();
            let first = std::thread::spawn(move || theirs.spoke("7", Who::Greeter, 1, &out));
            let end = Instant::now() + HEARD;
            while sessions.state().greeted.is_none() {
                assert!(Instant::now() < end);
                std::thread::sleep(Duration::from_millis(1));
            }
            let near = stays.then_some(near);
            let mut again = greeter(&sessions, &seat);
            first.join().unwrap();
            if let Some(near) = near {
                let mut line = String::new();
                BufReader::new(near).read_line(&mut line).unwrap();
                assert!(line.contains("get_ready"));
            } else {
                assert_eq!(again.hears()["say"], "get_ready");
            }
            again.heard_nothing();
        }
    }

    #[test]
    fn only_a_sign_in_screen_that_was_stopped_has_its_starts_counted_anew() {
        for state in ["active", "activating", "deactivating", "failed", ""] {
            assert!(!counts_anew(Some(state)), "{state}");
        }
        assert!(counts_anew(Some("inactive")) && !counts_anew(None));
    }

    #[test]
    fn a_sign_in_screen_that_runs_is_asked_as_a_desktop_is() {
        let (sessions, seat, mut mei, _tom) = two_on(Fake::default(), Limits { drawn: SHORT, ..AMPLE });
        let mut g = greeter(&sessions, &seat);
        let n = asks_for_the_screen(&sessions, &mut mei, &mut g);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert_eq!(g.hears(), json!({"say": "lock", "change": n}));
        seat.waits_for_unit(&rules("1"));
        assert_eq!(seat.unit().len(), 1, "not started");
    }

    #[test]
    fn a_sign_in_screen_that_does_not_draw_is_given_up_and_stopped() {
        // It never says a word, or says `people` and then no more.
        for speaks in [false, true] {
            let (sessions, seat, mut mei, _tom) = two_on(Fake::default(), Limits { start: Duration::from_secs(1), ..AMPLE });
            sessions.change(mei.spoke.clone(), Some("sam"));
            let n = mei.hears()["change"].as_u64().unwrap();
            seat.waits_for_unit("start");
            let g = speaks.then(|| greeter(&sessions, &seat));
            assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "start"}));
            // She was in front all the while.
            assert_eq!((seat.now().as_str(), seat.asked().len()), ("1", 0));
            seat.waits_for_unit(&rules("1"));
            is_over(&sessions);
            assert!(!seat.is_noted());
            if let Some(mut g) = g {
                assert_eq!(g.hears()["say"], "get_ready");
                assert_eq!(g.hears(), json!({"say": "lock", "change": n}));
            }
        }
    }

    #[test]
    fn a_sign_in_screen_that_shows_no_frame_goes_only_once_somebody_is_in_front_again() {
        // The one who asked is still there, or has no session any more.
        for is_there in [true, false] {
            let limits = Limits { brought: SHORT, late: Duration::from_secs(1), ..AMPLE };
            let (sessions, seat, mut mei, _tom) = two_on(Fake::default(), limits);
            let mut g = greeter(&sessions, &seat);
            let n = asks_for_the_screen(&sessions, &mut mei, &mut g);
            if !is_there {
                *seat.now.lock().unwrap() = vec![("mei", None)];
            }
            sessions.heard("7", n, Word::Drawn);
            seat.waits_for("7");
            assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
            let front = if is_there { "1" } else { "the sign-in screen" };
            seat.waits_for_unit(&rules(front));
            is_over(&sessions);
            assert_eq!((seat.now().as_str(), seat.unit().len()), (front, 1));
        }
    }

    #[test]
    fn a_sign_in_screen_left_behind_a_third_person_is_for_the_rules() {
        // They come forward before the switch, or after it.
        for is_switched in [false, true] {
            let (sessions, seat, mut mei, _tom) = two_on(Fake::default(), Limits { brought: SHORT, ..AMPLE });
            let mut g = greeter(&sessions, &seat);
            let n = asks_for_the_screen(&sessions, &mut mei, &mut g);
            if !is_switched {
                seat.set("9");
            }
            sessions.heard("7", n, Word::Drawn);
            if is_switched {
                seat.waits_for("7");
                seat.set("9");
            }
            assert_eq!(mei.hears()["answer"], "back");
            seat.waits_for_unit(&rules("9"));
            assert_eq!((seat.now().as_str(), seat.unit().len()), ("9", 1));
        }
        // It asked for somebody itself.
        let (sessions, seat, _mei, _tom) = two();
        let mut g = greeter_in_front(&sessions, &seat);
        sessions.change(g.spoke.clone(), Some("tom"));
        let n = g.hears()["change"].as_u64().unwrap();
        seat.set("9");
        sessions.heard("2", n, Word::Drawn);
        assert_eq!(g.hears()["answer"], "back");
        seat.waits_for_unit(&rules("9"));
        assert_eq!((seat.now().as_str(), seat.unit().len()), ("9", 1));
    }

    #[test]
    fn somebody_signed_in_is_brought_from_the_sign_in_screen_which_is_stopped_after() {
        // Slow, so that what is said right after `drawn` is there before the switch.
        let slow = Fake { slow: SHORT, ..Fake::default() };
        let (sessions, seat, _mei, mut tom) = two_on(slow, Limits { asking: AMPLE.before, ..AMPLE });
        let mut g = greeter_in_front(&sessions, &seat);
        sessions.change(g.spoke.clone(), Some("tom"));
        let n = g.hears()["change"].as_u64().unwrap();
        assert_eq!(tom.hears(), json!({"say": "get_ready", "change": n, "picked": true}));
        sessions.heard("2", n, Word::Drawn);
        sessions.heard("2", n, Word::Shown);
        // That one does not count: the change goes on waiting for one after the switch.
        seat.waits_for("2");
        std::thread::sleep(SHORT * 3);
        assert!(sessions.state().running.is_some() && seat.unit().is_empty());
        sessions.heard("2", n, Word::Shown);
        assert_eq!(g.hears(), json!({"answer": "done", "change": n}));
        seat.waits_for_unit(&rules("2"));
        is_over(&sessions);
        assert_eq!((seat.asked(), seat.is_noted()), (vec!["2".to_string()], false));
    }

    #[test]
    fn the_sign_in_screen_comes_back_and_stays_where_the_one_it_asked_for_does_not_come() {
        for draws in [false, true] {
            let limits = Limits { drawn: if draws { AMPLE.drawn } else { SHORT }, brought: SHORT, ..AMPLE };
            let (sessions, seat, _mei, mut tom) = two_on(Fake::default(), limits);
            let mut g = greeter_in_front(&sessions, &seat);
            sessions.change(g.spoke.clone(), Some("tom"));
            let n = g.hears()["change"].as_u64().unwrap();
            assert_eq!(tom.hears()["say"], "get_ready");
            if draws {
                sessions.heard("2", n, Word::Drawn);
            }
            assert_eq!(g.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
            assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
            is_over(&sessions);
            assert_eq!((seat.now().as_str(), seat.unit()), ("7", vec![rules("7")]));
        }
    }

    #[test]
    fn nothing_begins_until_the_sign_in_screen_behind_is_gone() {
        let (sessions, seat, _mei, mut tom) = two_on(Fake { rules_take: Duration::from_secs(3), ..Fake::default() }, AMPLE);
        let mut g = greeter_in_front(&sessions, &seat);
        sessions.change(g.spoke.clone(), Some("tom"));
        let n = g.hears()["change"].as_u64().unwrap();
        assert_eq!(tom.hears()["say"], "get_ready");
        sessions.heard("2", n, Word::Drawn);
        seat.waits_for("2");
        sessions.heard("2", n, Word::Shown);
        assert_eq!(g.hears()["answer"], "done");
        seat.waits_for_unit(&rules("2"));
        let began = Instant::now();
        // The turn, and the change's place.
        assert!(sessions.changes.as_ref().unwrap().turn.try_lock().is_err() && sessions.state().running.is_some());
        sessions.change(tom.spoke.clone(), None);
        assert_eq!(tom.hears(), json!({"answer": "busy"}));
        is_over(&sessions);
        assert!(began.elapsed() > Duration::from_secs(1), "both until the rules have looked");
        assert_eq!(seat.unit().len(), 1);
    }

    #[test]
    fn the_sign_in_screen_can_ask_only_for_one_who_has_a_desktop() {
        let (sessions, seat, _mei, _tom) = two();
        let mut g = greeter_in_front(&sessions, &seat);
        for (user, reason) in [(None, "error"), (Some("sam"), "error"), (Some("gone"), "closing"), (Some("nobody"), "account")] {
            sessions.change(g.spoke.clone(), user);
            assert_eq!(g.hears(), json!({"answer": "unavailable", "reason": reason}), "{user:?}");
        }
        assert!(sessions.state().running.is_none() && seat.unit().is_empty());
        assert!(sessions.can_bring("tom") && !sessions.can_bring("sam"));
    }

    #[test]
    fn a_sign_in_screen_is_told_once_whether_it_was_picked() {
        for is_empty in [true, false] {
            let seat = Fake { is_empty, ..Fake::default() };
            let (sessions, _, mei, _tom) = two_on(seat.clone(), AMPLE);
            let mut g = greeter(&sessions, &seat);
            let first = g.hears();
            assert_eq!((&first["say"], &first["picked"]), (&json!("get_ready"), &json!(is_empty)));
            assert!(first.get("user").is_none());
            // Not on a connection that it makes anew, and to nobody else.
            let mut again = greeter(&sessions, &seat);
            again.heard_nothing();
            let mut mei = Screen::led(&sessions, &mei.spoke.session, "mei", std::process::id());
            mei.heard_nothing();
            // The next sign-in screen is, with a higher number.
            let mut next = Screen::new(&sessions, "8", "the sign-in screen");
            assert!(next.hears()["change"].as_u64() > first["change"].as_u64());
        }
    }

    #[test]
    fn the_desktop_of_a_sign_in_opens_as_it_comes() {
        let (sessions, _seat, _mei, _tom) = two();
        // It says `people` only a while after it is ready.
        let theirs = sessions.clone();
        let sam = std::thread::spawn(move || {
            std::thread::sleep(SHORT);
            let mut sam = Screen::new(&theirs, "3", "sam");
            let open = sam.hears();
            let n = open["change"].as_u64().unwrap();
            assert_eq!(open, json!({"say": "open", "change": n}));
            theirs.heard("3", n, Word::WillOpen);
            (sam, n)
        });
        let opening = sessions.opens("sam", &|| false).unwrap();
        let (mut sam, n) = sam.join().unwrap();
        // The place is taken meanwhile.
        assert!(sessions.begin(Some("2")).is_none());
        // A frame of before it comes counts for nothing.
        sessions.heard("3", n, Word::Shown);
        opening.comes();
        assert!(opening.making.heard.waiting().is_empty());
        drop(opening);
        sam.heard_nothing();
        assert!(sessions.begin(Some("2")).is_some());
    }

    #[test]
    fn the_desktop_of_a_sign_in_is_shown_by_its_own_word_and_locked_where_it_is_not() {
        for shows in [true, false] {
            let limits = Limits { brought: Duration::from_secs(1), ..AMPLE };
            let (sessions, seat, _mei, _tom) = two_on(Fake::default(), limits);
            let mut sam = Screen::new(&sessions, "3", "sam");
            let theirs = sessions.clone();
            let opening = std::thread::scope(|sc| {
                let o = sc.spawn(|| theirs.opens("sam", &|| false).unwrap());
                let n = sam.hears()["change"].as_u64().unwrap();
                sessions.heard("3", n, Word::WillOpen);
                o.join().unwrap()
            });
            let n = opening.making.change;
            opening.comes();
            seat.set("3");
            if shows {
                sessions.heard("3", n, Word::SettingUp);
                sessions.heard("3", n, Word::Shown);
                assert!(opening.is_shown());
                drop(opening);
                sam.heard_nothing();
            } else {
                // Who comes back is the sign-in's to say (greet.rs): here after the limit.
                let began = Instant::now();
                assert!(!opening.is_shown());
                assert!(began.elapsed() < limits.brought * 5);
                opening.shuts();
                assert_eq!(sam.hears(), json!({"say": "lock", "change": n}));
            }
        }
    }

    #[test]
    fn a_desktop_that_cannot_be_told_to_open_holds_a_sign_in_for_a_moment_only() {
        // It never says `people`: it is brought forward all the same, and asks.
        let limits = Limits { speaks: SHORT, opens: SHORT, ..AMPLE };
        let (sessions, _, _mei, _tom) = two_on(Fake::default(), limits);
        assert!(sessions.opens("sam", &|| false).is_none());
        // It does not answer.
        let mut sam = Screen::new(&sessions, "3", "sam");
        assert!(sessions.opens("sam", &|| false).is_some());
        assert_eq!(sam.hears()["say"], "open");
        // Nobody waits for the sign-in any more: also one that is there hears nothing.
        let (sessions, _, _mei, mut tom) = two();
        let began = Instant::now();
        assert!(sessions.opens("sam", &|| true).is_none() && sessions.opens("tom", &|| true).is_none());
        assert!(began.elapsed() < HEARD);
        tom.heard_nothing();
        assert!(sessions.state().running.is_none());
        // And where changes are not made there is nothing to say.
        assert!(Sessions::default().opens("sam", &|| false).is_none());
    }
}
