//! A typing method, one that makes Korean or Chinese out of the keys, and what happens to a key while
//! one is on (T1922, piece 1; docs/proposals/input-methods.md, sections 4, 6 and 9).
//!
//! - **It is asked about a key only in a field** (`typing_field`): the app with the keyboard says that
//!   text is written there, and not that it is a password's. The desktop's own keys come before it, and
//!   one with Command, Control or Option held is never asked about (state.rs, `key_does`).
//! - **In an app that leaves its accents to us** (accents.rs) the keys go this way with no method on too,
//!   and in a password's field, where none is ever asked: accents as text among letters as keys can
//!   change places in it.
//! - **What comes while a question is open waits behind it,** keys and buttons, and the pointer behind
//!   a button (`Typing::waits`). So nothing overtakes, and the keyboard's own state is read in order. A
//!   key that waited is asked about only in the field that it was typed in, and only for as long as an
//!   answer may take: nothing waits for more than twice that.
//! - **A character that it does not take goes to the app as text,** in one change with what the method
//!   finished: a space sent as a key can land in front of the word that it ends. Any other key goes on
//!   as a key, after the text.
//! - **A word is finished here, without the method** (`typing_word_ends`): what is shown becomes text,
//!   and the method is told to forget it. So it is before a shortcut, a press of a button and another
//!   surface with the keyboard, the lock included, and when no answer comes.
//! - **A method that hangs or ends costs a moment and no letter:** `ANSWERS_WITHIN`, `ENDED_AFTER`,
//!   `LATES`, `ENDS`. While it owes an answer the keys go on as they are, and that answer is dropped.
//!   One whose answer can't be used is ended.
//! - What is typed is in the word that is shown and in the keys that wait, for as long as they are. None
//!   of these types can be written in a log.

use std::{
    collections::VecDeque,
    ops::Range,
    time::{Duration, Instant},
};

use smithay::{
    backend::input::{ButtonState, InputTime, KeyState},
    input::keyboard::{Keycode, Keysym},
    reexports::calloop::{
        RegistrationToken,
        timer::{TimeoutAction, Timer},
    },
    reexports::wayland_server::{Resource, backend::ClientId},
    utils::{Logical, Point},
};

use crate::{
    accents::{Accents, Made},
    engine::Engine,
    small_method::Small,
    state::{Comp, KeyFate},
    text_input::{Put, TEXT_MAX},
};

/// How long the keys wait for an answer.
const ANSWERS_WITHIN: Duration = Duration::from_millis(250);
/// A method that has not answered for this long is ended, and started again.
const ENDED_AFTER: Duration = Duration::from_secs(2);
/// So is one with this many late answers in a row.
const LATES: u32 = 3;
/// One that ends this often within `ENDS_WITHIN` is not started again.
const ENDS: usize = 3;
const ENDS_WITHIN: Duration = Duration::from_secs(60);

/// A key's press, as the layout under the method has it.
#[derive(Clone, Copy)]
pub struct Key {
    pub code: Keycode,
    pub sym: Keysym,
    pub time: InputTime,
    /// What was held, or on, with it.
    pub is_shifted: bool,
    pub is_caps: bool,
}

impl Key {
    /// The character it makes. None for Return, Tab, Backspace and the like.
    pub fn letter(&self) -> Option<char> {
        self.sym.key_char().filter(|c| !c.is_control())
    }
}

/// What a method says of the key it was asked about.
pub struct Answer {
    pub number: u64,
    /// The key is the method's, and the app gets nothing of it.
    pub is_taken: bool,
    pub finished: String,
    /// What is unfinished now, all of it.
    pub unfinished: String,
    pub marked: Option<Range<usize>>,
}

impl Answer {
    /// Whether an app can be sent it, and either text with the letter of the key besides (`typing_writes`).
    fn is_sound(&self) -> bool {
        let has_room = |text: &str| text.len() + char::MAX.len_utf8() <= TEXT_MAX;
        has_room(&self.finished) && has_room(&self.unfinished) && Put { finished: &self.finished, unfinished: &self.unfinished, marked: self.marked.clone(), is_typed: false }.is_sound()
    }
}

/// What turns the keys into text.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    /// The checks' own.
    Small,
    /// fcitx5's.
    Korean,
}

/// One start of what a method is asked of.
pub enum AskedOf {
    Small(Small),
    Engine(Box<Engine>),
}

/// What the person did while a question was open.
pub enum Waiting {
    /// The field that it was typed in (`typing_field`), and since when it waits.
    Key(Keycode, KeyState, InputTime, Option<u64>, Instant),
    Button(u32, ButtonState, InputTime),
    Pointer(Point<f64, Logical>, InputTime),
}

#[derive(Default)]
pub struct Typing {
    /// The person has added a method: who connects from now on is offered text input, if its toolkit was
    /// tried with it (toolkit.rs). For anybody else nothing changes.
    pub is_added: bool,
    /// The method that is on.
    on: Option<Method>,
    /// Who is asked. None while one is on: it has just ended.
    pub asked_of: Option<AskedOf>,
    /// The sequences of dead keys and Compose, which come before the method.
    pub accents: Accents,
    /// How many were started. A start is known by this number.
    pub starts: u32,
    ends: Vec<Instant>,
    /// The number of the last question.
    pub asked: u64,
    /// The key that waits for its answer.
    question: Option<Key>,
    /// Nobody waits for the answer to the last question any more. Until it has come nothing is asked.
    owes: bool,
    /// Runs from a question to its answer.
    clock: Option<RegistrationToken>,
    /// It has run for longer than `ANSWERS_WITHIN`.
    is_overdue: bool,
    /// The answers in a row that came only then.
    lates: u32,
    /// The field that was last asked for, and what is shown unfinished in it.
    field: u64,
    shown: String,
    waiting: VecDeque<Waiting>,
    /// `waiting` is being gone through: what is done now is what waited.
    pub is_going_on: bool,
    /// And that is a key that has waited for too long to be asked about.
    is_behind: bool,
    /// The app that was sent a key as a key, and has not said since that it has read it.
    pub reads: Option<Reads>,
    /// An app that did not say so in time. Nothing waits for it until it answers again.
    pub deaf: Option<ClientId>,
    /// For the trial: ms from a key to the app's answer, and ms that the first thing behind it waited.
    pub answers_ms: Vec<f64>,
    pub kept_ms: Vec<f64>,
}

pub struct Reads {
    client: ClientId,
    /// It was asked before this key already: once more after that answer.
    is_again: bool,
    since: Instant,
    clock: RegistrationToken,
}

/// The trial's: how long what comes after a key waits for the app at the most. 0: not at all.
fn reads_within() -> Duration {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    Duration::from_millis(*MS.get_or_init(|| std::env::var("ROUGE_TRIAL_WAIT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(0)))
}

impl Typing {
    /// Whether apps are offered text input: not where this system has no sequences, for then an accent
    /// among letters that are sent as text would be lost.
    pub fn is_offered(&self) -> bool {
        self.is_added && self.accents.is_there()
    }

    pub fn is_on(&self) -> bool {
        self.on.is_some()
    }

    /// fcitx5, if that start of it is the one that is asked.
    pub fn engine(&mut self, number: u32) -> Option<&mut Engine> {
        match &mut self.asked_of {
            Some(AskedOf::Engine(engine)) if engine.number == number => Some(engine),
            _ => None,
        }
    }

    /// fcitx5 was started and does not type yet.
    pub fn is_starting(&self) -> bool {
        matches!(&self.asked_of, Some(AskedOf::Engine(engine)) if !engine.is_ready())
    }

    /// How much waits (for the check).
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }

    /// Whether it owes an answer that nobody waits for any more (for the check).
    pub fn is_late(&self) -> bool {
        self.owes
    }

    /// Whether what comes now has to wait.
    pub fn is_busy(&self) -> bool {
        self.question.is_some() || self.reads.is_some() || (!self.waiting.is_empty() && !self.is_going_on)
    }

    /// Whether this waits behind an open question: it is done later then (`typing_goes_on`).
    pub fn waits(&mut self, what: Waiting) -> bool {
        if !self.is_busy() {
            return false;
        }
        if let Waiting::Pointer(..) = what {
            // Only behind a button, which is to land where the pointer was, and a move that waits itself.
            if !self.waiting.iter().any(|w| matches!(w, Waiting::Button(..) | Waiting::Pointer(..))) {
                return false;
            }
            self.waiting.pop_back_if(|w| matches!(w, Waiting::Pointer(..)));
        }
        self.waiting.push_back(what);
        true
    }

    /// Where the pointer will be once all that waits is done, if some of it moves it.
    pub fn pointer_goes_to(&self) -> Option<Point<f64, Logical>> {
        self.waiting.iter().rev().find_map(|w| if let Waiting::Pointer(at, _) = w { Some(*at) } else { None })
    }

    fn forgets(&mut self) {
        self.shown.clear();
        match &mut self.asked_of {
            Some(AskedOf::Small(small)) => small.forgets(),
            Some(AskedOf::Engine(engine)) => engine.forgets(),
            None => {}
        }
    }
}

impl Comp {
    /// A method is on from now, or none.
    pub fn typing_turns(&mut self, on: Option<Method>) {
        self.typing_word_ends();
        self.typing_clock_stops();
        self.typing.on = on;
        self.typing.owes = false;
        self.typing.lates = 0;
        self.typing.asked_of = None;
        self.typing.ends.clear();
        self.text_ask(on.is_some());
        self.typing_starts();
    }

    fn typing_starts(&mut self) {
        let Some(on) = self.typing.on else { return };
        self.typing.starts += 1;
        let started = match on {
            Method::Small => Ok(AskedOf::Small(Small::default())),
            Method::Korean => Engine::start(&self.handle, self.typing.starts, "hangul").map(|engine| AskedOf::Engine(Box::new(engine))),
        };
        match started {
            Ok(asked_of) => self.typing.asked_of = Some(asked_of),
            Err(e) => self.typing_starts_again(&format!("it can't be started: {e}")),
        }
    }

    /// The field that keys are written in as text now, by its number.
    pub fn typing_field(&self) -> Option<u64> {
        let field = self.text_field()?;
        (field.leaves_accents || (self.typing.is_on() && !field.kind.is_secret)).then_some(field.number)
    }

    /// A key pressed in the field that `typing_field` names.
    pub fn typing_key(&mut self, field: u64, key: Key) {
        if field != self.typing.field {
            // What was unfinished in the field before is its app's, to keep or to drop.
            self.typing.forgets();
            self.typing.accents.forgets();
            self.typing.field = field;
        }
        let made = self.typing.accents.hears(key.sym);
        if made != Made::Nothing {
            // Held, it is one key of the sequence all the same.
            self.key_repeat_stop();
        }
        match made {
            Made::Nothing => {}
            Made::Part => return,
            Made::Text(text) => {
                self.typing_word_ends();
                return self.typing_writes(Put { finished: &text, is_typed: true, ..Put::default() }, None, false);
            }
        }
        if self.typing.is_behind {
            self.typing_word_ends();
        }
        let kind = self.text_field().map(|f| f.kind);
        let may_ask = !self.typing.owes && !self.typing.is_behind && kind.is_some_and(|k| !k.is_secret);
        let Some(asked_of) = self.typing.asked_of.as_mut().filter(|_| may_ask) else {
            return self.typing_writes(Put { is_typed: true, ..Put::default() }, Some(key), false);
        };
        self.typing.asked += 1;
        let number = self.typing.asked;
        self.typing.question = Some(key);
        let asked = match asked_of {
            AskedOf::Small(small) => {
                small.asks(&self.handle, number, key);
                Ok(())
            }
            AskedOf::Engine(engine) => engine.asks(number, key, kind.is_some_and(|k| k.is_sensitive)),
        };
        self.typing.is_overdue = false;
        let clock = self.handle.insert_source(Timer::from_duration(ANSWERS_WITHIN), |_, _, state| {
            if !std::mem::replace(&mut state.typing.is_overdue, true) {
                state.typing_word_ends();
                return TimeoutAction::ToDuration(ENDED_AFTER - ANSWERS_WITHIN);
            }
            // One that still starts has a time of its own for that (engine.rs), and answers after it.
            if state.typing.is_starting() {
                return TimeoutAction::ToDuration(ENDED_AFTER - ANSWERS_WITHIN);
            }
            // (This source ends with its own answer.)
            state.typing.clock = None;
            state.typing_ended("it did not answer");
            TimeoutAction::Drop
        });
        match clock {
            Ok(token) => self.typing.clock = Some(token),
            Err(e) => {
                tracing::warn!("no timer for a typing method: {e}");
                return self.typing_ended("it can't be waited for");
            }
        }
        if let Err(why) = asked {
            self.typing_ended(&why);
        }
    }

    fn typing_clock_stops(&mut self) {
        if let Some(token) = self.typing.clock.take() {
            self.handle.remove(token);
        }
    }

    pub fn typing_answered(&mut self, answer: Answer) {
        // (Nobody is asked: it is of a method that has ended.)
        if answer.number != self.typing.asked || (self.typing.question.is_none() && !self.typing.owes) {
            return;
        }
        // While the key still waits: it goes on then.
        if !answer.is_sound() {
            return self.typing_ended("its answer can't be used");
        }
        self.typing_clock_stops();
        self.typing.owes = false;
        self.typing.lates = if self.typing.is_overdue { self.typing.lates + 1 } else { 0 };
        let Some(key) = self.typing.question.take() else {
            // It came too late, or the keyboard had gone elsewhere. The method was told to forget that word.
            if self.typing.lates == LATES {
                self.typing_ended("it was late each time");
            }
            return;
        };
        let put = Put { finished: &answer.finished, unfinished: &answer.unfinished, marked: answer.marked, is_typed: false };
        self.typing_writes(put, Some(key), answer.is_taken);
    }

    /// One change of the field, and with it a key that nobody took: a character as the end of what is
    /// finished, any other key after it. Where the change can't be made, a key that was taken goes on too.
    fn typing_writes(&mut self, put: Put, key: Option<Key>, is_taken: bool) {
        let letter = key.filter(|_| !is_taken).and_then(|k| k.letter());
        let mut finished = put.finished.to_owned();
        finished.extend(letter);
        let unfinished = put.unfinished;
        let is_change = !(finished.is_empty() && unfinished.is_empty() && self.typing.shown.is_empty());
        let is_put = is_change && self.text_put(self.typing.field, &Put { finished: &finished, ..put });
        if is_put {
            self.typing.shown = unfinished.to_owned();
        } else if is_change {
            self.typing.forgets();
        }
        let is_there = || self.text_field().is_some_and(|f| f.number == self.typing.field);
        let is_done = if is_change { is_put && (is_taken || letter.is_some()) } else { is_taken && is_there() };
        // (A menu of the app may have taken the keyboard by itself, and gets the key. Another app does not:
        // the keyboard goes there by `give_keyboard`, which ends the word first.)
        if let Some(key) = key.filter(|_| !is_done) {
            self.key_goes_on(key);
            self.typing_app_reads();
        }
    }

    /// The person goes on elsewhere, or with something else than text: the word ends, and so does a sequence
    /// that was begun.
    pub fn typing_breaks_off(&mut self) {
        self.typing.accents.forgets();
        self.typing_word_ends();
    }

    /// The word is finished as it is shown. A key that waits for its answer goes on as it is.
    fn typing_word_ends(&mut self) {
        let key = self.typing.question.take();
        if key.is_none() && self.typing.shown.is_empty() {
            return;
        }
        self.typing.owes |= key.is_some();
        let shown = std::mem::take(&mut self.typing.shown);
        self.typing.forgets();
        self.typing_writes(Put { finished: &shown, ..Put::default() }, key, false);
    }

    /// The method's program has ended, or is ended here for its silence.
    pub fn typing_ended(&mut self, why: &str) {
        // (Turned off meanwhile.)
        if self.typing.asked_of.take().is_none() {
            return;
        }
        self.typing_clock_stops();
        self.typing_word_ends();
        // Before the next one starts: the word that they belong to is over.
        self.typing_goes_on();
        self.typing.owes = false;
        self.typing.lates = 0;
        self.typing_starts_again(why);
    }

    /// The next start, unless too many have ended.
    fn typing_starts_again(&mut self, why: &str) {
        let now = Instant::now();
        self.typing.ends.retain(|t| now.duration_since(*t) < ENDS_WITHIN);
        self.typing.ends.push(now);
        if self.typing.ends.len() >= ENDS {
            tracing::warn!("the typing method has ended {ENDS} times within {} s ({why}): it stays off", ENDS_WITHIN.as_secs());
            return self.typing_turns(None);
        }
        tracing::warn!("the typing method has ended ({why}), and is started again");
        self.typing_starts();
    }

    /// What waited is done, up to the next question.
    pub fn typing_goes_on(&mut self) {
        while self.typing.question.is_none()
            && self.typing.reads.is_none()
            && let Some(what) = self.typing.waiting.pop_front()
        {
            self.typing.is_going_on = true;
            match what {
                Waiting::Key(code, state, time, field, since) => {
                    self.typing.is_behind = since.elapsed() > ANSWERS_WITHIN + reads_within();
                    let field = field.filter(|f| self.typing_field() == Some(*f));
                    self.key_is_done(code, state, time, field);
                    self.typing.is_behind = false;
                }
                Waiting::Button(button, state, time) => self.button_input(button, state, time),
                Waiting::Pointer(at, time) => self.pointer_to(at, time),
            }
            self.typing.is_going_on = false;
        }
    }

    /// A key went to the app as a key, in a field: what comes next waits until the app has read it.
    pub fn typing_app_reads(&mut self) {
        let most = reads_within();
        let focus = self.seat.get_keyboard().unwrap().current_focus();
        let Some(client) = focus.and_then(|f| f.client()).map(|c| c.id()) else { return };
        if most.is_zero() || self.typing.deaf.as_ref() == Some(&client) {
            return;
        }
        self.typing_reads_no_more();
        let clock = self.handle.insert_source(Timer::from_duration(most), |_, _, state| {
            if let Some(reads) = state.typing.reads.take() {
                state.typing.answers_ms.push(-1.0);
                state.typing_kept();
                state.typing.deaf = Some(reads.client);
                state.typing_goes_on();
            }
            TimeoutAction::Drop
        });
        let Ok(clock) = clock else { return };
        let is_again = !self.ping_now(&client);
        self.typing.reads = Some(Reads { client, is_again, since: Instant::now(), clock });
    }

    fn typing_kept(&mut self) {
        if let Some(since) = self.typing.waiting.iter().find_map(|w| if let Waiting::Key(_, KeyState::Pressed, _, _, since) = w { Some(*since) } else { None }) {
            self.typing.kept_ms.push(since.elapsed().as_secs_f64() * 1000.0);
        }
    }

    fn typing_reads_no_more(&mut self) {
        if let Some(reads) = self.typing.reads.take() {
            self.handle.remove(reads.clock);
        }
    }

    /// An app has answered a ping.
    pub fn typing_app_answered(&mut self, client: &ClientId) {
        self.typing.deaf.take_if(|c| c == client);
        let Some(reads) = self.typing.reads.as_mut().filter(|r| r.client == *client) else { return };
        if std::mem::take(&mut reads.is_again) && self.ping_now(client) {
            return;
        }
        let ms = self.typing.reads.as_ref().map_or(0.0, |r| r.since.elapsed().as_secs_f64() * 1000.0);
        self.typing.answers_ms.push(ms);
        self.typing_kept();
        self.typing_reads_no_more();
        self.typing_goes_on();
    }

    /// Nothing is unfinished and nothing waits: the screen is about to lock, or the session pauses and the
    /// releases that would come won't.
    pub fn typing_settles(&mut self) {
        self.typing_breaks_off();
        self.typing_reads_no_more();
        while !self.typing.waiting.is_empty() {
            self.typing_reads_no_more();
            self.typing_goes_on();
            self.typing_breaks_off();
        }
    }

    /// The repeat of a key that is held in a field. False: it is over.
    pub fn typing_repeats(&mut self, key: Key) -> bool {
        let held = self.seat.get_keyboard().unwrap().modifier_state();
        let field = self.typing_field().filter(|f| *f == self.typing.field && !(held.ctrl || held.alt || held.logo));
        // (With a question open, this time is left out.)
        if let Some(field) = field.filter(|_| !self.typing.is_busy()) {
            self.typing_key(field, key);
        }
        // (It may have gone on as a key, which the app repeats.)
        field.is_some() && matches!(self.key_fates.get(&key.code), Some(KeyFate::Typed))
    }
}
