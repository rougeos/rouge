//! What becomes of each notice, as of a moment that is given: no clock, no input or output.
//!
//! A notice passes three gates, in this order:
//!
//! 1. **Its app's count**, 20 a minute. It comes before the question, so that a flood asks little.
//! 2. **The person's yes**, asked for at each notice.
//! 3. **The count of all apps**, 60 a minute. It comes after the question, so that an app that is not
//!    allowed uses up nobody's share.
//!
//! Past a count, the newest notice of the app waits for the minute's end and begins again at the first
//! gate. Those between are lost. What is past all three is held until the desktop says that it has it.
use std::cmp::Reverse;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::Serialize;

const MINUTE: Duration = Duration::from_secs(60);
const OF_ONE_APP: u32 = 20;
const OF_ALL_APPS: u32 = 60;
/// More than notices: one that is not taken back stays on the screen.
const TAKEN_BACK: u32 = 60;
/// Apps that are counted at once. Only a program outside a sandbox can make up ids.
const APPS: usize = 256;
/// What is held at once with the person's yes, and as much again of all the rest: what waits, and what is
/// taken back. So nothing without a yes costs one that has it its place.
const HELD: usize = 100;
/// Over both.
const HELD_OF_ONE_APP: usize = 50;
/// From when it came.
const HELD_FOR: Duration = Duration::from_secs(10 * 60);
/// How long a notice may wait for the person's yes, while another app's is asked for.
const UNTIL_ANSWERED: Duration = Duration::from_secs(5);
/// How much the desktop is given at once.
const GIVEN: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notice {
    pub title: String,
    pub body: String,
    /// When it came, in milliseconds since 1970.
    pub posted: u64,
    /// The app asks that it is kept nowhere.
    pub is_transient: bool,
    /// The app asks for no banner.
    pub is_quiet: bool,
}

/// What is known of the person's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    /// It cannot be told.
    Unknown,
}

/// What the desktop said it has is not what it was given.
#[derive(Debug, PartialEq, Eq)]
pub struct NeverGiven;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Past a count: it waits for the minute's end.
    Late,
    /// For the question about its app.
    Waits,
    /// The question is on its way.
    Asked,
    /// Past the gates, with its number for the desktop.
    Passed(u64),
}

#[derive(Debug)]
struct Held {
    app: String,
    /// The app's own word for it.
    id: String,
    /// None: the app takes it back.
    notice: Option<Notice>,
    stage: Stage,
    came: Instant,
    /// When its wait for the person's yes began.
    since: Instant,
}

/// What the desktop is given at once.
#[derive(Debug, Serialize)]
pub struct Given<'a> {
    pub run: &'a str,
    pub entries: Vec<Entry<'a>>,
}

#[derive(Debug, Serialize)]
pub struct Entry<'a> {
    pub number: u64,
    pub app: &'a str,
    pub id: &'a str,
    /// None: the app took it back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<&'a Notice>,
}

/// How many came within a minute, which begins with the first.
#[derive(Debug, Clone, Copy, Default)]
struct Count(Option<(Instant, u32)>);

impl Count {
    fn so_far(&self, now: Instant) -> u32 {
        self.0.filter(|(since, _)| after(*since, MINUTE) > now).map_or(0, |(_, count)| count)
    }

    /// Whether there is room for one more, which is counted then.
    fn take(&mut self, limit: u32, now: Instant) -> bool {
        let count = self.so_far(now);
        if count >= limit {
            return false;
        }
        let since = self.0.filter(|_| count > 0).map_or(now, |(since, _)| since);
        self.0 = Some((since, count.saturating_add(1)));
        true
    }

    /// When there is room again: now, or with the minute's end.
    fn has_room(&self, limit: u32, now: Instant) -> Instant {
        match self.0 {
            Some((since, _)) if self.so_far(now) >= limit => after(since, MINUTE),
            _ => now,
        }
    }
}

#[derive(Debug, Default)]
struct App {
    notices: Count,
    taken_back: Count,
    /// Let go for a limit, and since when. It is said once a minute.
    lost: u32,
    lost_since: Option<Instant>,
}

impl App {
    fn is_quiet(&self, now: Instant) -> bool {
        self.lost == 0 && self.notices.so_far(now) == 0 && self.taken_back.so_far(now) == 0
    }

    fn says_at(&self) -> Option<Instant> {
        self.lost_since.map(|since| after(since, MINUTE))
    }
}

#[derive(Debug)]
pub struct Notices {
    /// This run of the program: a number means nothing in another one.
    run: String,
    /// In the order they came.
    held: Vec<Held>,
    apps: HashMap<String, App>,
    all: Count,
    /// The app whose answer is on its way.
    asked: Option<String>,
    last: u64,
    /// The highest number that the desktop was given.
    given: u64,
    /// For the journal: an app's id and a count, and never a word of a notice.
    pub lines: Vec<String>,
}

impl Notices {
    pub fn new(run: String) -> Self {
        Self { run, held: Vec::new(), apps: HashMap::new(), all: Count::default(), asked: None, last: 0, given: 0, lines: Vec::new() }
    }

    // ---- What an app does.

    pub fn add(&mut self, app: &str, id: &str, notice: Notice, now: Instant) {
        let Some(counts) = self.counts(app, now) else { return };
        let stage = if counts.notices.take(OF_ONE_APP, now) { Stage::Waits } else { Stage::Late };
        // One that is late may still be lost, so it replaces nothing before it has passed.
        if stage == Stage::Waits {
            self.replace(app, id, |_| true);
        }
        self.hold(Held { app: app.into(), id: id.into(), notice: Some(notice), stage, came: now, since: now }, now);
    }

    /// What is still here goes, always. The count limits only the word to the desktop, which is told
    /// whether or not something was here: only it knows whether it has the notice.
    pub fn take_back(&mut self, app: &str, id: &str, now: Instant) {
        self.replace(app, id, |_| true);
        let Some(counts) = self.counts(app, now) else { return };
        if !counts.taken_back.take(TAKEN_BACK, now) {
            return self.lose(app, now);
        }
        // One word is enough. (Past the count an earlier one stays, for the desktop has not had it.)
        self.held.retain(|held| !held.is(app, id));
        let stage = Stage::Passed(self.number());
        self.hold(Held { app: app.into(), id: id.into(), notice: None, stage, came: now, since: now }, now);
    }

    // ---- The person's yes.

    /// The app whose answer is to be asked for now. One question at a time, for all that waits of an
    /// app. What comes later is asked for anew.
    pub fn question(&mut self) -> Option<String> {
        if self.asked.is_some() {
            return None;
        }
        let app = self.held.iter().find(|held| held.stage == Stage::Waits)?.app.clone();
        for held in self.held.iter_mut().filter(|held| held.app == app && held.stage == Stage::Waits) {
            held.stage = Stage::Asked;
        }
        self.asked = Some(app.clone());
        Some(app)
    }

    pub fn answered(&mut self, answer: Answer, now: Instant) {
        let Some(app) = self.asked.take() else { return };
        match answer {
            Answer::Yes => {
                while let Some(at) = self.held.iter().position(|held| held.stage == Stage::Asked) {
                    let stage = if self.all.take(OF_ALL_APPS, now) { Stage::Passed(self.number()) } else { Stage::Late };
                    let Some(held) = self.held.get_mut(at) else { return };
                    held.stage = stage;
                    if let Stage::Passed(number) = stage {
                        let id = held.id.clone();
                        self.replace(&app, &id, |stage| matches!(stage, Stage::Passed(its) if its < number));
                    }
                    self.keep_newest_late(&app, now);
                    self.make_room(&app, now);
                }
            }
            // Nothing of the app is shown any more. What came after the question is asked for anew.
            Answer::No => self.held.retain(|held| held.app != app || held.notice.is_none() || held.stage == Stage::Waits),
            // Whoever waited for as long meanwhile does not wait for the next one too.
            Answer::Unknown => self.held.retain(|held| match held.stage {
                Stage::Asked => false,
                Stage::Waits => after(held.since, UNTIL_ANSWERED) > now,
                _ => true,
            }),
        }
    }

    // ---- The desktop.

    /// The desktop has everything up to `number` of that `run`.
    pub fn stored(&mut self, run: &str, number: u64) -> Result<(), NeverGiven> {
        if run != self.run {
            return Ok(());
        }
        if number > self.given {
            return Err(NeverGiven);
        }
        self.held.retain(|held| !matches!(held.stage, Stage::Passed(its) if its <= number));
        Ok(())
    }

    /// The next few things for the desktop, the oldest first. They are held until it has stored them.
    pub fn give(&mut self) -> Given<'_> {
        let mut entries: Vec<Entry> = self
            .held
            .iter()
            .filter_map(|Held { app, id, notice, stage, .. }| match stage {
                Stage::Passed(number) => Some(Entry { number: *number, app, id, notice: notice.as_ref() }),
                _ => None,
            })
            .collect();
        entries.sort_unstable_by_key(|entry| entry.number);
        entries.truncate(GIVEN);
        self.given = entries.last().map_or(self.given, |last| self.given.max(last.number));
        Given { run: &self.run, entries }
    }

    // ---- Time.

    /// When `go_on` has something to do, if nothing else happens.
    pub fn next(&self, now: Instant) -> Option<Instant> {
        let ages = self.held.iter().map(|held| after(held.came, HELD_FOR));
        let late = self.held.iter().filter(|held| held.stage == Stage::Late).map(|held| {
            let of_app = self.apps.get(&held.app).map_or(now, |app| app.notices.has_room(OF_ONE_APP, now));
            of_app.max(self.all.has_room(OF_ALL_APPS, now))
        });
        let lines = self.apps.values().filter_map(App::says_at);
        ages.chain(late).chain(lines).min()
    }

    pub fn go_on(&mut self, now: Instant) {
        self.held.retain(|held| after(held.came, HELD_FOR) > now);
        if self.all.has_room(OF_ALL_APPS, now) <= now {
            for held in self.held.iter_mut().filter(|held| held.stage == Stage::Late) {
                // (An app that is counted no more has all its room.)
                if self.apps.get_mut(&held.app).is_none_or(|app| app.notices.take(OF_ONE_APP, now)) {
                    (held.stage, held.since) = (Stage::Waits, now);
                }
            }
        }
        for (id, app) in &mut self.apps {
            if app.says_at().is_some_and(|at| at <= now) {
                self.lines.push(format!("{id}: {} let go in a minute, past what is taken of an app", app.lost));
                (app.lost, app.lost_since) = (0, None);
            }
        }
    }

    // ---- The counts.

    /// None: as many apps are counted as may be, and nothing is taken of one more.
    fn counts(&mut self, app: &str, now: Instant) -> Option<&mut App> {
        if !self.apps.contains_key(app) && self.apps.len() >= APPS {
            self.apps.retain(|_, app| !app.is_quiet(now));
            if self.apps.len() >= APPS {
                return None;
            }
        }
        Some(self.apps.entry(app.into()).or_default())
    }

    /// The app's older notices with this id go, for a new one or for good.
    fn replace(&mut self, app: &str, id: &str, is_older: impl Fn(Stage) -> bool) {
        self.held.retain(|held| !(held.is(app, id) && held.notice.is_some() && is_older(held.stage)));
    }

    fn number(&mut self) -> u64 {
        self.last = self.last.saturating_add(1);
        self.last
    }

    fn hold(&mut self, new: Held, now: Instant) {
        let app = new.app.clone();
        self.held.push(new);
        self.keep_newest_late(&app, now);
        self.make_room(&app, now);
    }

    /// For what this app has just put in, or has its yes for.
    fn make_room(&mut self, app: &str, now: Instant) {
        while let Some(at) = self.gives_way(app) {
            let gone = self.held.remove(at);
            self.lose(&gone.app, now);
        }
    }

    /// Past its own share, the app's oldest. Else, of those with a yes or of the rest, whichever are too
    /// many, the oldest of the app that has the most there.
    fn gives_way(&self, app: &str) -> Option<usize> {
        if self.held.iter().filter(|held| held.app == app).count() > HELD_OF_ONE_APP {
            return self.held.iter().position(|held| held.app == app);
        }
        [true, false].into_iter().find_map(|has_yes| {
            let mut apps: HashMap<&str, (usize, Reverse<usize>)> = HashMap::new();
            for (at, held) in self.held.iter().enumerate().filter(|(_, held)| held.has_yes() == has_yes) {
                let (count, _) = apps.entry(&held.app).or_insert((0, Reverse(at)));
                *count = count.saturating_add(1);
            }
            let all = apps.values().fold(0_usize, |all, (count, _)| all.saturating_add(*count));
            // (Among equals, the one whose oldest is the oldest.)
            apps.into_values().max().filter(|_| all > HELD).map(|(_, Reverse(oldest))| oldest)
        })
    }

    /// Of what is past a count, only an app's newest waits.
    fn keep_newest_late(&mut self, app: &str, now: Instant) {
        let is_late = |held: &Held| held.app == app && held.stage == Stage::Late;
        while self.held.iter().filter(|held| is_late(held)).count() > 1 {
            self.held.remove(self.held.iter().position(is_late).unwrap_or_default());
            self.lose(app, now);
        }
    }

    fn lose(&mut self, app: &str, now: Instant) {
        if let Some(app) = self.counts(app, now) {
            app.lost = app.lost.saturating_add(1);
            app.lost_since.get_or_insert(now);
        }
    }
}

impl Held {
    /// What is taken back was never asked for.
    fn has_yes(&self) -> bool {
        self.notice.is_some() && matches!(self.stage, Stage::Passed(_))
    }

    fn is(&self, app: &str, id: &str) -> bool {
        self.app == app && self.id == id
    }
}

/// Later than any time that is waited for here, it is that time itself.
fn after(start: Instant, time: Duration) -> Instant {
    start.checked_add(time).unwrap_or(start)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAT: &str = "org.example.Chat";

    /// The rules with a clock that is moved by hand, and a desktop that writes down what it is given.
    struct Trial {
        notices: Notices,
        now: Instant,
        /// The titles shown, `-id` for one taken back.
        shown: Vec<String>,
    }

    impl Trial {
        fn new() -> Self {
            Self { notices: Notices::new("run".into()), now: Instant::now(), shown: Vec::new() }
        }

        fn add(&mut self, app: &str, id: &str, title: &str) {
            let notice = Notice { title: title.into(), body: String::new(), posted: 0, is_transient: false, is_quiet: false };
            self.notices.add(app, id, notice, self.now);
        }

        fn later(&mut self, seconds: u64) {
            self.now += Duration::from_secs(seconds);
            self.notices.go_on(self.now);
        }

        /// Every question gets this answer.
        fn answer(&mut self, answer: Answer) -> usize {
            let mut questions = 0;
            while self.notices.question().is_some() {
                self.notices.answered(answer, self.now);
                questions += 1;
            }
            questions
        }

        /// The desktop takes all there is.
        fn show(&mut self) -> Vec<String> {
            let mut shown = Vec::new();
            loop {
                let entries = self.notices.give().entries;
                let Some(last) = entries.last().map(|entry| entry.number) else { break };
                shown.extend(entries.iter().map(|entry| entry.notice.map_or(format!("-{}", entry.id), |notice| notice.title.clone())));
                self.notices.stored("run", last).expect("it was given");
            }
            self.shown.extend(shown.iter().cloned());
            shown
        }

        fn flood(&mut self, app: &str, count: usize) {
            (0..count).for_each(|n| self.add(app, &format!("{app}{n}"), &format!("{app}{n}")));
        }
    }

    #[test]
    fn a_notice_is_shown_with_a_yes_alone() {
        for (answer, expected) in [(Answer::Yes, vec!["Hello"]), (Answer::No, vec![]), (Answer::Unknown, vec![])] {
            let mut trial = Trial::new();
            trial.add(CHAT, "a", "Hello");
            assert!(trial.show().is_empty(), "before the answer");
            assert_eq!(trial.answer(answer), 1);
            assert_eq!(trial.show(), expected, "{answer:?}");
            trial.later(3600);
            assert_eq!((trial.answer(Answer::Yes), trial.show().len()), (0, 0), "and nothing of it is left");
        }
    }

    #[test]
    fn each_notice_is_asked_for() {
        let mut trial = Trial::new();
        trial.add(CHAT, "a", "first");
        trial.answer(Answer::Yes);
        trial.add(CHAT, "b", "second");
        assert_eq!(trial.notices.question().as_deref(), Some(CHAT));
        // It comes while the answer is on its way, which may be from before the person's change.
        trial.add(CHAT, "c", "third");
        assert_eq!(trial.notices.question(), None, "one question at a time");
        trial.notices.answered(Answer::Yes, trial.now);
        assert_eq!(trial.show(), ["first", "second"]);
        assert_eq!(trial.answer(Answer::No), 1);
        assert!(trial.show().is_empty());
    }

    #[test]
    fn a_no_takes_what_the_desktop_has_not_fetched() {
        let mut trial = Trial::new();
        trial.add(CHAT, "a", "allowed");
        trial.add("org.example.Mail", "a", "mail");
        trial.answer(Answer::Yes);
        trial.add(CHAT, "b", "not any more");
        trial.answer(Answer::No);
        assert_eq!(trial.show(), ["mail"]);
        // When it cannot be told, what had its yes stays.
        trial.add(CHAT, "a", "allowed");
        trial.answer(Answer::Yes);
        trial.add(CHAT, "b", "nobody knows");
        trial.answer(Answer::Unknown);
        assert_eq!(trial.show(), ["allowed"]);
    }

    #[test]
    fn one_question_without_an_answer_does_not_make_the_others_wait() {
        let mut trial = Trial::new();
        trial.add(CHAT, "a", "a");
        assert!(trial.notices.question().is_some());
        trial.add("org.example.Mail", "a", "too late");
        trial.later(3);
        trial.add("org.example.News", "a", "in time");
        trial.later(2);
        trial.notices.answered(Answer::Unknown, trial.now);
        assert_eq!(trial.notices.question().as_deref(), Some("org.example.News"));
        trial.notices.answered(Answer::Yes, trial.now);
        assert_eq!((trial.answer(Answer::Yes), trial.show()), (0, vec!["in time".into()]));
    }

    #[test]
    fn of_a_flood_twenty_are_shown_and_then_the_newest() {
        let mut trial = Trial::new();
        trial.flood(CHAT, 1000);
        assert_eq!(trial.answer(Answer::Yes), 1, "one question for all of them");
        let shown = trial.show();
        assert_eq!((shown.len(), shown.first().cloned(), shown.last().cloned()), (20, Some(format!("{CHAT}0")), Some(format!("{CHAT}19"))));
        trial.later(59);
        assert_eq!((trial.answer(Answer::Yes), trial.show().len()), (0, 0));
        assert_eq!(trial.notices.next(trial.now), Some(trial.now + Duration::from_secs(1)));
        trial.later(1);
        assert_eq!(trial.answer(Answer::Yes), 1, "it is asked for anew");
        assert_eq!(trial.show(), [format!("{CHAT}999")]);
        // It counts in the new minute.
        trial.flood(CHAT, 20);
        trial.answer(Answer::Yes);
        assert_eq!(trial.show().len(), 19);
        assert_eq!(trial.notices.lines, [format!("{CHAT}: 979 let go in a minute, past what is taken of an app")]);
    }

    #[test]
    fn a_notice_replaced_a_thousand_times_is_one() {
        let mut trial = Trial::new();
        for n in 0..1000 {
            trial.add(CHAT, "same", &format!("{n}"));
        }
        assert_eq!(trial.notices.held.len(), 2, "the last that may be shown, and the newest");
        trial.answer(Answer::Yes);
        assert_eq!(trial.notices.held.len(), 2);
        trial.later(60);
        trial.answer(Answer::Yes);
        assert_eq!(trial.show(), ["999"], "of the two that the desktop finds, one");
    }

    #[test]
    fn one_that_is_lost_takes_no_other_with_it() {
        let mut trial = Trial::new();
        trial.flood(CHAT, 20);
        trial.flood(CHAT, 20);
        trial.answer(Answer::Yes);
        assert_eq!(trial.show().len(), 20);
    }

    #[test]
    fn all_apps_together_have_sixty() {
        let mut trial = Trial::new();
        // Those that are not allowed use up nothing.
        for app in 0..20 {
            trial.flood(&format!("org.example.No{app}"), 20);
            trial.answer(Answer::No);
        }
        for app in 0..5 {
            trial.flood(&format!("org.example.App{app}"), 20);
            trial.answer(Answer::Yes);
            trial.show();
        }
        assert_eq!(trial.shown.len(), 60);
        trial.later(60);
        assert_eq!(trial.answer(Answer::Yes), 2);
        assert_eq!(trial.show(), ["org.example.App319", "org.example.App419"]);
    }

    #[test]
    fn of_an_app_that_is_past_both_counts_the_newest_waits() {
        let mut trial = Trial::new();
        for app in ["org.example.A", "org.example.B", "org.example.C"] {
            trial.flood(app, 20);
            trial.answer(Answer::Yes);
        }
        // One past its own count as well, before the answer about those that are past the other.
        trial.flood(CHAT, 21);
        trial.answer(Answer::Yes);
        assert_eq!(trial.show().len(), 60);
        trial.later(60);
        trial.answer(Answer::Yes);
        assert_eq!(trial.show(), [format!("{CHAT}20")]);
    }

    #[test]
    fn more_apps_than_have_room_wait_for_another_minute() {
        let mut trial = Trial::new();
        (0..100).for_each(|n| trial.add(&format!("org.example.App{n}"), "a", &format!("{n}")));
        assert_eq!((trial.answer(Answer::Yes), trial.show().len()), (100, 60));
        trial.later(1);
        assert_eq!(trial.notices.next(trial.now), Some(trial.now + Duration::from_secs(59)), "nothing turns meanwhile");
        trial.later(59);
        assert_eq!((trial.answer(Answer::Yes), trial.show().len()), (40, 40));
        assert_eq!(trial.shown.len(), 100);
    }

    #[test]
    fn a_desktop_that_is_away_finds_the_newest() {
        let mut trial = Trial::new();
        trial.add("org.example.Mail", "a", "mail");
        trial.answer(Answer::Yes);
        // Four minutes of an app that sends all it may: 80, and it has room for 50.
        for minute in 0..4 {
            (0..20).for_each(|n| trial.add(CHAT, &format!("{minute} {n}"), &format!("{minute} {n}")));
            trial.answer(Answer::Yes);
            trial.later(60);
        }
        let shown = trial.show();
        assert_eq!((shown.len(), shown[0].as_str(), shown[1].as_str(), shown[50].as_str()), (51, "mail", "1 10", "3 19"));
        // Three of them have the same room in the end.
        for app in ["org.example.A", "org.example.B", "org.example.C"] {
            for minute in 0..2 {
                (0..20).for_each(|n| trial.add(app, &format!("{minute} {n}"), app));
                trial.answer(Answer::Yes);
                trial.later(60);
            }
        }
        let shown = trial.show();
        let of = |app: &str| shown.iter().filter(|title| *title == app).count();
        assert_eq!((shown.len(), of("org.example.A"), of("org.example.B"), of("org.example.C")), (100, 33, 33, 34));
    }

    #[test]
    fn what_has_no_yes_costs_nothing_that_has_one_its_place() {
        let mut trial = Trial::new();
        for app in 0..5 {
            trial.flood(&format!("org.example.App{app}"), 20);
            trial.answer(Answer::Yes);
            trial.later(20);
        }
        // Before anybody can say no to them, and what is never asked for.
        (0..200).for_each(|n| trial.add(&format!("made.up{n}"), "a", "never"));
        for app in ["org.example.X", "org.example.Y", "org.example.Z"] {
            (0..60).for_each(|n| trial.notices.take_back(app, &format!("{n}"), trial.now));
        }
        assert_eq!(trial.notices.held.len(), 2 * HELD, "both are full");
        // With its yes, one more does.
        trial.add(CHAT, "a", "new");
        while let Some(app) = trial.notices.question() {
            trial.notices.answered(if app == CHAT { Answer::Yes } else { Answer::No }, trial.now);
        }
        let shown: Vec<_> = trial.show().into_iter().filter(|title| !title.starts_with('-')).collect();
        assert_eq!((shown.len(), shown[0].as_str(), shown[99].as_str()), (100, "org.example.App01", "new"));
    }

    #[test]
    fn whoever_holds_the_most_gives_way() {
        let mut trial = Trial::new();
        trial.add("org.example.Mail", "a", "mail");
        trial.answer(Answer::Yes);
        for _ in 0..3 {
            for app in [CHAT, "org.example.News"] {
                trial.flood(app, 20);
                (0..20).for_each(|n| trial.notices.take_back(app, &format!("{n}"), trial.now));
            }
            trial.answer(Answer::Yes);
            trial.later(60);
        }
        // Few enough of each: 41 notices and 40 taken back. What comes now is one app's.
        assert_eq!(trial.notices.held.len(), 81);
        trial.notices.take_back("org.example.Mail", "b", trial.now);
        for minute in 0..3 {
            (0..20).for_each(|n| trial.add("org.example.Many", &format!("{minute} {n}"), "many"));
            trial.answer(Answer::Yes);
            (0..20).for_each(|n| trial.add(&format!("org.example.One{minute} {n}"), "a", "one"));
            trial.answer(Answer::Yes);
            trial.later(60);
        }
        let shown = trial.show();
        let of = |what: &str| shown.iter().filter(|title| title.starts_with(what)).count();
        // The one app's notices, and those of sixty with one each, cost those that have many.
        assert_eq!((of("mail"), of("one"), of("-b")), (1, 60, 1));
        assert_eq!((of(CHAT), of("org.example.News"), of("many")), (13, 13, 13));
    }

    #[test]
    fn a_wait_makes_nothing_younger() {
        let mut trial = Trial::new();
        trial.flood(CHAT, 21);
        trial.answer(Answer::Yes);
        assert_eq!(trial.show().len(), 20);
        // It was past the count, and has its yes a minute later.
        trial.later(60);
        assert_eq!(trial.answer(Answer::Yes), 1);
        assert_eq!(trial.notices.next(trial.now), Some(trial.now + Duration::from_secs(540)));
        trial.later(539);
        assert_eq!(trial.notices.held.len(), 1);
        trial.later(1);
        assert_eq!(trial.notices.held.len(), 0);
    }

    #[test]
    fn who_waited_for_a_minutes_end_has_five_seconds_for_the_answer() {
        let mut trial = Trial::new();
        trial.flood(CHAT, 21);
        trial.answer(Answer::Yes);
        trial.show();
        trial.later(58);
        trial.add("org.example.Mail", "a", "mail");
        assert!(trial.notices.question().is_some());
        trial.later(2);
        trial.notices.answered(Answer::Unknown, trial.now);
        assert_eq!((trial.answer(Answer::Yes), trial.show()), (1, vec![format!("{CHAT}20")]));
    }

    #[test]
    fn nothing_is_held_longer_than_ten_minutes() {
        let mut trial = Trial::new();
        trial.add(CHAT, "a", "a");
        trial.answer(Answer::Yes);
        assert_eq!(trial.notices.next(trial.now), Some(trial.now + HELD_FOR));
        trial.later(599);
        assert_eq!(trial.notices.held.len(), 1);
        trial.later(1);
        assert_eq!((trial.notices.held.len(), trial.show().len()), (0, 0));
        assert_eq!(trial.notices.next(trial.now), None, "and nothing wakes the program any more");
    }

    #[test]
    fn what_is_taken_back_is_not_shown() {
        for stage in 0..4 {
            let mut trial = Trial::new();
            if stage == 3 {
                trial.flood(CHAT, 20);
                trial.answer(Answer::No);
            }
            trial.add(CHAT, "a", "a");
            match stage {
                1 => assert!(trial.notices.question().is_some()),
                2 => assert_eq!(trial.answer(Answer::Yes), 1),
                _ => {}
            }
            trial.notices.take_back(CHAT, "a", trial.now);
            trial.notices.answered(Answer::Yes, trial.now);
            trial.later(60);
            trial.answer(Answer::Yes);
            assert_eq!(trial.show(), ["-a"], "at gate {stage}");
        }
    }

    #[test]
    fn one_taken_back_and_sent_anew_is_shown() {
        let mut trial = Trial::new();
        trial.notices.take_back(CHAT, "a", trial.now);
        trial.add(CHAT, "a", "new");
        trial.notices.take_back("org.example.Mail", "a", trial.now);
        trial.answer(Answer::Yes);
        assert_eq!(trial.show(), ["-a", "-a", "new"]);
        // Also when the new one gets no yes: the old one goes all the same.
        trial.notices.take_back(CHAT, "a", trial.now);
        trial.add(CHAT, "a", "new");
        trial.answer(Answer::No);
        assert_eq!(trial.show(), ["-a"]);
    }

    #[test]
    fn taking_back_a_thousand_times_costs_no_other_app_its_place() {
        let mut trial = Trial::new();
        trial.add("org.example.Mail", "a", "mail");
        trial.answer(Answer::Yes);
        (0..1000).for_each(|_| trial.notices.take_back(CHAT, "same", trial.now));
        assert_eq!(trial.notices.held.len(), 2);
        trial.later(60);
        (0..1000).for_each(|n| trial.notices.take_back(CHAT, &format!("{n}"), trial.now));
        let shown = trial.show();
        assert_eq!((shown.len(), shown[0].as_str(), shown[50].as_str()), (51, "mail", "-59"), "sixty a minute, and room for fifty");
    }

    #[test]
    fn past_its_count_what_is_taken_back_is_not_shown_either() {
        for stage in 0..4 {
            let mut trial = Trial::new();
            (0..60).for_each(|_| trial.notices.take_back(CHAT, "a", trial.now));
            if stage == 3 {
                trial.flood(CHAT, 20);
                trial.answer(Answer::No);
            }
            trial.add(CHAT, "a", "a");
            match stage {
                1 => assert!(trial.notices.question().is_some()),
                2 => assert_eq!(trial.answer(Answer::Yes), 1),
                _ => {}
            }
            trial.notices.take_back(CHAT, "a", trial.now);
            trial.notices.answered(Answer::Yes, trial.now);
            trial.later(60);
            trial.answer(Answer::Yes);
            // The word from before is still there: the desktop may have an older one.
            assert_eq!(trial.show(), ["-a"], "at gate {stage}");
        }
    }

    /// The framework's reader is held to the same file (kit/packages/system/test/appNoticesService.test.mjs).
    #[test]
    fn what_is_given_is_as_the_desktop_reads_it() {
        let mut trial = Trial::new();
        let notice = Notice { title: "Mia".into(), body: "Lunch?\nAt noon".into(), posted: 1_767_000_000_000, is_transient: true, is_quiet: false };
        trial.notices.add(CHAT, "message-1", notice, trial.now);
        assert!(trial.notices.question().is_some());
        trial.notices.answered(Answer::Yes, trial.now);
        trial.notices.take_back("org.example.Mail", "inbox", trial.now);
        let file: serde_json::Value = serde_json::from_str(include_str!("../../../test/taken.json")).expect("JSON");
        assert_eq!(serde_json::json!({ "parameters": trial.notices.give() }), file);
    }

    #[test]
    fn what_the_desktop_has_not_stored_is_given_again() {
        let mut trial = Trial::new();
        (0..3).for_each(|n| trial.add(CHAT, &format!("{n}"), &format!("{n}")));
        trial.answer(Answer::Yes);
        let numbers = |trial: &mut Trial| trial.notices.give().entries.iter().map(|entry| entry.number).collect::<Vec<_>>();
        assert_eq!(trial.notices.stored("run", 1), Err(NeverGiven), "nothing was given yet");
        assert_eq!((numbers(&mut trial), numbers(&mut trial)), (vec![1, 2, 3], vec![1, 2, 3]));
        assert_eq!(trial.notices.stored("run", 2), Ok(()));
        assert_eq!(numbers(&mut trial), [3]);
        assert_eq!(trial.notices.stored("another run", 3), Ok(()));
        assert_eq!(numbers(&mut trial), [3], "the numbers of another run mean nothing");
        assert_eq!(trial.notices.stored("run", 4), Err(NeverGiven));
        assert_eq!(numbers(&mut trial), [3]);
        // Replaced after it was given: the new one has another number.
        trial.add(CHAT, "2", "new");
        trial.answer(Answer::Yes);
        assert_eq!(trial.notices.stored("run", 3), Ok(()));
        assert_eq!(trial.show(), ["new"]);
    }

    #[test]
    fn a_few_are_given_at_once() {
        let mut trial = Trial::new();
        for app in ["org.example.A", "org.example.B"] {
            trial.flood(app, 20);
            trial.answer(Answer::Yes);
        }
        assert_eq!(trial.notices.give().entries.len(), 20);
        assert_eq!(trial.show().len(), 40);
    }

    #[test]
    fn made_up_apps_take_no_room_for_ever() {
        let mut trial = Trial::new();
        for n in 0..10_000 {
            trial.add(&format!("made.up{n}"), "a", "a");
        }
        assert_eq!((trial.notices.apps.len(), trial.notices.held.len()), (APPS, HELD), "none of them has a yes");
        // The minute over and said, there is room for others again.
        trial.later(60);
        trial.add(CHAT, "a", "a");
        assert!(trial.notices.held.iter().any(|held| held.app == CHAT));
        assert!(trial.notices.apps.len() <= APPS);
    }

    #[test]
    fn time_never_stands_at_the_same_moment() {
        // Whatever is held, `go_on` at the moment that `next` names leaves another moment, or none.
        let mut trial = Trial::new();
        for round in 0..200_u64 {
            for app in 0..(round % 7) {
                trial.flood(&format!("org.example.App{app}"), usize::try_from(round % 23).expect("a count"));
            }
            trial.answer(if round % 3 == 0 { Answer::No } else { Answer::Yes });
            for _ in 0..3 {
                if let Some(next) = trial.notices.next(trial.now) {
                    trial.now = trial.now.max(next);
                    trial.notices.go_on(trial.now);
                    trial.answer(Answer::Yes);
                    assert!(trial.notices.next(trial.now).is_none_or(|next| next > trial.now), "round {round}");
                }
            }
        }
    }
}
