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

/// What a change asks of the system.
pub trait Screens: Send + Sync {
    /// The login session that is in front.
    fn front(&self) -> Option<String>;
    /// Bring a session forward.
    fn activate(&self, session: &str) -> bool;
    /// The account is being signed out.
    fn closing(&self, user: &str) -> bool;
}

/// The login service's seat.
pub struct Seat;

fn loginctl(args: &[&str]) -> Option<String> {
    let o = util::run("loginctl", args, &[], Duration::from_secs(5)).ok()?;
    (o.code == 0).then(|| o.stdout.trim().to_string())
}

impl Screens for Seat {
    fn front(&self) -> Option<String> {
        loginctl(&["show-seat", "seat0", "-p", "ActiveSession", "--value"]).filter(|s| !s.is_empty())
    }

    fn activate(&self, session: &str) -> bool {
        loginctl(&["activate", session]).is_some()
    }

    fn closing(&self, user: &str) -> bool {
        own::state(user) == "closing"
    }
}

/// How long each step of a change may take.
#[derive(Clone, Copy)]
pub struct Limits {
    /// `get_ready` to `drawn`.
    drawn: Duration,
    /// Brought forward to `setting_up` or `shown`.
    brought: Duration,
    /// One `setting_up` to the next word.
    step: Duration,
    /// Brought forward to `shown`, all of it.
    after: Duration,
}

/// All that comes before the switch has 2 s and one question to the login
/// service: within the 15 s the compositor that asked waits.
const LIMITS: Limits =
    Limits { drawn: Duration::from_secs(2), brought: Duration::from_secs(3), step: Duration::from_secs(10), after: Duration::from_secs(60) };

struct Changes {
    screens: Box<dyn Screens>,
    limits: Limits,
}

/// A connection that has said `people`.
#[derive(Clone)]
pub struct Spoke {
    pub session: String,
    /// The account whose session it is.
    pub name: String,
    pub out: Arc<Out>,
}

/// The change under way: its number, the sessions it is between, and where
/// their answers go.
struct Running {
    change: u64,
    sessions: [String; 2],
    heard: Arc<Answers>,
}

#[derive(Default)]
struct State {
    spoke: Vec<Spoke>,
    /// The sessions that were told `lock` and have not said `locked`.
    owed: Vec<(String, u64)>,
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
    pub fn making_changes(screens: impl Screens + 'static, limits: Limits) -> Sessions {
        Sessions { state: Default::default(), changes: Some(Changes { screens: Box::new(screens), limits }) }
    }

    /// The image's own switch: `ROUGE_BETWEEN_PEOPLE=on` in the service's unit.
    pub fn of_the_image() -> Sessions {
        match std::env::var("ROUGE_BETWEEN_PEOPLE").is_ok_and(|v| v == "on") {
            true => Sessions::making_changes(Seat, LIMITS),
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
    pub fn spoke(&self, session: &str, name: &str, out: &Arc<Out>) {
        let owed = {
            let mut state = self.state();
            state.spoke.retain(|s| s.session != session);
            state.spoke.push(Spoke { session: session.into(), name: name.into(), out: out.clone() });
            state.owed.iter().find(|(id, _)| id == session).map(|&(_, n)| n)
        };
        if let Some(change) = owed {
            out.say(&lock_line(change));
        }
    }

    /// The connection `out` is over.
    pub fn gone(&self, out: &Arc<Out>) {
        self.state().spoke.retain(|s| !Arc::ptr_eq(&s.out, out));
    }

    /// An answer from `session` for the change `change`.
    pub fn heard(&self, session: &str, change: u64, word: Word) {
        let mut state = self.state();
        if word == Word::Locked {
            state.owed.retain(|(id, n)| (id.as_str(), *n) != (session, change));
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

    /// `session` is to be locked: said now, and again to each new connection of
    /// its until it says `locked`.
    fn lock(&self, session: &str, change: u64) {
        {
            let mut state = self.state();
            state.owed.retain(|(id, _)| id != session);
            state.owed.push((session.into(), change));
        }
        self.say(session, &lock_line(change));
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

    /// The compositor of `from` asks for `user`. What it hears of it goes out
    /// on its connection, from here or from the change's own thread.
    pub fn change(self: &Arc<Self>, from: Spoke, user: Option<&str>) {
        let refused = |reason: &str| {
            from.out.say(&json!({"answer": "unavailable", "reason": reason}).to_string());
        };
        let busy = || {
            from.out.say(r#"{"answer":"busy"}"#);
        };
        // The greeter, and one who is not signed in: not made yet.
        let (Some(changes), Some(user)) = (&self.changes, user) else { return refused("error") };
        if user == from.name || !util::valid_name(user) {
            return refused("account");
        }
        if self.state().running.is_some() {
            return busy();
        }
        // Only the one in front may ask.
        if changes.screens.front().as_deref() != Some(&from.session) {
            return refused("error");
        }
        if changes.screens.closing(user) {
            return refused("closing");
        }
        let Some(to) = self.state().spoke.iter().find(|s| s.name == user).cloned() else { return refused("error") };
        let Some((change, heard)) = self.begin([&from.session, &to.session]) else { return busy() };
        let (sessions, asker) = (self.clone(), from.out.clone());
        let started = std::thread::Builder::new().name("change".into()).spawn(move || {
            // One turn with the sign-ins, which change the screen too.
            match greet::turn(&greet::ONE_TRY, Duration::ZERO, || false) {
                Some(_turn) => sessions.run(&from, &to, change, &heard),
                None => {
                    sessions.end();
                    from.out.say(r#"{"answer":"busy"}"#);
                }
            }
        });
        if started.is_err() {
            self.end();
            asker.say(r#"{"answer":"unavailable","reason":"error"}"#);
        }
    }

    fn run(&self, from: &Spoke, to: &Spoke, change: u64, heard: &Answers) {
        from.out.say(&json!({"step": "changing", "change": change}).to_string());
        let made = self.made(from, to, change, heard);
        if let Err(reason) = made {
            if let Some(c) = &self.changes {
                if c.screens.front().as_deref() == Some(&to.session) {
                    c.screens.activate(&from.session);
                }
            }
            self.lock(&to.session, change);
            rouge_peer::log!("between people: a change was given up: {reason}");
        }
        // Over before the word: a new press is not "busy".
        self.end();
        from.out.say(&match made {
            Ok(()) => json!({"answer": "done", "change": change}),
            Err(reason) => json!({"answer": "back", "change": change, "reason": reason}),
        }
        .to_string());
    }

    /// The steps of a change. Err: why it is given up.
    fn made(&self, from: &Spoke, to: &Spoke, change: u64, heard: &Answers) -> Result<(), &'static str> {
        let Some(Changes { screens, limits }) = &self.changes else { return Err("error") };
        {
            // What `get_ready` gives takes the place of an owed lock.
            self.state().owed.retain(|(id, _)| id != &to.session);
        }
        if !to.out.say(&json!({"say": "get_ready", "change": change, "picked": true}).to_string()) {
            return Err("error");
        }
        let end = Instant::now() + limits.drawn;
        loop {
            match heard.from(&to.session, end) {
                Some(Word::Drawn) => break,
                Some(Word::No) => return Err("error"),
                Some(_) => {}
                None => return Err("silent"),
            }
        }
        // Still there, and still in front: else nobody is brought forward.
        if from.out.gone() || screens.front().as_deref() != Some(&from.session) {
            return Err("error");
        }
        if !screens.activate(&to.session) {
            return Err("error");
        }
        let all = Instant::now() + limits.after;
        let mut end = Instant::now() + limits.brought;
        loop {
            match heard.from(&to.session, end.min(all)) {
                Some(Word::Shown) => return Ok(()),
                Some(Word::SettingUp) => end = Instant::now() + limits.step,
                Some(Word::No) => return Err("error"),
                Some(_) => {}
                None => return Err("silent"),
            }
        }
    }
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

    /// A seat: who is in front, and who was brought forward.
    #[derive(Clone, Default)]
    struct Fake(Arc<Mutex<(String, Vec<String>)>>);

    impl Screens for Fake {
        fn front(&self) -> Option<String> {
            Some(self.0.lock().unwrap().0.clone())
        }
        fn activate(&self, session: &str) -> bool {
            let mut f = self.0.lock().unwrap();
            f.0 = session.into();
            f.1.push(session.into());
            true
        }
        fn closing(&self, user: &str) -> bool {
            user == "gone"
        }
    }

    const SHORT: Limits = Limits {
        drawn: Duration::from_millis(400),
        brought: Duration::from_millis(400),
        step: Duration::from_millis(600),
        after: Duration::from_secs(20),
    };

    /// One compositor's end of its connection.
    struct Screen {
        spoke: Spoke,
        lines: BufReader<UnixStream>,
    }

    impl Screen {
        fn new(sessions: &Sessions, session: &str, name: &str) -> Screen {
            let (near, far) = UnixStream::pair().unwrap();
            near.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            // This process stands for the leader.
            // SAFETY: our own process's descriptor.
            let pidfd = unsafe { libc::syscall(libc::SYS_pidfd_open, libc::getpid(), 0) } as RawFd;
            let out = Arc::new(Out::new(&far, pidfd).unwrap());
            sessions.spoke(session, name, &out);
            Screen { spoke: Spoke { session: session.into(), name: name.into(), out }, lines: BufReader::new(near) }
        }

        fn hears(&mut self) -> Value {
            let mut line = String::new();
            self.lines.read_line(&mut line).unwrap();
            serde_json::from_str(&line).unwrap()
        }
    }

    /// Mei in front, on the session 1; Tom behind, on 2.
    fn two() -> (Arc<Sessions>, Fake, Screen, Screen) {
        let seat = Fake::default();
        seat.0.lock().unwrap().0 = "1".into();
        let sessions = Arc::new(Sessions::making_changes(seat.clone(), SHORT));
        let (mei, tom) = (Screen::new(&sessions, "1", "mei"), Screen::new(&sessions, "2", "tom"));
        (sessions, seat, mei, tom)
    }

    /// The changes of these tests take the one turn of the sign-ins.
    static TURN: Mutex<()> = Mutex::new(());

    fn turn() -> MutexGuard<'static, ()> {
        TURN.lock().unwrap_or_else(|e| e.into_inner())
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
        let _turn = turn();
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        assert!(seat.0.lock().unwrap().1.is_empty(), "nothing before drawn");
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
        assert_eq!(seat.0.lock().unwrap().1, ["2"]);
    }

    #[test]
    fn one_that_does_not_draw_is_not_brought_forward_and_is_locked() {
        let _turn = turn();
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert!(seat.0.lock().unwrap().1.is_empty());
        assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
        // A connection made anew hears it again, until it says `locked`.
        let mut again = Screen::new(&sessions, "2", "tom");
        assert_eq!(again.hears(), json!({"say": "lock", "change": n}));
        sessions.heard("2", n, Word::Locked);
        assert!(sessions.state().owed.is_empty());
    }

    #[test]
    fn one_that_shows_no_frame_once_forward_gives_way_to_the_one_who_asked() {
        let _turn = turn();
        let (sessions, seat, mut mei, mut tom) = two();
        let n = asks(&sessions, &mut mei, &mut tom);
        sessions.heard("2", n, Word::Drawn);
        assert_eq!(mei.hears(), json!({"answer": "back", "change": n, "reason": "silent"}));
        assert_eq!(seat.0.lock().unwrap().1, ["2", "1"]);
        assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
    }

    #[test]
    fn nobody_is_brought_forward_for_one_who_has_gone_or_is_no_longer_in_front() {
        let _turn = turn();
        for gone in [true, false] {
            let (sessions, seat, mut mei, mut tom) = two();
            let n = asks(&sessions, &mut mei, &mut tom);
            if gone {
                mei.lines.get_ref().shutdown(Shutdown::Both).unwrap();
            } else {
                seat.0.lock().unwrap().0 = "9".into();
            }
            sessions.heard("2", n, Word::Drawn);
            assert_eq!(tom.hears(), json!({"say": "lock", "change": n}));
            assert!(seat.0.lock().unwrap().1.is_empty());
        }
    }

    #[test]
    fn a_change_is_refused_with_its_reason_and_nobody_is_told_to_get_ready() {
        let _turn = turn();
        let (sessions, seat, mut mei, mut tom) = two();
        for (user, reason) in [(Some("mei"), "account"), (Some("../x"), "account"), (Some("gone"), "closing"),
                               (Some("sam"), "error"), (None, "error")] {
            sessions.change(mei.spoke.clone(), user);
            assert_eq!(mei.hears(), json!({"answer": "unavailable", "reason": reason}), "{user:?}");
        }
        // Not from one that is behind.
        sessions.change(tom.spoke.clone(), Some("mei"));
        assert_eq!(tom.hears(), json!({"answer": "unavailable", "reason": "error"}));
        assert!(sessions.state().running.is_none() && seat.0.lock().unwrap().1.is_empty());
        // Where the image makes no change.
        Arc::new(Sessions::default()).change(mei.spoke.clone(), Some("tom"));
        assert_eq!(mei.hears(), json!({"answer": "unavailable", "reason": "error"}));
    }
}
