//! What a person can start at a locked screen without the password (T2219;
//! docs/proposals/lock-and-sign-in.md, section 8).
//!
//! **[`Start`] is the whole list.** The program that draws the locked screen says one of its words, after a
//! press on it (lock_program.rs). Anything else is none of its words, and ends it. At the sign-in screen none of
//! it counts: there is no desktop to do it.
//!
//! - **Sleep** goes on at once. Before the two others the person is asked, as open apps are closed: the question
//!   stands in the state that the program is told, and only `{"answer":"yes"}` goes on, with a press that began
//!   when the question was on the screen. A character that is typed, Escape, `ASKS` without a key of its own, a menu
//!   that opens, a check, a dark screen, a sleep, another session and the way in take it back.
//! - **The desktop's program does it** (the piece with `ends = yes`), told `{"leave":"restart","n":4}` on its feed. It
//!   asks the leave service, looks for work under way, and orders the windows closed (closing.rs), once, which it may
//!   behind the lock for this alone. `{"leave":"back","n":4}` tells it that the person has come in, or gone.
//! - **What becomes of it** it says in one word, `{"leaves":"work","n":4}`, and the locked screen says it in a sentence
//!   until the next key, or for `SAYS`. No name and no number of anything crosses over.
//! - **`n`** is the order's, and all that the desktop's program says of one has it. A word of another order than the
//!   last is late, and passed over.

use std::time::Duration;

use serde_json::json;
use smithay::{
    input::keyboard::{Keysym, ModifiersState},
    reexports::calloop::RegistrationToken,
};

use crate::{
    lock_program::{ESCAPE, named},
    state::Comp,
};

/// How long the question stands without a key, and a sentence.
const ASKS: Duration = Duration::from_secs(10);
const SAYS: Duration = Duration::from_secs(10);
/// By when the computer is on its way, or the desktop's program has said why not: longer than its calls may take.
const GOES: Duration = Duration::from_secs(120);

/// The list. (Sign Out is not on it: it would throw away open work.)
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Start {
    Sleep,
    Restart,
    ShutDown,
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
    Goes(Order),
    Came(Came),
}

/// What the desktop's program was told to do: the piece, which feed of its, and the order's own number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub piece: usize,
    pub generation: u64,
    pub n: u64,
}

#[derive(Debug)]
pub struct Leave {
    what: Start,
    is: Is,
    /// Windows were asked to close for it.
    has_closed: bool,
    /// The first state with the question that the program was told.
    first: Option<u64>,
    clock: Option<RegistrationToken>,
}

impl Leave {
    /// What the program that draws the locked screen is told of it.
    pub fn told(&self) -> serde_json::Value {
        let is = match self.is {
            Is::Asks => json!("asks"),
            Is::Goes(_) => json!("goes"),
            Is::Came(why) => json!(why),
        };
        json!({"what": self.what, "is": is, "closed": self.has_closed})
    }

    pub fn asks(&self) -> bool {
        self.is == Is::Asks
    }
}

impl Comp {
    /// The person has pressed on one of the list.
    pub fn leave_starts(&mut self, what: Start) {
        match self.leave {
            _ if self.lock.is_greeter => {}
            Some(Leave { is: Is::Goes(_), .. }) => {}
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

    /// The question, once its picture is here: the first state that has it.
    pub fn leave_question(&self) -> Option<u64> {
        let first = self.leave.as_ref().filter(|l| l.asks())?.first?;
        self.lock_program.told_and_drawn().filter(|(_, drawn)| *drawn >= first).map(|_| first)
    }

    /// The program was told that state, which has the question if one stands.
    pub fn leave_is_told(&mut self, n: u64) {
        if let Some(l) = self.leave.as_mut().filter(|l| l.asks()) {
            l.first.get_or_insert(n);
        }
    }

    /// A key at the lock. Whether it was the question's: Escape takes it back, and those that a menu has are its
    /// own and give it its time again, or nobody's until the question can be read. (What is typed ends it:
    /// `lock_key`.)
    pub fn leave_key(&mut self, syms: &[Keysym], held: &ModifiersState) -> bool {
        if matches!(self.leave, Some(Leave { is: Is::Came(_), .. })) {
            self.leave_over();
        }
        let asks = self.leave.as_ref().is_some_and(Leave::asks) && self.lock_program.is_seen();
        let Some(name) = named(syms, held).filter(|_| asks) else { return false };
        if name == ESCAPE {
            self.leave_over();
        } else if let Some(question) = self.leave_question() {
            self.lock_program.sends_key(name, Some(question));
            self.leave_clock();
        }
        true
    }

    /// Something is typed, which is the password's, or the question is not seen any more: it is over. An
    /// order goes on.
    pub fn leave_asks_no_more(&mut self) {
        if self.leave.as_ref().is_some_and(Leave::asks) {
            self.leave_over();
        }
    }

    fn leave_goes(&mut self, what: Start) {
        self.leave_orders += 1;
        let n = self.leave_orders;
        let goes = self.feed_leave(json!(what), n).map(|(piece, generation)| Is::Goes(Order { piece, generation, n }));
        self.leave_is(what, goes.unwrap_or(Is::Came(Came::Failed)), false);
    }

    fn leave_is(&mut self, what: Start, is: Is, has_closed: bool) {
        self.leave_clock_stops();
        self.leave = Some(Leave { what, is, has_closed, first: None, clock: None });
        self.leave_clock();
    }

    /// Its time begins, or begins again. With no clock there is no end to it: it is as if that had rung.
    fn leave_clock(&mut self) {
        self.leave_clock_stops();
        let of = match &self.leave {
            None => return,
            Some(Leave { is: Is::Asks, .. }) => ASKS,
            Some(Leave { is: Is::Goes(_), .. }) => GOES,
            Some(Leave { is: Is::Came(_), .. }) => SAYS,
        };
        match self.after(of, |state| state.leave_rings()) {
            None => self.leave_rings(),
            clock => {
                if let Some(l) = &mut self.leave {
                    l.clock = clock;
                }
            }
        }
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
            Is::Goes(_) => self.leave_came_to_nothing(Came::Failed),
            _ => self.leave = None,
        }
    }

    /// Nothing of it stands any more. One that is under way is taken back, as far as it can be.
    pub fn leave_over(&mut self) {
        self.leave_clock_stops();
        if let Some(Leave { is: Is::Goes(order), .. }) = self.leave.take() {
            self.feed_leave(json!("back"), order.n);
            self.end_back();
        }
    }

    /// The desktop's program says why it came to nothing.
    pub fn leave_said(&mut self, order: Order, why: Came) {
        if self.leave_is_order(order) {
            self.leave_came_to_nothing(why);
        }
    }

    /// Whether that order stands.
    pub fn leave_is_order(&self, order: Order) -> bool {
        self.leave.as_ref().is_some_and(|l| l.is == Is::Goes(order))
    }

    fn leave_came_to_nothing(&mut self, why: Came) {
        let Some(Leave { what, has_closed, .. }) = self.leave else { return };
        self.leave_over();
        self.leave_is(what, Is::Came(why), has_closed);
    }

    /// Whether the windows are closed for that order now, behind the lock: once.
    pub fn leave_closes(&mut self, order: Order) -> bool {
        match &mut self.leave {
            Some(l) if l.what != Start::Sleep && l.is == Is::Goes(order) && !l.has_closed => {
                l.has_closed = true;
                true
            }
            _ => false,
        }
    }

    /// Whether an order to close stands though the screen is locked.
    pub fn leave_stands(&self) -> bool {
        self.leave.as_ref().is_some_and(|l| l.has_closed && matches!(l.is, Is::Goes(_)))
    }

    /// At each turn of the loop: the desktop's program may have ended with it in hand.
    pub fn leave_follow(&mut self) {
        if let Some(Leave { is: Is::Goes(order), .. }) = self.leave
            && !self.feed_stands(order.piece, order.generation)
        {
            self.leave_came_to_nothing(Came::Failed);
        }
    }
}
