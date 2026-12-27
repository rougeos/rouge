//! The questions that wait, in their order: which one the person sees, and
//! how long a start waits for it. Nothing here reads a clock or a socket.

use crate::messages::{Question, Start};
use std::time::{Duration, Instant};

/// How long a question has to come on the screen, and how long it may wait
/// behind one that is there.
#[derive(Clone, Copy)]
pub struct Times {
    pub to_be_shown: Duration,
    pub in_line: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// What was said is kept.
    Answered,
    Closed,
    /// It did not come on the screen.
    TakenBack,
}

struct Entry {
    start: Start,
    question: Question,
    came: Instant,
    is_shown: bool,
    /// The answer is on its way to rouge-answers: nothing else ends it now.
    is_saving: bool,
    /// How many starts wait for it.
    waiting: usize,
    end: Option<End>,
}

pub struct Questions {
    times: Times,
    /// The first half of every number: another one after each start.
    first_half: String,
    made: u64,
    /// In the order they came, with those that ended and that a start has not
    /// read yet. The first that has not ended is the one to show.
    line: Vec<Entry>,
    /// The first in line has its time from here on, if it came before: the end
    /// of the last question on the screen, or a dialog that is new or gone.
    free: Instant,
    /// The number of the caller of Watch.
    watch: Option<u64>,
    watches: u64,
}

impl Questions {
    pub fn new(times: Times, first_half: String, now: Instant) -> Questions {
        Questions { times, first_half, made: 0, line: Vec::new(), free: now, watch: None, watches: 0 }
    }

    /// A start waits: for the question that another start of the same app
    /// waits for already, or for this one. The answer is its number, which the
    /// start gives back with `leave`.
    pub fn join(&mut self, start: &Start, question: Question, now: Instant) -> String {
        let same = |e: &&mut Entry| e.end.is_none() && (&e.start.app, &e.start.words, &e.start.asked) == (&start.app, &start.words, &start.asked);
        if let Some(e) = self.line.iter_mut().find(same) {
            e.waiting += 1;
            return e.question.number.clone();
        }
        self.made += 1;
        let number = format!("{}-{}", self.first_half, self.made);
        let question = Question { number: number.clone(), ..question };
        self.line.push(Entry { start: start.clone(), question, came: now, is_shown: false, is_saving: false, waiting: 1, end: None });
        number
    }

    /// A start waits no more, whatever for. A question that nobody waits for
    /// goes.
    pub fn leave(&mut self, number: &str, now: Instant) {
        if let Some(e) = self.line.iter_mut().find(|e| e.question.number == number) {
            e.waiting -= 1;
            self.clear(now);
        }
    }

    fn clear(&mut self, now: Instant) {
        if self.line.iter().any(|e| e.waiting == 0 && !e.is_saving && e.is_shown && e.end.is_none()) {
            self.free = now;
        }
        self.line.retain(|e| e.waiting > 0 || e.is_saving);
    }

    /// Takes back what had its time.
    fn look(&mut self, now: Instant) {
        while let Some(at) = self.line.iter().position(|e| e.end.is_none()) {
            let first = &mut self.line[at];
            if first.is_shown || first.is_saving || now < first.came.max(self.free) + self.times.to_be_shown {
                break;
            }
            first.end = Some(End::TakenBack);
        }
        let in_line = self.times.in_line;
        for e in self.line.iter_mut().filter(|e| e.end.is_none()).skip(1) {
            if now >= e.came + in_line {
                e.end = Some(End::TakenBack);
            }
        }
    }

    /// How a question ended, if it did.
    pub fn end(&mut self, number: &str, now: Instant) -> Option<End> {
        self.look(now);
        self.line.iter().find(|e| e.question.number == number).map_or(Some(End::TakenBack), |e| e.end)
    }

    /// The question to show now.
    pub fn current(&mut self, now: Instant) -> Option<&Question> {
        self.look(now);
        self.line.iter().find(|e| e.end.is_none()).map(|e| &e.question)
    }

    /// The dialog is there, or a new one in the place of the old. What the old
    /// one showed is on the screen no more. The answer is its own number.
    pub fn watch(&mut self, now: Instant) -> u64 {
        self.look(now);
        self.watches += 1;
        self.watch = Some(self.watches);
        self.begin_anew(now);
        self.watches
    }

    /// The dialog with this number is gone.
    pub fn unwatch(&mut self, watch: u64, now: Instant) {
        if self.is_watching(watch) {
            self.watch = None;
            self.begin_anew(now);
        }
    }

    pub fn is_watching(&self, watch: u64) -> bool {
        self.watch == Some(watch)
    }

    fn begin_anew(&mut self, now: Instant) {
        self.free = now;
        self.line.iter_mut().for_each(|e| e.is_shown = false);
    }

    /// The question to show, if it is this one.
    fn standing(&mut self, number: &str, now: Instant) -> Option<&mut Entry> {
        self.look(now);
        self.line.iter_mut().find(|e| e.end.is_none()).filter(|e| e.question.number == number && !e.is_saving)
    }

    /// False: it does not stand any more, as in all that follow.
    pub fn shown(&mut self, number: &str, now: Instant) -> bool {
        self.standing(number, now).map(|e| e.is_shown = true).is_some()
    }

    /// The person answered: the start it is about, and the question. It stands
    /// still while the answer is kept, and `saved` says how that went.
    pub fn answered(&mut self, number: &str, now: Instant) -> Option<(Start, Question)> {
        let e = self.standing(number, now).filter(|e| e.is_shown)?;
        e.is_saving = true;
        Some((e.start.clone(), e.question.clone()))
    }

    pub fn saved(&mut self, number: &str, is_kept: bool, now: Instant) {
        if let Some(e) = self.line.iter_mut().find(|e| e.question.number == number) {
            e.is_saving = false;
            if is_kept {
                e.end = Some(End::Answered);
                self.free = now;
            }
            self.clear(now);
        }
    }

    pub fn closed(&mut self, number: &str, now: Instant) -> bool {
        let Some(e) = self.standing(number, now).filter(|e| e.is_shown) else { return false };
        e.end = Some(End::Closed);
        self.free = now;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::messages::tests::{question, start};

    const S: Duration = Duration::from_secs(1);

    struct T(Questions, Instant);

    impl T {
        fn new() -> T {
            let now = Instant::now();
            T(Questions::new(Times { to_be_shown: 10 * S, in_line: 120 * S }, "1f".into(), now), now)
        }
        /// This many seconds after the beginning.
        fn at(&self, s: u32) -> Instant {
            self.1 + s * S
        }
        fn join(&mut self, app: &str, s: u32) -> String {
            let now = self.at(s);
            self.0.join(&start(app), question(app), now)
        }
        fn end(&mut self, number: &str, s: u32) -> Option<End> {
            let now = self.at(s);
            self.0.end(number, now)
        }
        fn current(&mut self, s: u32) -> Option<String> {
            let now = self.at(s);
            self.0.current(now).map(|q| q.number.clone())
        }
        fn shown(&mut self, number: &str, s: u32) -> bool {
            let now = self.at(s);
            self.0.shown(number, now)
        }
        fn closed(&mut self, number: &str, s: u32) -> bool {
            let now = self.at(s);
            self.0.closed(number, now)
        }
        fn watch(&mut self, s: u32) -> u64 {
            let now = self.at(s);
            self.0.watch(now)
        }
        fn answer(&mut self, number: &str, s: u32) -> bool {
            let now = self.at(s);
            let stood = self.0.answered(number, now).is_some();
            self.0.saved(number, stood, now);
            stood
        }
        fn leave(&mut self, number: &str, s: u32) {
            let now = self.at(s);
            self.0.leave(number, now)
        }
    }

    #[test]
    fn one_that_nobody_shows_is_taken_back() {
        let mut t = T::new();
        let a = t.join("a.b.C", 100);
        assert_eq!((t.end(&a, 109), t.current(109)), (None, Some(a.clone())));
        assert_eq!((t.end(&a, 110), t.current(110)), (Some(End::TakenBack), None));
        assert!(!t.shown(&a, 110) && !t.answer(&a, 110) && !t.closed(&a, 110));
        t.leave(&a, 110);
        // The next press asks anew, with a number of its own.
        let b = t.join("a.b.C", 111);
        assert_ne!(a, b);
        assert_eq!(t.end(&b, 120), None);
        // One that nobody knows has ended.
        assert_eq!(t.end(&a, 111), Some(End::TakenBack));
    }

    #[test]
    fn one_on_the_screen_stays() {
        let mut t = T::new();
        let a = t.join("a.b.C", 0);
        t.watch(5);
        assert!(!t.answer(&a, 14) && !t.closed(&a, 14), "nobody saw it yet");
        assert!(t.shown(&a, 14));
        assert_eq!(t.end(&a, 100_000), None);
        assert!(t.answer(&a, 100_000));
        assert_eq!((t.end(&a, 100_000), t.current(100_000)), (Some(End::Answered), None));
        assert!(!t.answer(&a, 100_000) && !t.closed(&a, 100_000));
    }

    #[test]
    fn a_dialog_that_ends_shows_nothing_any_more() {
        let mut t = T::new();
        let a = t.join("a.b.C", 0);
        let one = t.watch(0);
        t.shown(&a, 1);
        let two = t.watch(50);
        assert!(!t.0.is_watching(one) && t.0.is_watching(two));
        assert!(!t.answer(&a, 51), "the new one has not shown it");
        assert_eq!(t.end(&a, 59), None);
        assert!(t.shown(&a, 59));
        // The old one says that it goes: that is nothing new.
        let now = t.at(60);
        t.0.unwatch(one, now);
        assert_eq!(t.end(&a, 500), None);
        let now = t.at(500);
        t.0.unwatch(two, now);
        assert_eq!((t.end(&a, 509), t.end(&a, 510)), (None, Some(End::TakenBack)));
    }

    #[test]
    fn one_after_the_other() {
        let mut t = T::new();
        let (a, b, c) = (t.join("a.b.A", 0), t.join("a.b.B", 1), t.join("a.b.C", 2));
        assert!(t.shown(&a, 3) && !t.shown(&b, 3), "only the first is to be shown");
        assert_eq!(t.current(100), Some(a.clone()));
        assert!(t.closed(&a, 118));
        // Each has its ten seconds from when the screen is free.
        assert_eq!((t.end(&a, 118), t.current(127)), (Some(End::Closed), Some(b.clone())));
        assert_eq!((t.end(&b, 128), t.end(&c, 128)), (Some(End::TakenBack), Some(End::TakenBack)));
        // Behind one that stays, two minutes.
        let mut t = T::new();
        let (a, b) = (t.join("a.b.A", 0), t.join("a.b.B", 5));
        t.shown(&a, 3);
        assert_eq!((t.end(&b, 124), t.end(&b, 125), t.end(&a, 126)), (None, Some(End::TakenBack), None));
        // With no dialog at all nobody waits longer than that.
        let mut t = T::new();
        let all: Vec<String> = (0..5).map(|n| t.join(&format!("a.b.C{n}"), n)).collect();
        for (n, number) in (0..).zip(&all) {
            assert_eq!((t.end(number, 9 + n), t.end(number, 10 + n)), (None, Some(End::TakenBack)), "{n}");
        }
    }

    #[test]
    fn two_starts_of_one_app_share_a_question() {
        let mut t = T::new();
        let a = t.join("a.b.C", 0);
        assert_eq!(t.join("a.b.C", 5), a);
        // Another build of it is another question.
        let mut other = start("a.b.C");
        other.asked.commit = "other".into();
        let now = t.at(5);
        assert_ne!(t.0.join(&other, question("a.b.C"), now), a);
        t.shown(&a, 5);
        t.leave(&a, 6);
        assert_eq!(t.current(6), Some(a.clone()), "one of the two still waits");
        assert!(t.answer(&a, 7));
        assert_eq!(t.end(&a, 7), Some(End::Answered));
        // One that comes now is not a part of what has ended.
        assert_ne!(t.join("a.b.C", 7), a);
    }

    #[test]
    fn a_question_goes_with_who_waits_for_it() {
        let mut t = T::new();
        let (a, b) = (t.join("a.b.A", 0), t.join("a.b.B", 0));
        t.shown(&a, 1);
        t.leave(&a, 60);
        assert_eq!((t.current(69), t.shown(&a, 69)), (Some(b.clone()), false));
        // Not while its answer is being kept: that is said to the end.
        t.shown(&b, 69);
        let now = t.at(70);
        assert_eq!(t.0.answered(&b, now).unwrap().0.app, "a.b.B");
        assert!(t.0.answered(&b, now).is_none() && !t.closed(&b, 70) && !t.shown(&b, 70));
        t.leave(&b, 71);
        assert_eq!(t.current(200), Some(b.clone()));
        let now = t.at(200);
        t.0.saved(&b, true, now);
        assert_eq!(t.current(200), None);
        assert!(t.0.line.is_empty());
    }

    #[test]
    fn an_answer_that_is_not_kept_can_be_given_again() {
        let mut t = T::new();
        let a = t.join("a.b.A", 0);
        t.shown(&a, 1);
        let now = t.at(300);
        assert!(t.0.answered(&a, now).is_some());
        t.0.saved(&a, false, now);
        assert_eq!((t.end(&a, 400), t.current(400)), (None, Some(a.clone())));
        assert!(t.answer(&a, 400));
    }
}
