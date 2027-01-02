//! Which key presses a page had no use for, and whether its process still answers (docs/web-view.md, "Keys over a
//! page"). The engine's program keeps one for each page.
//!
//! The Embedded Framework gives back each event of a key that nothing in the page used, and says nothing of one
//! that was used. So a press is unused when all its events came back, and they come in the order they were sent.
//! Whether the page's process answers is asked beside the press: one that has not answered for [`PAGE_ANSWER`] is
//! taken not to answer, until it does or the page has another document.

use std::collections::VecDeque;

/// How long a page's process may take over a key's press before the app takes that the page does not answer.
pub use kit_core::surface::PAGE_ANSWER;
/// The most presses that may still come back.
const WAITING: usize = 64;

/// One event of a press, as it is known again when it comes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// The key going down.
    Down { native: i32, windows: i32 },
    /// A character that it types.
    Char { native: i32, character: u16 },
}

#[derive(Default)]
pub struct Presses {
    /// The oldest first: the press and the events of it that have not come back.
    waiting: VecDeque<(u32, VecDeque<Sent>)>,
    /// The question whose answer is awaited.
    asked: Option<u32>,
    questions: u32,
    is_silent: bool,
}

impl Presses {
    /// A press was given to the page as these events.
    pub fn sent(&mut self, press: u32, events: impl IntoIterator<Item = Sent>) {
        if self.waiting.len() == WAITING {
            self.waiting.pop_front();
        }
        self.waiting.push_back((press, events.into_iter().collect()));
    }

    /// An event came back unused: the press that nothing used, once this was the last of its events.
    pub fn came_back(&mut self, event: Sent) -> Option<u32> {
        let at = self.waiting.iter().position(|(_, events)| events.front() == Some(&event))?;
        // What was pressed before it and has not come back was used.
        self.waiting.drain(..at);
        let (press, events) = self.waiting.front_mut()?;
        events.pop_front();
        let press = *press;
        events.is_empty().then(|| {
            self.waiting.pop_front();
            press
        })
    }

    /// The number of a question to put to the page's process; none while one is open.
    pub fn ask(&mut self) -> Option<u32> {
        if self.asked.is_some() {
            return None;
        }
        self.questions = self.questions.wrapping_add(1);
        self.asked = Some(self.questions);
        self.asked
    }

    /// [`PAGE_ANSWER`] has passed since this question. True when the page is from now on taken not to answer.
    /// The next press asks again.
    pub fn is_late(&mut self, question: u32) -> bool {
        self.asked.take_if(|asked| *asked == question).is_some() && !std::mem::replace(&mut self.is_silent, true)
    }

    /// The page's process answered, whichever question. True when it had been taken not to.
    pub fn answered(&mut self) -> bool {
        self.asked = None;
        std::mem::replace(&mut self.is_silent, false)
    }

    /// The page has another document, or another process: nothing of before is to come. True when the one before
    /// was taken not to answer.
    pub fn starts_over(&mut self) -> bool {
        self.waiting.clear();
        self.answered()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: Sent = Sent::Down { native: 27, windows: 82 };
    const A: Sent = Sent::Down { native: 38, windows: 65 };
    const TYPED: Sent = Sent::Char { native: 38, character: 97 };

    #[test]
    fn a_press_is_unused_once_all_its_events_came_back() {
        let mut p = Presses::default();
        p.sent(1, [A, TYPED]);
        assert_eq!(p.came_back(A), None, "its character may still be used");
        assert_eq!(p.came_back(TYPED), Some(1));
        assert_eq!(p.came_back(TYPED), None, "once");
        p.sent(2, [R]);
        assert_eq!(p.came_back(R), Some(2));
    }

    #[test]
    fn a_letter_that_was_typed_is_not_taken_for_the_next_one() {
        let mut p = Presses::default();
        p.sent(1, [A, TYPED]);
        p.sent(2, [A, TYPED]);
        assert_eq!(p.came_back(A), None);
        assert_eq!(p.came_back(A), None, "the first typed its letter, this is the second");
        assert_eq!(p.came_back(TYPED), Some(2));
    }

    #[test]
    fn what_was_used_is_passed_over() {
        let mut p = Presses::default();
        p.sent(1, [A]);
        p.sent(2, [R]);
        assert_eq!(p.came_back(R), Some(2));
        assert_eq!(p.came_back(A), None, "it was used: what came after it came back");
        p.sent(3, [R]);
        assert!(!p.starts_over());
        assert_eq!(p.came_back(R), None, "it was the document before's");
    }

    #[test]
    fn a_page_that_does_not_answer_in_time_is_silent_until_it_does() {
        let mut p = Presses::default();
        let first = p.ask().unwrap();
        assert_eq!(p.ask(), None);
        assert!(!p.answered());
        assert!(!p.is_late(first), "it was answered");
        let second = p.ask().unwrap();
        assert!(p.is_late(second));
        let third = p.ask().unwrap();
        assert!(!p.is_late(third), "said once");
        assert!(p.answered());
        assert!(!p.starts_over());
    }
}
