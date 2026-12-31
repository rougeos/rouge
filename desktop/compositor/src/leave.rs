//! What a person can start at a locked screen without the password (T2219;
//! docs/proposals/lock-and-sign-in.md, section 8).
//!
//! **[`Start`] and [`Saved`] are the whole list.** The program that draws the locked screen says one of its words,
//! after a press on it (lock_program.rs). Anything else is none of its words, and ends it. At the sign-in screen
//! Restart and Shut Down count alone, and the leave service is asked for them from here (leave_service.rs).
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
//! - **A network that the computer has saved** is joined by the same program, told `{"join":"<id>","n":5}`, and the
//!   word that comes back is `{"joins":"done","n":5}`, or `"failed"`. The id's form is looked at here, and nothing
//!   else: whether it is a saved network is the network service's to say, and no password goes with it. One that has
//!   none is joined only while the computer is on no network, which that program sees to (`joinAtLock.ts`).
//!   `JOINS_AGAIN` lies between two. One that is under way goes on as the person comes in.
//! - **`n`** is the order's, and all that the desktop's program says of one has it. A word of another order than the
//!   last is late, and passed over.
//! - **`by`** is when it has to have begun, in milliseconds of the clock that Node's `process.hrtime` is: `BEGINS`
//!   from the press. The line may lie unread while that program stands still, and what is read later is not done.
//!
//! What the list does not hold: the program that draws the locked screen runs as the person, so the services would
//! answer it without us, as they do every program of the person's outside a sandbox. The list keeps our own program
//! to what it is for. It is no wall against one that was taken over.

use std::time::{Duration, Instant};

use serde_json::json;
use smithay::{
    input::keyboard::{Keysym, ModifiersState},
    reexports::calloop::RegistrationToken,
};

use crate::{
    apps,
    leave_service::{LEAVE, SignedIn, Step},
    lock::since_boot,
    lock_program::{ESCAPE, named},
    state::Comp,
};

/// How long the question stands without a key, and a sentence.
const ASKS: Duration = Duration::from_secs(10);
const SAYS: Duration = Duration::from_secs(10);
/// By when the computer is on its way, or the desktop's program has said why not: longer than its calls may take.
const GOES: Duration = Duration::from_secs(120);
/// The same of a network, which the service joins within 75 s, or not.
const JOINS: Duration = Duration::from_secs(100);
/// By when the desktop's program has begun an order, or does not any more.
const BEGINS: Duration = Duration::from_secs(5);
/// The least time between two joins: of two that lie unread, only the last can still be begun.
const JOINS_AGAIN: Duration = BEGINS;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Came {
    /// An app has work under way, or a window did not close.
    Work,
    /// Others are signed in.
    People,
    /// The system has to finish something first. (The leave service's alone.)
    #[serde(skip_deserializing)]
    Held,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    Asks,
    Goes(Order),
    /// The same at the sign-in screen, where the leave service is asked.
    Served(Step),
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
    /// Who is signed in, where that is why, at the sign-in screen.
    signed_in: Option<SignedIn>,
    /// The first state with the question that the program was told.
    first: Option<u64>,
    clock: Option<RegistrationToken>,
    /// Since when it is at this, on the clock that goes on in a sleep, and for how long it may be.
    since: Duration,
    limit: Duration,
    /// How many of that service's answers were not known.
    unknown: u32,
}

impl Leave {
    /// Whether the leave service has had its time. (`clock` only wakes the loop for that: it stands still in a sleep,
    /// and may not be there.)
    fn is_late(&self, now: Duration) -> bool {
        matches!(self.is, Is::Served(_)) && now.saturating_sub(self.since) >= self.limit
    }

    /// What the program that draws the locked screen is told of it. `knows`: whether this screen shows somebody now.
    pub fn told(&self, knows: impl Fn(&String) -> bool) -> serde_json::Value {
        let is = match self.is {
            Is::Asks => json!("asks"),
            Is::Served(Step::Begun) => json!("begun"),
            Is::Goes(_) | Is::Served(_) => json!("goes"),
            Is::Came(why) => json!(why),
        };
        let mut told = json!({"what": self.what, "is": is, "closed": self.has_closed});
        if let Some(who) = &self.signed_in {
            let (people, others) = who.told(knows);
            (told["people"], told["others"]) = (json!(people), json!(others));
        }
        told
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
    Goes(Order),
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
        let goes = self.leave_orders(json!({"join": network}));
        self.join_is(Some(goes.map_or(JoinIs::Failed, JoinIs::Goes)));
    }

    fn join_is(&mut self, is: Option<JoinIs>) {
        if let Some(t) = self.join.clock.take() {
            self.handle.remove(t);
        }
        self.join.is = is;
        self.join.clock = match is {
            Some(JoinIs::Goes(_)) => self.after(JOINS, |state| state.join_rings()),
            Some(JoinIs::Failed) => self.after(SAYS, |state| state.join_rings()),
            None => return,
        };
        // (As for the others: `leave_clock`.)
        if self.join.clock.is_none() {
            self.join_rings();
        }
    }

    fn join_rings(&mut self) {
        self.join.clock = None;
        self.join_is(match self.join.is {
            Some(JoinIs::Goes(_)) => Some(JoinIs::Failed),
            _ => None,
        });
    }

    /// Nothing more is said of it. One that is under way goes on.
    pub fn join_over(&mut self) {
        self.join_is(None);
    }

    /// And the next need not wait for it: a sleep may have been between them, in which its clock stands still.
    pub fn join_forgets(&mut self) {
        self.join_over();
        self.join.last = None;
    }

    /// The desktop's program says what became of one.
    pub fn join_said(&mut self, order: Order, came: Joined) {
        if self.join.is == Some(JoinIs::Goes(order)) {
            self.join_is((came == Joined::Failed).then_some(JoinIs::Failed));
        }
    }

    /// The person has pressed on one of the list.
    pub fn leave_starts(&mut self, what: Start) {
        match self.leave {
            _ if self.lock.is_greeter && what == Start::Sleep => {}
            Some(Leave { is: Is::Goes(_) | Is::Served(_), .. }) => {}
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
        if self.join.is == Some(JoinIs::Failed) {
            self.join_over();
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

    /// Tells the desktop's program to do that, by a number of its own. None: there is no such program.
    fn leave_orders(&mut self, mut line: serde_json::Value) -> Option<Order> {
        self.leave_n += 1;
        let n = self.leave_n;
        (line["n"], line["by"]) = (json!(n), json!((apps::now() + BEGINS).as_millis() as u64));
        self.feed_order(&line).map(|(piece, generation)| Order { piece, generation, n })
    }

    fn leave_goes(&mut self, what: Start) {
        if self.lock.is_greeter {
            if !self.leave_line.can_open() {
                return self.leave_is(what, Is::Came(Came::Failed), false);
            }
            self.leave_is(what, Is::Served(Step::Prepares), false);
            return self.accounts_open(LEAVE);
        }
        let is = self.leave_orders(json!({"leave": what})).map_or(Is::Came(Came::Failed), Is::Goes);
        self.leave_is(what, is, false);
    }

    fn leave_is(&mut self, what: Start, is: Is, has_closed: bool) {
        self.leave_clock_stops();
        let limit = self.leave_limit(is);
        self.leave = Some(Leave { what, is, has_closed, signed_in: None, first: None, clock: None, since: since_boot(), limit, unknown: 0 });
        self.leave_clock();
    }

    fn leave_limit(&self, is: Is) -> Duration {
        match is {
            Is::Asks => ASKS,
            Is::Goes(_) => GOES,
            Is::Served(step) => self.check.limit(step.limit()),
            Is::Came(_) => SAYS,
        }
    }

    /// What the leave service is asked for, and how far that is.
    pub fn leave_served(&self) -> Option<(Start, Step)> {
        self.leave.as_ref().and_then(|l| if let Is::Served(step) = l.is { Some((l.what, step)) } else { None })
    }

    /// Whether the computer may be on its way by that: nobody can take it back, and nothing else is begun here.
    pub fn leave_is_sent(&self) -> bool {
        matches!(self.leave_served(), Some((_, Step::Sent | Step::Begun)))
    }

    /// The leave service has said something, and that is where it is now, `since` then.
    pub fn leave_goes_on(&mut self, step: Step, since: Duration) {
        let limit = self.leave_limit(Is::Served(step));
        if let Some(l) = &mut self.leave {
            (l.is, l.since, l.limit) = (Is::Served(step), since, limit);
        }
        self.leave_clock();
    }

    /// Ends what the leave service was asked for, if it has had its time.
    pub fn leave_ends_late(&mut self) {
        if self.leave.as_ref().is_some_and(|l| l.is_late(since_boot())) {
            self.leave_came_to_nothing(Came::Failed);
            // (The program is told of it in the next turn.)
            self.loop_signal.wakeup();
        }
    }

    /// One more of its answers is not known. How many that makes.
    pub fn leave_unknown(&mut self) -> u32 {
        self.leave.as_mut().map_or(0, |l| {
            l.unknown += 1;
            l.unknown
        })
    }

    /// It has said why not.
    pub fn leave_refused(&mut self, why: Came, signed_in: Option<SignedIn>) {
        self.leave_came_to_nothing(why);
        if let Some(l) = &mut self.leave {
            l.signed_in = signed_in;
        }
    }

    /// Its time begins, or begins again. With no clock there is no end to it: it is as if that had rung. (But for
    /// what the leave service is asked: `leave_ends_late`.)
    fn leave_clock(&mut self) {
        self.leave_clock_stops();
        let Some(limit) = self.leave.as_ref().map(|l| l.limit) else { return };
        match self.after(limit, |state| state.leave_rings()) {
            None if self.leave_served().is_some() => {}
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
            Is::Goes(_) | Is::Served(_) => self.leave_came_to_nothing(Came::Failed),
            _ => self.leave = None,
        }
    }

    /// Nothing of it stands any more. One that is under way is taken back, as far as it can be.
    pub fn leave_over(&mut self) {
        self.leave_clock_stops();
        match self.leave.take() {
            Some(Leave { is: Is::Goes(order), .. }) => {
                self.feed_order(&json!({"leave": "back", "n": order.n}));
                self.end_back();
            }
            Some(Leave { is: Is::Served(_), .. }) => self.leave_line.leave(),
            _ => {}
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

    /// At each turn of the loop: the desktop's program may have ended with it in hand; and at the sign-in screen
    /// somebody may sign in, whom the leave service does not see yet.
    pub fn leave_follow(&mut self) {
        self.leave_ends_late();
        if matches!(self.leave_served(), Some((_, Step::Prepares))) && !self.lock_program_is_free() {
            self.leave_over();
        }
        if let Some(Leave { is: Is::Goes(order), .. }) = self.leave
            && !self.feed_stands(order.piece, order.generation)
        {
            self.leave_came_to_nothing(Came::Failed);
        }
        if let Some(JoinIs::Goes(order)) = self.join.is
            && !self.feed_stands(order.piece, order.generation)
        {
            self.join_is(Some(JoinIs::Failed));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leave(is: Is) -> Leave {
        let (since, limit) = (Duration::from_secs(100), Duration::from_secs(35));
        Leave { what: Start::Restart, is, has_closed: false, signed_in: None, first: None, clock: None, since, limit, unknown: 0 }
    }

    /// With no word of the loop's clock.
    #[test]
    fn what_the_leave_service_is_asked_has_an_end() {
        for step in [Step::Prepares, Step::Sent, Step::Begun] {
            let at = |s| leave(Is::Served(step)).is_late(Duration::from_secs(s));
            assert_eq!([99, 100, 134, 135, 9000].map(at), [false, false, false, true, true], "{step:?}");
        }
        assert!(!leave(Is::Asks).is_late(Duration::from_secs(9000)), "the rest is its clock's");
    }

    /// The list may be another one by the time that the program is told.
    #[test]
    fn it_names_those_that_the_screen_shows_now() {
        let mut l = leave(Is::Came(Came::People));
        l.signed_in = Some(SignedIn { people: vec!["annwyl".into(), "tomasz".into()], others: 1 });
        let told = |shown: &[&str]| {
            let told = l.told(|user| shown.contains(&user.as_str()));
            (told["people"].clone(), told["others"].clone())
        };
        assert_eq!(told(&["tomasz", "annwyl"]), (json!(["annwyl", "tomasz"]), json!(1)));
        assert_eq!(told(&["annwyl"]), (json!(["annwyl"]), json!(2)));
        assert_eq!(told(&[]), (json!([]), json!(3)));
    }
}
