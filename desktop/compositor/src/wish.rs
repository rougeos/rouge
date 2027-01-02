//! A size tried before it is kept (T3209). The system helper, which alone writes the person's
//! choice, first asks for a size in `$XDG_RUNTIME_DIR/rouge-compositor/wish.json`,
//! `{"wish": TOKEN, "screen": ID, "size": [1680, 1050]}` (`null`: the default), and keeps it only
//! after we have said that the screen shows it, in `displays.json`'s `answers`
//! (displays.rs). So no size that was never shown is there at the next start. The folder is the
//! session's own, and no app's sandbox is given it.
//!
//! - **A change while running**, a wish or a file that says something new, is on trial until a
//!   frame has been drawn with it. One that is refused, that cannot be taken, whose picture
//!   cannot be made or that no frame shows within `SHOWN_WITHIN`, leaves the screen at the size it
//!   had. (A screen's start, and one plugged in, take the default instead: screen_size.rs.) The
//!   wait for a frame is a wish's alone: a file's change stays on trial until one is drawn.
//! - **Answers**: `applied`, `not_offered`, `too_large`, `failed`, `superseded` (another size was
//!   asked of that screen before this one was shown) and `gone` (no such screen now). Each is
//!   said once for a token; a token seen is not acted on again.
//! - **A wish left from before** is taken away as we start.

use std::{io, path::Path, thread, time::Duration};

use smithay::reexports::calloop::{
    channel::{Event, channel},
    timer::{TimeoutAction, Timer},
};

use serde::Serialize;

use crate::{
    scale::{Defaults, Way},
    screens::ScreenId,
    state::Comp,
};

pub const NAME: &str = "wish.json";
/// The helper waits longer than this for the answer.
const SHOWN_WITHIN: Duration = Duration::from_secs(3);
/// The answers kept in what is told.
const ANSWERS: usize = 4;
const TOKEN_MOST: usize = 64;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Answer {
    pub wish: String,
    pub result: &'static str,
}

/// What the screen was at before.
#[derive(Clone, Copy)]
struct Before {
    exact: Option<(i32, i32)>,
    scale: f64,
    way: Way,
}

struct Trial {
    screen: ScreenId,
    before: Before,
    /// The frames drawn when it began: one more shows it.
    drawn: u64,
    /// None: the file's, which nobody waits for.
    token: Option<String>,
    is_failed: bool,
    number: u64,
}

#[derive(Default)]
pub struct Wishes {
    trials: Vec<Trial>,
    pub answers: Vec<Answer>,
    seen: String,
    number: u64,
}

#[derive(Debug, PartialEq)]
struct Wish {
    token: String,
    screen: String,
    /// None: the default.
    size: Option<(i32, i32)>,
}

/// The wish in `file`; `Some(None)` where there is none. None: it cannot be taken.
fn read(file: &Path) -> Option<Option<Wish>> {
    let Some(said) = crate::shortcut_key::object(file).ok()? else { return Some(None) };
    let word = |name: &str| said.get(name)?.as_str().filter(|w| !w.is_empty() && w.len() <= TOKEN_MOST).map(str::to_string);
    let size = match said.get("size")? {
        serde_json::Value::Null => None,
        size => Some(serde_json::from_value(size.clone()).ok()?),
    };
    Some(Some(Wish { token: word("wish")?, screen: word("screen")?, size }))
}

/// Follows the wishes in `folder`.
pub fn follow(state: &mut Comp, folder: &Path) -> io::Result<()> {
    let (tell, told) = channel::<Option<Wish>>();
    state
        .handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(Some(wish)) = event {
                state.wished(wish);
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    let folder = folder.to_path_buf();
    thread::Builder::new().name("size-wish".into()).spawn(move || crate::shortcut_key::follow(&folder, NAME, Duration::ZERO, &tell, read))?;
    Ok(())
}

impl Comp {
    fn answer_wish(&mut self, wish: String, result: &'static str) {
        tracing::info!("a wish for a screen's size: {result}");
        let answers = &mut self.screen_sizes.wishes.answers;
        answers.push(Answer { wish, result });
        if answers.len() > ANSWERS {
            answers.remove(0);
        }
        self.screen_sizes.count_up();
    }

    fn wished(&mut self, wish: Wish) {
        // (The folder is read at each change in it, our own writes included.)
        if self.screen_sizes.wishes.seen == wish.token {
            return;
        }
        self.screen_sizes.wishes.seen = wish.token.clone();
        let Some(screen) = self.listed_screens().into_iter().find(|(_, id)| *id == wish.screen).map(|(screen, _)| screen) else {
            return self.answer_wish(wish.token, "gone");
        };
        if let Some(why) = wish.size.and_then(|size| self.why_not_offered(screen, size)) {
            return self.answer_wish(wish.token, why);
        }
        self.try_size(screen, wish.size, Some(wish.token));
    }

    /// The screen made `size` (None: its default), if it shows it. `token`: who waits to hear.
    pub fn try_size(&mut self, screen: ScreenId, size: Option<(i32, i32)>, token: Option<String>) {
        let mut before = Before { exact: self.exact_size(screen), scale: self.scale(screen), way: self.scale_way(screen) };
        // One on trial is not shown yet: what was before it stays what is gone back to.
        let earlier = self.screen_sizes.wishes.trials.iter().position(|t| t.screen == screen).map(|at| self.screen_sizes.wishes.trials.remove(at));
        let is_untried = earlier.is_none();
        if let Some(earlier) = earlier {
            before = earlier.before;
            if let Some(token) = earlier.token {
                self.answer_wish(token, "superseded");
            }
        }
        match self.change_to(screen, size) {
            Err(e) => {
                tracing::warn!("the size is not taken: {e}");
                if !is_untried {
                    self.go_back(screen, before);
                }
                self.tried(screen, token, "failed");
            }
            // It is what the screen shows already.
            Ok(false) if is_untried => self.tried(screen, token, "applied"),
            Ok(_) => {
                self.backend.redraw_all();
                self.schedule_redraw();
                let wishes = &mut self.screen_sizes.wishes;
                wishes.number += 1;
                let number = wishes.number;
                wishes.trials.push(Trial { screen, before, drawn: self.screens[screen].frames.drawn, token, is_failed: false, number });
                if self.screen_sizes.wishes.trials.last().is_some_and(|t| t.token.is_none()) {
                    return;
                }
                let late = move |_, _: &mut (), state: &mut Comp| {
                    if let Some(trial) = state.screen_sizes.wishes.trials.iter_mut().find(|t| t.number == number) {
                        trial.is_failed = true;
                    }
                    TimeoutAction::Drop
                };
                if self.handle.insert_source(Timer::from_duration(SHOWN_WITHIN), late).is_err() {
                    tracing::warn!("a size on trial has no end to its wait");
                }
            }
        }
    }

    fn tried(&mut self, screen: ScreenId, token: Option<String>, result: &'static str) {
        if result == "applied" {
            self.screen_sizes.clear_failed(screen);
        }
        match token {
            Some(token) => self.answer_wish(token, result),
            // (The file's: the word stands beside the choice.)
            None if result != "applied" => self.screen_sizes.set_failed(screen),
            None => {}
        }
    }

    /// Whether the screen was changed to `size`, or to its default.
    fn change_to(&mut self, screen: ScreenId, size: Option<(i32, i32)>) -> Result<bool, String> {
        if let Some(size) = size.or_else(|| self.screen_sizes.default_size_applies().then(|| self.default_size(screen)).flatten()) {
            if self.exact_size(screen) == Some(size) {
                return Ok(false);
            }
            return self.set_size(screen, size, Some(Way::Shrink)).map(|_| true);
        }
        let default = self.screens[screen].output.user_data().get::<Defaults>().map(|d| d.default).ok_or("the screen has no default")?;
        let scale = if self.logical_refusal(screen, default).is_some() { 1.0 } else { default };
        if self.asked_size(screen).is_none() && self.scale(screen) == scale {
            return Ok(false);
        }
        self.set_scale(screen, scale, Some(self.screen_sizes.way())).map(|_| true)
    }

    fn go_back(&mut self, screen: ScreenId, before: Before) {
        let back = match before.exact {
            Some(size) => self.set_size(screen, size, Some(Way::Shrink)),
            None => self.set_scale(screen, before.scale, Some(before.way)),
        };
        if let Err(e) = back {
            tracing::warn!("the size there was is not taken again: {e}");
        }
    }

    /// The shrink way's picture failed: where the screen's size is on trial, the trial has failed,
    /// and it is for `trial_turn` to go back.
    pub fn is_trial_failed(&mut self, screen: ScreenId) -> bool {
        let trial = self.screen_sizes.wishes.trials.iter_mut().find(|t| t.screen == screen);
        trial.map(|t| t.is_failed = true).is_some()
    }

    /// Ends the trials that have their verdict.
    pub fn trial_turn(&mut self) {
        let mut at = 0;
        while at < self.screen_sizes.wishes.trials.len() {
            let trial = &self.screen_sizes.wishes.trials[at];
            let is_there = self.screens.has(trial.screen);
            if is_there && !trial.is_failed && self.screens[trial.screen].frames.drawn == trial.drawn {
                at += 1;
                continue;
            }
            let trial = self.screen_sizes.wishes.trials.remove(at);
            let result = match (is_there, trial.is_failed) {
                (false, _) => "gone",
                (true, false) => "applied",
                (true, true) => {
                    self.go_back(trial.screen, trial.before);
                    "failed"
                }
            };
            self.tried(trial.screen, trial.token, result);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_wish_says() {
        let file = std::env::temp_dir().join(format!("rouge-size-wish-{}", std::process::id()));
        assert_eq!(read(&file), Some(None));
        let wish = |size| Some(Some(Wish { token: "1-2".into(), screen: "a-2".into(), size }));
        for (text, said) in [
            (r#"{"wish":"1-2","screen":"a-2","size":[1680,1050]}"#, wish(Some((1680, 1050)))),
            (r#"{"wish":"1-2","screen":"a-2","size":null}"#, wish(None)),
            (r#"{"wish":"1-2","screen":"a-2"}"#, None),
            (r#"{"wish":"","screen":"a","size":null}"#, None),
            (r#"{"wish":"1","screen":"a","size":[1]}"#, None),
            ("{", None),
        ] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(read(&file), said, "{text}");
        }
        std::fs::remove_file(&file).unwrap();
    }
}
