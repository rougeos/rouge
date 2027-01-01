//! The questions that wait, in their order: which one the person sees, and
//! how long a start waits for it. One for a word alone waits as long as the app
//! does. Nothing here reads a clock or a socket.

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
    /// The answer to another question about the same app is kept: there may be
    /// less to ask now, or nothing.
    Overtaken,
    Closed,
    /// It did not come on the screen.
    TakenBack,
    /// What was said could not be kept: one for a word alone comes again later.
    Failed,
}

/// What a question is put for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum For {
    Start(Start),
    /// An app that wants one thing now.
    Alone { app: String, word: String },
}

impl For {
    pub fn app(&self) -> &str {
        match self {
            For::Start(start) => &start.app,
            For::Alone { app, .. } => app,
        }
    }

    fn is_alone(&self) -> bool {
        matches!(self, For::Alone { .. })
    }

    /// One question is enough for both.
    fn is_like(&self, other: &For) -> bool {
        match (self, other) {
            (For::Start(a), For::Start(b)) => (&a.app, &a.words, &a.asked) == (&b.app, &b.words, &b.asked),
            _ => self == other,
        }
    }
}

struct Entry {
    what: For,
    question: Question,
    came: Instant,
    /// When it came to the front, where it is the one to show.
    turn: Option<Instant>,
    /// Since when the dialog that is there shows it.
    shown: Option<Instant>,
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
    /// When there was last another dialog, or none: the first in line has its
    /// time from here on, if it came before.
    anew: Instant,
    /// How many were answered.
    answered: u64,
    /// The number of the caller of Watch.
    watch: Option<u64>,
    watches: u64,
}

impl Questions {
    pub fn new(times: Times, first_half: String, now: Instant) -> Questions {
        Questions { times, first_half, made: 0, line: Vec::new(), anew: now, answered: 0, watch: None, watches: 0 }
    }

    /// Whether no start and no app waits for one: then none has a time.
    pub fn is_empty(&self) -> bool {
        self.line.is_empty()
    }

    /// How many questions were answered so far, for `join`.
    pub fn answered_so_far(&self) -> u64 {
        self.answered
    }

    /// A start waits, or an app: for the question that another one like it
    /// waits for already, or for this one. The answer is its number, to be
    /// given back with `leave`. None: a question was answered since the
    /// start read what is kept (`answered`), so that it has to read it again.
    pub fn join(&mut self, what: &For, question: Question, answered: u64, now: Instant) -> Option<String> {
        self.look(now);
        if self.answered != answered {
            return None;
        }
        if let Some(e) = self.line.iter_mut().find(|e| e.end.is_none() && e.what.is_like(what)) {
            e.waiting += 1;
            return Some(e.question.number.clone());
        }
        self.made += 1;
        let number = format!("{}-{}", self.first_half, self.made);
        let question = Question { number: number.clone(), ..question };
        self.line.push(Entry { what: what.clone(), question, came: now, turn: None, shown: None, is_saving: false, waiting: 1, end: None });
        self.look(now);
        Some(number)
    }

    /// A start waits no more, whatever for. A question that nobody waits for
    /// goes.
    pub fn leave(&mut self, number: &str, now: Instant) {
        self.look(now);
        if let Some(e) = self.line.iter_mut().find(|e| e.question.number == number) {
            e.waiting -= 1;
            self.clear(now);
        }
    }

    fn clear(&mut self, now: Instant) {
        self.line.retain(|e| e.waiting > 0 || e.is_saving);
        self.look(now);
    }

    /// Takes back what had its time, before anything else changes: what is over
    /// is not joined, and does not come to the front any more. With a dialog
    /// there, each has its own from when it came to the front. Without one
    /// nobody waits for a longer time than that. However often the dialog
    /// begins anew, one that it does not show ends in time.
    ///
    /// One for a word alone holds nobody up: it goes behind the others, and
    /// stands there with its number for as long as the app waits.
    fn look(&mut self, now: Instant) {
        let has_dialog = self.watch.is_some();
        while let Some(at) = self.line.iter().position(|e| e.end.is_none()) {
            let first = &mut self.line[at];
            let turn = *first.turn.get_or_insert(now);
            let since = if has_dialog { turn } else { first.came };
            let end = (since.max(self.anew) + self.times.to_be_shown).min(turn + self.times.in_line);
            if first.shown.is_some() || first.is_saving || now < end {
                break;
            }
            if first.what.is_alone() {
                (first.came, first.turn) = (now, None);
                self.line[at..].rotate_left(1);
            } else {
                first.end = Some(End::TakenBack);
            }
        }
        let in_line = self.times.in_line;
        for e in self.line.iter_mut().filter(|e| e.end.is_none()).skip(1) {
            if now >= e.came + in_line && !e.what.is_alone() {
                e.end = Some(End::TakenBack);
            }
        }
    }

    /// How a question ended, if it did.
    pub fn end(&mut self, number: &str, now: Instant) -> Option<End> {
        self.look(now);
        self.line.iter().find(|e| e.question.number == number).map_or(Some(End::TakenBack), |e| e.end)
    }

    /// The question to show now. Not one whose answer is on its way, to a
    /// dialog that has not shown it: it is told of it if that fails.
    pub fn current(&mut self, now: Instant) -> Option<&Question> {
        self.look(now);
        self.line.iter().find(|e| e.end.is_none()).filter(|e| !e.is_saving || e.shown.is_some()).map(|e| &e.question)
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
        self.look(now);
        if self.is_watching(watch) {
            self.watch = None;
            self.begin_anew(now);
        }
    }

    pub fn is_watching(&self, watch: u64) -> bool {
        self.watch == Some(watch)
    }

    fn begin_anew(&mut self, now: Instant) {
        self.anew = now;
        for e in &mut self.line {
            // One that was really on the screen is as good as new.
            if e.shown.take().is_some_and(|at| now >= at + self.times.to_be_shown) {
                e.turn = Some(now);
            }
        }
    }

    /// The question to show, if it is this one.
    fn standing(&mut self, number: &str, now: Instant) -> Option<&mut Entry> {
        self.look(now);
        self.line.iter_mut().find(|e| e.end.is_none()).filter(|e| e.question.number == number && !e.is_saving)
    }

    /// False: it does not stand any more, as in all that follow. Without a
    /// dialog nothing is on the screen.
    pub fn shown(&mut self, number: &str, now: Instant) -> bool {
        let has_dialog = self.watch.is_some();
        self.standing(number, now).filter(|_| has_dialog).map(|e| e.shown = e.shown.or(Some(now))).is_some()
    }

    /// Whether this one is for a word alone, and the word.
    pub fn alone(&self, number: &str) -> Option<String> {
        self.line.iter().find(|e| e.question.number == number).and_then(|e| match &e.what {
            For::Alone { word, .. } => Some(word.clone()),
            For::Start(_) => None,
        })
    }

    /// The person answered: what it is for, and the question. It stands
    /// still while the answer is kept, and `saved` says what came of it: its
    /// end, or none, and it is to be answered again.
    pub fn answered(&mut self, number: &str, now: Instant) -> Option<(For, Question)> {
        let e = self.standing(number, now).filter(|e| e.shown.is_some())?;
        e.is_saving = true;
        Some((e.what.clone(), e.question.clone()))
    }

    pub fn saved(&mut self, number: &str, end: Option<End>, now: Instant) {
        self.look(now);
        let Some(e) = self.line.iter_mut().find(|e| e.question.number == number && e.is_saving) else { return };
        e.is_saving = false;
        e.end = end;
        if end == Some(End::Answered) {
            let app = e.what.app().to_string();
            self.answered += 1;
            self.line.iter_mut().filter(|e| e.end.is_none() && e.what.app() == app).for_each(|e| e.end = Some(End::Overtaken));
        } else if end.is_none() && e.shown.is_none() {
            // Another dialog came meanwhile, and hears of it only now.
            e.turn = Some(now);
        }
        self.clear(now);
    }

    pub fn closed(&mut self, number: &str, now: Instant) -> bool {
        let Some(e) = self.standing(number, now).filter(|e| e.shown.is_some()) else { return false };
        e.end = Some(End::Closed);
        self.look(now);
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
            let answered = self.0.answered_so_far();
            self.0.join(&For::Start(start(app)), question(app), answered, now).unwrap()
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
        fn unwatch(&mut self, watch: u64, s: u32) {
            let now = self.at(s);
            self.0.unwatch(watch, now)
        }
        fn answer(&mut self, number: &str, s: u32) -> bool {
            let now = self.at(s);
            let stood = self.0.answered(number, now).is_some();
            self.0.saved(number, stood.then_some(End::Answered), now);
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
        t.unwatch(one, 60);
        assert_eq!(t.end(&a, 500), None);
        t.unwatch(two, 500);
        assert_eq!((t.end(&a, 509), t.end(&a, 510)), (None, Some(End::TakenBack)));
    }

    #[test]
    fn one_after_the_other() {
        let mut t = T::new();
        t.watch(0);
        let (a, b, c) = (t.join("a.b.A", 0), t.join("a.b.B", 1), t.join("a.b.C", 2));
        assert!(t.shown(&a, 3) && !t.shown(&b, 3), "only the first is to be shown");
        assert_eq!(t.current(90), Some(a.clone()));
        assert!(t.closed(&a, 90));
        // Each has its ten seconds from when it is its turn, whether the one
        // before was shown or not.
        assert_eq!((t.end(&a, 90), t.current(99)), (Some(End::Closed), Some(b.clone())));
        assert_eq!((t.end(&b, 100), t.current(100)), (Some(End::TakenBack), Some(c.clone())));
        assert_eq!((t.end(&c, 109), t.end(&c, 110)), (None, Some(End::TakenBack)));
        // The same where the start of the first goes, which nobody saw.
        let (a, b) = (t.join("a.b.A", 200), t.join("a.b.B", 200));
        t.leave(&a, 209);
        assert_eq!((t.end(&b, 218), t.end(&b, 219)), (None, Some(End::TakenBack)));
        // Behind one that stays, two minutes.
        let mut t = T::new();
        t.watch(0);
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
        t.watch(0);
        let a = t.join("a.b.C", 0);
        assert_eq!(t.join("a.b.C", 5), a);
        // Another build of it is another question.
        let mut other = start("a.b.C");
        other.asked.commit = "other".into();
        let now = t.at(5);
        let b = t.0.join(&For::Start(other.clone()), question("a.b.C"), 0, now).unwrap();
        assert_ne!(b, a);
        t.shown(&a, 5);
        t.leave(&a, 6);
        assert_eq!(t.current(6), Some(a.clone()), "one of the two still waits");
        assert!(t.answer(&a, 7));
        assert_eq!(t.end(&a, 7), Some(End::Answered));
        // One that comes now is not a part of what has ended.
        assert_ne!(t.join("a.b.C", 7), a);
        // The other build's looks again at what is left to ask, and so does a
        // start that read what is kept before the answer.
        assert_eq!(t.end(&b, 7), Some(End::Overtaken));
        let now = t.at(7);
        assert_eq!(t.0.join(&For::Start(other.clone()), question("a.b.C"), 0, now), None);
        assert_eq!(t.0.answered_so_far(), 1);
    }

    #[test]
    fn a_dialog_that_begins_anew_again_and_again() {
        let mut t = T::new();
        let a = t.join("a.b.C", 0);
        // It never shows it: not for longer than one waits in line.
        (0..24).for_each(|n| assert!(t.watch(n * 5) > 0));
        assert_eq!((t.end(&a, 119), t.end(&a, 120)), (None, Some(End::TakenBack)));
        // Nor where it says so and ends at once.
        let a = t.join("a.b.C", 200);
        for n in 0..24 {
            t.watch(200 + n * 5);
            assert!(t.shown(&a, 200 + n * 5));
        }
        t.watch(319);
        assert_eq!((t.end(&a, 319), t.end(&a, 320)), (None, Some(End::TakenBack)));
        // One that was on the screen has its time again.
        let a = t.join("a.b.C", 400);
        t.watch(400);
        t.shown(&a, 401);
        let two = t.watch(900);
        assert_eq!(t.end(&a, 909), None);
        t.unwatch(two, 909);
        assert_eq!((t.end(&a, 918), t.end(&a, 919)), (None, Some(End::TakenBack)));
    }

    #[test]
    fn a_question_goes_with_who_waits_for_it() {
        let mut t = T::new();
        t.watch(0);
        let (a, b) = (t.join("a.b.A", 0), t.join("a.b.B", 0));
        t.shown(&a, 1);
        t.leave(&a, 60);
        assert_eq!((t.current(69), t.shown(&a, 69)), (Some(b.clone()), false));
        // Not while its answer is being kept: that is said to the end.
        t.shown(&b, 69);
        let now = t.at(70);
        assert_eq!(t.0.answered(&b, now).unwrap().0.app(), "a.b.B");
        assert!(t.0.answered(&b, now).is_none() && !t.closed(&b, 70) && !t.shown(&b, 70));
        t.leave(&b, 71);
        assert_eq!(t.current(200), Some(b.clone()));
        let now = t.at(200);
        t.0.saved(&b, Some(End::Answered), now);
        assert_eq!(t.current(200), None);
        assert!(t.0.line.is_empty());
    }

    #[test]
    fn an_answer_that_is_not_kept_can_be_given_again() {
        let mut t = T::new();
        t.watch(0);
        let a = t.join("a.b.A", 0);
        t.shown(&a, 1);
        let now = t.at(300);
        assert!(t.0.answered(&a, now).is_some());
        t.0.saved(&a, None, now);
        assert_eq!((t.end(&a, 400), t.current(400)), (None, Some(a.clone())));
        // Another dialog comes while it is being kept: there is nothing for it
        // to show, unless that fails.
        let now = t.at(401);
        assert!(t.0.answered(&a, now).is_some());
        assert_eq!(t.current(402), Some(a.clone()));
        t.watch(402);
        assert_eq!((t.current(420), t.end(&a, 420)), (None, None));
        let now = t.at(420);
        t.0.saved(&a, None, now);
        assert_eq!((t.current(429), t.end(&a, 429)), (Some(a.clone()), None));
        assert!(!t.answer(&a, 429) && t.shown(&a, 429) && t.answer(&a, 500));
        // The other dialog has ten seconds for it, however long it stands.
        let a = t.join("a.b.A", 600);
        for s in (609..=708).step_by(9) {
            assert!(t.shown(&a, s - 1));
            t.watch(s);
        }
        assert!(t.shown(&a, 716));
        let now = t.at(716);
        assert!(t.0.answered(&a, now).is_some());
        t.watch(717);
        let now = t.at(719);
        t.0.saved(&a, None, now);
        assert_eq!((t.current(728), t.end(&a, 728), t.end(&a, 729)), (Some(a.clone()), None, Some(End::TakenBack)));
    }

    #[test]
    fn without_a_dialog_nothing_is_shown() {
        let mut t = T::new();
        let a = t.join("a.b.C", 0);
        assert!(!t.shown(&a, 1));
        assert_eq!((t.end(&a, 9), t.end(&a, 10)), (None, Some(End::TakenBack)));
        let one = t.watch(20);
        let a = t.join("a.b.C", 20);
        t.unwatch(one, 21);
        assert!(!t.shown(&a, 22) && !t.answer(&a, 22) && !t.closed(&a, 22));
        assert_eq!((t.end(&a, 30), t.end(&a, 31)), (None, Some(End::TakenBack)));
    }

    /// Nobody looked at the time meanwhile.
    #[test]
    fn what_is_over_does_not_come_back() {
        let mut t = T::new();
        let a = t.join("a.b.C", 0);
        assert_ne!(t.join("a.b.C", 10), a);
        assert_eq!(t.end(&a, 10), Some(End::TakenBack));
        // The dialog goes.
        let mut t = T::new();
        let one = t.watch(0);
        let a = t.join("a.b.C", 0);
        t.unwatch(one, 10);
        assert_eq!(t.end(&a, 10), Some(End::TakenBack));
        // The one before it is answered, is closed, or has nobody any more.
        for how in 0..3 {
            let mut t = T::new();
            t.watch(0);
            let (a, b) = (t.join("a.b.A", 0), t.join("a.b.B", 0));
            t.shown(&a, 1);
            match how {
                0 => assert!(t.answer(&a, 120)),
                1 => assert!(t.closed(&a, 120)),
                _ => t.leave(&a, 120),
            }
            assert_eq!(t.end(&b, 120), Some(End::TakenBack), "{how}");
        }
        // Its answer took that long.
        let mut t = T::new();
        t.watch(0);
        let (a, b) = (t.join("a.b.A", 0), t.join("a.b.B", 0));
        t.shown(&a, 1);
        let now = t.at(119);
        assert!(t.0.answered(&a, now).is_some());
        let now = t.at(120);
        t.0.saved(&a, Some(End::Answered), now);
        assert_eq!((t.end(&a, 120), t.end(&b, 120)), (Some(End::Answered), Some(End::TakenBack)));
    }

    /// One for a word alone is never taken back, and holds nobody up.
    #[test]
    fn one_for_a_word_alone_stands() {
        let alone = |t: &mut T, app: &str, s: u32| {
            let now = t.at(s);
            let answered = t.0.answered_so_far();
            t.0.join(&For::Alone { app: app.into(), word: "microphone".into() }, question(app), answered, now).unwrap()
        };
        let mut t = T::new();
        let a = alone(&mut t, "a.b.A", 0);
        assert_eq!((alone(&mut t, "a.b.A", 1), t.0.alone(&a), t.0.alone("1f-9")), (a.clone(), Some("microphone".into()), None));
        t.leave(&a, 1);
        // Without a dialog, and with one that does not show it.
        assert_eq!((t.end(&a, 500), t.current(500)), (None, Some(a.clone())));
        t.watch(500);
        assert_eq!((t.end(&a, 1000), t.current(1000)), (None, Some(a.clone())));
        // A start comes to the front when its time is over, and it goes on after.
        let b = t.join("a.b.B", 1001);
        assert_eq!((t.0.alone(&b), t.current(1009), t.current(1010)), (None, Some(a.clone()), Some(b.clone())));
        assert_eq!((t.current(1019), t.current(1020), t.end(&b, 1020)), (Some(b.clone()), Some(a.clone()), Some(End::TakenBack)));
        t.leave(&b, 1020);
        // On the screen it stays. An answer that cannot be kept ends it.
        assert!(t.shown(&a, 1021));
        let now = t.at(5000);
        assert!(t.0.answered(&a, now).is_some());
        t.0.saved(&a, Some(End::Failed), now);
        assert_eq!((t.end(&a, 5000), t.current(5000), t.0.answered_so_far()), (Some(End::Failed), None, 0));
        // It goes with the last that wants it.
        t.leave(&a, 5001);
        let a = alone(&mut t, "a.b.A", 5030);
        assert_eq!(t.current(5030), Some(a.clone()));
        t.leave(&a, 5031);
        assert_eq!(t.current(5031), None);
    }
}
