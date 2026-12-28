//! What a person can start at a locked screen without the password (T2219;
//! docs/proposals/lock-and-sign-in.md, section 8).
//!
//! **[`Start`] and [`Saved`] are the whole list.** The program that draws the locked screen says one of its words,
//! after a press on it (lock_program.rs). Anything else is none of its words, and ends it. At the sign-in screen
//! none of it counts: there is no desktop to do it.
//!
//! - **Sleep** goes on at once. Before the two others the person is asked, as open apps are closed: the question
//!   stands in the state that the program is told, and only `{"answer":"yes"}` with a press of its own goes on.
//!   A character that is typed, Escape, `ASKS` without a key, a sleep, another session and the way in take it back.
//! - **The desktop's program does it** (the piece with `ends = yes`), told `{"leave":"restart"}` on its feed. It asks
//!   the leave service, looks for work under way, and orders the windows closed (closing.rs), once, which it may
//!   behind the lock for this alone. `{"leave":"back"}` tells it that the person has come in, or gone.
//! - **What becomes of it** it says in one word, `{"leaves":"work"}`, and the locked screen says it in a sentence
//!   until the next key, or for `SAYS`. No name and no number of anything crosses over.
//! - **A network that the computer has saved** is joined by the same program, told `{"join":"<id>"}`, and the word
//!   that comes back is `{"joins":"done"}` or `{"joins":"failed"}`. The id's form is looked at here, and nothing
//!   else: whether it is a saved network is the network service's to say, and no password goes with it. `JOINS_AGAIN`
//!   lies between two. One that is under way goes on as the person comes in.
//!
//! What the list does not hold: the program that draws the locked screen runs as the person, so the services would
//! answer it without us, as they do every program of the person's outside a sandbox. The list keeps our own program
//! to what it is for. It is no wall against one that was taken over.

use std::time::{Duration, Instant};

use serde_json::json;
use smithay::reexports::calloop::RegistrationToken;

use crate::state::Comp;

/// How long the question stands without a key, and a sentence.
const ASKS: Duration = Duration::from_secs(10);
const SAYS: Duration = Duration::from_secs(10);
/// By when the computer is on its way, or the desktop's program has said why not: longer than its calls may take.
const GOES: Duration = Duration::from_secs(120);
/// The same of a network, which the service joins within 75 s, or not.
const JOINS: Duration = Duration::from_secs(100);
/// The least time between two joins.
const JOINS_AGAIN: Duration = Duration::from_secs(5);

/// The list. (Sign Out is not on it: it would throw away open work.)
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Start {
    Sleep,
    Restart,
    ShutDown,
}

/// A network that the computer has saved, as the network service names it: 1 to 64 letters and digits.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(try_from = "String")]
pub struct Saved(String);

impl TryFrom<String> for Saved {
    type Error = &'static str;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        if (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric()) { Ok(Self(id)) } else { Err("no network's id") }
    }
}

/// Why it came to nothing.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Came {
    /// An app has work under way, or a window did not close.
    Work,
    /// Others are signed in.
    People,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    Asks,
    /// With the desktop's program: the piece, and which feed of its.
    Goes(usize, u64),
    Came(Came),
}

#[derive(Debug)]
pub struct Leave {
    what: Start,
    is: Is,
    /// Windows were asked to close for it.
    has_closed: bool,
    clock: Option<RegistrationToken>,
}

impl Leave {
    /// What the program that draws the locked screen is told of it.
    pub fn told(&self) -> serde_json::Value {
        let is = match self.is {
            Is::Asks => json!("asks"),
            Is::Goes(..) => json!("goes"),
            Is::Came(why) => json!(why),
        };
        json!({"what": self.what, "is": is, "closed": self.has_closed})
    }

    pub fn asks(&self) -> bool {
        self.is == Is::Asks
    }
}

/// What became of a join.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Joined {
    Done,
    Failed,
}

#[derive(Debug, Default)]
pub struct Join {
    is: Option<JoinIs>,
    clock: Option<RegistrationToken>,
    /// When the last one was started.
    last: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum JoinIs {
    /// With the desktop's program: the piece, and which feed of its.
    Goes(usize, u64),
    Failed,
}

impl Join {
    /// What the program that draws the locked screen is told of it.
    pub fn told(&self) -> Option<&'static str> {
        self.is.map(|is| if is == JoinIs::Failed { "failed" } else { "goes" })
    }
}

impl Comp {
    /// The person has pressed on one of the networks. The last one pressed counts.
    pub fn join_starts(&mut self, network: &Saved) {
        if self.lock.is_greeter || self.join.last.is_some_and(|t| t.elapsed() < JOINS_AGAIN) {
            return;
        }
        self.join.last = Some(Instant::now());
        let goes = self.feed_order(&json!({"join": network}));
        self.join_is(Some(goes.map_or(JoinIs::Failed, |(i, generation)| JoinIs::Goes(i, generation))));
    }

    fn join_is(&mut self, is: Option<JoinIs>) {
        if let Some(t) = self.join.clock.take() {
            self.handle.remove(t);
        }
        self.join.is = is;
        self.join.clock = match is {
            Some(JoinIs::Goes(..)) => self.after(JOINS, |state| state.join_rings()),
            Some(JoinIs::Failed) => self.after(SAYS, |state| state.join_rings()),
            None => None,
        };
    }

    fn join_rings(&mut self) {
        self.join.clock = None;
        self.join_is(match self.join.is {
            Some(JoinIs::Goes(..)) => Some(JoinIs::Failed),
            _ => None,
        });
    }

    /// Nothing more is said of it. One that is under way goes on.
    pub fn join_over(&mut self) {
        self.join_is(None);
    }

    /// The desktop's program says what became of the last one it was told.
    pub fn join_said(&mut self, i: usize, generation: u64, came: Joined) {
        if self.join.is == Some(JoinIs::Goes(i, generation)) {
            self.join_is((came == Joined::Failed).then_some(JoinIs::Failed));
        }
    }

    /// The person has pressed on one of the list.
    pub fn leave_starts(&mut self, what: Start) {
        match self.leave {
            _ if self.lock.is_greeter => {}
            Some(Leave { is: Is::Goes(..), .. }) => {}
            _ if what == Start::Sleep => self.leave_goes(what),
            _ => self.leave_is(what, Is::Asks, false),
        }
    }

    /// And on one of the question's buttons.
    pub fn leave_answered(&mut self, is_yes: bool) {
        match self.leave {
            Some(Leave { is: Is::Asks, what, .. }) if is_yes => self.leave_goes(what),
            Some(Leave { is: Is::Asks, .. }) => self.leave_over(),
            _ => {}
        }
    }

    /// A key at the lock. Whether it was the question's: Escape takes it back, and any other gives it its
    /// time again. (What is typed ends it: `lock_key`.)
    pub fn leave_key(&mut self, is_escape: bool) -> bool {
        if self.join.is == Some(JoinIs::Failed) {
            self.join_over();
        }
        match self.leave {
            Some(Leave { is: Is::Asks, .. }) if is_escape => {
                self.leave_over();
                return true;
            }
            Some(Leave { is: Is::Asks, what, .. }) => self.leave_is(what, Is::Asks, false),
            Some(Leave { is: Is::Came(_), .. }) => self.leave_over(),
            _ => {}
        }
        false
    }

    /// Something is typed, which is the password's, or the question is not seen any more: it is over. An
    /// order goes on.
    pub fn leave_asks_no_more(&mut self) {
        if self.leave.as_ref().is_some_and(Leave::asks) {
            self.leave_over();
        }
    }

    fn leave_goes(&mut self, what: Start) {
        let is = self.feed_order(&json!({"leave": what})).map_or(Is::Came(Came::Failed), |(i, generation)| Is::Goes(i, generation));
        self.leave_is(what, is, false);
    }

    fn leave_is(&mut self, what: Start, is: Is, has_closed: bool) {
        self.leave_clock_stops();
        let clock = match is {
            Is::Asks => self.after(ASKS, |state| state.leave_rings()),
            Is::Goes(..) => self.after(GOES, |state| state.leave_rings()),
            Is::Came(_) => self.after(SAYS, |state| state.leave_rings()),
        };
        self.leave = Some(Leave { what, is, has_closed, clock });
    }

    fn leave_clock_stops(&mut self) {
        if let Some(t) = self.leave.as_mut().and_then(|l| l.clock.take()) {
            self.handle.remove(t);
        }
    }

    fn leave_rings(&mut self) {
        let Some(l) = &mut self.leave else { return };
        l.clock = None;
        match l.is {
            Is::Goes(..) => self.leave_came_to_nothing(Came::Failed),
            _ => self.leave = None,
        }
    }

    /// Nothing of it stands any more. One that is under way is taken back, as far as it can be.
    pub fn leave_over(&mut self) {
        self.leave_clock_stops();
        if let Some(Leave { is: Is::Goes(..), .. }) = self.leave.take() {
            self.feed_order(&json!({"leave": "back"}));
            self.end_back();
        }
    }

    /// The desktop's program says why it came to nothing.
    pub fn leave_said(&mut self, i: usize, generation: u64, why: Came) {
        if self.leave.as_ref().is_some_and(|l| l.is == Is::Goes(i, generation)) {
            self.leave_came_to_nothing(why);
        }
    }

    fn leave_came_to_nothing(&mut self, why: Came) {
        let Some(Leave { what, has_closed, .. }) = self.leave else { return };
        self.leave_over();
        self.leave_is(what, Is::Came(why), has_closed);
    }

    /// Whether that piece orders the windows closed for it now, behind the lock: once.
    pub fn leave_closes(&mut self, i: usize, generation: u64) -> bool {
        match &mut self.leave {
            Some(l) if l.what != Start::Sleep && l.is == Is::Goes(i, generation) && !l.has_closed => {
                l.has_closed = true;
                true
            }
            _ => false,
        }
    }

    /// Whether an order to close stands though the screen is locked.
    pub fn leave_stands(&self) -> bool {
        self.leave.as_ref().is_some_and(|l| l.has_closed && matches!(l.is, Is::Goes(..)))
    }

    /// At each turn of the loop: the desktop's program may have ended with it in hand.
    pub fn leave_follow(&mut self) {
        if let Some(Leave { is: Is::Goes(i, generation), .. }) = self.leave
            && !self.feed_stands(i, generation)
        {
            self.leave_came_to_nothing(Came::Failed);
        }
        if let Some(JoinIs::Goes(i, generation)) = self.join.is
            && !self.feed_stands(i, generation)
        {
            self.join_is(Some(JoinIs::Failed));
        }
    }
}
