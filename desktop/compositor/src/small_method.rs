//! A typing method small enough to foretell, for the checks (test/steps/typing.py). Only the control
//! socket turns it on, so nothing of it is in the program for people.
//!
//! It gathers letters as capitals and shows them unfinished. A third one finishes the two before it;
//! Backspace takes the last one back; any other key finishes the word and is not taken.

use std::time::Duration;

use smithay::{
    input::keyboard::Keysym,
    reexports::calloop::{
        LoopHandle,
        timer::{TimeoutAction, Timer},
    },
};

use crate::{
    state::Comp,
    text_input::TEXT_MAX,
    typing::{Answer, Key},
};

#[derive(Default)]
pub struct Small {
    word: String,
    pub how: How,
}

/// What it does with the next questions.
#[derive(Clone, Copy, Default, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    #[default]
    Answers,
    AnswersAfter(u64),
    IsSilent,
    Ends,
    /// Its answers can't be used: a mark that is no place in the text, a zero byte, a text too long.
    IsUnsound(Unsound),
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unsound {
    Mark,
    Zero,
    Long,
}

impl Small {
    pub fn forgets(&mut self) {
        self.word.clear();
    }

    pub fn asks(&mut self, handle: &LoopHandle<'static, Comp>, number: u64, key: Key) {
        let mut finished = String::new();
        let is_taken = match key.letter().filter(char::is_ascii_alphabetic) {
            Some(letter) => {
                if self.word.len() == 2 {
                    finished = std::mem::take(&mut self.word);
                }
                self.word.push(letter.to_ascii_uppercase());
                true
            }
            None if key.sym == Keysym::BackSpace => self.word.pop().is_some(),
            None => {
                finished = std::mem::take(&mut self.word);
                false
            }
        };
        let end = self.word.len();
        let mut answer = Some(Answer { number, is_taken, finished, unfinished: self.word.clone(), marked: Some(end..end), words: Default::default() });
        let (after, ends) = match self.how {
            How::Answers => (0, false),
            How::AnswersAfter(ms) => (ms, false),
            How::IsSilent => return,
            How::Ends => (0, true),
            How::IsUnsound(what) => {
                if let Some(answer) = &mut answer {
                    match what {
                        Unsound::Mark => answer.marked = Some(0..end + 1),
                        Unsound::Zero => answer.finished.push('\0'),
                        // With the letter that may come behind it.
                        Unsound::Long => answer.finished = "x".repeat(TEXT_MAX - 1),
                    }
                }
                (0, false)
            }
        };
        // In a later turn of the loop, as over a line.
        let _ = handle.insert_source(Timer::from_duration(Duration::from_millis(after)), move |_, _, state| {
            match answer.take() {
                _ if ends => state.typing_ended("the check"),
                Some(answer) => state.typing_answered(answer),
                None => {}
            }
            TimeoutAction::Drop
        });
    }
}
