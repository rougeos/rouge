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
//! gave. So do a sleep, `lock`, and the end of the connection. An answer that is still
//! owed then is said on the next connection.
//!
//! - **The connection** is the one for password checks (check.rs). The sign-in screen has
//!   one for this alone, beside its list's. `people` is the first thing said on each, to a
//!   service that has said that it knows these words. To any other nothing of this is said,
//!   and all is as it was before.
//! - **A screen that comes back without being picked takes no key** (`Keys`) until a press
//!   on it, or Escape: the rest of somebody's password never lands in another's field.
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
    check::{self, Answer, Said},
    lock::Event,
    state::Comp,
};

/// The version of the page that is spoken here.
const VERSION: u32 = 1;
/// How long the lock's program has for its new picture.
const DRAWS: Duration = Duration::from_millis(1500);
/// How long a sign-in screen in front waits to be told who was picked, from its `people`,
/// or from its list where the service says nothing on the other connection. After it nobody
/// else's screen can be meant.
const TOLD: Duration = Duration::from_secs(2);
/// Between two frames of the program that draws behind another session, where no screen
/// has a refresh.
const FRAME: Duration = Duration::from_millis(16);

/// The sign-in screen's connection for these words.
pub const WORDS: Holder = Holder { line: |state| &mut state.between.line, longest: 256, said: Comp::between_said, lost: Comp::between_lost };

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
    /// It was picked, and its first frame is not on a screen yet.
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

#[derive(Default)]
pub struct Between {
    /// The sign-in screen's (`WORDS`).
    line: AccountsLine,
    /// `people` was said on the connection that is open now.
    is_open: bool,
    /// The service has said once that it knows these words.
    speaks: bool,
    /// The highest number heard.
    heard: Option<u64>,
    /// The change whose `open` counts no more: it was taken, or is over.
    over: Option<u64>,
    /// It was told to get ready, and whether it was picked.
    ready: Option<bool>,
    draws: Option<Draws>,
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

    /// Whether the service knows these words.
    pub fn speaks(&self) -> bool {
        self.speaks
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
        serde_json::json!({ "speaks": self.speaks, "change": self.heard, "keys": keys })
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
    fn between_holder(&self) -> Holder {
        if self.lock.is_greeter { WORDS } else { check::HOLDER }
    }

    /// One line on the sign-in screen's connection. Err: it is none of these, or not its
    /// turn for it.
    fn between_said(&mut self, line: &[u8]) -> Result<(), &'static str> {
        match serde_json::from_slice(line).map_err(|_| check::ELSE)? {
            Said::Word(word) => self.between_word(word),
            Said::Answer(Answer::Ready { people }) => {
                self.between.line.answers()?;
                self.between_ready(people)
            }
            Said::Answer(_) => Err(TURN),
        }
    }

    fn between_lost(&mut self, why: &dyn Display) {
        if self.accounts_lost(WORDS) {
            tracing::warn!("nobody else can be brought forward now: {why}");
        }
        self.between_line_ends();
    }

    /// The service answers on the connection. `version`: of these words, 0 where it knows
    /// none. Err: the connection is to end, and why.
    pub fn between_ready(&mut self, version: u32) -> Result<(), &'static str> {
        // (One that started open is not locked as it leaves the front, so it has no part in this.)
        if version == 0 || self.lock.opens_by_tool() {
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
        (self.between.is_open, self.between.speaks) = (true, true);
        while let Some(&(word, change)) = self.between.unsaid.first() {
            line(self).say(&said_line(word, change))?;
            self.between.unsaid.remove(0);
        }
        self.between_told_stops();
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

    /// The connection has ended, by whomever. What was given on it is gone; what is owed is
    /// said on the next.
    pub fn between_line_ends(&mut self) {
        if !std::mem::take(&mut self.between.is_open) {
            return;
        }
        let (owed, locks) = (self.between_draws_no_more(), self.between.locks);
        self.between_over();
        self.between.locks = locks;
        if let Some(change) = owed {
            self.between_says("drawn", change);
        }
    }

    /// An answer, or a word of ours: now, or on the next connection.
    fn between_says(&mut self, word: &'static str, change: u64) {
        let holder = self.between_holder();
        if self.between.is_open {
            match (holder.line)(self).say(&said_line(word, change)) {
                Ok(()) => return,
                Err(why) => (holder.lost)(self, &why),
            }
        }
        self.between.unsaid.retain(|(w, _)| *w != word);
        self.between.unsaid.push((word, change));
    }

    /// One of the three words. Err: nobody has said to the service that they are known.
    pub fn between_word(&mut self, word: Word) -> Result<(), &'static str> {
        if !self.between.is_open {
            return Err(TURN);
        }
        let change = word.change();
        let Some(is_new) = self.between.hears(change) else { return Ok(()) };
        if is_new {
            self.between_over();
            self.between.unsaid.clear();
        }
        // It opens by the word from now on, or by the file, and never by both.
        self.lock.permit_ends();
        let now = Now { is_sleep_near: self.lock.is_sleep_near, is_greeter: self.lock.is_greeter, is_in_front: self.lock.is_in_front() };
        let does = word.does(&now);
        tracing::info!("the account service: {}, change {change}: {does:?}", word.name());
        match (does, word) {
            (Does::Draws, Word::GetReady { picked, user, .. }) => self.between_draws(change, picked, user),
            (Does::Opens, _) if self.between.over != Some(change) => {
                self.between.over = Some(change);
                self.lock.is_told_open = true;
                self.between_says("will_open", change);
            }
            (Does::Locks, _) => {
                self.between_over();
                self.between.over = Some(change);
                if !self.lock.is_greeter {
                    self.check_ends("the account service has it locked");
                }
                self.lock_on(Event::Order, "the account service");
                self.between.locks = Some(change);
            }
            (Does::Nothing, _) => {}
            _ => self.between_says("no", change),
        }
        Ok(())
    }

    /// What the last word gave is gone, and what was being done for it.
    fn between_over(&mut self) {
        self.between_draws_no_more();
        (self.between.ready, self.between.locks) = (None, None);
        (self.lock.is_told_open, self.lock.gets_ready) = (false, false);
    }

    /// `get_ready`: a new picture. In front, which only the sign-in screen can be, it says who
    /// was picked.
    fn between_draws(&mut self, change: u64, is_picked: bool, user: Option<String>) {
        self.between_draws_no_more();
        if self.lock.is_greeter {
            self.password.wipe();
            self.lock.said = None;
            if let Some(user) = user {
                self.greet_told(user);
            }
        }
        if self.lock.is_in_front() {
            self.between_told_stops();
            self.between_keys(match is_picked {
                true if self.between.shows => Keys::AfterFrame,
                true => Keys::Take,
                false => Keys::Never,
            });
        } else {
            self.between.ready = Some(is_picked);
            self.lock.gets_ready = true;
            // What it drew before may be hours old.
            self.lock_program_anew();
        }
        // (With no timer there would be no end to it, so it is not waited for.)
        let clock = self.handle.insert_source(Timer::from_duration(FRAME), |_, _, state| state.between_tick());
        match clock {
            Ok(clock) => self.between.draws = Some(Draws { change, state: None, since: Instant::now(), clock: Some(clock) }),
            Err(_) => self.between_says("drawn", change),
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
        if let Some(change) = self.between_draws_no_more() {
            self.between_says("drawn", change);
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
        if self.between.shows && self.lock.has_frame() {
            self.between.shows = false;
            if self.between.keys == Keys::AfterFrame {
                self.between_keys(Keys::Take);
            }
            if let Some(change) = self.between.heard {
                self.between_says("shown", change);
            }
        }
        if self.lock.is_said()
            && let Some(change) = self.between.locks.take()
        {
            self.between_says("locked", change);
        }
        if let Some(draws) = &mut self.between.draws {
            let is_drawn = match self.lock_program.told_and_drawn() {
                // The cover is what is seen.
                None => true,
                Some((told, drawn)) => drawn >= *draws.state.get_or_insert(told),
            };
            if is_drawn {
                self.between_drawn();
            }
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
        self.between_draws_no_more();
        self.between.comes();
        self.between_waits();
        self.lock_field();
    }

    /// Another session comes to the front.
    pub fn between_goes(&mut self) {
        (self.between.was_behind, self.between.shows) = (true, false);
    }

    /// The computer goes to sleep: that ends a change for everyone. The next one has another
    /// number.
    pub fn between_sleeps(&mut self) {
        self.between_over();
        self.between.over = self.between.heard;
    }

    /// The person is there: a press on the screen, or Escape.
    pub fn between_wakes(&mut self) {
        if self.between.keys == Keys::Never {
            self.between_keys(Keys::Take);
        }
    }

    /// The lock has opened: the next one is this person's own.
    pub fn between_opened(&mut self) {
        self.between.keys = Keys::Take;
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
    fn a_lower_number_is_dropped() {
        let mut b = Between::default();
        assert_eq!([41, 41, 40, 0, 42, 41, 42].map(|n| b.hears(n)), [Some(true), Some(false), None, None, Some(true), None, Some(false)]);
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
