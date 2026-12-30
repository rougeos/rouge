//! The program that draws the locked screen (T2218; docs/proposals/lock-and-sign-in.md, section 4).
//!
//! It is the piece of the shell whose file says `lock = yes` (pieces.rs; one has it). It draws over
//! the cover (lock.rs), which is always under it, and **the lock needs nothing of it:** the password
//! is typed, counted, checked and wiped without it. Where it is missing, late or wrong, the cover is
//! what is seen from the next frame on.
//!
//! - **Its surfaces** are layer surfaces, one an output, each of its output's size. They are kept
//!   here and are in no output's layer map, so nothing of the desktop can come upon one: they have no
//!   zone, no keyboard and no place among the windows. A window of its, or a menu that is a surface
//!   of its own, is none.
//! - **Its line** is a socket of its own (`ENV`), a JSON object a line. It is told the version,
//!   `{"lock":1}`, and then the whole state each time that changes, with a number (`Told`). No letter
//!   is ever in it, only how many there are, and no more than the field shows (`lock::DOTS_MAX`).
//!   At the sign-in screen the state has four fields more (greet.rs, `Who`): the `people`, who is
//!   `chosen`, the `step` of a sign-in that runs, and `why` the last one came to nothing.
//!   While the screen reader is on the state has `reader`: how often it has come on (spoken.rs).
//! - **With the screen reader on** it sends what is there to hear, `{"say":{"of":N,"lang":"de","text":"…"}}`,
//!   of the state N that it draws (spoken.rs): a line of `HEARD_MAX` bytes at most, any other of its words
//!   too. The compositor has it said at the lock and the sign-in screen alone, and writes it nowhere.
//! - **It says** `{"drawn":N}` once its pictures of the state N are committed, on every output;
//!   `{"submit":"now"}`, which is Return; `{"choose":"tom"}`, by the sign-in name; `{"menu":"open"}`
//!   and `{"menu":"closed"}`. The second to the fourth count after a press that it was sent, one for
//!   each press (`PRESS_LIFE`). It has no word that opens the screen. Anything else that it says ends
//!   it. On a person's own locked screen a choice asks for that person's (between.rs). A press while the lock
//!   takes no keys asks for nothing, nor does one from before a sleep or before another session was in front.
//! - **At rest** (`rests`: the screen is open, the computer goes to sleep, another session is in
//!   front, no screen is lit or they are about to go dark) it is to draw its finished picture without the time, and nothing after
//!   that. So the first frame of a lock is its picture, already there, and what a sleep or the dark leaves
//!   on the screen, which is seen again before any new frame of its, never has an old time on it. Where
//!   it did not come to rest, what it drew before is not shown after it.
//! - **Its moves** are its own, inside its picture (`moves`: whether there is to be one): it is told the
//!   stage, and what it draws says nothing of how much of the desktop is seen (lock_move.rs). While the
//!   screen is open, its picture at rest is the first one of the move that locks it, grown and blurred. So
//!   where the screen locks with no move, no picture from before that is shown: the cover is, until it has
//!   drawn itself in place (`lock_program_in_place`).
//! - **It is seen** (`LockProgram::shown`) while the cover is, as strong as that, once it has drawn a
//!   state told since the screen was open last. Not while it is late, and not after Escape three
//!   times in a row, until the next lock.
//! - **It is late** when it has not drawn a state `LATE` after it was told it. After `HANGS` it is
//!   killed and started again, but never before it has been late for the rest of that time: where we
//!   stood still ourselves it may have waited for a frame. Nobody looks while the screen is open or
//!   another session is in front. One that never answered since it started has `STARTS`.
//! - **The pointer** is its alone, and drawn, while it is seen on a locked screen. No scroll and no
//!   gesture is. As the cover takes its place, what is held on it is let go.
//! - **A menu** of its has the arrows and Tab, said on the line (`{"key":"down"}`): it never has the
//!   keyboard. What is typed closes the menu, and is the password's. Escape closes it too, and so
//!   does Return, which it is told of: the next Return is the password's.
//! - **Tab goes from the field to its bar** (T2219), and the arrows, Tab and Return are then said on the
//!   line as for a menu. The first character that is typed is the password's all the same, and brings the
//!   person back to the field, so that the Return after it is the password's too. Escape goes back and
//!   empties nothing. Return in the bar, or on something in a menu, counts as a press on the program.
//! - **What it can start** without the password is the list in leave.rs, and nothing else: `{"start":"restart"}`,
//!   or `{"join":"<id>"}` for a saved network, after a press, and `{"answer":"yes"}` or `{"answer":"no"}` to the
//!   question that then stands in its state. That question has the arrows, Tab and Return as a menu has, once its
//!   picture is here. A press that began before that is no yes to it, and those keys are nobody's until then.
//! - **With several keyboard layouts** (T2485) its state has `"layouts":{"names":["English (US)","French"],"on":1}`,
//!   and `{"layout":0}`, after a press, goes to one by its place there, as Control-Space goes to the next. A place
//!   counts once it has drawn that list. A lock begins with the account's own, the first, and so it does again after a
//!   sleep or another session, and once the cover is where it has the field: that does not say which is on. No typing
//!   method is among them.
//! - **None of the three stays** (a menu, the bar, the question) once a password is checked, somebody else is
//!   asked for or the screen goes dark: `Comp::lock_program_is_free`.
//! - **Each key it is told of** is a state too, with one more in `keys`, which it answers as any other.
//! - **A key for the volume or a light** (T2219) is the desktop's program's to act on, locked or not. What
//!   that says the level is then (feed.rs, `LevelIs`) comes on this line too, for the pill:
//!   `{"level":"volume","at":4375,"muted":false}`, an event and no state. It comes only while this program is
//!   seen on a locked screen, within `LEVEL_LIFE` of a key for that level, and `LEVELS` times a key at most:
//!   a volume that an app changes shows nothing here.
//! - **A question for an administrator** (administrator.rs) is its to draw too, over the open desktop: on a surface of
//!   its own, whose namespace ends in `QUESTION`, on the output that the state's `question` names. While one stands it has
//!   the pointer, a menu and the bar as the locked screen does, and says `{"submit":"now"}`, `{"answer":"no"}` and
//!   `{"by":1}`, an administrator by the place in the list, each after a press. The question whether it is the person
//!   (T2530) is drawn there too; a press on it is what gives it the keys where its app was not in front.
//! - **While nobody is to see it** its frames come as a hidden window's do, once a second.

use std::{
    collections::VecDeque,
    io::{ErrorKind, Read, Write},
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};

use serde_json::json;
use smithay::{
    backend::{
        input::{ButtonState, InputTime},
        renderer::utils::with_renderer_surface_state,
    },
    desktop::{LayerSurface, WindowSurfaceType},
    input::{
        keyboard::{Keysym, ModifiersState, keysyms},
        pointer::{ButtonEvent, CursorImageStatus},
    },
    output::Output,
    reexports::{
        calloop::{Interest, Mode, PostAction, RegistrationToken, generic::Generic},
        wayland_server::{
            Resource,
            protocol::{wl_output::WlOutput, wl_surface::WlSurface},
        },
    },
    utils::{IsAlive, Logical, Point, Rectangle, SERIAL_COUNTER},
    wayland::{compositor::with_states, presentation::PresentationFeedbackCachedState},
};

use crate::{
    check::PasswordSet,
    feed::{self, Level, LevelIs, SystemKey},
    greet::Who,
    launcher::{is_configured, tell_size},
    leave::{Saved, Start},
    lock::{Sign, Stage},
    password::{Did, For},
    screens::ScreenId,
    spoken::Sentence,
    state::{Comp, has_buffer},
};

/// The variable that names the program's end of its line.
pub const ENV: &str = "ROUGE_SHELL_LOCK";
const VERSION: u32 = 1;

/// How long a state may go unanswered: until the cover is shown instead, and
/// until the program is ended; and that where it has not answered yet at all.
const LATE: Duration = Duration::from_secs(1);
const HANGS: Duration = Duration::from_secs(5);
const STARTS: Duration = Duration::from_secs(30);
/// How long a sleep, or the dark, waits for the picture without the time. Then it has the cover.
pub const SETTLES: Duration = Duration::from_millis(300);
/// How long after a press, or its release, something may be asked for with it.
const PRESS_LIFE: Duration = Duration::from_secs(1);
/// The longest line that it may send: a screen's sentences.
const HEARD_MAX: usize = 4096;
/// The button that presses something of the program's: the first one.
const BTN_LEFT: u32 = 0x110;
/// Of a key's names (`named`), those that something here goes by.
pub const TAB: &str = "tab";
pub const BACKTAB: &str = "backtab";
pub const RETURN: &str = "return";
pub const ESCAPE: &str = "escape";
/// The last part of the namespace of the surface with the question for an administrator: its app's id is before it.
const QUESTION: &str = "question";
/// How long after a key for a level it is told how that level stands, and how often: as it was, no longer
/// muted, as it is, and once more.
const LEVEL_LIFE: Duration = Duration::from_secs(1);
const LEVELS: u8 = 4;
/// Within which Escape three times shows the cover instead of the program.
const ESCAPES: Duration = Duration::from_secs(2);

/// What the program is told.
#[derive(Debug, Clone, PartialEq)]
struct Told {
    stage: Stage,
    rests: bool,
    /// A sign-in's desktop arrives (lock.rs): it draws the sign-in screen's last picture.
    arriving: bool,
    /// What it draws goes and comes with the stage as the desktop does. Not with reduced motion, nor
    /// where there is no graphics card: then it stays in its place, and is faded over the desktop.
    moves: bool,
    /// The outputs, each to have a surface: the main screen's first, which has
    /// the time and the person.
    screens: Vec<String>,
    typed: usize,
    is_caps: bool,
    /// What the keyboard types with now, by its name in the keyboard's data.
    layout: String,
    /// Those that there are, as `Comp::typing_at_lock` says it, for a person who has several.
    layouts: Option<serde_json::Value>,
    check: &'static str,
    /// When the next password can be tried, in seconds since the machine
    /// started, its sleeps included: it needs no other line while that comes,
    /// nor when it is past.
    until: Option<u64>,
    /// Beside a wrong password, and only there: how the one that counts was set.
    password_set: Option<PasswordSet>,
    /// Where the account service knows of a change between people (between.rs).
    way: Option<Way>,
    /// What was started here, as `Leave::told` says it.
    leave: Option<serde_json::Value>,
    /// Of a network, as `Join::told` says it.
    join: Option<&'static str>,
    /// How many keys it was sent: a state to draw for each, so that one that hangs with them is seen to be late.
    keys: u64,
    /// While the screen reader is on: how often it has come on.
    reader: Option<u32>,
    /// At the sign-in screen.
    who: Option<Who>,
    /// The question for an administrator, as `Comp::asking_told` says it.
    question: Option<serde_json::Value>,
}

/// The way to another person.
#[derive(Debug, Clone, PartialEq)]
struct Way {
    /// There is a field, and what is typed counts.
    has_field: bool,
    /// Somebody else can be asked for.
    has_others: bool,
    /// Somebody is asked for, and is not there yet.
    is_asked: bool,
    /// Why the last change came to nothing, while its sign stands: the service's reason.
    why: Option<String>,
}

impl Told {
    fn line(&self, n: u64) -> serde_json::Value {
        let mut line = json!({
            "n": n, "stage": self.stage.name(), "rests": self.rests, "moves": self.moves, "screens": self.screens,
            "typed": self.typed, "caps": self.is_caps, "layout": self.layout, "check": self.check, "until": self.until, "keys": self.keys,
        });
        if self.arriving {
            line["arriving"] = true.into();
        }
        if let Some(way) = &self.way {
            (line["field"], line["others"], line["change"], line["why"]) = (json!(way.has_field), json!(way.has_others), json!(way.is_asked), json!(way.why));
        }
        if let Some(set) = &self.password_set {
            line["password_set"] = json!(set);
        }
        if let Some(layouts) = &self.layouts {
            line["layouts"] = layouts.clone();
        }
        if let Some(leave) = &self.leave {
            line["leave"] = leave.clone();
        }
        if let Some(join) = self.join {
            line["join"] = json!(join);
        }
        if let Some(turn) = self.reader {
            line["reader"] = turn.into();
        }
        if let Some(who) = &self.who {
            who.add_to(&mut line);
        }
        if let Some(question) = &self.question {
            line["question"] = question.clone();
        }
        line
    }
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Answer {
    Yes,
    No,
}

/// What Return does now, and so the program's button for it: a password for whom, or, with no field, nothing
/// or their own locked screen.
#[derive(Debug, Clone, Default, PartialEq)]
struct Returns {
    whose: Option<String>,
    has_field: bool,
}

/// Something of it was pressed, by the pointer or by Return in its bar, a menu or its question.
#[derive(Debug, Clone, PartialEq)]
struct Press {
    /// When it began, or the button was let go. None: it opened a menu under the button, which is still held.
    at: Option<Instant>,
    /// What Return did as it began. (For Return itself: with no field and nobody, it is no press on the button
    /// for it.)
    did: Returns,
    /// The question that was on the screen as it began (`Comp::leave_question`).
    question: Option<u64>,
    is_button: bool,
    /// It opened a menu. What is left of it is for one of its items.
    has_opened: bool,
}

/// What it says, one line each.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Say {
    Drawn(u64),
    /// What is there to hear (spoken.rs).
    #[serde(rename = "say")]
    Heard(Sentence),
    Submit(Now),
    /// None: somebody else, who is picked at the sign-in screen.
    Choose(Option<String>),
    Menu(Menu),
    /// An administrator, by the place in the question's list.
    By(usize),
    /// Its last stop was passed: the keys are the field's again.
    Bar(Closed),
    /// One of the list of what can be started here, and the answer to its question (leave.rs).
    Start(Start),
    Answer(Answer),
    /// A saved network to join, of the same list.
    Join(Saved),
    /// The layout to type with, by its place in the state's `layouts`.
    Layout(usize),
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Closed {
    Closed,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Now {
    Now,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Menu {
    Open,
    Closed,
}

struct Line {
    stream: UnixStream,
    /// Which start of the program it is of (`ShellProc::generation`).
    generation: u64,
    /// What it said of a line that is not whole yet.
    heard: Vec<u8>,
    /// The last state told, and its number: 0 before the first.
    told: Option<Told>,
    n: u64,
    /// The state whose pictures it says are committed, and the one whose are
    /// here: a commit may still wait for its picture to be finished (ready.rs).
    said: u64,
    drawn: u64,
    /// The first state whose pictures may be shown (`LockProgram::is_stale`);
    /// and the first of the rest that is told now.
    fresh: u64,
    rest: u64,
    /// The first state with whoever is chosen now at the sign-in screen.
    whose: u64,
    /// The question for an administrator, by its number, and the first state with it.
    asks: Option<(u64, u64)>,
    /// The first with the keyboard layouts that there are now.
    lists: u64,
    /// When it was told the last.
    told_at: Option<Instant>,
    /// The states it is to draw and has not, the oldest first, and when it was told each. (Of a few
    /// seconds: then it is ended.)
    waits: VecDeque<(u64, Instant)>,
}

impl Line {
    /// Whether what it drew last is its picture at rest, which has no time on it.
    fn is_at_rest(&self) -> bool {
        self.told.as_ref().is_some_and(|t| t.rests) && self.drawn >= self.rest
    }

    /// What it says that it has drawn is here.
    fn drew(&mut self) {
        // It starts: what it was told meanwhile counts from now.
        if self.drawn == 0 {
            self.waits.iter_mut().for_each(|w| w.1 = Instant::now());
        }
        self.drawn = self.said;
        self.waits.retain(|(n, _)| *n > self.drawn);
    }
}

/// How long until it is late, or is ended: its oldest state has `waited`, it was found late `late_for`
/// ago, and it is ended after `hangs`.
fn left(waited: Duration, late_for: Option<Duration>, hangs: Duration) -> Duration {
    match late_for {
        Some(late_for) if waited >= LATE => hangs.saturating_sub(waited).max(hangs.saturating_sub(LATE).saturating_sub(late_for)),
        _ => LATE.saturating_sub(waited),
    }
}

/// Whether nothing is seen through a surface anywhere on its screen, by what it says itself: its opaque
/// region is all of the screen, or its picture has no alpha channel and is as large.
pub fn is_opaque(output: &Output, l: &LayerSurface) -> bool {
    // (As large as it is told to be: `Space::output_geometry`.)
    let Some(px) = output.current_mode().map(|m| output.current_transform().transform_size(m.size)) else { return false };
    let screen = Rectangle::from_size(px.to_f64().to_logical(output.current_scale().fractional_scale()).to_i32_ceil::<i32>());
    let covers = |of: &[Rectangle<i32, Logical>]| screen.subtract_rects(of.iter().copied()).is_empty();
    with_renderer_surface_state(l.wl_surface(), |s| s.opaque_regions().is_some_and(covers)).unwrap_or(false)
}

pub struct LockProgram {
    line: Option<Line>,
    surfaces: Vec<(Output, LayerSurface)>,
    /// The one with the question for an administrator, which is not among those.
    question: Option<(Output, LayerSurface)>,
    /// The screen was open since the last state told, or a rest is over that it
    /// did not come to: what it drew before is not shown again.
    is_stale: bool,
    /// The screen was locked with no move, and the picture that it has is still one of a move's.
    is_misplaced: bool,
    /// It is told the state again, though it is the same.
    is_untold: bool,
    /// Since when it is known that it is late.
    late: Option<Instant>,
    is_aside: bool,
    /// It did not come to rest for the sleep, or the dark, that comes: the cover is shown until that
    /// is over, whatever it answers.
    is_put_away: bool,
    /// Why it is ended, at the end of this turn of the loop.
    fault: Option<&'static str>,
    has_menu: bool,
    /// Tab went to its bar, and nothing was typed since.
    has_bar: bool,
    /// The last press, until it is used up.
    press: Option<Press>,
    /// How many keys it was sent.
    keys: u64,
    /// The last key for a level: which, when, and how many lines it still gives.
    level: Option<(Level, Instant, u8)>,
    /// The last two Escapes, with no other key since.
    escapes: [Option<Instant>; 2],
    clock: Option<RegistrationToken>,
    /// The screens it was seen on at the end of the last turn, a bit for each,
    /// whether the one with the field was among them, and the lock's stage then.
    seen: Option<(u8, bool, Stage)>,
    /// `STARTS`, shorter for the check.
    pub starts: Duration,
}

impl Default for LockProgram {
    fn default() -> Self {
        Self {
            line: None,
            surfaces: Vec::new(),
            question: None,
            is_stale: false,
            is_misplaced: false,
            is_untold: false,
            late: None,
            is_aside: false,
            is_put_away: false,
            fault: None,
            has_menu: false,
            has_bar: false,
            press: None,
            keys: 0,
            level: None,
            escapes: [None; 2],
            clock: None,
            seen: None,
            starts: STARTS,
        }
    }
}

impl LockProgram {
    /// Its surface on an output, if it is to be seen there at that stage.
    pub fn shown(&self, output: &Output, stage: Stage) -> Option<&LayerSurface> {
        let has_drawn = self.line.as_ref().is_some_and(|l| l.fresh > 0 && l.drawn >= l.fresh);
        if stage == Stage::Open || self.late.is_some() || self.is_aside || self.is_put_away || self.is_stale || !has_drawn {
            return None;
        }
        self.surfaces.iter().find(|(o, l)| o == output && l.alive() && has_buffer(l.wl_surface())).map(|(_, l)| l)
    }

    /// Whether the picture that a sign-in's desktop arrives with is there on that output.
    pub fn has_arrival(&self, output: &Output) -> bool {
        // (Shown: what it drew is that state or a newer one, `lock_program_tell`.)
        let is_told = self.line.as_ref().is_some_and(|l| l.told.as_ref().is_some_and(|t| t.arriving));
        is_told && self.shown(output, Stage::Opening).is_some()
    }

    /// Its surface with the question of that number, once what it drew last is that one.
    pub fn question_on(&self, output: &Output, number: u64) -> Option<&LayerSurface> {
        let l = self.line.as_ref()?;
        let is_drawn = l.asks.is_some_and(|(n, state)| n == number && l.drawn >= state);
        self.question.as_ref().filter(|(o, l)| is_drawn && o == output && l.alive() && has_buffer(l.wl_surface())).map(|(_, l)| l)
    }

    /// Whether what it draws is to be seen, and it answers.
    pub fn draws(&self) -> bool {
        self.late.is_none() && !self.is_aside && !self.is_put_away && self.line.as_ref().is_some_and(|l| l.drawn > 0)
    }

    /// Whether it does not: none runs, or it is late or aside. (One that starts is neither this nor that.)
    pub fn is_mute(&self) -> bool {
        self.line.is_none() || self.late.is_some() || self.is_aside || self.is_put_away
    }

    /// Whether what it has said of the state `of` may still be said: it is of whoever is chosen now, and it is
    /// not late, faulted or aside.
    pub fn may_speak(&self, of: u64) -> bool {
        self.fault.is_none() && !self.is_mute() && self.line.as_ref().is_some_and(|l| of >= l.whose)
    }

    /// Whether a picture of whoever is chosen is here.
    pub fn has_shown(&self) -> bool {
        self.line.as_ref().is_some_and(|l| l.drawn > 0 && l.drawn >= l.whose)
    }

    /// The number of the next state that it is told.
    pub fn next_number(&self) -> u64 {
        self.line.as_ref().map_or(0, |l| l.n + 1)
    }

    /// The next state is told though it is the same.
    pub fn tells_anew(&mut self) {
        self.is_untold = true;
    }

    /// Whether it is late with something that it was told.
    pub fn is_late(&self) -> bool {
        self.late.is_some()
    }

    /// Whether what is seen of it on an output may stay there while nobody
    /// draws: it is not seen there at all, or it has drawn itself at rest.
    pub fn is_calm(&self, output: &Output, stage: Stage) -> bool {
        match self.shown(output, stage) {
            None => !self.comes_in_place(),
            Some(_) => self.line.as_ref().is_some_and(Line::is_at_rest),
        }
    }

    /// It answers, and is to draw itself in place: a sleep waits for that as for its rest, or the next
    /// thing seen would be the cover, and then it.
    fn comes_in_place(&self) -> bool {
        self.is_misplaced && self.late.is_none() && !self.is_aside && !self.is_put_away && self.line.as_ref().is_some_and(|l| l.drawn > 0)
    }

    /// Whether its very first picture is still to come, and it is not late with it.
    pub fn is_awaited(&self) -> bool {
        self.line.as_ref().is_some_and(|l| l.drawn == 0) && self.late.is_none() && !self.is_aside && !self.is_put_away
    }

    /// The last state that it was told, and the one that it has drawn. None: the cover is seen in its
    /// place, whatever it draws.
    pub fn told_and_drawn(&self) -> Option<(u64, u64)> {
        self.line.as_ref().filter(|_| !self.is_aside && !self.is_put_away).map(|l| (l.n, l.drawn))
    }

    /// Whether nothing that it draws now is to be seen: it is put aside, or the screen is open and it
    /// has had the time to draw what it was told last.
    pub fn is_hidden(&self, stage: Stage) -> bool {
        if self.line.as_ref().is_some_and(|l| l.asks.is_some()) {
            return false;
        }
        let is_new = |l: &Line| l.told_at.is_some_and(|at| at.elapsed() < if l.drawn == 0 { self.starts } else { LATE });
        self.is_aside || stage == Stage::Open && !self.line.as_ref().is_some_and(is_new)
    }

    /// Whether it is on any screen.
    pub fn is_seen(&self) -> bool {
        self.seen.is_some_and(|(screens, ..)| screens != 0)
    }

    /// And on the one with the field.
    pub fn has_field(&self) -> bool {
        self.seen.is_some_and(|(_, has_field, _)| has_field)
    }

    /// Its surfaces, seen or not, with their outputs.
    pub fn surfaces(&self) -> impl Iterator<Item = (&Output, &LayerSurface)> {
        self.surfaces.iter().chain(&self.question).map(|(o, l)| (o, l))
    }

    /// Those on one output.
    pub fn on<'a>(&'a self, output: &'a Output) -> impl Iterator<Item = &'a LayerSurface> {
        self.surfaces().filter(move |(o, _)| *o == output).map(|(_, l)| l)
    }

    /// The output that a surface of its is on.
    pub fn output_of(&self, root: &WlSurface) -> Option<&Output> {
        self.surfaces().find(|(_, l)| l.wl_surface() == root).map(|(o, _)| o)
    }

    /// A line to it. What it does not take at once ends it: the socket has room
    /// for some hundreds of them.
    fn send(&mut self, line: &serde_json::Value) {
        let Some(l) = &self.line else { return };
        let text = format!("{line}\n");
        if !matches!(feed::Sender(&l.stream).write(text.as_bytes()), Ok(n) if n == text.len()) {
            self.fault = Some("does not take what it is told");
        }
    }

    fn menu_closes(&mut self) {
        if std::mem::take(&mut self.has_menu) {
            self.send(&json!({"menu": "closed"}));
        }
    }

    /// It says that a menu is open. If it was told to rest by then, that menu may be on its picture at rest, for
    /// anybody who lights the screen. It is closed at the end of this turn (`lock_program_turn`), and the next
    /// state comes after that: at rest it is once it has drawn that one.
    fn menu_at_rest(&mut self) {
        if let Some(l) = self.line.as_mut().filter(|l| l.told.as_ref().is_some_and(|t| t.rests)) {
            l.rest = l.n + 1;
            self.is_untold = true;
        }
    }

    /// Tab, at the field: its bar has the keys, this one first.
    pub fn bar_opens(&mut self) {
        self.has_bar |= self.is_seen() && !self.has_menu;
    }

    /// The same at the question for an administrator.
    pub fn question_opens_bar(&mut self) {
        self.has_bar |= !self.has_menu;
    }

    pub fn has_menu(&self) -> bool {
        self.has_menu
    }

    /// What was pressed before is over.
    pub fn press_over(&mut self) {
        self.press = None;
    }

    fn bar_closes(&mut self) {
        if std::mem::take(&mut self.has_bar) {
            self.send(&json!({"bar": "closed"}));
        }
    }

    /// The press that what it asks for comes from, which is then used up.
    fn takes_press(&mut self) -> Option<Press> {
        let press = self.press.take()?;
        let age = press.at?.elapsed();
        if age >= PRESS_LIFE {
            tracing::warn!("the program that draws the locked screen answered a press after {} ms: it counts for nothing", age.as_millis());
        }
        (age < PRESS_LIFE).then_some(press)
    }

    /// The button is let go. A press that is used up stays so, but for the one that opened a menu: over an item
    /// of it, the same button chooses that one as it is let go.
    fn let_go(&mut self) {
        if let Some(press) = self.press.as_mut().filter(|p| p.is_button) {
            press.at = Some(Instant::now());
        }
    }

    /// A system key went to the desktop's program behind the lock, pressed or repeated.
    pub fn level_key(&mut self, key: SystemKey) {
        if let Some(level) = key.level() {
            self.level = Some((level, Instant::now(), LEVELS));
        }
    }

    /// Whether a line on that level comes from a key, which gives so many.
    fn takes_level(&mut self, of: Level) -> bool {
        match &mut self.level {
            Some((level, at, left)) if *level == of && *left > 0 && at.elapsed() < LEVEL_LIFE => {
                *left -= 1;
                true
            }
            _ => false,
        }
    }

    /// A key pressed at the lock, whosever it is then: what was pressed before it is over, and Escape three
    /// times puts the program aside whatever stands.
    pub fn any_key(&mut self, name: Option<&str>) {
        self.press = None;
        if name == Some(ESCAPE) {
            let now = Instant::now();
            if self.escapes[0].is_some_and(|first| now - first < ESCAPES) && self.line.is_some() {
                (self.is_aside, self.level) = (true, None);
            }
            self.escapes = [self.escapes[1], Some(now)];
        } else {
            self.escapes = [None; 2];
        }
    }

    /// Whether that key is for its menu or its bar, before the password has it.
    pub fn key(&mut self, name: &'static str) -> bool {
        if !(self.has_menu || self.has_bar) {
            return false;
        }
        match name {
            // From a menu back to the bar, and from there to the field.
            ESCAPE if self.has_menu => self.menu_closes(),
            ESCAPE => self.bar_closes(),
            _ => self.sends_key(name, None),
        }
        // One Return is a menu's at most: the next is the password's, whatever it does.
        if name == RETURN && self.has_menu {
            self.menu_closes();
            self.bar_closes();
        }
        true
    }

    /// It is told of a key, of the question if that has the keys.
    pub fn sends_key(&mut self, name: &'static str, question: Option<u64>) {
        self.send(&json!({"key": name}));
        self.keys += 1;
        if name == RETURN {
            self.press = Some(Press { at: Some(Instant::now()), did: Returns::default(), question, is_button: false, has_opened: false });
        }
    }

    /// And after it: what is typed closes the menu, and is back at the field.
    pub fn typed(&mut self, did: &Did) {
        if *did != Did::Nothing {
            self.menu_closes();
            self.bar_closes();
        }
    }

    /// The control socket's, with `lock_state`.
    pub fn report(&self) -> serde_json::Value {
        let l = self.line.as_ref();
        json!({
            "runs": l.is_some(), "shown": self.seen.map_or(0, |(screens, ..)| screens.count_ones()), "surfaces": self.surfaces.len(),
            "opaque": self.surfaces.iter().filter(|(o, l)| is_opaque(o, l)).count(),
            "told": l.map(|l| l.n), "drawn": l.map(|l| l.drawn), "late": self.late.is_some(), "aside": self.is_aside, "away": self.is_put_away, "menu": self.has_menu, "bar": self.has_bar,
        })
    }
}

/// The names of the layouts in what `typing_at_lock` tells.
fn names_in(layouts: &Option<serde_json::Value>) -> Option<&serde_json::Value> {
    layouts.as_ref().map(|l| &l["names"])
}

/// The name of a key that a menu, the bar or the question has, as the program is told it. (Of Escape it is told
/// only what that closes.)
pub fn named(syms: &[Keysym], held: &ModifiersState) -> Option<&'static str> {
    let [sym] = syms else { return None };
    let name = match sym.raw() {
        keysyms::KEY_Up => "up",
        keysyms::KEY_Down => "down",
        keysyms::KEY_Left => "left",
        keysyms::KEY_Right => "right",
        keysyms::KEY_Tab => TAB,
        keysyms::KEY_ISO_Left_Tab => BACKTAB,
        keysyms::KEY_Return | keysyms::KEY_KP_Enter => RETURN,
        keysyms::KEY_Escape => ESCAPE,
        _ => return None,
    };
    (!(held.ctrl || held.alt || held.logo)).then_some(name)
}

impl Comp {
    /// The program's end of the line, at its start.
    pub fn lock_program_attach(&mut self, generation: u64, stream: UnixStream) {
        self.lock_program_gone();
        self.spoken_forgets();
        let source = stream.try_clone().map_err(|e| e.to_string()).and_then(|fd| {
            self.handle
                .insert_source(Generic::new(fd, Interest::READ, Mode::Level), move |_, _, state: &mut Comp| {
                    Ok(if state.lock_program_hears(generation) { PostAction::Continue } else { PostAction::Remove })
                })
                .map_err(|e| e.to_string())
        });
        if let Err(e) = source {
            tracing::warn!("what the program that draws the locked screen says cannot be read ({e}): the cover is shown");
            return;
        }
        self.lock_program.line = Some(Line { stream, generation, heard: Vec::new(), told: None, n: 0, said: 0, drawn: 0, fresh: 0, rest: 0, whose: 0, asks: None, lists: 0, told_at: None, waits: VecDeque::new() });
        self.lock_program.send(&json!({"lock": VERSION}));
    }

    /// It has ended, or its line is of no use: nothing of it is seen any more.
    pub fn lock_program_gone(&mut self) {
        self.lock_program_unwatch();
        let p = &mut self.lock_program;
        p.surfaces.clear();
        p.question = None;
        (p.late, p.fault, p.has_menu, p.has_bar, p.press, p.level) = (None, None, false, false, None, None);
        if let Some(l) = p.line.take() {
            feed::close(l.stream);
        }
    }

    /// Reads what it said, a turn's at most. Whether it is heard further.
    fn lock_program_hears(&mut self, generation: u64) -> bool {
        let Some(l) = self.lock_program.line.as_mut().filter(|l| l.generation == generation) else { return false };
        let mut chunk = [0; feed::CHUNK];
        let said = match (&l.stream).read(&mut chunk) {
            Ok(n) if n > 0 => feed::hear_most::<Say>(&mut l.heard, &chunk[..n], HEARD_MAX).map_err(|_| "says what is none of its words"),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => return true,
            _ => Err("closed its line"),
        };
        for say in said.unwrap_or_else(|why| {
            self.lock_program.fault = Some(why);
            Vec::new()
        }) {
            match say {
                Say::Drawn(n) => match &mut self.lock_program.line {
                    Some(l) if n <= l.n => l.said = l.said.max(n),
                    _ => self.lock_program.fault = Some("has drawn what it was not told"),
                },
                Say::Heard(sentence) => match &self.lock_program.line {
                    Some(l) if sentence.of <= l.n => self.spoken_takes(sentence),
                    _ => self.lock_program.fault = Some("speaks of what it was not told"),
                },
                // (As at the lock, not by the press that opened a menu. The same for no.)
                Say::Submit(Now::Now) if self.asking.has_input() => {
                    if self.lock_program_may_ask().is_some_and(|p| !p.has_opened) {
                        self.asking_typed(Did::Ask);
                    }
                }
                Say::Submit(Now::Now) => self.lock_program_submits(),
                Say::By(by) => {
                    if self.lock_program_may_ask().is_some() && self.asking_is_free() {
                        self.asking_by(by);
                    }
                }
                Say::Choose(user) => {
                    let may_ask = self.lock_program_may_ask().is_some() && !self.between.changes();
                    match user {
                        _ if !may_ask => {}
                        user if !self.lock.is_greeter => self.between_asks(user.as_deref()),
                        Some(user) => self.greet_pick(&user),
                        None => {}
                    }
                }
                Say::Bar(Closed::Closed) => self.lock_program.has_bar = false,
                Say::Start(what) => {
                    if self.lock_program_may_ask().is_some() && self.lock_program_is_free() {
                        self.leave_starts(what);
                    }
                }
                Say::Join(network) => {
                    if self.lock_program_may_ask().is_some() && self.lock_program_is_free() {
                        self.join_starts(&network);
                    }
                }
                Say::Layout(place) => {
                    if self.lock_program_may_ask().is_some() && self.typing_may_switch() && self.lock_program_has_list() {
                        self.typing_at_lock_is(place);
                    }
                }
                // (By a press that began with the question there to be read.)
                Say::Answer(Answer::Yes) => {
                    let of = self.lock_program_may_ask().and_then(|p| p.question);
                    if of.is_some() && of == self.leave_question() && self.lock_program_is_free() {
                        self.leave_answered(true);
                    }
                }
                Say::Answer(Answer::No) if self.asking.has_input() => {
                    if self.lock_program_may_ask().is_some_and(|p| !p.has_opened) {
                        self.asking_typed(Did::Emptied);
                    }
                }
                Say::Answer(Answer::No) => self.leave_answered(false),
                Say::Menu(Menu::Closed) => self.lock_program.has_menu = false,
                Say::Menu(Menu::Open) => {
                    self.lock_program.has_menu = true;
                    match self.lock_program_may_ask() {
                        Some(press) if !press.has_opened => {
                            // Its button chooses as it is let go, which it may have been by now.
                            let is_down = self.buttons_down.contains(&BTN_LEFT) && !self.kept_presses.contains(&BTN_LEFT);
                            let at = press.at.filter(|_| press.is_button && !is_down);
                            self.lock_program.press = Some(Press { at, has_opened: true, ..press });
                            self.leave_asks_no_more();
                        }
                        _ => self.lock_program.menu_closes(),
                    }
                    self.lock_program.menu_at_rest();
                }
            }
        }
        // (The newest of this turn's, after all else that it said.)
        self.spoken_passes();
        self.lock_program.fault.is_none()
    }

    /// Whether what it asks for counts: it comes from a press on it, and it is what the person sees, on a
    /// screen that takes keys too.
    fn lock_program_may_ask(&mut self) -> Option<Press> {
        let is_seen = match self.asking.has_input() {
            true => self.asking_counts(),
            false => self.between.takes_keys() && !self.leave_is_sent() && self.lock_program.is_seen() && self.screens.ids().any(|s| self.lock_program_has_pointer(s)),
        };
        self.lock_program.takes_press().filter(|_| is_seen)
    }

    /// Whether something may be started or confirmed here now: the lock takes keys, on a screen that is lit, and
    /// neither a password is checked nor somebody else asked for. A menu, the bar and the question stand no
    /// longer than that.
    pub fn lock_program_is_free(&self) -> bool {
        let is_lit = self.lock.is_shut() && !self.lock.rests() && !self.unused.rests();
        is_lit && self.between.takes_keys() && !self.between.changes() && !self.check.runs() && !self.leave_is_sent()
    }

    /// Whether it has drawn the keyboard layouts that there are now: a place in another list is not one in this.
    fn lock_program_has_list(&self) -> bool {
        let now = self.typing_at_lock();
        self.lock_program.line.as_ref().is_some_and(|l| l.said >= l.lists && l.told.as_ref().is_some_and(|t| names_in(&t.layouts) == names_in(&now)))
    }

    fn lock_program_folds(&mut self) {
        self.lock_program.menu_closes();
        self.lock_program.bar_closes();
        self.leave_asks_no_more();
    }

    /// The desktop's program says how a level stands: passed on for the pill, after a key for it alone.
    pub fn lock_program_level(&mut self, is: &LevelIs) {
        let is_lit = self.lock.is_shut() && !self.lock.rests() && !self.unused.rests();
        // (As it is now: `is_seen` is of the end of the last turn.)
        let stage = self.lock.stage();
        let is_shown = self.lock_program.fault.is_none() && self.screens.ids().any(|s| self.lock_program.shown(&self.screens[s].output, stage).is_some());
        if is_lit && is_shown && self.lock_program.takes_level(is.level) {
            self.lock_program.send(&json!(is));
        }
    }

    fn lock_program_returns(&self) -> Returns {
        Returns { whose: self.greet_who().and_then(|who| who.chosen), has_field: !self.has_no_field() }
    }

    /// It has a button for Return. A press that began while Return did something else counts for nothing.
    fn lock_program_submits(&mut self) {
        let has_question = self.password.dots(For::Lock) > 0 || self.greet_signed_in().is_some();
        let is_same = self.lock_program_may_ask().is_some_and(|p| !p.has_opened && p.did == self.lock_program_returns());
        if is_same && !self.check.runs() && !self.between.changes() && has_question {
            self.lock_typed(Did::Ask);
        }
    }

    /// At the end of each turn of the loop, when what came in it is done: its
    /// commits before what it says of them, and all of a change in one state.
    pub fn lock_program_turn(&mut self) {
        let Some(i) = self.shell.iter().position(|p| p.lock) else { return };
        self.lock_program_drew(i);
        self.asking_turn();
        if !self.lock_program_is_free() && !self.asking_is_free() {
            self.lock_program_folds();
        }
        self.lock_program_tell();
        self.lock_program_look();
        if let Some(why) = self.lock_program.fault.take() {
            tracing::warn!("shell process `{}` draws the locked screen and {why}: ended, to start again", self.shell[i].name());
            self.lock_program_gone();
            crate::shell::end(self, i);
            self.asking_turn();
        }
        let stage = self.lock.stage();
        let is_on = |s: &ScreenId| self.lock_program.shown(&self.screens[*s].output, stage).is_some();
        let seen = self.screens.ids().filter(is_on).fold(0, |on, s| on | s.bit());
        let now = (seen, seen & self.lock_program_main().bit() != 0, stage);
        if self.lock_program.seen.replace(now) == Some(now) {
            return;
        }
        if self.lock.is_shut() && !self.lock_program.has_field() {
            self.typing_at_lock_forgets();
            // (Now: what it says of the state before may be heard first in the next turn.)
            self.lock_program_tell();
        }
        if self.lock.is_shut() && seen == 0 {
            self.lock_program_folds();
            self.lock_program_leaves();
        }
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// The states it says it has drawn count once their commits are here.
    fn lock_program_drew(&mut self, i: usize) {
        let is_held = self.shell[i].client.as_ref().is_some_and(|c| self.held.has(c));
        let Some(l) = self.lock_program.line.as_mut().filter(|l| l.said != l.drawn && !is_held) else { return };
        l.drew();
        if l.drawn == l.n {
            self.lock_program.late = None;
        }
        // (Also with a picture that it draws once the sleep is over: nothing else would say so.)
        if !self.lock_program.is_stale && l.drawn >= l.fresh {
            self.lock_program.is_misplaced = false;
        }
        self.lock_program_unwatch();
        self.schedule_redraw();
    }

    /// The state as it is now, if it is another one.
    fn lock_program_tell(&mut self) {
        if self.lock_program.line.is_none() {
            return;
        }
        let now = self.lock_program_state();
        // (Behind another session it has no clock but that of its new picture, between.rs.)
        let number = self.asking.number();
        let is_looked_at = (now.stage != Stage::Open || number.is_some()) && self.lock.is_in_front();
        if !is_looked_at {
            self.lock_program_unwatch();
        }
        let is_stale = std::mem::take(&mut self.lock_program.is_stale);
        let is_untold = std::mem::take(&mut self.lock_program.is_untold);
        let Some(l) = &mut self.lock_program.line else { return };
        if !is_looked_at {
            l.waits.clear();
        } else if l.waits.is_empty() && l.drawn < l.n {
            // It was told that while nobody looked: its time begins now.
            l.waits.push_back((l.n, Instant::now()));
        }
        if l.told.as_ref() == Some(&now) && !is_stale && !is_untold {
            let n = l.n;
            return self.leave_is_told(n);
        }
        l.n += 1;
        if is_stale || l.n == 1 {
            l.fresh = l.n;
        }
        // (Another picture at rest too: with a move, or with none.)
        if now.rests && (is_stale || !l.told.as_ref().is_some_and(|t| t.rests && t.moves == now.moves)) {
            l.rest = l.n;
            // While it is open that is the picture a move begins with, and no other is shown for it.
            if now.stage == Stage::Open {
                l.fresh = l.n;
            }
        }
        // (Nothing older than that is shown for it.)
        if now.arriving && !l.told.as_ref().is_some_and(|t| t.arriving) {
            l.fresh = l.n;
        }
        let whose = |t: &Told| t.who.as_ref().and_then(|who| who.chosen.clone());
        if l.told.as_ref().is_some_and(|t| whose(t) != whose(&now)) {
            l.whose = l.n;
        }
        if l.asks.map(|(n, _)| n) != number {
            l.asks = number.map(|number| (number, l.n));
        }
        if l.told.as_ref().is_some_and(|t| names_in(&t.layouts) != names_in(&now.layouts)) {
            l.lists = l.n;
        }
        // Something is typed for somebody whom its picture does not show yet: the cover does, until it does.
        if now.typed > 0 && l.drawn < l.whose {
            l.fresh = l.fresh.max(l.whose);
        }
        let (line, at, n) = (now.line(l.n), Instant::now(), l.n);
        (l.told, l.told_at) = (Some(now), Some(at));
        if is_looked_at {
            l.waits.push_back((l.n, at));
        }
        self.lock_program.send(&line);
        self.leave_is_told(n);
    }

    /// The screen with the time and the field: the main one, but not one that is away (held_screens.rs).
    fn lock_program_main(&self) -> ScreenId {
        self.screens.ids().find(|s| !self.is_held(*s)).unwrap_or(self.main_screen())
    }

    fn lock_program_state(&self) -> Told {
        let (stage, main) = (self.lock.stage(), self.lock_program_main());
        let others = self.screens.ids().filter(|s| *s != main);
        let screens = std::iter::once(main).chain(others).map(|s| self.screens[s].output.name()).collect();
        let moves = !self.reduced_motion && !self.backend.is_pixman();
        let keys = self.lock_program.keys;
        let reader = self.spoken_reader_turn();
        if stage == Stage::Open {
            // (Its picture is there as the next lock begins, which has the account's own.)
            let layout = self.layouts.own().name.clone();
            // (A question has its own: the picture of the locked screen begins with the account's.)
            let question = self.asking_told();
            let layouts = question.is_none().then(|| self.typing_at_lock()).flatten();
            return Told { stage, rests: true, arriving: false, moves, screens, typed: 0, is_caps: false, layout, layouts, check: "ready", until: None, password_set: None, way: None, leave: None, join: None, keys, reader, who: None, question };
        }
        let (typed, sign) = self.lock.typed();
        let check = match sign {
            _ if self.check.runs() => "checking",
            None => "ready",
            Some(Sign::Wrong) => "wrong",
            Some(Sign::Wait) => "wait",
            Some(Sign::Cannot) => "cannot",
        };
        let password_set = self.check.password_set.clone().filter(|_| check == "wrong");
        let (layout, layouts) = (self.layouts.has().name.clone(), self.typing_at_lock());
        // As it opens the keys are the apps' already: it hears no more of them.
        let last = self.lock_program.line.as_ref().and_then(|l| l.told.as_ref());
        let (is_caps, layout, layouts) = match last {
            _ if stage != Stage::Opening => (self.seat.get_keyboard().unwrap().modifier_state().caps_lock, layout, layouts),
            Some(told) => (told.is_caps, told.layout.clone(), told.layouts.clone()),
            None => (false, self.layouts.own().name.clone(), layouts),
        };
        let arriving = self.lock.is_arriving() || self.lock.arrives(crate::lock::since_boot());
        let rests = (self.lock.rests() || self.unused.rests()) && !arriving;
        let way = self.between.speaks().then(|| Way {
            has_field: !self.has_no_field(),
            has_others: self.between.offers(),
            is_asked: self.between.changes(),
            why: self.check.greet.why.clone().filter(|_| self.lock.said.is_some()),
        });
        Told { stage, rests, arriving, moves, screens, typed, is_caps, layout, layouts, check, until: self.lock.until, password_set, way, leave: self.leave.as_ref().map(|l| l.told(|user| self.check.greet.knows(user))), join: self.join.told(), keys, reader, who: self.greet_who(), question: None }
    }

    fn lock_program_unwatch(&mut self) {
        if let Some(t) = self.lock_program.clock.take() {
            self.handle.remove(t);
        }
    }

    /// How long the oldest state that it has not drawn has waited: asked when that is another one, and
    /// when its clock has rung, at the end of the turn, so that what it said meanwhile is counted.
    fn lock_program_look(&mut self) {
        let is_asked = self.asking.has_input();
        let p = &mut self.lock_program;
        let Some(l) = p.line.as_ref().filter(|_| p.clock.is_none()) else { return };
        let Some((_, since)) = l.waits.front() else { return };
        let (waited, has_drawn) = (since.elapsed(), l.drawn > 0);
        if waited >= LATE && p.late.is_none() {
            p.late = Some(Instant::now());
            if has_drawn {
                let meanwhile = if is_asked { "no key counts for the question" } else { "the cover is shown" };
                tracing::warn!("the program that draws the locked screen does not answer: {meanwhile}");
            }
        }
        let left = left(waited, p.late.map(|at| at.elapsed()), if has_drawn { HANGS } else { p.starts });
        if left.is_zero() {
            p.fault = Some("does not answer");
            return;
        }
        self.lock_program.clock = self.after(left, |state| state.lock_program.clock = None);
        // With no timer nobody would see that it hangs.
        if self.lock_program.clock.is_none() {
            self.lock_program.late.get_or_insert_with(Instant::now);
        }
    }

    /// The computer goes to sleep, or the screens go dark, and what is on one may
    /// still have the time on it.
    pub fn lock_program_settles(&mut self) {
        if !self.lock.is_calm() {
            tracing::warn!("the program that draws the locked screen does not come to rest: the cover is shown");
            self.lock_program.is_put_away = true;
            // (Where its picture is seen, the end of this turn has the screen drawn without it.)
            self.lock.bare_may_stay();
            self.unused_shown();
        }
    }

    /// The sleep, or the dark, is over.
    pub fn lock_program_is_back(&mut self) {
        if !self.lock.is_sleep_near && std::mem::take(&mut self.lock_program.is_put_away) {
            self.lock_program_rested();
        }
    }

    /// A rest is over that may have been long. If it did not come to rest for it, what it drew before may
    /// have an old time on it, and is not shown again. (Said before the first pass, which may come before
    /// it is told anything.)
    pub fn lock_program_rested(&mut self) {
        let p = &mut self.lock_program;
        p.is_stale |= p.line.as_ref().is_some_and(|l| !l.is_at_rest());
    }

    /// What it drew before is not shown again, as it may be old: it is told how the lock is now, and
    /// draws that.
    pub fn lock_program_anew(&mut self) {
        self.lock_program.is_stale = true;
    }

    /// The screen is locked. Where the program was told last that it is open, or opens, what it has drawn
    /// is a picture of a move, not in its place and blurred, but where there are none: it has not heard of
    /// this lock, as a sleep came with no move, or in one turn with the order. (Said before the first pass,
    /// as above.)
    pub fn lock_program_in_place(&mut self) {
        let p = &mut self.lock_program;
        let told = p.line.as_ref().and_then(|l| l.told.as_ref());
        if told.is_some_and(|t| t.moves && matches!(t.stage, Stage::Open | Stage::Opening)) {
            (p.is_stale, p.is_misplaced) = (true, true);
        }
    }

    /// Another session comes to the front, or a sleep: what was begun on it counts no more after that. (But for a
    /// restart that nobody can take back: leave_service.rs.)
    pub fn lock_program_forgets(&mut self) {
        if !self.leave_is_sent() {
            self.leave_over();
        }
        self.join_forgets();
        self.lock_program.menu_closes();
        self.lock_program.bar_closes();
        // (Their clock stands still in a sleep.)
        (self.lock_program.press, self.lock_program.escapes, self.lock_program.level) = (None, [None; 2], None);
        // The sign-in screen never opens, so that it is never locked anew either. What was drawn before
        // the program was put aside is old by now.
        if self.lock.is_greeter {
            self.lock_program.is_stale |= self.lock_program.is_aside;
            self.lock_program_shuts();
        }
    }

    /// The screen is locked: the program has another chance.
    pub fn lock_program_shuts(&mut self) {
        (self.lock_program.is_aside, self.lock_program.level) = (false, None);
    }

    /// The person is let in, though the program is seen a while longer, or the cover
    /// takes its place: a button held on it is let go for it, and its own release is
    /// nobody's.
    pub fn lock_program_leaves(&mut self) {
        (self.lock_program.has_menu, self.lock_program.has_bar, self.lock_program.press) = (false, false, None);
        let held: Vec<u32> = self.buttons_down.iter().copied().filter(|b| !self.kept_presses.contains(b)).collect();
        for button in &held {
            self.lock_program_release(*button, InputTime::now());
        }
        for button in held {
            self.press_kept(button);
        }
        // (It may be one of the program's.)
        self.cursor_status = CursorImageStatus::default_named();
    }

    /// It has no window: a second way onto the screen is none it needs.
    pub fn lock_program_opens_window(&mut self) {
        self.lock_program.fault = Some("opens a window");
    }

    /// The desktop is there again, and nothing of the lock.
    pub fn lock_program_opened(&mut self) {
        (self.lock_program.is_stale, self.lock_program.is_put_away, self.lock_program.level) = (true, false, None);
        self.lock_program.is_misplaced = false;
    }

    // -----------------------------------------------------------------------
    // Its surfaces

    /// A layer surface was made: whether it is the program's, which is never put
    /// among the desktop's.
    pub fn lock_program_made(&mut self, layer: &LayerSurface, asked: Option<&WlOutput>) -> bool {
        let Some(client) = layer.wl_surface().client().filter(crate::shell::draws_lock) else { return false };
        let output = match asked {
            None => Some(self.screens[self.lock_program_main()].output.clone()),
            Some(o) => Output::from_resource(o).filter(|o| self.screens.ids().any(|s| self.screens[s].output == *o)),
        };
        let Some(output) = output.filter(|_| crate::shell::running(self, &client).is_some()) else {
            layer.layer_surface().send_close();
            return true;
        };
        // One an output, and one for a question: the newest.
        if layer.namespace().rsplit('.').next() == Some(QUESTION) {
            if let Some((_, old)) = self.lock_program.question.replace((output, layer.clone())) {
                old.layer_surface().send_close();
            }
            return true;
        }
        self.lock_program_one_off(&output);
        self.lock_program.surfaces.push((output, layer.clone()));
        true
    }

    /// None of its surfaces is wanted on an output any more.
    pub fn lock_program_off(&mut self, output: &Output) {
        self.lock_program_one_off(output);
        if let Some((_, l)) = self.lock_program.question.take_if(|(o, _)| o == output) {
            l.layer_surface().send_close();
        }
    }

    fn lock_program_one_off(&mut self, output: &Output) {
        self.lock_program.surfaces.retain(|(o, l)| {
            if o == output {
                l.layer_surface().send_close();
            }
            o != output
        });
    }

    /// A layer surface goes, or the surface under one. Whether it was one of the
    /// program's.
    pub fn lock_program_lost(&mut self, is_it: impl Fn(&LayerSurface) -> bool) -> bool {
        let had = self.lock_program.surfaces.len();
        self.lock_program.surfaces.retain(|(_, l)| !is_it(l));
        self.lock_program.question.take_if(|(_, l)| is_it(l)).is_some() || self.lock_program.surfaces.len() != had
    }

    /// A surface committed, of the tree under `root`. True if it is the
    /// program's: nothing more is to be done for it. `hides`: it took its picture
    /// away, and is told its size at the commit after that.
    pub fn lock_program_commit(&mut self, surface: &WlSurface, root: &WlSurface, hides: bool) -> bool {
        let Some((output, l)) = self.lock_program.surfaces().find(|(_, l)| l.wl_surface() == root).map(|(o, l)| (o.clone(), l.clone())) else { return false };
        output.enter(surface);
        let is_seen = |of: Option<&LayerSurface>| of.is_some_and(|l| l.wl_surface() == root);
        if !is_seen(self.lock_program.shown(&output, self.lock.stage())) && !is_seen(self.asking.surface(&self.lock_program, &output)) {
            // (It is not seen: nothing takes these at a frame.)
            with_states(surface, |states| {
                let mut feedback = states.cached_state.get::<PresentationFeedbackCachedState>();
                feedback.current().callbacks.drain(..).for_each(|f| f.discarded());
            });
        }
        if surface == root && !hides {
            let answers = self.take_size_asked(l.layer_surface()) || !is_configured(surface);
            self.lock_program_size(&output, &l, answers);
        }
        if self.lock_program.is_hidden(self.lock.stage())
            && let Some(screen) = self.screens.ids().find(|s| self.screens[*s].output == output)
        {
            self.answer_lock_hidden(screen);
        }
        true
    }

    fn lock_program_size(&self, output: &Output, l: &LayerSurface, answers: bool) {
        if let Some(screen) = self.screens.ids().find(|s| self.screens[*s].output == *output) {
            tell_size(l, self.output_rect(screen).size, answers);
        }
    }

    /// An output changed: its surface is told the size, once it has had its first.
    pub fn lock_program_lay(&self) {
        for (output, l) in self.lock_program.surfaces().filter(|(_, l)| l.alive() && is_configured(l.wl_surface())) {
            self.lock_program_size(output, l, false);
        }
    }

    // -----------------------------------------------------------------------
    // The pointer

    /// Whether the pointer is drawn on a locked screen, and may press there; or on a question for an administrator.
    pub fn lock_program_has_pointer(&self, screen: ScreenId) -> bool {
        self.lock_program_pressed_on(screen).is_some()
    }

    /// Its surface that has the pointer on that screen.
    fn lock_program_pressed_on(&self, screen: ScreenId) -> Option<&LayerSurface> {
        let output = &self.screens[screen].output;
        let question = self.asking.surface(&self.lock_program, output);
        question.or_else(|| self.lock_program.shown(output, Stage::Locked).filter(|_| self.lock.stage() == Stage::Locked))
    }

    /// What of it is under a point, on a locked screen or where the question is.
    pub fn lock_program_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        let screen = self.screen_at(pos);
        let l = self.lock_program_pressed_on(screen)?;
        let corner = self.output_rect(screen).loc;
        l.surface_under(pos - corner.to_f64(), WindowSurfaceType::ALL).map(|(s, at)| (s, (at + corner).to_f64()))
    }

    /// Whether the pointer's events go to it.
    fn lock_program_is_pointed_at(&self) -> bool {
        let focus = self.seat.get_pointer().unwrap().current_focus();
        focus.and_then(|f| f.client()).is_some_and(|c| crate::shell::draws_lock(&c))
    }

    /// A press on a locked screen, or while a question stands: whether it is the program's.
    pub fn lock_program_press(&mut self, button: u32, time: InputTime) -> bool {
        let pointer = self.seat.get_pointer().unwrap();
        // It goes to what is under the pointer now.
        if !pointer.is_grabbed() {
            self.refresh_pointer_focus();
        }
        if !self.lock_program_has_pointer(self.pointer_screen()) || !self.lock_program_is_pointed_at() {
            return false;
        }
        self.lock_program.bar_closes();
        // (One that wakes the lock has done so by now: `between_wakes`.)
        if button == BTN_LEFT {
            self.leave_ends_late();
            let press = || Press { at: Some(Instant::now()), did: self.lock_program_returns(), question: self.leave_question(), is_button: true, has_opened: false };
            let takes = if self.asking.has_input() { self.asking_counts() } else { self.between.takes_keys() && !self.leave_is_sent() };
            self.lock_program.press = takes.then(press);
            // (A question that had no keys has them from a press on it.)
            self.asking_takes_keys();
        }
        self.lock_program_button(button, ButtonState::Pressed, time);
        true
    }

    /// The release of one that was. The library has counted that one, so it hears of this also where
    /// the program is gone: it reaches nobody then.
    pub fn lock_program_release(&mut self, button: u32, time: InputTime) {
        // (What a button does it does at the release.)
        if button == BTN_LEFT {
            self.lock_program.let_go();
        }
        self.lock_program_button(button, ButtonState::Released, time);
    }

    fn lock_program_button(&mut self, button: u32, state: ButtonState, time: InputTime) {
        let pointer = self.seat.get_pointer().unwrap();
        pointer.button(self, &ButtonEvent { button, state, serial: SERIAL_COUNTER.next_serial(), time });
        pointer.frame(self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(line: &str) -> Option<Vec<Say>> {
        feed::hear_most(&mut Vec::new(), format!("{line}\n").as_bytes(), HEARD_MAX).ok()
    }

    #[test]
    fn it_has_no_word_but_these() {
        assert_eq!(heard(r#"{"drawn":7}"#), Some(vec![Say::Drawn(7)]));
        assert_eq!(heard(r#"{"submit":"now"}"#), Some(vec![Say::Submit(Now::Now)]));
        assert_eq!(heard(r#"{"choose":"tom"}"#), Some(vec![Say::Choose(Some("tom".into()))]));
        assert_eq!(heard(r#"{"choose":null}"#), Some(vec![Say::Choose(None)]));
        assert_eq!(heard(r#"{"menu":"open"}"#), Some(vec![Say::Menu(Menu::Open)]));
        assert_eq!(heard(r#"{"menu":"closed"}"#), Some(vec![Say::Menu(Menu::Closed)]));
        assert_eq!(heard(r#"{"bar":"closed"}"#), Some(vec![Say::Bar(Closed::Closed)]));
        assert_eq!(heard(r#"{"start":"shutDown"}"#), Some(vec![Say::Start(Start::ShutDown)]));
        assert_eq!(heard(r#"{"answer":"yes"}"#), Some(vec![Say::Answer(Answer::Yes)]));
        assert_eq!(heard(r#"{"join":"a1B2"}"#), Some(vec![Say::Join(Saved::try_from("a1B2".to_owned()).unwrap())]));
        assert_eq!(heard(r#"{"layout":1}"#), Some(vec![Say::Layout(1)]));
        let sentence = Sentence { of: 7, lang: "de".into(), text: "Hallo".into() };
        assert_eq!(heard(r#"{"say":{"of":7,"lang":"de","text":"Hallo"}}"#), Some(vec![Say::Heard(sentence)]));
        let long = |letters: usize| format!(r#"{{"say":{{"of":7,"lang":"de","text":"{}"}}}}"#, "a".repeat(letters));
        assert!(heard(&long(4000)).is_some() && heard(&long(HEARD_MAX)).is_none());
        for bad in [r#"{"say":"Hallo"}"#, r#"{"say":{"of":7,"text":"Hallo"}}"#, r#"{"say":{"of":7,"lang":"de","text":"Hallo","now":true}}"#, r#"{"say":{"of":-1,"lang":"de","text":"Hallo"}}"#] {
            assert_eq!(heard(bad), None, "{bad}");
        }
        for bad in [r#"{"layout":"French"}"#, r#"{"layout":-1}"#, r#"{"start":"signOut"}"#, r#"{"start":"org.example.App"}"#, r#"{"answer":"now"}"#, r#"{"join":""}"#, r#"{"join":"a b"}"#, r#"{"join":null}"#, r#"{"join":{"name":"Home"}}"#, r#"{"bar":"open"}"#, r#"{"drawn":-1}"#, r#"{"drawn":"7"}"#, r#"{"submit":"open"}"#, r#""submit""#, r#"{"choose":7}"#, r#"{"unlock":"now"}"#, r#"{"stage":"open"}"#, r#"{"drawn":7,"unlock":"now"}"#, "{}", "", "7"] {
            assert_eq!(heard(bad), None, "{bad}");
        }
        let network = |letters: usize| format!(r#"{{"join":"{}"}}"#, "a".repeat(letters));
        assert!(heard(&network(64)).is_some() && heard(&network(65)).is_none());
    }

    #[test]
    fn a_state_says_how_many_and_never_what() {
        let told = Told { stage: Stage::Locked, rests: false, arriving: false, moves: true, screens: vec!["eDP-1".into(), "DP-2".into()], typed: 4, is_caps: true, layout: "German".into(), layouts: None, check: "wrong", until: Some(90), password_set: None, way: None, leave: None, join: None, keys: 7, reader: None, who: None, question: None };
        let is = json!({"n": 3, "stage": "locked", "rests": false, "moves": true, "screens": ["eDP-1", "DP-2"], "typed": 4, "caps": true, "layout": "German", "check": "wrong", "until": 90, "keys": 7});
        assert_eq!(told.line(3), is);
        // How the password that counts was set goes on as the service said it.
        let set = json!({"what": "password_by_administrator", "time": 1798459200, "by": {"name": "eve"}});
        let told = Told { password_set: serde_json::from_value(set.clone()).unwrap(), ..told };
        assert_eq!(told.line(3)["password_set"], set);
    }

    fn press(p: &mut LockProgram, sym: u32) -> bool {
        let name = named(&[Keysym::new(sym)], &ModifiersState::default());
        p.any_key(name);
        name.is_some_and(|name| p.key(name))
    }

    /// One with a line, whose other end is given.
    fn program() -> (LockProgram, UnixStream) {
        let (stream, theirs) = UnixStream::pair().unwrap();
        let line = Line { stream, generation: 1, heard: Vec::new(), told: None, n: 0, said: 0, drawn: 0, fresh: 0, rest: 0, whose: 0, asks: None, lists: 0, told_at: None, waits: VecDeque::new() };
        (LockProgram { line: Some(line), ..Default::default() }, theirs)
    }

    fn told(theirs: &mut UnixStream) -> String {
        theirs.set_nonblocking(true).unwrap();
        let mut b = [0; 512];
        theirs.read(&mut b).map(|n| String::from_utf8_lossy(&b[..n]).into_owned()).unwrap_or_default()
    }

    #[test]
    fn a_level_is_told_after_a_key_for_it_alone_and_not_for_ever() {
        let mut p = LockProgram::default();
        assert!(!p.takes_level(Level::Volume), "with no key");
        for (key, level, other) in [
            (SystemKey::Mute, Level::Volume, Level::Brightness),
            (SystemKey::BrightnessDown, Level::Brightness, Level::Keyboard),
            (SystemKey::KeyboardLightUp, Level::Keyboard, Level::Volume),
        ] {
            p.level_key(key);
            assert!(!p.takes_level(other), "{key:?}");
            assert_eq!((0..10).filter(|_| p.takes_level(level)).count(), usize::from(LEVELS), "{key:?}");
        }
        p.level_key(SystemKey::VolumeUp);
        // One that is for no level leaves the last that was.
        for key in [SystemKey::Play, SystemKey::MicMute, SystemKey::Next, SystemKey::Previous] {
            p.level_key(key);
        }
        assert!(p.takes_level(Level::Volume));
        p.level = p.level.map(|(level, at, left)| (level, at - LEVEL_LIFE, left));
        assert!(!p.takes_level(Level::Volume), "too long after it");
    }

    #[test]
    fn a_menu_has_the_arrows_tab_and_one_return_and_nothing_else() {
        let (mut p, mut theirs) = program();
        let keys = [keysyms::KEY_Up, keysyms::KEY_Down, keysyms::KEY_Left, keysyms::KEY_Right, keysyms::KEY_Tab, keysyms::KEY_ISO_Left_Tab, keysyms::KEY_Return, keysyms::KEY_KP_Enter];
        assert!(keys.iter().all(|k| !press(&mut p, *k)), "with no menu they are the password's");
        assert_eq!(told(&mut theirs), "");
        p.has_menu = true;
        let (moves, returns) = keys.split_at(6);
        assert!(moves.iter().all(|k| press(&mut p, *k)) && p.has_menu);
        let names = ["up", "down", "left", "right", "tab", "backtab"];
        assert_eq!(told(&mut theirs), names.map(|k| format!("{{\"key\":\"{k}\"}}\n")).concat());
        for sym in returns {
            p.has_menu = true;
            assert!(press(&mut p, *sym) && !p.has_menu, "the first is the menu's, which it closes");
            assert!(!press(&mut p, *sym), "and the next the password's");
            assert_eq!(told(&mut theirs), "{\"key\":\"return\"}\n{\"menu\":\"closed\"}\n");
        }
        p.has_menu = true;
        for other in [keysyms::KEY_a, keysyms::KEY_space, keysyms::KEY_BackSpace, keysyms::KEY_Shift_L] {
            assert!(!press(&mut p, other), "{other}");
        }
        let held = ModifiersState { ctrl: true, ..Default::default() };
        assert_eq!(named(&[Keysym::new(keysyms::KEY_Down)], &held), None);
        assert!(p.has_menu);
        assert_eq!(told(&mut theirs), "", "and it is told of none");
        p.typed(&Did::Nothing);
        assert!(p.has_menu);
        p.typed(&Did::Changed);
        assert!(!p.has_menu);
        assert_eq!(told(&mut theirs), "{\"menu\":\"closed\"}\n");
        p.has_menu = true;
        assert!(press(&mut p, keysyms::KEY_Escape) && !p.has_menu, "Escape closes it, and leaves what is typed");
        assert!(!press(&mut p, keysyms::KEY_Escape));
    }

    #[test]
    fn the_bar_has_the_keys_until_something_is_typed() {
        let (mut p, mut theirs) = program();
        p.bar_opens();
        assert!(!p.has_bar, "not while the cover is seen");
        p.seen = Some((1, true, Stage::Locked));
        p.bar_opens();
        assert!(press(&mut p, keysyms::KEY_Tab) && press(&mut p, keysyms::KEY_Right) && press(&mut p, keysyms::KEY_ISO_Left_Tab));
        assert_eq!(told(&mut theirs), "{\"key\":\"tab\"}\n{\"key\":\"right\"}\n{\"key\":\"backtab\"}\n");
        assert_eq!(p.takes_press(), None);
        assert!(press(&mut p, keysyms::KEY_Return) && p.takes_press().is_some() && p.takes_press().is_none(), "Return is a press, once");
        assert_eq!(told(&mut theirs), "{\"key\":\"return\"}\n");
        // A letter, and the Return after it.
        press(&mut p, keysyms::KEY_Return);
        assert!(!press(&mut p, keysyms::KEY_a) && p.takes_press().is_none(), "a letter is the password's, and ends what Return began");
        p.typed(&Did::Changed);
        assert!(!press(&mut p, keysyms::KEY_Return), "and so is the Return after it");
        assert_eq!(told(&mut theirs), "{\"key\":\"return\"}\n{\"bar\":\"closed\"}\n");
        // Shift alone types nothing.
        p.bar_opens();
        assert!(!press(&mut p, keysyms::KEY_Shift_L));
        p.typed(&Did::Nothing);
        assert!(press(&mut p, keysyms::KEY_ISO_Left_Tab));
        assert!(press(&mut p, keysyms::KEY_Escape) && !p.has_bar, "Escape goes to the field, and is not the password's");
        assert_eq!(told(&mut theirs), "{\"key\":\"backtab\"}\n{\"bar\":\"closed\"}\n");
        // A menu that was opened from it.
        p.bar_opens();
        p.has_menu = true;
        assert!(press(&mut p, keysyms::KEY_Escape) && !p.has_menu && p.has_bar);
        p.has_menu = true;
        assert!(press(&mut p, keysyms::KEY_Return) && !p.has_menu && !p.has_bar, "the next Return is the password's");
        assert!(p.takes_press().is_some() && p.takes_press().is_none(), "and this one is a press, for what it was on");
        assert_eq!(told(&mut theirs), "{\"menu\":\"closed\"}\n{\"key\":\"return\"}\n{\"menu\":\"closed\"}\n{\"bar\":\"closed\"}\n");
    }

    #[test]
    fn escape_three_times_in_a_row_puts_it_aside() {
        let (mut p, _theirs) = program();
        for sym in [keysyms::KEY_Escape, keysyms::KEY_Escape, keysyms::KEY_a, keysyms::KEY_Escape, keysyms::KEY_Escape] {
            press(&mut p, sym);
            assert!(!p.is_aside);
        }
        press(&mut p, keysyms::KEY_Escape);
        assert!(p.is_aside);
        let (mut slow, _theirs) = program();
        slow.escapes = [Instant::now().checked_sub(ESCAPES), Some(Instant::now())];
        press(&mut slow, keysyms::KEY_Escape);
        assert!(!slow.is_aside);
    }

    #[test]
    fn a_state_waits_since_it_was_told() {
        let (mut p, _theirs) = program();
        let l = p.line.as_mut().unwrap();
        let ago = |ms| Instant::now().checked_sub(Duration::from_millis(ms)).unwrap();
        let of = |l: &Line| l.waits.iter().map(|(n, at)| (*n, at.elapsed().as_millis() / 100)).collect::<Vec<_>>();
        l.waits = [(1, ago(3000)), (2, ago(2000)), (3, ago(500))].into();
        l.said = 1;
        l.drew();
        assert_eq!(of(l), [(2, 0), (3, 0)], "its first answer: it has started");
        l.waits = [(2, ago(900)), (3, ago(500)), (4, ago(100))].into();
        l.said = 2;
        l.drew();
        assert_eq!(of(l), [(3, 5), (4, 1)], "a part answered makes the rest no younger");
        l.said = 4;
        l.drew();
        assert!(l.waits.is_empty());
    }

    #[test]
    fn it_is_never_late_and_ended_in_one_look() {
        let ms = Duration::from_millis;
        assert_eq!(left(ms(300), None, HANGS), ms(700));
        // Found late in time: ended when the state is as old as that.
        assert_eq!(left(LATE, Some(ms(0)), HANGS), ms(4000));
        assert_eq!(left(ms(2500), Some(ms(1500)), HANGS), ms(2500));
        assert_eq!(left(HANGS, Some(ms(4000)), HANGS), ms(0));
        // Found late after we stood still, for however long.
        for waited in [ms(1500), HANGS, HANGS * 20] {
            assert_eq!(left(waited, Some(ms(0)), HANGS), ms(4000), "{waited:?}");
            assert_eq!(left(waited, Some(ms(1000)), HANGS), ms(3000).max(HANGS.saturating_sub(waited)), "{waited:?}");
        }
        // Late for long, and going on answering: by the oldest that it has not drawn.
        assert_eq!(left(ms(1200), Some(ms(60_000)), HANGS), ms(3800));
        assert_eq!(left(ms(200), Some(ms(60_000)), HANGS), ms(800));
        assert_eq!(left(HANGS, Some(ms(0)), STARTS), ms(29_000));
    }

    #[test]
    fn it_is_at_rest_once_it_has_drawn_the_first_state_of_one() {
        let (mut p, _theirs) = program();
        let l = p.line.as_mut().unwrap();
        assert!(!l.is_at_rest(), "told nothing");
        let of = |rests| Told { stage: Stage::Locked, rests, arriving: false, moves: true, screens: Vec::new(), typed: 0, is_caps: false, layout: String::new(), layouts: None, check: "ready", until: None, password_set: None, way: None, leave: None, join: None, keys: 0, reader: None, who: None, question: None };
        (l.told, l.n, l.rest, l.drawn) = (Some(of(true)), 7, 6, 5);
        assert!(!l.is_at_rest(), "it has drawn what was before it");
        l.drawn = 6;
        assert!(l.is_at_rest());
        l.told = Some(of(false));
        assert!(!l.is_at_rest(), "the rest is over");
    }

    #[test]
    fn its_frames_are_a_hidden_window_s_while_nobody_is_to_see_it() {
        let (mut p, _theirs) = program();
        assert!(p.is_hidden(Stage::Open) && !p.is_hidden(Stage::Locking) && !p.is_hidden(Stage::Locked));
        let told = |p: &mut LockProgram, ago: Duration, drawn| {
            let l = p.line.as_mut().unwrap();
            (l.told_at, l.drawn) = (Instant::now().checked_sub(ago), drawn);
        };
        told(&mut p, LATE, 0);
        assert!(!p.is_hidden(Stage::Open), "it starts");
        told(&mut p, LATE, 1);
        assert!(p.is_hidden(Stage::Open));
        told(&mut p, Duration::ZERO, 1);
        assert!(!p.is_hidden(Stage::Open), "it has something to draw");
        p.is_aside = true;
        assert!(p.is_hidden(Stage::Open) && p.is_hidden(Stage::Locked));
    }

    #[test]
    fn one_that_takes_nothing_is_ended() {
        let (mut p, _theirs) = program();
        let line = json!({"key": "down"});
        p.send(&line);
        assert_eq!(p.fault, None);
        for _ in 0..1_000_000 {
            if p.fault.is_some() {
                return;
            }
            p.send(&line);
        }
        panic!("its socket is never full");
    }

    #[test]
    fn a_press_is_good_once_and_not_for_long() {
        let mut p = LockProgram::default();
        let ann = Returns { whose: Some("ann".into()), has_field: true };
        let of = |at, is_button| Some(Press { at, did: ann.clone(), question: None, is_button, has_opened: false });
        let ago = |ago: Duration| of(Instant::now().checked_sub(ago), true);
        let took = |p: &mut LockProgram| p.takes_press().map(|p| p.did);
        assert_eq!(took(&mut p), None);
        p.press = ago(Duration::ZERO);
        assert_eq!((took(&mut p), took(&mut p)), (Some(ann.clone()), None));
        p.press = ago(PRESS_LIFE);
        assert_eq!(took(&mut p), None);
        // Used up, it stays so as it is let go, but for one that opened a menu.
        p.press = ago(Duration::ZERO);
        assert_eq!(took(&mut p), Some(ann.clone()));
        p.let_go();
        assert_eq!(took(&mut p), None);
        p.press = of(None, true);
        assert_eq!(took(&mut p), None);
        p.press = of(None, true);
        p.let_go();
        assert_eq!((took(&mut p), took(&mut p)), (Some(ann.clone()), None));
        // Return's does not, whatever button is let go meanwhile.
        p.press = of(None, false);
        p.let_go();
        assert_eq!(took(&mut p), None);
        // A key after it ends it.
        p.press = ago(Duration::ZERO);
        press(&mut p, keysyms::KEY_a);
        p.let_go();
        assert_eq!(p.takes_press(), None);
    }
}
