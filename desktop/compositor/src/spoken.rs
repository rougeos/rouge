//! What the locked screen and the sign-in screen have said of themselves (T2709; section 3 and 4 of
//! kit/docs/proposals/speech-before-sign-in.md). voice.rs speaks, only there and only with the reader on;
//! here is what it is given.
//!
//! - **The words are the drawing program's** (lock_program.rs, `say`): the sentences that it draws, with their
//!   language. Those that wait are passed on as one, `GAP` after the ones before at the soonest, and at most
//!   as much waits as the voice takes at once, the oldest going first. One that was said of a state from
//!   before the screen was locked or opened, a right password taken back, a sleep, another session, the screen
//!   going dark, a turn of the reader's keys or another person chosen is dropped, and so is one of a program
//!   that is late, faulted or aside. One of a program that has not drawn yet waits for it.
//! - **Typing is heard as a mark** and nothing of it: at the sign-in screen one for each character and another
//!   for one taken back; at a person's lock one as the field fills and one as it empties, whatever is between,
//!   as a program of theirs could record the sound and count. Return is no mark.
//! - **A program that does not draw** (none, hung, ended, put aside): the name that the cover shows is said,
//!   after "Screen reader on" where nothing of the screen has been said since the reader came on: the two in
//!   one, or the name would cut it off.
//! - Nothing of it is in any log.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use smithay::reexports::calloop::RegistrationToken;

use crate::{password::For, reader_words, state::Comp, voice::SAID_MOST};

/// Between two sentences of the program's: what it says cannot keep the voice busy.
const GAP: Duration = Duration::from_millis(100);
/// The marks, as words that every one of the voice's languages says in one short sound.
const TYPED: &str = "tick";
const TAKEN: &str = "tock";

/// What the drawing program has to be said.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sentence {
    /// The number of the state that it draws.
    pub of: u64,
    pub lang: String,
    pub text: String,
}

#[derive(Default)]
pub struct Spoken {
    /// What waits to be passed on, the oldest first.
    waits: VecDeque<Sentence>,
    /// States before this one are of an older screen.
    from: u64,
    passed: Option<Instant>,
    clock: Option<RegistrationToken>,
    /// The name that was said in place of the program.
    cover: Option<String>,
    /// The reader was turned on, and nothing of the screen has been said since.
    came_on: bool,
    /// How often it has come on: the program is told, so that one that missed a turn of it says all again.
    turns: u32,
    /// Whether the screen was dark or at rest at the last turn.
    rested: bool,
}

impl Comp {
    /// A sentence of the program's, of a state that it was told.
    pub fn spoken_takes(&mut self, sentence: Sentence) {
        if sentence.of < self.spoken.from {
            return;
        }
        let waits = &mut self.spoken.waits;
        waits.push_back(sentence);
        // (With a space after each but the last.)
        while waits.len() > 1 && waits.iter().map(|s| s.text.len() + 1).sum::<usize>() > SAID_MOST + 1 {
            waits.pop_front();
        }
    }

    /// Those that wait are passed on as one, now or once `GAP` is over, and once their picture is there.
    pub fn spoken_passes(&mut self) {
        let program = &self.lock_program;
        self.spoken.waits.retain(|s| program.may_speak(s.of));
        if self.spoken.waits.is_empty() || self.spoken.clock.is_some() || !program.has_shown() {
            return;
        }
        let left = self.spoken.passed.map_or(Duration::ZERO, |at| GAP.saturating_sub(at.elapsed()));
        if !left.is_zero() {
            self.spoken.clock = self.after(left, |state| {
                state.spoken.clock = None;
                state.spoken_passes();
            });
            // (With no timer it is said at once.)
            if self.spoken.clock.is_some() {
                return;
            }
        }
        // (A program has one language.)
        let Some(lang) = self.spoken.waits.back().map(|s| s.lang.clone()) else { return };
        let text = self.spoken.waits.drain(..).map(|s| s.text).collect::<Vec<_>>().join(" ");
        self.spoken.passed = Some(Instant::now());
        if !self.screen_rests() && self.voice_say(&text, &lang) {
            // (The program's own words begin with that it is on.)
            self.spoken.came_on = false;
        }
    }

    /// Whether nobody is to hear anything: the screen is dark or about to be, or not there.
    fn screen_rests(&self) -> bool {
        self.lock.rests() || self.unused.rests()
    }

    /// Another screen from here on: nothing that was said of an older one is passed on.
    pub fn spoken_hushes(&mut self) {
        self.spoken.waits.clear();
        self.spoken.from = self.lock_program.next_number();
        // (The program is told a state of that number, though nothing in it may be new: without one, what it
        // says of the screen as it is now would be taken for the older one's.)
        self.lock_program.tells_anew();
    }

    /// The reader was turned on or off.
    pub fn spoken_reader_moved(&mut self) {
        self.spoken_hushes();
        self.spoken.came_on = self.reader_switch.is_on();
        if self.spoken.came_on {
            self.spoken.turns = self.spoken.turns.wrapping_add(1);
        }
        self.spoken.cover = None;
    }

    /// While the reader is on: how often it has come on.
    pub fn spoken_reader_turn(&self) -> Option<u32> {
        self.reader_switch.is_on().then_some(self.spoken.turns)
    }

    /// The drawing program is another one, which counts its states anew.
    pub fn spoken_forgets(&mut self) {
        self.spoken.waits.clear();
        self.spoken.from = 0;
    }

    /// A key, or the limit to their time, has changed what is typed at the lock, which had `before`
    /// characters.
    pub fn spoken_mark(&mut self, before: usize) {
        let after = self.password.dots(For::Lock);
        let is_each = self.lock.is_greeter;
        let mark = match after.cmp(&before) {
            std::cmp::Ordering::Greater if is_each || before == 0 => TYPED,
            std::cmp::Ordering::Less if is_each || after == 0 => TAKEN,
            _ => return,
        };
        // (What goes by its time while the screen is dark is heard by nobody.)
        if self.unused.rests() {
            return;
        }
        let lang = self.voice_own_language();
        self.voice_say(mark, &lang);
    }

    /// At the end of each turn of the loop: what waits for its picture, and the cover's name where the program
    /// does not draw.
    pub fn spoken_turn(&mut self) {
        let rests = self.screen_rests();
        if rests && !std::mem::replace(&mut self.spoken.rested, true) {
            self.spoken_hushes();
            self.voice_hush();
        }
        self.spoken.rested = rests;
        self.spoken_passes();
        let is_spoken = self.reader_switch.is_on() && self.voice_speaks_here() && self.lock.is_shut() && !rests;
        if !is_spoken || self.lock_program.draws() {
            self.spoken.cover = None;
            return;
        }
        // (One that starts is neither: it has its time, lock_program.rs, `LATE`.)
        if !self.lock_program.is_mute() {
            return;
        }
        // (The sign-in name, without the marks for Left and Right that the cover draws beside it.)
        let Some(name) = self.lock.name().map(|shown| shown.trim_matches(['<', '>', ' '])) else { return };
        if self.spoken.cover.as_deref() != Some(name) {
            let name = name.to_owned();
            let lang = self.voice_own_language();
            // (With the words of voice.rs, `voice_reader_moved`, which this one replaces.)
            let said = if self.spoken.came_on { format!("{}. {name}", reader_words::of(&lang).on) } else { name.clone() };
            if self.voice_say(&said, &lang) {
                self.spoken.came_on = false;
                self.spoken.cover = Some(name);
            }
        }
    }
}
