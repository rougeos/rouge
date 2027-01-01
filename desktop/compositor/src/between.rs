//! The change from one signed-in person to another, as far as this compositor has a
//! part in it (T2315). Every line that goes over the connection is in
//! docs/proposals/between-people-line.md, and the reasons are in
//! docs/proposals/several-people.md, section 3.
//!
//! The account service alone changes who is in front. It says three words to a
//! compositor, each with the number of its change, and each has its answer:
//!
//! - **`get_ready`**, to one behind: the lock's program draws a new picture, and
//!   `drawn` says that it is there. After `DRAWS` it is said all the same, and the cover
//!   comes to the front instead.
//! - **`open`**, to one behind whose person has just signed in at the sign-in screen: it
//!   opens as it comes to the front, once.
//! - **`lock`**, to any: `locked` once nothing of the desktop is on a lit screen.
//!
//! What does not fit is answered with `no` (`Word::does` is the page's table). One with a
//! lower number than the highest heard is dropped, and a higher one ends what a lower one
//! gave. So do a sleep, `lock`, and the end of the connection. An answer that could not be
//! said is said on the next connection, as long as it is true: `will_open` never, and what
//! is said of a stay in front only until that is over.
//!
//! - **The connection** is the one for password checks (check.rs). The sign-in screen has
//!   one for this alone, beside its list's. `people` is the first thing said on each, to a
//!   service that has said that it knows these words. To any other nothing of this is said,
//!   and all is as it was before.
//! - **The person asks for somebody else** (`between_asks`) on their own locked screen,
//!   or at the sign-in screen for one who is signed in, by a press or Return and never by a
//!   program's word alone. The cover has a sign for it, for where no program draws the
//!   locked screen: a press on it, or Tab and Return. That ends a check, and what was typed goes. One change is asked for
//!   at a time. Until the other's screen is there no key counts but Escape, which gives it
//!   up, as do a sleep and a limit: the connection ends, so that nothing the service still
//!   says of it has a way in. It is offered only where the service says that it can.
//! - **A screen that comes back without being picked takes no key** (`Keys`) until a press
//!   on it, or Escape: the rest of somebody's password never lands in another's field. One that
//!   was picked takes them once it is what is seen, and the sign-in screen with the name that
//!   was picked.
//! - **The log** has the words and their numbers, and nobody's name.

use std::{
    fmt::Display,
    time::{Duration, Instant},
};

use smithay::reexports::calloop::{
    RegistrationToken,
    timer::{TimeoutAction, Timer},
};

use crate::{
    accounts_line::{AccountsLine, Holder, TURN},
    check::{self, Answer, Answered, Said},
    greet,
    lock::{Event, Sign, Stage},
    state::Comp,
};

/// The version of the page that is spoken here: with the question for an administrator (administrator.rs).
const VERSION: u32 = 2;
/// How long the lock's program has for its new picture.
const DRAWS: Duration = Duration::from_millis(1500);
/// How long a sign-in screen in front waits to be told who was picked, from its `people`,
/// or from its list where the service says nothing on the other connection. After it nobody
/// else's screen can be meant.
pub const TOLD: Duration = Duration::from_secs(2);
/// From the press to the service's first word of the change, with a new connection if one is
/// needed; and then for the change, as long as this session is in front. (The service gives
/// one up before that.)
const TAKEN: Duration = Duration::from_secs(1);
const CHANGES: Duration = Duration::from_secs(15);
/// How long a change that is taken goes on before it has a sign.
const MOMENT: Duration = Duration::from_millis(1500);
/// Between two frames of the program that draws behind another session, where no screen
/// has a refresh.
const FRAME: Duration = Duration::from_millis(16);
/// How long `will_open` waits for the picture that the desktop arrives with: a sign-in waits for its move
/// no longer than this. (The service gives it 1 s.)
const SOON: Duration = Duration::from_millis(300);

/// The sign-in screen's connection for these words.
pub const WORDS: Holder = Holder { line: |state| &mut state.between.line, longest: check::LONGEST, end: b'\n', opened: |_| {}, said: Comp::between_said, lost: Comp::between_lost };

/// What the account service says at any moment.
#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(tag = "say", rename_all = "snake_case")]
pub enum Word {
    /// This one comes to the front next.
    GetReady {
        change: u64,
        /// The person chose it: keys count right after its first frame.
        #[serde(default)]
        picked: bool,
        /// To the sign-in screen: who was chosen.
        #[serde(default)]
        user: Option<String>,
    },
    Open {
        change: u64,
    },
    Lock {
        change: u64,
    },
}

/// What it says of a change that was asked for, before the end.
#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum Step {
    /// It is taken, and has this number.
    Changing { change: u64 },
}

/// What a compositor is, for the table.
struct Now {
    is_sleep_near: bool,
    is_greeter: bool,
    is_in_front: bool,
}

/// What is done at a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Does {
    /// It does not fit: `no`.
    Refuses,
    /// The lock's program draws a new picture, then `drawn`.
    Draws,
    /// `will_open`, if that is not over for this change.
    Opens,
    /// It is locked, if it was not, then `locked`.
    Locks,
    /// It is locked by now, and owes no answer.
    Nothing,
}

impl Word {
    fn change(&self) -> u64 {
        match self {
            Word::GetReady { change, .. } | Word::Open { change } | Word::Lock { change } => *change,
        }
    }

    /// Without who it is about.
    fn name(&self) -> &'static str {
        match self {
            Word::GetReady { .. } => "get ready",
            Word::Open { .. } => "open",
            Word::Lock { .. } => "lock",
        }
    }

    /// The page's table. Where the lock stands makes no difference to it.
    fn does(&self, now: &Now) -> Does {
        match self {
            // A sleep goes before all else: it has ended the change for everyone.
            Word::Lock { .. } if now.is_sleep_near => Does::Nothing,
            _ if now.is_sleep_near => Does::Refuses,
            Word::Lock { .. } => Does::Locks,
            Word::GetReady { .. } if now.is_greeter || !now.is_in_front => Does::Draws,
            Word::Open { .. } if !now.is_greeter && !now.is_in_front => Does::Opens,
            Word::GetReady { .. } | Word::Open { .. } => Does::Refuses,
        }
    }
}

/// Whether the lock takes what is typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Keys {
    #[default]
    Take,
    /// It was picked, and that is not what is seen yet: its first frame, and what the lock's
    /// program was told last.
    AfterFrame,
    /// Nobody picked it: not before a press on it, or Escape.
    Never,
    /// The sign-in screen has not heard yet who was picked, if anybody.
    Waits,
}

/// The picture that is asked for by `get_ready`.
struct Draws {
    change: u64,
    /// The state that has to be drawn. None: the program is still to be told it.
    state: Option<u64>,
    since: Instant,
    clock: Option<RegistrationToken>,
}

/// The desktop arrives from the sign-in screen (lock.rs): its program draws that picture behind.
struct Arrival {
    since: Instant,
    /// The change whose `will_open` waits for that.
    owes: Option<u64>,
    /// Its frames. None: they are over.
    clock: Option<RegistrationToken>,
}

/// The change that the person has asked for.
#[derive(Default)]
struct Change {
    /// Its line, until that is said.
    asks: Option<String>,
    /// Once the service has taken it.
    number: Option<u64>,
    clock: Option<RegistrationToken>,
    /// It goes on since `MOMENT`; and the end of that.
    is_long: bool,
    moment: Option<RegistrationToken>,
}

impl Change {
    /// What comes of it at the service's answer: the sign, and the reason. None: that is
    /// no answer to it.
    fn ends(&self, answer: Answer) -> Option<(Option<Sign>, Option<String>)> {
        match (answer, self.number) {
            _ if self.asks.is_some() => None,
            (Answer::Done { change }, Some(n)) if change == n => Some((None, None)),
            (Answer::Back { change, reason }, Some(n)) if change == n => Some((Some(Sign::Cannot), Some(reason))),
            (Answer::Busy, None) => Some((Some(Sign::Wait), None)),
            // They are being signed out: a press after that is taken.
            (Answer::Unavailable { reason }, None) if reason == "closing" => Some((Some(Sign::Wait), Some(reason))),
            (Answer::Unavailable { reason }, None) => Some((Some(Sign::Cannot), Some(reason))),
            _ => None,
        }
    }
}

#[derive(Default)]
pub struct Between {
    /// The sign-in screen's (`WORDS`).
    line: AccountsLine,
    /// `people` was said on the connection that is open now.
    is_open: bool,
    /// The service has said once that it knows these words.
    speaks: bool,
    /// And that it can bring another person forward.
    has_others: bool,
    change: Option<Change>,
    /// Return is for the cover's sign for somebody else, and not for the field.
    pub has_keys: bool,
    /// The highest number heard.
    heard: Option<u64>,
    /// The change whose `open` counts no more: it was taken, or is over.
    over: Option<u64>,
    /// It was told to get ready, and whether it was picked.
    ready: Option<bool>,
    /// The end of that, once its picture is there.
    ready_clock: Option<RegistrationToken>,
    draws: Option<Draws>,
    arrival: Option<Arrival>,
    /// The change whose `lock` has no answer yet.
    locks: Option<u64>,
    /// It is in front, and its first frame since is not on a screen yet.
    shows: bool,
    /// Answers for the next connection, one of each word at most.
    unsaid: Vec<(&'static str, u64)>,
    keys: Keys,
    /// It has been behind another session.
    was_behind: bool,
    /// The end of `TOLD`.
    told_clock: Option<RegistrationToken>,
}

impl Between {
    /// Whether the lock has a field, and takes what is typed.
    pub fn takes_keys(&self) -> bool {
        self.keys == Keys::Take
    }

    /// Whether the service has been told, on the connection that is open now, that they are known here.
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Whether the service knows these words.
    pub fn speaks(&self) -> bool {
        self.speaks
    }

    /// Whether somebody else can be asked for.
    pub fn offers(&self) -> bool {
        self.has_others
    }

    /// Whether somebody else is asked for, and not there yet.
    pub fn changes(&self) -> bool {
        self.change.is_some()
    }

    /// And whether that has a sign by now.
    pub fn is_long(&self) -> bool {
        self.change.as_ref().is_some_and(|c| c.is_long)
    }

    /// A word with that number comes. None: a higher one was heard, and it is dropped.
    /// Else whether it is of another change than the last.
    fn hears(&mut self, change: u64) -> Option<bool> {
        let is_new = self.heard < Some(change);
        (self.heard <= Some(change)).then(|| {
            self.heard = Some(change);
            is_new
        })
    }

    /// Whether an `open` of the change that `word` is of still counts. It does once at most: not after one
    /// that was refused, nor after a `lock`, nor after anything that is said while a sleep is near.
    fn may_open(&mut self, word: &Word, is_sleep_near: bool) -> bool {
        let change = Some(word.change());
        let may_open = self.over != change;
        if is_sleep_near || !matches!(word, Word::GetReady { .. }) {
            self.over = change;
        }
        may_open
    }

    /// It comes to the front: whether what is typed counts from then on.
    fn comes(&mut self) {
        let is_picked = self.ready.take() == Some(true);
        self.shows = true;
        self.keys = match self.keys {
            _ if is_picked => Keys::AfterFrame,
            // (One that is in front from its start on was there before anybody could pick.)
            _ if self.was_behind && self.speaks => Keys::Never,
            keys => keys,
        };
    }

    /// For the control socket's `lock_state`.
    pub fn report(&self) -> serde_json::Value {
        let keys = match self.keys {
            Keys::Take => "take",
            Keys::AfterFrame => "after the frame",
            Keys::Never => "never",
            Keys::Waits => "wait",
        };
        serde_json::json!({ "speaks": self.speaks, "others": self.has_others, "change": self.heard, "asks": self.changes(), "keys": keys })
    }
}

fn said_line(word: &str, change: u64) -> String {
    format!("{{\"op\":\"{word}\",\"change\":{change}}}\n")
}

impl Comp {
    /// At the start, once it is known whether this session is in front, and which it is.
    pub fn between_start(&mut self) {
        self.between.was_behind = !self.is_in_front();
        if self.lock.is_greeter {
            self.between.keys = Keys::Waits;
        }
    }

    /// The connection that these words go over.
    pub fn between_holder(&self) -> Holder {
        if self.lock.is_greeter { WORDS } else { check::HOLDER }
    }

    /// One line on the sign-in screen's connection. Err: it is none of these, or not its
    /// turn for it.
    fn between_said(&mut self, line: &[u8]) -> Result<(), &'static str> {
        match serde_json::from_slice(line).map_err(|_| check::ELSE)? {
            Said::Word(word) => self.between_word(word),
            Said::Question(word) => self.asking_word(word),
            Said::Step(step) => self.between_step(step),
            Said::Answer(Answered { question: Some(_), .. }) => Err(TURN),
            Said::Answer(Answered { answer: Answer::Ready { people, others }, .. }) => {
                self.between.line.answers()?;
                self.between_ready(people, others)?;
                // For somebody who is signed in there is a field only where nobody can bring them.
                if self.greet_signed_in().is_some() {
                    self.password.wipe();
                }
                self.lock_field();
                Ok(())
            }
            Said::Answer(Answered { answer, .. }) => self.between_answered(answer),
        }
    }

    fn between_lost(&mut self, why: &dyn Display) {
        if self.accounts_lost(WORDS) {
            tracing::warn!("nobody else can be brought forward now: {why}");
        }
        self.between_line_ends();
    }

    /// The service answers on the connection. `version`: of these words, 0 where it knows
    /// none. `has_others`: it can bring another person forward. Err: the connection is to end,
    /// and why.
    pub fn between_ready(&mut self, version: u32, has_others: bool) -> Result<(), &'static str> {
        // (One that started open is not locked as it leaves the front, so it has no part in this.)
        let is_known = version > 0 && !self.lock.opens_by_tool();
        self.between.has_others = is_known && has_others;
        if !self.between.has_others {
            self.between_fails("the service brings nobody else forward");
        }
        if !is_known {
            // (The sign-in screen has asked nothing on this one, and is let go for that after a while.)
            self.between.line.close();
            if self.between.keys == Keys::Waits {
                self.between_keys(Keys::Take);
            }
            return Ok(());
        }
        let line = self.between_holder().line;
        let is_shown = self.lock.is_in_front() && self.lock.has_frame();
        line(self).say(&format!("{{\"op\":\"people\",\"version\":{VERSION},\"shown\":{is_shown}}}\n"))?;
        self.between.is_open = true;
        // `TOLD` is from its first `people`, and not from each: a service that comes and goes would keep
        // the keys away for ever.
        if !std::mem::replace(&mut self.between.speaks, true) {
            self.between_told_stops();
        }
        while let Some(&(word, change)) = self.between.unsaid.first() {
            line(self).say(&said_line(word, change))?;
            self.between.unsaid.remove(0);
        }
        self.between_change_said()?;
        self.between_waits();
        Ok(())
    }

    /// The sign-in screen is in front, and does not know yet who was picked: from now on it waits for
    /// that `TOLD` at most.
    pub fn between_waits(&mut self) {
        let has_begun = self.between.is_open || self.greet_has_list();
        if self.between.keys != Keys::Waits || self.between.told_clock.is_some() || !has_begun || !self.lock.is_in_front() {
            return;
        }
        self.between.told_clock = self.after(self.check.limit(TOLD), Comp::between_waits_no_more);
        if self.between.told_clock.is_none() {
            self.between_waits_no_more();
        }
    }

    fn between_waits_no_more(&mut self) {
        self.between.told_clock = None;
        if self.between.keys == Keys::Waits {
            tracing::info!("nobody has said who was picked: the sign-in screen takes keys");
            self.between_keys(Keys::Take);
        }
    }

    /// The connection has ended, by whomever. What was given on it is gone. `locked` is said on the next, if
    /// it is still owed, and a picture that is not drawn is owed no more: the service has a limit for it.
    pub fn between_line_ends(&mut self) {
        if !std::mem::take(&mut self.between.is_open) {
            return;
        }
        self.asking_ends();
        let locks = self.between.locks;
        self.between_over();
        self.between.locks = locks;
        // Of a change that it was asked for nobody hears any more. (One that is not said yet goes over
        // the next.)
        if self.between.change.as_ref().is_some_and(|c| c.asks.is_none()) {
            self.between_change_over();
            tracing::warn!("the change to another person has no answer: the connection is lost");
            self.between_cannot();
        }
    }

    /// An answer, or a word of ours: now, or on the next connection. (Not `will_open`: with its
    /// connection an `open` has lapsed.)
    fn between_says(&mut self, word: &'static str, change: u64) {
        let holder = self.between_holder();
        if self.between.is_open {
            match (holder.line)(self).say(&said_line(word, change)) {
                Ok(()) => return,
                Err(why) => (holder.lost)(self, &why),
            }
        }
        if word != "will_open" {
            self.between.unsaid.retain(|(w, _)| *w != word);
            self.between.unsaid.push((word, change));
        }
    }

    /// One of the three words. Err: nobody has said to the service that they are known.
    pub fn between_word(&mut self, word: Word) -> Result<(), &'static str> {
        if !self.between.is_open {
            return Err(TURN);
        }
        let change = word.change();
        let Some(is_new) = self.between.hears(change) else { return Ok(()) };
        if is_new {
            self.between_newer();
        }
        // It opens by the word from now on, or by the file, and never by both.
        self.lock.permit_ends();
        let now = Now { is_sleep_near: self.lock.is_sleep_near, is_greeter: self.lock.is_greeter, is_in_front: self.lock.is_in_front() };
        let does = word.does(&now);
        tracing::info!("the account service: {}, change {change}: {does:?}", word.name());
        let may_open = self.between.may_open(&word, now.is_sleep_near);
        match (does, word) {
            (Does::Draws, Word::GetReady { picked, user, .. }) => self.between_draws(change, picked, user),
            (Does::Opens, _) if may_open => {
                self.lock.is_told_open = true;
                self.arrival_starts(Some(change));
            }
            (Does::Locks, _) => {
                self.between_over();
                if !self.lock.is_greeter {
                    self.check_ends("the account service has it locked");
                }
                self.lock_on(Event::Order, "the account service");
                self.lock_field();
                self.between.locks = Some(change);
            }
            (Does::Nothing, _) => {}
            _ => self.between_says("no", change),
        }
        Ok(())
    }

    /// A change with a higher number than all before: nothing of those is waited for, or owed.
    fn between_newer(&mut self) {
        self.between_over();
        self.between.unsaid.clear();
        self.greet_told(None);
    }

    /// The person has pressed for another one: for `to`, or, with nobody, for whoever is then picked at
    /// the sign-in screen. What was typed goes, and a check of it.
    pub fn between_asks(&mut self, to: Option<&str>) {
        let is_locked = self.lock.stage() == Stage::Locked && !self.lock.opens_soon() && self.lock.is_in_front() && !self.lock.is_sleep_near;
        if !is_locked || !self.between.offers() || self.between.changes() || to.is_some_and(|name| !greet::is_name(name)) {
            return;
        }
        tracing::info!("another person is asked for");
        self.between.has_keys = false;
        self.check_ends("another person is asked for");
        self.password.wipe();
        (self.lock.said, self.lock.until, self.check.greet.why) = (None, None, None);
        let mut asks = serde_json::json!({ "op": "change" });
        if let Some(name) = to {
            asks["user"] = name.into();
        }
        self.between.change = Some(Change { asks: Some(format!("{asks}\n")), ..Default::default() });
        if !self.between_change_has(TAKEN) {
            // (Without a limit it could last for ever.)
            self.between_fails("no limit to its time");
            return;
        }
        let holder = self.between_holder();
        self.accounts_open(holder);
        if let Err(why) = self.between_change_said() {
            (holder.lost)(self, &why);
        }
        self.lock_field();
    }

    /// Whether a session's cover has a sign for somebody else, under the field (lock.rs). For where
    /// no program draws the locked screen.
    pub fn between_has_sign(&self) -> bool {
        self.between.offers() && !self.lock.is_greeter && !self.between.changes()
    }

    /// Whether the pointer is drawn on the cover, for that.
    pub fn between_has_pointer(&self) -> bool {
        self.between_has_sign() && self.lock.stage() == Stage::Locked
    }

    /// A press on the cover: on that sign it asks for somebody else, on a screen that takes keys too. (One that
    /// wakes it has done so by now.)
    pub fn between_press(&mut self) {
        let screen = self.pointer_screen();
        if !self.between_has_sign() || !self.between.takes_keys() || self.lock_program_has_pointer(screen) {
            return;
        }
        let (at, on) = (self.seat.get_pointer().unwrap().current_location(), self.output_rect(screen));
        if crate::lock::is_on_others(at - on.loc.to_f64(), on.size) {
            self.between_asks(None);
        }
    }

    /// The change that waits is asked for, if the service hears it now. Err: as `AccountsLine::say`.
    fn between_change_said(&mut self) -> Result<(), &'static str> {
        if !self.between.is_open {
            return Ok(());
        }
        let Some(asks) = self.between.change.as_mut().and_then(|c| c.asks.take()) else { return Ok(()) };
        (self.between_holder().line)(self).say(&asks)
    }

    /// The change has `limit` from now, in the place of the limit before. Whether it has one: where
    /// there is no timer that is the one before, if any.
    fn between_change_has(&mut self, limit: Duration) -> bool {
        let clock = self.after(self.check.limit(limit), |state| {
            if let Some(change) = &mut state.between.change {
                change.clock = None;
            }
            state.between_fails("there was no answer in time");
        });
        let Some(change) = &mut self.between.change else { return false };
        let was = if clock.is_some() { std::mem::replace(&mut change.clock, clock) } else { None };
        let has_one = change.clock.is_some();
        if let Some(t) = was {
            self.handle.remove(t);
        }
        has_one
    }

    /// One that is taken has `CHANGES` in front, and behind another session, which may be the one that it is
    /// for, as long as the service needs. (Until then it has `TAKEN`, wherever this session is.)
    fn between_change_goes_on(&mut self) {
        let is_in_front = self.lock.is_in_front();
        let Some(change) = self.between.change.as_mut().filter(|c| c.number.is_some()) else { return };
        if is_in_front {
            self.between_change_has(CHANGES);
        } else if let Some(t) = change.clock.take() {
            self.handle.remove(t);
        }
    }

    /// The service has taken the change. Err: there is none that it could have, or its number is of one that
    /// was before.
    pub fn between_step(&mut self, step: Step) -> Result<(), &'static str> {
        let Step::Changing { change: n } = step;
        if !self.between.change.as_ref().is_some_and(|c| c.asks.is_none() && c.number.is_none()) {
            return Err(TURN);
        }
        if self.between.hears(n).ok_or(TURN)? {
            self.between_newer();
        }
        tracing::info!("change {n} to another person begins");
        // (For the check, within its limit.)
        let moment = self.after(self.check.test_limit.map_or(MOMENT, |limit| limit / 2), |state| {
            if let Some(change) = &mut state.between.change {
                (change.moment, change.is_long) = (None, true);
            }
            state.lock_field();
        });
        if let Some(change) = &mut self.between.change {
            (change.number, change.is_long, change.moment) = (Some(n), moment.is_none(), moment);
        }
        self.between_change_goes_on();
        self.lock_field();
        Ok(())
    }

    /// And what came of it. Behind another session nobody sees that, and as this one comes to the front, which may
    /// be hours later, it is long over.
    pub fn between_answered(&mut self, answer: Answer) -> Result<(), &'static str> {
        tracing::info!("the change to another person: {answer:?}");
        let (sign, why) = self.between.change.as_ref().and_then(|c| c.ends(answer)).ok_or(TURN)?;
        self.between_change_over();
        if self.lock.is_in_front() {
            (self.lock.said, self.check.greet.why) = (sign, why);
        }
        self.lock_field();
        Ok(())
    }

    /// The change is given up, if one is asked for: where the service has heard of it the connection
    /// ends, and the next is opened.
    pub fn between_gives_up(&mut self, why: &str) -> bool {
        let Some(change) = self.between_change_over() else { return false };
        tracing::info!("the change to another person is given up: {why}");
        if change.asks.is_none() {
            let holder = self.between_holder();
            (holder.line)(self).close();
            self.between_line_ends();
            self.accounts_open(holder);
            self.feed_can_lock();
        }
        self.lock_field();
        true
    }

    fn between_fails(&mut self, why: &str) {
        if self.between_gives_up(why) {
            self.between_cannot();
        }
    }

    /// The person hears that it came to nothing, if they are there.
    fn between_cannot(&mut self) {
        if self.lock.is_in_front() {
            self.check.greet.why = Some("error".into());
            self.lock_says(Sign::Cannot);
        }
    }

    fn between_change_over(&mut self) -> Option<Change> {
        let mut change = self.between.change.take()?;
        for t in [change.clock.take(), change.moment.take()].into_iter().flatten() {
            self.handle.remove(t);
        }
        Some(change)
    }

    /// What the last word gave is gone, and what was being done for it.
    fn between_over(&mut self) {
        self.between_draws_no_more();
        self.between_unready();
        self.arrival_ends();
        (self.between.locks, self.lock.is_told_open) = (None, false);
    }

    /// What `get_ready` gave is gone. Behind another session it rests again.
    fn between_unready(&mut self) {
        if let Some(t) = self.between.ready_clock.take() {
            self.handle.remove(t);
        }
        (self.between.ready, self.lock.gets_ready) = (None, false);
    }

    /// `get_ready`: a new picture. In front, which only the sign-in screen can be, it says who
    /// was picked.
    fn between_draws(&mut self, change: u64, is_picked: bool, user: Option<String>) {
        self.between_draws_no_more();
        self.between_unready();
        if self.lock.is_greeter {
            // With what was typed goes a sign-in that waits to be sent.
            self.greet_ends("somebody was picked on the screen before");
            self.password.wipe();
            self.lock.said = None;
            self.greet_told(user);
        }
        if self.lock.is_in_front() {
            self.between_told_stops();
            self.between.keys = if is_picked { Keys::AfterFrame } else { Keys::Never };
        } else {
            self.between.ready = Some(is_picked);
            self.lock.gets_ready = true;
            // What it drew before may be hours old.
            self.lock_program_anew();
        }
        self.lock_field();
        let clock = self.handle.insert_source(Timer::from_duration(FRAME), |_, _, state| state.between_tick()).ok();
        let has_end = clock.is_some();
        self.between.draws = Some(Draws { change, state: None, since: Instant::now(), clock });
        // With no timer there would be no end to it, so it is not waited for.
        if !has_end {
            self.between_drawn();
        }
    }

    /// While the program draws: its frames, which no pass gives it behind another session, and
    /// the end of its time.
    fn between_tick(&mut self) -> TimeoutAction {
        let limit = self.check.limit(DRAWS);
        let Some(draws) = &mut self.between.draws else { return TimeoutAction::Drop };
        if draws.since.elapsed() >= limit {
            draws.clock = None;
            tracing::warn!("the program that draws the locked screen has no new picture in time: the cover comes to the front");
            self.between_drawn();
            return TimeoutAction::Drop;
        }
        if !self.lock.is_in_front() {
            self.answer_lock_ready();
        }
        TimeoutAction::ToDuration(FRAME)
    }

    fn between_drawn(&mut self) {
        let Some(change) = self.between_draws_no_more() else { return };
        self.between_says("drawn", change);
        // A change may come to nothing with no word of it. Then the program would draw behind the other session
        // for as long as that is there, and be shown at the next front with what it drew then.
        if self.lock.gets_ready {
            self.between.ready_clock = self.after(self.check.limit(CHANGES), |state| {
                state.between.ready_clock = None;
                tracing::info!("the account service brings nobody forward: at rest again");
                state.between_unready();
            });
        }
    }

    /// Nobody waits for the new picture any more. The change that it was for.
    fn between_draws_no_more(&mut self) -> Option<u64> {
        let draws = self.between.draws.take()?;
        if let Some(t) = draws.clock {
            self.handle.remove(t);
        }
        Some(draws.change)
    }

    /// At the end of each turn of the loop, after the lock's program was told how it is now: the
    /// answers that wait for something to be seen.
    pub fn between_turn(&mut self) {
        // (A permission says nothing: its desktop arrives from the start.)
        if self.between.arrival.is_none() && self.lock.arrives(crate::lock::since_boot()) {
            self.arrival_starts(None);
        }
        if self.between.arrival.as_ref().is_some_and(|a| a.owes.is_some()) && self.arrival_is_drawn() {
            self.arrival_says();
        }
        if self.between.shows && self.lock.has_frame() {
            self.between.shows = false;
            if let Some(change) = self.between.heard {
                self.between_says("shown", change);
            }
        }
        if self.lock.is_said()
            && let Some(change) = self.between.locks.take()
        {
            self.between_says("locked", change);
        }
        // Where it has none the cover is what is seen, which is always new. In front that is also so once the
        // program is late with it.
        let is_in_front = self.lock.is_in_front();
        let program = self.lock_program.told_and_drawn().filter(|_| !is_in_front || self.lock_program.is_seen());
        if let Some(draws) = &mut self.between.draws
            && program.is_none_or(|(told, drawn)| drawn >= *draws.state.get_or_insert(told))
        {
            self.between_drawn();
        }
        let is_new = !self.between.shows && program.is_none_or(|(told, drawn)| drawn >= told);
        if self.between.keys == Keys::AfterFrame && is_in_front && is_new {
            self.between_keys(Keys::Take);
        }
    }

    /// Whether every screen has the picture that the desktop arrives with.
    pub fn arrival_is_drawn(&self) -> bool {
        self.screens.ids().all(|s| self.lock_program.has_arrival(&self.screens[s].output))
    }

    /// Its program gets frames to draw that picture, which no pass gives it behind another session. `owes`: the
    /// change whose `will_open` is said once it is there, or after `SOON`.
    fn arrival_starts(&mut self, owes: Option<u64>) {
        self.arrival_ends();
        let is_drawn_here = self.shell.iter().any(|p| p.lock) && self.lock.arrives(crate::lock::since_boot());
        let clock = is_drawn_here.then(|| self.handle.insert_source(Timer::from_duration(FRAME), |_, _, state| state.arrival_tick()).ok()).flatten();
        let has_end = clock.is_some();
        self.between.arrival = Some(Arrival { since: Instant::now(), owes, clock });
        if !has_end {
            self.arrival_says();
        }
    }

    fn arrival_tick(&mut self) -> TimeoutAction {
        let Some(since) = self.between.arrival.as_ref().map(|a| a.since) else { return TimeoutAction::Drop };
        if since.elapsed() >= SOON && self.between.arrival.as_ref().is_some_and(|a| a.owes.is_some()) {
            tracing::warn!("the desktop's picture to arrive with is not there after {SOON:?}: it opens as it comes");
            self.arrival_says();
        }
        if since.elapsed() >= DRAWS || self.lock.is_in_front() {
            if let Some(a) = &mut self.between.arrival {
                a.clock = None;
            }
            return TimeoutAction::Drop;
        }
        self.answer_lock_ready();
        TimeoutAction::ToDuration(FRAME)
    }

    fn arrival_says(&mut self) {
        let Some(a) = &mut self.between.arrival else { return };
        let (waited, owes) = (a.since.elapsed(), a.owes.take());
        if let Some(change) = owes {
            tracing::info!("will_open after {waited:?}");
            self.between_says("will_open", change);
        }
    }

    fn arrival_ends(&mut self) {
        if let Some(clock) = self.between.arrival.take().and_then(|a| a.clock) {
            self.handle.remove(clock);
        }
    }

    /// It is in front, and sets up the screens: at the start of that, after each of them, and at
    /// each new try.
    pub fn between_sets_up(&mut self) {
        if let Some(change) = self.between.heard {
            self.between_says("setting_up", change);
        }
    }

    /// It comes to the front (lock.rs, `lock_on`).
    pub fn between_comes(&mut self) {
        self.between_sets_up();
        self.arrival_ends();
        self.between_draws_no_more();
        self.between_change_goes_on();
        self.between.comes();
        self.between_unready();
        self.between_waits();
        self.lock_field();
    }

    /// Another session comes to the front. A change that the service has goes on: it may be that one. What was
    /// to be said of this stay in front, and to be seen or waited for in it, is over.
    pub fn between_goes(&mut self) {
        (self.between.was_behind, self.between.shows, self.between.has_keys) = (true, false, false);
        self.between.unsaid.retain(|(word, _)| !matches!(*word, "setting_up" | "shown"));
        self.between_draws_no_more();
        self.arrival_ends();
        self.between_told_stops();
        if self.between.change.as_ref().is_some_and(|c| c.asks.is_some()) {
            self.between_gives_up("another session is in front");
        }
        self.between_change_goes_on();
    }

    /// The computer goes to sleep: that ends a change for everyone. The next one has another
    /// number. That it is locked stays true.
    pub fn between_sleeps(&mut self) {
        self.between_gives_up("the computer is about to sleep");
        self.between_over();
        self.between.over = self.between.heard;
        self.between.unsaid.retain(|(word, _)| *word == "locked");
    }

    /// The person is there: a press on the screen, or Escape.
    pub fn between_wakes(&mut self) {
        if self.between.keys == Keys::Never {
            self.between_keys(Keys::Take);
        }
    }

    /// The lock has opened: the next one is this person's own.
    pub fn between_opened(&mut self) {
        self.between_gives_up("the screen is open");
        (self.between.keys, self.between.has_keys) = (Keys::Take, false);
    }

    fn between_told_stops(&mut self) {
        if let Some(t) = self.between.told_clock.take() {
            self.handle.remove(t);
        }
    }

    fn between_keys(&mut self, keys: Keys) {
        self.between.keys = keys;
        self.lock_field();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Option<Word> {
        serde_json::from_str(line).ok()
    }

    #[test]
    fn the_words_of_the_page() {
        assert_eq!(read(r#"{"say":"get_ready","change":41,"picked":true}"#), Some(Word::GetReady { change: 41, picked: true, user: None }));
        assert_eq!(read(r#"{"say":"get_ready","change":41}"#), Some(Word::GetReady { change: 41, picked: false, user: None }));
        let greeter = r#"{"say":"get_ready","change":41,"picked":true,"user":"tom"}"#;
        assert_eq!(read(greeter), Some(Word::GetReady { change: 41, picked: true, user: Some("tom".into()) }));
        assert_eq!(read(r#"{"say":"open","change":41}"#), Some(Word::Open { change: 41 }));
        // A field that is not known is passed over, and a line that is not known is none.
        assert_eq!(read(r#"{"say":"lock","change":18446744073709551615,"why":"x"}"#), Some(Word::Lock { change: u64::MAX }));
        for other in [r#"{"say":"lock"}"#, r#"{"say":"close","change":1}"#, r#"{"say":"open","change":-1}"#, r#"{"say":"open","change":"1"}"#, r#"{"change":1}"#] {
            assert_eq!(read(other), None, "{other}");
        }
        assert_eq!(said_line("will_open", 41), "{\"op\":\"will_open\",\"change\":41}\n");
        // What the service reads at once, its end included, with the highest number.
        assert!(said_line("setting_up", u64::MAX).len() <= 64);
    }

    #[test]
    fn every_cell_of_the_table() {
        use Does::*;
        let words = || [Word::GetReady { change: 1, picked: true, user: None }, Word::Open { change: 1 }, Word::Lock { change: 1 }];
        for (is_sleep_near, is_greeter, is_in_front, want) in [
            (false, false, true, [Refuses, Refuses, Locks]),
            (false, false, false, [Draws, Opens, Locks]),
            (false, true, true, [Draws, Refuses, Locks]),
            (false, true, false, [Draws, Refuses, Locks]),
            (true, false, true, [Refuses, Refuses, Nothing]),
            (true, false, false, [Refuses, Refuses, Nothing]),
            (true, true, true, [Refuses, Refuses, Nothing]),
            (true, true, false, [Refuses, Refuses, Nothing]),
        ] {
            let now = Now { is_sleep_near, is_greeter, is_in_front };
            assert_eq!(words().map(|w| w.does(&now)), want, "a sleep {is_sleep_near}, the sign-in screen {is_greeter}, in front {is_in_front}");
        }
    }

    #[test]
    fn what_ends_a_change() {
        let change = |is_said: bool, number| Change { asks: (!is_said).then(String::new), number, ..Default::default() };
        let back = |change| Answer::Back { change, reason: "silent".into() };
        let no = || Answer::Unavailable { reason: "memory".into() };
        // Asked for, and not said yet: nothing is an answer to it.
        for answer in [Answer::Busy, no(), back(41), Answer::Done { change: 41 }] {
            assert_eq!(change(false, None).ends(answer), None);
        }
        // Said, and not taken.
        assert_eq!(change(true, None).ends(Answer::Busy), Some((Some(Sign::Wait), None)));
        assert_eq!(change(true, None).ends(no()), Some((Some(Sign::Cannot), Some("memory".into()))));
        let closing = Answer::Unavailable { reason: "closing".into() };
        assert_eq!(change(true, None).ends(closing), Some((Some(Sign::Wait), Some("closing".into()))));
        for answer in [back(41), Answer::Done { change: 41 }, Answer::Right, Answer::Wrong { seconds: 0, password_set: None }] {
            assert_eq!(change(true, None).ends(answer), None);
        }
        // Taken.
        assert_eq!(change(true, Some(41)).ends(Answer::Done { change: 41 }), Some((None, None)));
        assert_eq!(change(true, Some(41)).ends(back(41)), Some((Some(Sign::Cannot), Some("silent".into()))));
        for answer in [back(40), Answer::Done { change: 42 }, Answer::Busy, no(), Answer::Right] {
            assert_eq!(change(true, Some(41)).ends(answer), None);
        }
    }

    #[test]
    fn a_lower_number_is_dropped() {
        let mut b = Between::default();
        assert_eq!([41, 41, 40, 0, 42, 41, 42].map(|n| b.hears(n)), [Some(true), Some(false), None, None, Some(true), None, Some(false)]);
    }

    #[test]
    fn it_opens_once_for_each_change() {
        let get_ready = |change| Word::GetReady { change, picked: true, user: None };
        let open = |change| Word::Open { change };
        let mut b = Between::default();
        assert!(b.may_open(&get_ready(1), false) && b.may_open(&open(1), false));
        assert!(!b.may_open(&open(1), false) && !b.may_open(&get_ready(1), false));
        b.may_open(&Word::Lock { change: 2 }, false);
        assert!(!b.may_open(&open(2), false));
        // Whatever was said while a sleep was near, it opens nothing after it.
        for word in [get_ready(3), open(3), Word::Lock { change: 3 }] {
            let mut b = Between::default();
            b.may_open(&word, true);
            assert!(!b.may_open(&open(3), false), "{word:?}");
            assert!(b.may_open(&open(4), false), "and another change does");
        }
    }

    #[test]
    fn keys_count_where_somebody_picked_it() {
        let comes = |was_behind, speaks, ready, keys| {
            let mut b = Between { was_behind, speaks, ready, keys, ..Default::default() };
            b.comes();
            assert!(b.ready.is_none(), "it counts once");
            b.keys
        };
        assert_eq!(comes(true, true, Some(true), Keys::Take), Keys::AfterFrame);
        assert_eq!(comes(true, true, Some(true), Keys::Never), Keys::AfterFrame);
        assert_eq!(comes(true, true, Some(false), Keys::Take), Keys::Never);
        assert_eq!(comes(true, true, None, Keys::Take), Keys::Never);
        assert_eq!(comes(true, true, None, Keys::Waits), Keys::Never);
        // In front from its start on, after a crash; and the sign-in screen, which waits.
        assert_eq!(comes(false, true, None, Keys::Take), Keys::Take);
        assert_eq!(comes(false, true, None, Keys::Waits), Keys::Waits);
        // A service that knows none of this.
        assert_eq!(comes(true, false, None, Keys::Take), Keys::Take);
    }
}
