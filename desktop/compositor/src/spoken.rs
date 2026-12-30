//! What the locked screen and the sign-in screen have said of themselves (T2709; section 3 and 4 of
//! kit/docs/proposals/speech-before-sign-in.md). voice.rs speaks, only there and only with the reader on;
//! here is what it is given.
//!
//! - **The words are the drawing program's** (lock_program.rs, `say`): the sentences that it draws, with their
//!   language. The newest alone is passed on, `GAP` after the one before at the soonest. One that was said of
//!   a state from before the screen was locked or opened, a sleep, another session, a turn of the reader's
//!   keys or another person chosen is dropped, and so is one of a program whose picture is not to be seen.
//! - **Typing is heard as a mark** and nothing of it: at the sign-in screen one for each character and another
//!   for one taken back; at a person's lock one as the field fills and one as it empties, whatever is between,
//!   as a program of theirs could record the sound and count. Return is no mark.
//! - **A program that does not draw** (none, hung, ended, put aside): the name that the cover shows is said,
//!   after "Screen reader on" where the reader has just come on: the two in one, or the name would cut it off.
//! - Nothing of it is in any log.

use std::time::{Duration, Instant};

use smithay::reexports::calloop::RegistrationToken;

use crate::{password::For, state::Comp};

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
    /// The newest sentence that waits to be passed on.
    waits: Option<Sentence>,
    /// States before this one are of an older screen.
    from: u64,
    passed: Option<Instant>,
    clock: Option<RegistrationToken>,
    /// The name that was said in place of the program.
    cover: Option<String>,
    /// Whether the reader was on at the last turn.
    was_on: bool,
}

impl Comp {
    /// A sentence of the program's, of a state that it was told.
    pub fn spoken_takes(&mut self, sentence: Sentence) {
        if sentence.of >= self.spoken.from {
            self.spoken.waits = Some(sentence);
        }
    }

    /// The newest of them is passed on, now or once `GAP` is over.
    pub fn spoken_passes(&mut self) {
        if self.spoken.waits.is_none() || self.spoken.clock.is_some() {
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
        let Some(sentence) = self.spoken.waits.take() else { return };
        if self.lock_program.may_speak(sentence.of) {
            self.spoken.passed = Some(Instant::now());
            self.voice_say(&sentence.text, &sentence.lang);
        }
    }

    /// Another screen from here on: nothing that was said of an older one is passed on.
    pub fn spoken_hushes(&mut self) {
        self.spoken.waits = None;
        self.spoken.from = self.lock_program.next_number();
        // (The program is told a state of that number, though nothing in it may be new: without one, what it
        // says of the screen as it is now would be taken for the older one's.)
        self.lock_program.tells_anew();
    }

    /// The drawing program is another one, which counts its states anew.
    pub fn spoken_forgets(&mut self) {
        self.spoken.waits = None;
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
        let lang = self.voice.lang().to_owned();
        self.voice_say(mark, &lang);
    }

    /// The reader is on from the start (reader_kept.rs): it has not just come on.
    pub fn spoken_starts_on(&mut self) {
        self.spoken.was_on = true;
    }

    /// At the end of each turn of the loop: the cover's name, where the program does not draw.
    pub fn spoken_turn(&mut self) {
        let is_on = self.reader_switch.is_on();
        let came_on = !std::mem::replace(&mut self.spoken.was_on, is_on) && is_on;
        let is_spoken = is_on && self.voice_speaks_here() && self.lock.is_shut() && !self.lock.rests() && !self.unused.rests();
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
            let lang = self.voice.lang().to_owned();
            // (With the words of voice.rs, `voice_reader_moved`, which this one replaces.)
            let said = if came_on { format!("Screen reader on. {name}") } else { name.clone() };
            self.voice_say(&said, &lang);
            self.spoken.cover = Some(name);
        }
    }
}
