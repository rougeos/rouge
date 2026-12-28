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
//! No change between two people is made yet: a `change` is answered
//! `unavailable`.

use crate::check::ended;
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
    leader: OwnedFd,
}

impl Out {
    /// `leader`: the pidfd of the leader of the connection's session.
    pub fn new(stream: &UnixStream, leader: RawFd) -> io::Result<Out> {
        let stream = stream.try_clone()?;
        stream.set_write_timeout(Some(WRITE))?;
        // SAFETY: the caller's descriptor, open for as long as this call.
        let leader = unsafe { BorrowedFd::borrow_raw(leader) }.try_clone_to_owned()?;
        Ok(Out { stream: Mutex::new(stream), leader })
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

    /// The next answer: its session and word. None once `end` has passed.
    // For the change between two people, which is not made yet.
    #[cfg_attr(not(test), allow(dead_code))]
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

/// The change under way: its number, the sessions it is between, and where
/// their answers go.
struct Running {
    change: u64,
    sessions: [String; 2],
    heard: Arc<Answers>,
}

#[derive(Default)]
struct State {
    /// The connections that have said `people`: each with its session.
    spoke: Vec<(String, Arc<Out>)>,
    running: Option<Running>,
}

/// The sessions whose compositors can be said words to. Its lock is never held
/// while a line is written.
#[derive(Default)]
pub struct Sessions(Mutex<State>);

impl Sessions {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The connection `out` of `session` has said `people`; it takes the place
    /// of an earlier one.
    pub fn spoke(&self, session: &str, out: &Arc<Out>) {
        let mut state = self.state();
        state.spoke.retain(|(id, _)| id != session);
        state.spoke.push((session.into(), out.clone()));
    }

    /// The connection `out` is over.
    pub fn gone(&self, out: &Arc<Out>) {
        self.state().spoke.retain(|(_, o)| !Arc::ptr_eq(o, out));
    }

    /// An answer from `session` for the change `change`.
    pub fn heard(&self, session: &str, change: u64, word: Word) {
        if let Some(r) = &self.state().running {
            if r.change == change && r.sessions.iter().any(|s| s == session) {
                r.heard.put(session, word);
            }
        }
    }

    /// A word to `session`'s compositor. False: it has said no `people`, or the
    /// word was not said.
    // For the change between two people, which is not made yet.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn say(&self, session: &str, line: &str) -> bool {
        let out = self.state().spoke.iter().find(|(id, _)| id == session).map(|(_, o)| o.clone());
        out.is_some_and(|o| o.say(line))
    }

    /// The change `change`, between these two sessions, is under way: their
    /// answers come out of what is returned, until another is begun.
    // For the change between two people, which is not made yet.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn begin(&self, change: u64, sessions: [&str; 2]) -> Arc<Answers> {
        let heard = Arc::new(Answers::default());
        let answers = heard.clone();
        self.state().running = Some(Running { change, sessions: sessions.map(String::from), heard });
        answers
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
        let answers = sessions.begin(7, ["1", "2"]);
        sessions.heard("3", 7, Word::Drawn);
        sessions.heard("1", 6, Word::Locked);
        sessions.heard("1", 8, Word::Locked);
        sessions.heard("2", 7, Word::Drawn);
        sessions.heard("1", 7, Word::Locked);
        let now = Instant::now();
        assert_eq!(std::iter::from_fn(|| answers.next(now)).collect::<Vec<_>>(), [("2".into(), Word::Drawn), ("1".into(), Word::Locked)]);
    }

    #[test]
    fn a_word_said_again_and_again_fills_nothing_and_keeps_no_other_out() {
        let sessions = Sessions::default();
        let answers = sessions.begin(7, ["1", "2"]);
        for _ in 0..10_000 {
            sessions.heard("1", 7, Word::SettingUp);
        }
        sessions.heard("2", 7, Word::Drawn);
        assert_eq!(answers.waiting().len(), 2);
        let now = Instant::now();
        assert_eq!(answers.next(now), Some(("1".into(), Word::SettingUp)));
        assert_eq!(answers.next(now), Some(("2".into(), Word::Drawn)));
        assert_eq!(answers.next(now), None);
        // Taken, it counts again: each new try of a screen says it.
        sessions.heard("1", 7, Word::SettingUp);
        assert_eq!(answers.next(now), Some(("1".into(), Word::SettingUp)));
    }
}
