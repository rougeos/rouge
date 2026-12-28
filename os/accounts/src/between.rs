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
//! screen the one who asked hears `done`. Each step has its limit, and a
//! change that is given up leaves or brings back the one who asked, and locks
//! the other (a `lock` that is owed until `locked`, and said again to a new
//! connection). Changes are made only where the image switches them on; else
//! `change` is answered `unavailable`. Not yet: a change to the greeter or to
//! one who is not signed in, a sleep, and a sign-out that comes in between.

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
    /// How long a switch that was asked for is watched for after a change is
    /// given up.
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
    pub fn spoke(&self, session: &str, name: &str, version: u64, out: &Arc<Out>) {
        let owed = {
            let mut state = self.state();
            state.spoke.retain(|s| s.session != session);
            state.spoke.push(Spoke { session: session.into(), name: name.into(), version, out: out.clone() });
            state.forget_ended();
            state.owed.iter().find(|o| o.session == session).map(|o| o.change)
        };
        if let Some(change) = owed {
            out.say(&lock_line(change));
        }
    }

    /// `session`'s connection, once it has said `people`.
    pub fn of(&self, session: &str) -> Option<Spoke> {
        self.state().spoke.iter().find(|s| s.session == session).cloned()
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
        let end = Instant::now() + changes.limits.before;
        let to = self.state().spoke.iter().find(|s| s.name == user).cloned();
        // The one change's place, taken before anything is asked.
        let other = to.as_ref().map_or("", |s| &s.session);
        let Some((change, heard)) = self.begin([&from.session, other]) else {
            from.out.say(BUSY);
            return;
        };
        let (sessions, asker, user) = (self.clone(), from.out.clone(), user.to_string());
        let started = std::thread::Builder::new().name("change".into()).spawn(move || {
            let answer = sessions.run(&from, &user, to.as_ref(), change, &heard, end);
            // Over before the word: a new press is not "busy".
            sessions.end();
            from.out.say(&answer);
        });
        if started.is_err() {
            self.end();
            asker.say(&unavailable("error"));
        }
    }

    /// The change that has its place: what the one who asked hears of its end.
    fn run(&self, from: &Spoke, user: &str, to: Option<&Spoke>, change: u64, heard: &Answers, end: Instant) -> String {
        let Some(Changes { screens, turn, .. }) = &self.changes else { return unavailable("error") };
        let Some(_turn) = greet::turn(turn, Duration::ZERO, || false) else { return BUSY.into() };
        // Only the one in front may ask.
        if screens.front(end).as_deref() != Some(&from.session) {
            return unavailable("error");
        }
        if screens.closing(user) {
            return unavailable("closing");
        }
        let Some(to) = to else { return unavailable("error") };
        from.out.say(&json!({"step": "changing", "change": change}).to_string());
        let mut asked = false;
        let made = self.made(from, to, change, heard, end, &mut asked);
        if let Err(reason) = made {
            if asked {
                self.bring_back(&from.session, &to.session);
            }
            self.lock(to, change);
            rouge_peer::log!("between people: a change was given up: {reason}");
        }
        match made {
            Ok(()) => json!({"answer": "done", "change": change}),
            Err(reason) => json!({"answer": "back", "change": change, "reason": reason}),
        }
        .to_string()
    }

    /// `to` was asked for and is not to stay: `from` is brought forward, also
    /// where the switch to `to` is still on its way. Somebody else who has come
    /// forward meanwhile is left there.
    fn bring_back(&self, from: &str, to: &str) {
        let Some(Changes { screens, limits, .. }) = &self.changes else { return };
        let end = Instant::now() + limits.late;
        // Room for the questions themselves.
        let asking = end + limits.late;
        loop {
            match screens.front(asking) {
                Some(f) if f == to => {
                    screens.activate(from, asking);
                    return;
                }
                Some(f) if f != from => return,
                _ => {}
            }
            if Instant::now() >= end {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// The steps of a change. Err: why it is given up. `asked`: the other was
    /// asked to be brought forward, whatever came of it.
    fn made(&self, from: &Spoke, to: &Spoke, change: u64, heard: &Answers, end: Instant, asked: &mut bool) -> Result<(), &'static str> {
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
        *asked = true;
        if !screens.activate(&to.session, end) {
            return Err("error");
        }
        let all = Instant::now() + limits.after;
        let mut next = Instant::now() + limits.brought;
        loop {
            match heard.from(&to.session, next.min(all)) {
                Some(Word::Shown) => return Ok(()),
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
    /// A switch comes `late`, and asking for the one in front does nothing.
    #[derive(Clone, Default)]
    struct Fake {
        seat: Arc<Mutex<(String, Vec<String>)>>,
        late: Duration,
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
    }

    impl Screens for Fake {
        fn front(&self, _: Instant) -> Option<String> {
            Some(self.now())
        }
        fn activate(&self, session: &str, _: Instant) -> bool {
            let mut f = self.seat.lock().unwrap();
            f.1.push(session.into());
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

    const SHORT: Limits = Limits {
        before: Duration::from_secs(5),
        drawn: Duration::from_millis(400),
        brought: Duration::from_millis(400),
        step: Duration::from_millis(600),
        after: Duration::from_secs(20),
        late: Duration::from_secs(2),
    };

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
            near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            // SAFETY: a process's descriptor, ours to own.
            let pidfd = unsafe { libc::syscall(libc::SYS_pidfd_open, leader as libc::pid_t, 0) } as RawFd;
            let out = Arc::new(Out::new(&far, pidfd).unwrap());
            sessions.spoke(session, name, 1, &out);
            Screen { spoke: sessions.of(session).unwrap(), lines: BufReader::new(near) }
        }

        fn hears(&mut self) -> Value {
            let mut line = String::new();
            self.lines.read_line(&mut line).unwrap();
            serde_json::from_str(&line).unwrap()
        }
    }

    /// Mei in front, on the session 1; Tom behind, on 2.
    fn two() -> (Arc<Sessions>, Fake, Screen, Screen) {
        two_on(Fake::default(), SHORT)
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
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        assert!(seat.asked().is_empty(), "nothing before drawn");
        // A second pick meanwhile.
        sessions.change(mei.spoke.clone(), Some("tom"));
        assert_eq!(mei.hears(), json!({"answer": "busy"}));
        sessions.heard("2", n, Word::Drawn);
        // Longer in all than any one step: each word of it is in time.
        for _ in 0..4 {
            std::thread::sleep(SHORT.step / 2);
            sessions.heard("2", n, Word::SettingUp);
        }
        sessions.heard("2", n, Word::Shown);
        assert_eq!(mei.hears(), json!({"answer": "done", "change": n}));
        assert_eq!(seat.asked(), ["2"]);
    }

    #[test]
    fn one_that_does_not_draw_is_not_brought_forward_and_is_locked() {
        let (sessions, seat, mut mei, mut tom) = two();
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
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert_eq!(seat.asked(), ["2", "1"]);
        assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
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
        // Not from one that is behind.
        sessions.change(tom.spoke.clone(), Some("mei"));
        assert_eq!(tom.hears(), json!({"answer": "unavailable", "reason": "error"}));
        assert!(sessions.state().running.is_none() && seat.asked().is_empty());
        // Where the image makes no change.
        Arc::new(Sessions::default()).change(mei.spoke.clone(), Some("tom"));
        assert_eq!(mei.hears(), json!({"answer": "unavailable", "reason": "error"}));
    }

    #[test]
    fn a_switch_still_on_its_way_when_a_change_is_given_up_is_undone() {
        let late = Duration::from_millis(500);
        let (sessions, seat, mut mei, mut tom) = two_on(Fake { late, ..Fake::default() }, SHORT);
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        sessions.heard("2", n, Word::No);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "error"}));
        // Both switches have had their time.
        std::thread::sleep(late * 3);
        assert_eq!(seat.now(), "1");
        assert_eq!(seat.asked(), ["2", "1"]);
    }

    #[test]
    fn the_switch_has_one_limit_from_the_asking_on() {
        let limits = Limits { before: Duration::from_millis(100), ..SHORT };
        let (sessions, seat, mut mei, mut tom) = two_on(Fake::default(), limits);
        let n = asks(&sessions, &mut mei, &mut tom);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert!(seat.asked().is_empty());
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
