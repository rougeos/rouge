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
//!   answer may take: nothing waits for more than twice that, once the app has read the key before it.
//! - **A character that it does not take goes to the app as text,** in one change with what the method
//!   finished: a space sent as a key can land in front of the word that it ends. Any other key goes on
//!   as a key, after the text.
//! - **What comes after such a key waits until the app has read it** (`typing_app_reads`): many take text as
//!   it comes and look at their keys later, so a Return would land behind the word typed after it. An app
//!   that answers our pings is not felt to wait; one that stands still costs `READS_WITHIN`, once. A click,
//!   Escape, or a key with Command, Control or Option waits for no app (`is_leaving`).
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
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use smithay::{
    backend::input::{ButtonState, InputTime, KeyState},
    input::keyboard::{Keycode, Keysym, ModifiersState, keysyms},
    reexports::{
        calloop::{
            RegistrationToken,
            channel::{Event, channel},
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{Resource, backend::ClientId},
    },
    utils::{Logical, Point},
};

use crate::{
    accents::{Accents, Made},
    engine::{self, Engine, Then},
    layout::{Keymap, Names, keymap_of},
    shortcut_key::FileId,
    small_method::Small,
    state::{ClientState, Comp, KeyFate, client_id},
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

/// Within this time of a word fcitx5 writes down what it learned from it. It takes some milliseconds.
const SAVES_WITHIN: Duration = Duration::from_secs(60);

/// How long what comes after a key waits for the app to have read it. With 250 ms, one that stood still for
/// 0.44 s had its lines mixed up.
const READS_WITHIN: Duration = Duration::from_secs(1);

/// A key's press, as the layout under the method has it.
#[derive(Clone, Copy)]
pub struct Key {
    pub code: Keycode,
    pub sym: Keysym,
    pub time: InputTime,
    /// What was held, or on, with it.
    pub is_shifted: bool,
    pub is_caps: bool,
    /// The person pressed the word of this number in the list (word_list.rs): it is the method's or nobody's.
    pub is_of_list: bool,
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
    pub words: Words,
}

/// The words that a method has for what is unfinished, a page of them. The person takes one by its place, 1
/// to 9, or the marked one with Space.
#[derive(Clone, Default, PartialEq)]
pub struct Words {
    pub rows: Vec<String>,
    pub marked: Option<usize>,
    /// Whether there are pages before and after this one.
    pub has_before: bool,
    pub has_after: bool,
}

impl Answer {
    /// Whether an app can be sent it, and either text with the letter of the key besides (`typing_writes`).
    fn is_sound(&self) -> bool {
        let has_room = |text: &str| text.len() + char::MAX.len_utf8() <= TEXT_MAX;
        has_room(&self.finished) && has_room(&self.unfinished) && Put { finished: &self.finished, unfinished: &self.unfinished, marked: self.marked.clone(), is_typed: false }.is_sound()
    }
}

/// The most letters of a word that is unfinished. Pinyin takes a whole sentence, and from some 60 on it can
/// need seconds for the next one, and more memory than it has.
const LETTERS_MAX: usize = 50;

/// The code of the key 1 in the first row.
const CODE_OF_1: u32 = 10;

/// The most entries that are read of the person's list.
const LISTED: usize = 16;

/// What turns the keys into text.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    /// The checks' own.
    Small,
    /// fcitx5's.
    Korean,
    Pinyin,
}

/// One of the person's list: a layout (T2485), or a method, with the account's own layout under it.
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    Layout(Arc<Keymap>),
    Typing(Method),
}

impl Way {
    /// The person's list, `"methods": [{"layout": "ch", "variant": "fr"}, {"typing": "korean"}]` in the file that
    /// shortcut_key.rs reads, on its thread: the layouts are compiled here. The account's own layout comes before
    /// them and is not said there. What cannot be used is passed over, and what a later version knows. None: it is
    /// no list, and the last one stays.
    pub fn listed(said: Option<&serde_json::Value>) -> Option<Vec<Way>> {
        let mut ways = Vec::new();
        let entries = said.map_or(Some(&[][..]), |s| s.as_array().map(Vec::as_slice))?;
        for entry in entries.iter().take(LISTED) {
            let name = |of: &str| entry.get(of).and_then(|name| name.as_str());
            let way = match (name("typing"), name("layout")) {
                (Some("korean"), _) => Way::Typing(Method::Korean),
                (Some("pinyin"), _) => Way::Typing(Method::Pinyin),
                (None, Some(layout)) => match keymap_of(layout, name("variant").unwrap_or_default()) {
                    Ok(keymap) => Way::Layout(Arc::new(keymap)),
                    Err(_) => {
                        tracing::warn!("a keyboard layout of the person's list cannot be used, and is passed over");
                        continue;
                    }
                },
                _ => continue,
            };
            if !ways.contains(&way) {
                ways.push(way);
            }
        }
        Some(ways)
    }

    fn method(&self) -> Option<Method> {
        match self {
            Way::Layout(_) => None,
            Way::Typing(method) => Some(*method),
        }
    }

    fn is(&self, entry: &Entry) -> bool {
        match (self, entry) {
            (Way::Layout(keymap), Entry::Layout(names)) => keymap.names == *names,
            (Way::Typing(method), Entry::Typing { typing }) => method == typing,
            _ => false,
        }
    }

    /// For the menu bar's item.
    fn told(&self) -> serde_json::Value {
        match self {
            Way::Layout(keymap) => layout_told(keymap),
            Way::Typing(method) => serde_json::json!({"typing": method}),
        }
    }
}

fn layout_told(keymap: &Keymap) -> serde_json::Value {
    let Names { layout, variant } = &keymap.names;
    let mut told = serde_json::json!({"layout": layout, "name": keymap.name});
    if !variant.is_empty() {
        told["variant"] = variant.as_str().into();
    }
    told
}

impl Method {
    /// What fcitx5 calls it, if it is one of its own.
    fn of_engine(self) -> Option<&'static str> {
        match self {
            Method::Small => None,
            Method::Korean => Some("hangul"),
            Method::Pinyin => Some("pinyin"),
        }
    }
}

/// Whether this key switches the method, and if so whether it is Control-Space, which goes on through the list
/// for as long as Control is held. The other is the key 한/영 of a Korean keyboard.
pub fn switch_of(first: Option<u32>, held: &ModifiersState) -> Option<bool> {
    match first {
        Some(keysyms::KEY_space) if held.ctrl && !(held.alt || held.logo || held.shift) => Some(true),
        Some(keysyms::KEY_Hangul) if !(held.ctrl || held.alt || held.logo) => Some(false),
        _ => None,
    }
}

/// What a switch goes to, None being the account's own layout alone: to what was on before, or, `on_and_on`, to
/// the next in the list.
fn switched<'a, T: PartialEq>(ways: &'a [T], on: Option<&T>, before: Option<&'a T>, on_and_on: bool) -> Option<&'a T> {
    if !on_and_on && before != on && before.is_none_or(|b| ways.contains(b)) {
        return before;
    }
    match on.and_then(|on| ways.iter().position(|w| w == on)) {
        Some(at) => ways.get(at + 1),
        None => ways.first(),
    }
}

/// Whether the method is not asked about this key, and nobody gets it: `Up` at the first word of all, which
/// fcitx5 takes to the last page, of characters that nobody knows; and a letter more than `LETTERS_MAX`.
fn is_past_an_end(words: &Words, shown: &str, key: Key) -> bool {
    let is_first = words.marked == Some(0) && !words.has_before;
    let is_letter = key.letter().is_some_and(|c| c.is_ascii_alphabetic());
    (is_first && key.sym == Keysym::Up) || (is_letter && shown.chars().filter(char::is_ascii_alphabetic).count() >= LETTERS_MAX)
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

/// The app that was sent a key as a key, and has not said yet that it has read it.
struct Reader {
    app: ClientId,
    /// It still owed the answer to an earlier ping then. It is asked again after that.
    is_again: bool,
    clock: RegistrationToken,
}

#[derive(Default)]
pub struct Typing {
    /// The person has added a method, and not layouts alone: who connects from now on is offered text input, if
    /// its toolkit was tried with it (toolkit.rs). For anybody else nothing changes.
    pub is_added: bool,
    /// The person's list as their file has it.
    listed: Vec<Way>,
    /// What there is to switch to after the account's own layout, which is not in it a second time.
    ways: Vec<Way>,
    /// The one that is on. None: the account's own layout alone.
    way: Option<Way>,
    /// And what was before the last switch.
    before: Option<Way>,
    /// The same two for a password, on a locked screen or for a question for an administrator, which has the layouts
    /// alone. None: the account's own.
    at_lock: Option<Arc<Keymap>>,
    before_at_lock: Option<Arc<Keymap>>,
    /// Control has been held since the last switch.
    pub is_choosing: bool,
    /// It lit a dark screen as it was pressed, and is held since.
    pub has_lit: bool,
    /// Who is asked. It runs from the time that a method is in the list, on or not, so that a switch waits for
    /// nothing. None while one is on: it has just ended, or this session is not the one in front.
    pub asked_of: Option<AskedOf>,
    /// The method that it types with. None: fcitx5, and it was not told of one yet.
    is_for: Option<Method>,
    /// It has ended too often, and is started again only as the person switches.
    is_given_up: bool,
    /// What it has learned is being removed: none runs meanwhile.
    is_unlearning: bool,
    /// The file that asked for that last.
    unlearned_for: Option<FileId>,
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
    /// The words to choose from for that.
    words: Words,
    /// Runs from a word to `SAVES_WITHIN`, or what a check says instead.
    saves: Option<RegistrationToken>,
    pub saves_within: Option<Duration>,
    waiting: VecDeque<Waiting>,
    /// `waiting` is being gone through: what is done now is what waited.
    pub is_going_on: bool,
    /// And that is a key that has waited for too long to be asked about.
    is_behind: bool,
    reader: Option<Reader>,
    /// Since when nobody waits for an app any more.
    read_at: Option<Instant>,
    /// Among what waits the person has gone on to something else than text: none of it waits for an app.
    pub is_leaving: bool,
    /// What the menu bar was last told (`typing_told`).
    pub told: Option<serde_json::Value>,
}

/// `{"method":{"typing":"korean"}}` from the menu bar: what the person chose in its menu.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    method: Entry,
}

/// One of the person's list by its name, or the account's own layout.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(untagged)]
enum Entry {
    Typing { typing: Method },
    Layout(Names),
}

impl Typing {
    /// Whether apps are offered text input: not where this system has no sequences, for then an accent
    /// among letters that are sent as text would be lost.
    pub fn is_offered(&self) -> bool {
        self.is_added && self.is_offered_to_pieces()
    }

    /// Whether the desktop's own pieces are. They start before the person's list is read, and hear nothing of it
    /// until a method is on.
    pub fn is_offered_to_pieces(&self) -> bool {
        self.accents.is_there()
    }

    pub fn is_on(&self) -> bool {
        self.on().is_some()
    }

    /// The method that is on. None: the keys are a layout's alone.
    pub fn on(&self) -> Option<Method> {
        self.way.as_ref()?.method()
    }

    /// Whether the keys that switch are the desktop's. Without a choice they are the app's.
    pub fn has_choice(&self) -> bool {
        !self.ways.is_empty()
    }

    /// The layouts of the list: a password is typed with nothing else.
    fn layouts(&self) -> Vec<Arc<Keymap>> {
        let layout = |way: &Way| match way {
            Way::Layout(keymap) => Some(keymap.clone()),
            Way::Typing(_) => None,
        };
        self.ways.iter().filter_map(layout).collect()
    }

    /// The first method there is to switch to.
    fn first(&self) -> Option<Method> {
        self.ways.iter().find_map(Way::method)
    }

    /// fcitx5, if that start of it is the one that is asked.
    pub fn engine(&mut self, number: u32) -> Option<&mut Engine> {
        match &mut self.asked_of {
            Some(AskedOf::Engine(engine)) if engine.number == number => Some(engine),
            _ => None,
        }
    }

    /// fcitx5 goes on with this method of its own, with no new start. False: it is not one, or it does not run.
    fn goes_over(&mut self, to: Method) -> bool {
        let (Some(AskedOf::Engine(engine)), Some(name)) = (&mut self.asked_of, to.of_engine()) else { return false };
        let does = engine.turns(name).is_ok();
        if does {
            self.is_for = Some(to);
        }
        does
    }

    /// fcitx5 was started and does not type yet.
    pub fn is_starting(&self) -> bool {
        matches!(&self.asked_of, Some(AskedOf::Engine(engine)) if !engine.is_ready())
    }

    /// How much waits (for the check).
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }

    /// Whether an app is waited for (for the check).
    pub fn is_app_reading(&self) -> bool {
        self.reader.is_some()
    }

    /// Whether the release of this key waits.
    pub fn lets_go(&self, code: Keycode) -> bool {
        self.waiting.iter().any(|w| matches!(w, Waiting::Key(c, KeyState::Released, ..) if *c == code))
    }

    /// `down`: the keys that are down, as they will be once all that waits is done.
    pub fn lets_be_down(&self, down: &mut std::collections::HashSet<Keycode>) {
        for what in &self.waiting {
            match what {
                Waiting::Key(code, KeyState::Pressed, ..) => {
                    down.insert(*code);
                }
                Waiting::Key(code, KeyState::Released, ..) => {
                    down.remove(code);
                }
                _ => {}
            }
        }
    }

    /// Whether it owes an answer that nobody waits for any more (for the check).
    pub fn is_late(&self) -> bool {
        self.owes
    }

    /// Whether what comes now has to wait.
    pub fn is_busy(&self) -> bool {
        self.question.is_some() || self.reader.is_some() || (!self.waiting.is_empty() && !self.is_going_on)
    }

    /// Whether a click or a move waits (taken.rs).
    pub fn holds_pointer(&self) -> bool {
        self.waiting.iter().any(|w| matches!(w, Waiting::Button(..) | Waiting::Pointer(..)))
    }

    /// Whether this waits, behind an open question or an app that reads: it is done later then
    /// (`typing_goes_on`).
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
        self.is_leaving |= matches!(what, Waiting::Button(_, ButtonState::Pressed, _));
        self.waiting.push_back(what);
        true
    }

    /// Where the pointer will be once all that waits is done, if some of it moves it.
    pub fn pointer_goes_to(&self) -> Option<Point<f64, Logical>> {
        self.waiting.iter().rev().find_map(|w| if let Waiting::Pointer(at, _) = w { Some(*at) } else { None })
    }

    pub fn words(&self) -> &Words {
        &self.words
    }

    /// What is unfinished, as it is shown.
    pub fn shown(&self) -> &str {
        &self.shown
    }

    fn forgets(&mut self) {
        self.shown.clear();
        self.words = Words::default();
        match &mut self.asked_of {
            Some(AskedOf::Small(small)) => small.forgets(),
            Some(AskedOf::Engine(engine)) => engine.forgets(),
            None => {}
        }
    }
}

impl Comp {
    /// The person's list has changed.
    pub fn typing_lists(&mut self, listed: Vec<Way>) {
        self.typing.listed = listed;
        self.typing_list_settles();
    }

    /// Or the account's own layout has: it is not in the list a second time.
    pub fn typing_list_settles(&mut self) {
        let own = &self.layouts.own().names;
        let is_own = |w: &&Way| matches!(w, Way::Layout(keymap) if keymap.names == *own);
        let ways: Vec<Way> = self.typing.listed.iter().filter(|w| !is_own(w)).cloned().collect();
        if ways == self.typing.ways {
            return;
        }
        self.typing.ways = ways;
        self.typing.is_added = self.typing.first().is_some();
        self.typing.is_given_up = false;
        let layouts = self.typing.layouts();
        let is_gone = self.typing.at_lock.take_if(|on| !layouts.contains(on)).is_some();
        let way = self.typing.way.take().filter(|way| self.typing.ways.contains(way));
        self.typing_is(way);
        // What was typed at the lock was typed in that one.
        if is_gone && !self.check.runs() {
            self.password.wipe();
            self.lock_field();
        }
    }

    /// A key that switches (`switch_of`). The word is finished as it is shown; a sequence of dead keys goes on.
    pub fn typing_switches(&mut self, is_held: bool) {
        let is_taken = self.keys_are_taken();
        let typing = &mut self.typing;
        if is_taken {
            let to = switched(&typing.layouts(), typing.at_lock.as_ref(), typing.before_at_lock.as_ref(), typing.is_choosing).cloned();
            if !typing.is_choosing {
                typing.before_at_lock = typing.at_lock.clone();
            }
            typing.is_choosing = is_held;
            typing.at_lock = to;
            return self.typing_lays();
        }
        let to = switched(&typing.ways, typing.way.as_ref(), typing.before.as_ref(), typing.is_choosing).cloned();
        if !typing.is_choosing {
            typing.before = typing.way.clone();
        }
        typing.is_choosing = is_held;
        typing.is_given_up = false;
        self.typing_is(to);
    }

    /// A method is on from now, or none, and is started anew.
    pub fn typing_turns(&mut self, on: Option<Method>) {
        self.typing_stops(None);
        self.typing_is(on.map(Way::Typing));
    }

    fn typing_is(&mut self, way: Option<Way>) {
        self.typing_word_ends();
        self.typing.way = way;
        self.text_ask(self.typing.is_on());
        self.typing_runs();
        self.typing_lays();
    }

    /// The keys have the layout that is on. With a method on they have the account's own.
    fn typing_lays(&mut self) {
        let listed = match &self.typing.way {
            _ if self.keys_are_taken() => self.typing.at_lock.clone(),
            Some(Way::Layout(keymap)) => Some(keymap.clone()),
            _ => None,
        };
        self.layout_is(listed);
    }

    /// The screen has locked or opened, a question for an administrator has come or gone, the computer sleeps or
    /// another session comes in front, or the cover is where the program would say which layout is on. A password is
    /// typed in the account's own then, whatever the person was writing in.
    pub fn typing_at_lock_forgets(&mut self) {
        let was = self.typing.at_lock.take();
        (self.typing.before_at_lock, self.typing.is_choosing) = (None, false);
        self.typing_lays();
        // (A picture that says the other is not shown again.)
        if was.is_some() && self.lock.is_shut() {
            self.lock_program_anew();
        }
    }

    /// Whether the person may go to another now: there is one, and on a locked screen it is seen which is on and the
    /// keys are the field's. Control that lit a dark screen has done that alone. For a question for an administrator
    /// it is the same.
    pub fn typing_may_switch(&self) -> bool {
        if !self.lock.is_shut() {
            return match self.asking.has_keys() {
                true => self.asking_is_free() && !self.typing.layouts().is_empty(),
                // (One without the keys leaves them to the app, which the key for the next layout is then.)
                false => !self.asking.has_input() && self.typing.has_choice(),
            };
        }
        let has_lit = self.typing.has_lit || self.unused.only_lights;
        self.lock_program.has_field() && self.lock_program_is_free() && !has_lit && !self.typing.layouts().is_empty()
    }

    /// The person chose one on the locked screen, by its place in what `typing_at_lock` tells.
    pub fn typing_at_lock_is(&mut self, place: usize) {
        let layouts = self.typing.layouts();
        if place > layouts.len() {
            return;
        }
        let to = place.checked_sub(1).map(|at| layouts[at].clone());
        let typing = &mut self.typing;
        if to != typing.at_lock {
            typing.before_at_lock = typing.at_lock.clone();
        }
        (typing.at_lock, typing.is_choosing) = (to, false);
        self.typing_lays();
    }

    /// For the locked screen or a question for an administrator: the layouts by their names, the account's own first,
    /// and which of them the seat has, whatever was asked of it. (As it opens, and open, that is the session's: the
    /// account's own is said.) None: there is that one alone.
    pub fn typing_at_lock(&self) -> Option<serde_json::Value> {
        let layouts = self.typing.layouts();
        let mut all: Vec<_> = std::iter::once(self.layouts.own()).chain(layouts.iter().map(|l| &**l)).collect();
        let has = if self.keys_are_taken() { self.layouts.has() } else { self.layouts.own() };
        let on = all.iter().position(|l| l.names == has.names).unwrap_or(all.len());
        // (It took none of these, and has one that is in the list no more. That can't be chosen.)
        if on == all.len() {
            all.push(has);
        }
        let names: Vec<&str> = all.iter().map(|l| &*l.name).collect();
        (names.len() > 1).then(|| serde_json::json!({"names": names, "on": on}))
    }

    /// What is asked runs while there is a method to switch to and this session is in front: nothing of a
    /// person who is away runs beside the next one's. (Without a list a check has turned it on.)
    pub fn typing_runs(&mut self) {
        let is_wanted = !self.typing.is_unlearning && if self.typing.first().is_some() { self.lock.is_in_front() && !self.typing.is_given_up } else { self.typing.is_on() };
        let other = self.typing.on().filter(|on| self.typing.is_for != Some(*on));
        if !is_wanted || other.is_some_and(|other| !self.typing.goes_over(other)) {
            self.typing_stops(None);
        }
        if is_wanted && self.typing.asked_of.is_none() {
            self.typing.ends.clear();
            self.typing_starts();
        }
    }

    /// `then`: once its program has ended, if there is one.
    fn typing_stops(&mut self, then: Option<Then>) {
        self.typing_word_ends();
        self.typing_clock_stops();
        self.typing.owes = false;
        self.typing.lates = 0;
        match (self.typing.asked_of.take(), then) {
            (Some(AskedOf::Engine(engine)), then) => engine.leaves(then),
            (_, Some(then)) => engine::on_its_thread(then),
            _ => {}
        }
    }

    /// What fcitx5 has learned is forgotten, as the person asks in Settings (shortcut_key.rs): it ends, what it
    /// wrote is removed, and it starts anew with the same method. `asked`: the file that asks, which does so once,
    /// however often it is read before it is written anew. `done`, on a thread of its own: once nothing is left.
    pub fn typing_unlearns(&mut self, asked: FileId, done: impl FnOnce() + Send + 'static) {
        let is_known = self.typing.unlearned_for.replace(asked) == Some(asked);
        // (What another file asks meanwhile is one with it.)
        if is_known || self.typing.is_unlearning {
            return;
        }
        let (over, told) = channel::<()>();
        let told = self.handle.insert_source(told, |event, _, state| {
            if matches!(event, Event::Closed) {
                state.typing.is_unlearning = false;
                state.typing_runs();
            }
        });
        if let Err(e) = told {
            return tracing::warn!("what a typing method has learned is not removed: {e}");
        }
        self.typing.is_unlearning = true;
        self.typing_stops(Some(Box::new(move || {
            let gone = engine::unlearns();
            // (Typing does not wait for the file.)
            drop(over);
            match gone {
                Ok(()) => done(),
                Err(e) => tracing::warn!("what a typing method has learned can't be removed: {e}"),
            }
        })));
    }

    fn typing_starts(&mut self) {
        let on = self.typing.on();
        let Some(first) = on.or(self.typing.first()) else { return };
        self.typing.starts += 1;
        self.typing.is_for = on;
        let started = if first.of_engine().is_none() {
            self.typing.is_for = Some(first);
            Ok(AskedOf::Small(Small::default()))
        } else {
            // With none on yet it has the plain letters: pinyin holds 40 MB from the time that it is turned to.
            let name = on.and_then(Method::of_engine).unwrap_or(Engine::PLAIN);
            Engine::start(&self.handle, self.typing.starts, name).map(|engine| AskedOf::Engine(Box::new(engine)))
        };
        match started {
            Ok(asked_of) => self.typing.asked_of = Some(asked_of),
            Err(e) => self.typing_starts_again(&format!("it can't be started: {e}")),
        }
    }

    /// The field that keys are written in as text now, by its number.
    pub fn typing_field(&self) -> Option<u64> {
        // (The system's question may want a password, whatever its field says.)
        let field = self.text_field().filter(|_| !self.question_has_keyboard())?;
        (field.leaves_accents || (self.typing.is_on() && !field.kind.is_secret)).then_some(field.number)
    }

    /// The words to choose from, for whoever shows them: only while the field that they were typed for is the
    /// one in use, and none once it is a password's or the screen is locked. Beside a question that has not
    /// the keys they go on: what is composed there is the app's still.
    pub fn typing_offers(&self) -> Option<&Words> {
        let words = Some(&self.typing.words).filter(|w| !w.rows.is_empty() && !self.keys_are_taken())?;
        let field = self.text_field().filter(|f| f.number == self.typing.field)?;
        (!field.kind.is_secret && !self.question_has_keyboard()).then_some(words)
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
        let may_ask = self.typing.is_on() && !self.typing.owes && !self.typing.is_behind && kind.is_some_and(|k| !k.is_secret);
        if !may_ask || self.typing.asked_of.is_none() {
            return self.typing_writes(Put { is_typed: true, ..Put::default() }, Some(key), false);
        }
        if !is_past_an_end(&self.typing.words, &self.typing.shown, key) {
            self.typing_asks(key, kind.is_some_and(|k| k.is_sensitive));
        }
    }

    /// The person pressed the word at `at` in the list that is there now.
    pub fn typing_chooses(&mut self, at: usize) {
        let typing = &self.typing;
        let Some(number) = u32::try_from(at).ok().filter(|n| *n < 9 && at < typing.words.rows.len()) else { return };
        // (While a key waits, the list is about to be another one.)
        let is_its = !typing.is_busy() && !typing.owes && self.typing_field() == Some(typing.field);
        let Some(field) = self.text_field().filter(|_| is_its) else { return };
        let code = Keycode::new(CODE_OF_1 + number);
        let sym = Keysym::new(keysyms::KEY_1 + number);
        self.typing_asks(Key { code, sym, time: InputTime::now(), is_shifted: false, is_caps: false, is_of_list: true }, field.kind.is_sensitive);
    }

    /// The method is asked about a key, and is given its time to answer.
    fn typing_asks(&mut self, key: Key, is_sensitive: bool) {
        let Some(asked_of) = self.typing.asked_of.as_mut() else { return };
        self.typing.asked += 1;
        let number = self.typing.asked;
        self.typing.question = Some(key);
        let asked = match asked_of {
            AskedOf::Small(small) => {
                small.asks(&self.handle, number, key);
                Ok(())
            }
            AskedOf::Engine(engine) => engine.asks(number, key, is_sensitive),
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

    /// What was learned from the last words is written down, all of it at once.
    fn typing_saves_soon(&mut self) {
        if self.typing.saves.is_some() {
            return;
        }
        let within = self.typing.saves_within.unwrap_or(SAVES_WITHIN);
        let timer = self.handle.insert_source(Timer::from_duration(within), |_, _, state| {
            state.typing.saves = None;
            if let Some(AskedOf::Engine(engine)) = &mut state.typing.asked_of
                && let Err(why) = engine.saves()
            {
                state.typing_ended(&why);
            }
            TimeoutAction::Drop
        });
        self.typing.saves = timer.ok();
    }

    pub fn typing_answered(&mut self, mut answer: Answer) {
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
        if self.typing.on() == Some(Method::Pinyin) {
            if !answer.finished.is_empty() {
                self.typing_saves_soon();
            }
            // A sign that has more than one form: it asks which, with words of its own. The first one is it.
            if !answer.unfinished.is_empty() && !answer.unfinished.contains(|c: char| c.is_ascii_alphabetic()) {
                answer.finished.push_str(&std::mem::take(&mut answer.unfinished));
                answer.marked = None;
                self.typing.forgets();
            }
        }
        let put = Put { finished: &answer.finished, unfinished: &answer.unfinished, marked: answer.marked, is_typed: false };
        self.typing_writes(put, Some(key), answer.is_taken);
        // (The app may not have shown it.)
        self.typing.words = if self.typing.shown.is_empty() { Words::default() } else { answer.words };
    }

    /// One change of the field, and with it a key that nobody took: a character as the end of what is
    /// finished, any other key after it. Where the change can't be made, a key that was taken goes on too.
    fn typing_writes(&mut self, put: Put, key: Option<Key>, is_taken: bool) {
        let key = key.filter(|k| !k.is_of_list);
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
        }
    }

    /// The person goes on elsewhere, or with something else than text: the word ends, and so does a sequence
    /// that was begun.
    pub fn typing_breaks_off(&mut self) {
        self.typing.accents.forgets();
        self.typing_word_ends();
        self.typing_reads_no_more();
    }

    /// A key has gone to the app that has the keyboard, as a key, in a field. What comes next waits until the
    /// app has read it, which it says by answering a ping.
    pub fn typing_app_reads(&mut self) {
        self.typing_reads_no_more();
        // (An app may leave its accents to us after the person has taken the last method away.)
        if self.typing.is_leaving || !self.typing.is_added {
            return;
        }
        let focus = self.seat.get_keyboard().unwrap().current_focus();
        let window = focus.and_then(|f| self.window_of(&f));
        let Some((app, shell)) = window.as_ref().and_then(|w| Some((client_id(w)?, Rc::new(w.toplevel()?.client())))) else { return };
        let (is_missed, is_again) = self.pings.get(&app).map_or((false, false), |p| (p.is_missed, p.pending.is_some()));
        if is_missed || !(is_again || self.ping_now(app.clone(), shell)) {
            return;
        }
        let clock = self.handle.insert_source(Timer::from_duration(READS_WITHIN), |_, _, state| {
            // (This source ends with its own answer.)
            if let Some(reader) = state.typing.reader.take() {
                state.typing.read_at = Some(Instant::now());
                if let Some(ping) = state.pings.get_mut(&reader.app) {
                    ping.is_missed = true;
                }
            }
            TimeoutAction::Drop
        });
        // (With no clock nothing waits.)
        if let Ok(clock) = clock {
            self.typing.reader = Some(Reader { app, is_again, clock });
        }
    }

    /// An app has answered a ping.
    pub fn typing_app_answers(&mut self, app: &ClientId) {
        let Some(reader) = self.typing.reader.as_mut().filter(|r| r.app == *app) else { return };
        if std::mem::take(&mut reader.is_again)
            && let Some(shell) = self.pings.get(app).map(|p| p.shell.clone())
            && self.ping_now(app.clone(), shell)
        {
            return;
        }
        self.typing_reads_no_more();
    }

    fn typing_reads_no_more(&mut self) {
        if let Some(reader) = self.typing.reader.take() {
            self.handle.remove(reader.clock);
            self.typing.read_at = Some(Instant::now());
        }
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
            self.typing.is_given_up = true;
            self.typing_stops(None);
            // (A layout that is on has nothing to do with it.)
            let layout = self.typing.way.take_if(|way| way.method().is_none());
            return self.typing_is(layout);
        }
        tracing::warn!("the typing method has ended ({why}), and is started again");
        self.typing_starts();
    }

    /// What waited is done, up to the next question or the next app that reads.
    pub fn typing_goes_on(&mut self) {
        if self.typing.is_leaving {
            self.typing_reads_no_more();
        }
        while self.typing.question.is_none()
            && self.typing.reader.is_none()
            && let Some(what) = self.typing.waiting.pop_front()
        {
            self.typing.is_going_on = true;
            match what {
                Waiting::Key(code, state, time, field, since) => {
                    // (What it waited for an app is not the method's doing.)
                    let since = self.typing.read_at.map_or(since, |t| t.max(since));
                    self.typing.is_behind = since.elapsed() > ANSWERS_WITHIN;
                    let field = field.filter(|f| self.typing_field() == Some(*f));
                    self.key_is_done(code, state, time, field);
                    self.typing.is_behind = false;
                }
                Waiting::Button(button, state, time) => self.button_input(button, state, time),
                Waiting::Pointer(at, time) => self.pointer_to(at, time),
            }
            self.typing.is_going_on = false;
        }
        self.typing.is_leaving &= !self.typing.waiting.is_empty();
        let told = self.typing_told();
        if told != self.typing.told {
            self.typing.told = told;
            self.feed_update();
        }
    }

    /// The person's list for the menu bar's item, which of it is on, and why the keys type plain letters all
    /// the same. None: there is no choice, and no item.
    fn typing_told(&self) -> Option<serde_json::Value> {
        let typing = &self.typing;
        if !typing.has_choice() {
            return None;
        }
        let mut methods = vec![layout_told(self.layouts.own())];
        methods.extend(typing.ways.iter().map(Way::told));
        let on = typing.way.as_ref().and_then(|on| typing.ways.iter().position(|w| w == on)).map_or(0, |at| at + 1);
        Some(serde_json::json!({"methods": methods, "on": on, "plain": self.typing_plain()}))
    }

    /// Why nobody is asked though a method is on: `app`, the one in front is of no kind that takes text, or
    /// `field`, it may want a password. Where nothing is typed, there is no reason.
    fn typing_plain(&self) -> Option<&'static str> {
        if !self.typing.is_on() {
            return None;
        }
        match self.text_field() {
            _ if self.question_has_keyboard() => Some("field"),
            Some(field) => field.kind.is_secret.then_some("field"),
            // (The window in front, for the bar's own menu may have the keyboard.)
            None => {
                let client = self.feed_focused()?.client()?;
                (!client.get_data::<ClientState>()?.takes_text).then_some("app")
            }
        }
    }

    /// The person chose one in the menu bar.
    pub fn typing_said(&mut self, say: Say) {
        let is_own = matches!(&say.method, Entry::Layout(names) if *names == self.layouts.own().names);
        let is_taken = self.input_is_taken();
        let typing = &mut self.typing;
        let to = typing.ways.iter().find(|w| w.is(&say.method)).cloned();
        if to.is_none() && !is_own || !typing.has_choice() || is_taken {
            return;
        }
        if to != typing.way {
            typing.before = typing.way.clone();
        }
        typing.is_given_up = false;
        self.typing_is(to);
    }

    /// Nothing is unfinished and nothing waits: the screen is about to lock, or the session pauses and the
    /// releases that would come won't.
    pub fn typing_settles(&mut self) {
        self.typing_breaks_off();
        while !self.typing.waiting.is_empty() {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_keys_go_nowhere_at_an_end() {
        let words = |marked, has_before| Words { rows: vec!["a".into(), "b".into()], marked, has_before, has_after: true };
        let key = |sym| Key { code: Keycode::new(38), sym, time: InputTime::from_millis(0), is_shifted: false, is_caps: false, is_of_list: false };
        let first = words(Some(0), false);
        assert!(is_past_an_end(&first, "ni", key(Keysym::Up)));
        for (words, sym) in [(&words(Some(1), false), Keysym::Up), (&words(Some(0), true), Keysym::Up), (&words(None, false), Keysym::Up), (&Words::default(), Keysym::Up), (&first, Keysym::Down)] {
            assert!(!is_past_an_end(words, "ni", key(sym)));
        }
        // Only what is still letters counts, and only a letter is one too many.
        let long = "\u{4f60}".to_owned() + &"ni hao ".repeat(LETTERS_MAX / 5);
        for (shown, sym, is_past) in [(&long[..], Keysym::a, true), (&long, Keysym::A, true), (&long, Keysym::_1, false), (&long, Keysym::BackSpace, false), (&long[..long.len() - 2], Keysym::a, false)] {
            assert_eq!(is_past_an_end(&first, shown, key(sym)), is_past, "{shown} {sym:?}");
        }
    }

    #[test]
    fn a_switch_goes_back_and_with_control_held_through_the_list() {
        let all = [Way::Typing(Method::Korean), Way::Layout(Arc::default())];
        let (korean, small) = (Some(&all[0]), Some(&all[1]));
        for (ways, on, before, on_and_on, to) in [
            // One method: there and back, however it is pressed.
            (&all[..1], None, None, false, korean),
            (&all[..1], korean, None, false, None),
            (&all[..1], korean, None, true, None),
            (&all[..1], None, korean, true, korean),
            // Two: to the one before, or on through all three.
            (&all, small, korean, false, korean),
            (&all, korean, small, false, small),
            (&all, None, None, false, korean),
            (&all, korean, None, true, small),
            (&all, small, None, true, None),
            // What was before is no longer in the list.
            (&all[..1], korean, small, false, None),
            (&all[..1], None, small, false, korean),
        ] {
            assert_eq!(switched(ways, on, before, on_and_on), to, "{ways:?} {on:?} {before:?} {on_and_on}");
        }
    }

    #[test]
    fn the_bar_chooses_an_entry_of_the_list() {
        let said = |line: &str| serde_json::from_str::<Say>(line).ok().map(|say| say.method);
        assert_eq!(said(r#"{"method":{"typing":"korean"}}"#), Some(Entry::Typing { typing: Method::Korean }));
        let names = |layout: &str, variant: &str| Some(Entry::Layout(Names { layout: layout.into(), variant: variant.into() }));
        assert_eq!(said(r#"{"method":{"layout":"us"}}"#), names("us", ""));
        assert_eq!(said(r#"{"method":{"layout":"ch","variant":"fr"}}"#), names("ch", "fr"));
        for other in [r#"{"method":"korean"}"#, r#"{"method":{"typing":"other"}}"#, r#"{"method":{}}"#, r#"{"method":{"layout":"us"},"more":1}"#] {
            assert_eq!(said(other), None, "{other}");
        }
    }

    #[test]
    fn two_keys_switch() {
        let held = |ctrl, alt, logo, shift| ModifiersState { ctrl, alt, logo, shift, ..Default::default() };
        let of = |sym, held: ModifiersState| switch_of(Some(sym), &held);
        assert_eq!(of(keysyms::KEY_space, held(true, false, false, false)), Some(true));
        assert_eq!(of(keysyms::KEY_Hangul, held(false, false, false, false)), Some(false));
        for other in [held(false, false, false, false), held(true, true, false, false), held(true, false, true, false), held(true, false, false, true)] {
            assert_eq!(of(keysyms::KEY_space, other), None);
        }
        assert_eq!(of(keysyms::KEY_Hangul, held(true, false, false, false)), None);
        assert_eq!(of(keysyms::KEY_a, held(true, false, false, false)), None);
    }
}
