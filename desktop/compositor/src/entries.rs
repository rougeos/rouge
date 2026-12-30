//! Which windows come back after the session's end (T426, D242;
//! kit/docs/proposals/restoring-apps.md, "The states" and "Coming back").
//! Only the rules are here, with the time given to them: the file is
//! record.rs's, and who starts an app is the desktop's program (feed.rs).
//!
//! - **An entry** is a window that is open, or is to come back. Those of the
//!   open ones are not here: they are read from the windows as the record is
//!   written. Here are the others: waiting for their app's turn, being started,
//!   or set aside.
//! - **An app that names its windows** (sessions.rs) has an entry for each that
//!   has a name. One that names none has a single one, for the window in front
//!   of its others: nobody can tell them apart as they come back.
//! - **An app's turn:** first the one that had the keyboard, alone, then the
//!   others from the front to the back, `AT_ONCE` at a time. The next one's comes
//!   as a window of the one before shows, as that one is over, or `HOLDS` after
//!   its start: an app that hangs holds up nobody for longer. The start is what
//!   the desktop's program says it is, so while there is no such program nothing
//!   is lost.
//! - **An app that comes before its turn,** by a window or by its question, has it then.
//!   Nobody waits for it, and it is not started again.
//! - **What ends an entry:** its window shows; its app has said which windows it
//!   brought and this is none of them; its app could not be started, or ended; or
//!   `OPENS` went by since its start. It is gone then, and is not started again
//!   at the next sign-in.
//! - **Set aside** is what is offered to the person instead: after a restore that went
//!   wrong (guard.rs), with Shift held, and when nobody has started the app within
//!   `TURN`. It is offered for `OFFERED`, by the date at the start and our own time
//!   from then on (restore.rs): a clock that is set right meanwhile makes nothing old,
//!   nor does one that was ahead keep anything for longer. A window that
//!   shows after all is taken out of it. Once the person takes the offer its apps are
//!   started, and it is written as set aside still, until its window is here or the
//!   session ends on purpose: a fault on the way is then one more offer, whatever
//!   became of the guard.
//! - **How many:** as many as there are places (places.rs), of each app and in
//!   all, from the front. None goes for another. What waits has its room before what is
//!   open: the person sees what is open, and would lose the other unseen.
//! - **What went a moment ago** (`Went`) is here too, for an end that nobody told:
//!   within `GOES`, and no more of it than of the entries.

use std::{collections::HashSet, time::Duration};

use serde::{Deserialize, Serialize};

use crate::places::{ALL, AN_APP, Owner, Place, is_kept};

/// The apps being started at once, after the first.
const AT_ONCE: usize = 2;
/// How long an app holds up the next one.
const HOLDS: Duration = Duration::from_secs(3);
/// How long an app has to show its windows.
const OPENS: Duration = Duration::from_secs(60);
/// How long an app waits to be started.
const TURN: Duration = Duration::from_secs(120);
/// How long before an end that nobody told an app may have gone by that end.
const GOES: Duration = Duration::from_secs(5);
/// How long what was set aside is offered, in seconds.
const OFFERED: u64 = 7 * 24 * 3600;

/// What an app calls a window: its session, and the name in it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Name {
    pub session: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// By its id: what is in no app's unit is not started again.
    pub app: String,
    /// None: its app names no window.
    pub name: Option<Name>,
    pub place: Place,
    /// Which desktop of its row it was on, the first one being 0 (T629). Nothing reads it yet. It is
    /// written only of a window on another than the first, so that for who has one desktop the file
    /// is as it was, and a version of before can read it.
    #[serde(default, skip_serializing_if = "is_first")]
    pub desktop: usize,
    pub had_keyboard: bool,
    /// Since when it is set aside, in seconds since 1970.
    pub aside: Option<u64>,
    /// It was, and the person took the offer: it comes back like any other.
    #[serde(skip)]
    pub is_taken: bool,
    /// The number of its picture (restart_pictures.rs). Written only where there is one, so that
    /// a version of before reads the file where there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<u64>,
}

fn is_first(desktop: &usize) -> bool {
    *desktop == 0
}

impl Entry {
    pub fn is_aside(&self) -> bool {
        self.aside.is_some() && !self.is_taken
    }

    fn is_put_aside(&mut self, date: u64) {
        self.aside.get_or_insert(date);
        self.is_taken = false;
    }

    fn is_same(&self, app: &str, name: Option<&Name>) -> bool {
        self.app == app && self.name.as_ref() == name
    }

    /// `name`: None: any of the session.
    pub fn is_of(&self, app: &str, session: &str, name: Option<&str>) -> bool {
        self.app == app && self.name.as_ref().is_some_and(|n| n.session == session && name.is_none_or(|name| n.name == name))
    }

    fn is_sane(&self) -> bool {
        let (session, name) = self.name.as_ref().map_or(("", ""), |n| (&n.session, &n.name));
        is_kept(&Owner(Some(self.app.clone())), session, name, &self.place)
    }
}

/// What becomes of the last session's entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    ComesBack,
    SetAside,
}

/// An app whose turn has come.
#[derive(Clone, Debug)]
struct Turn {
    app: String,
    /// Since when it runs, or is said to.
    started: Option<Duration>,
    /// The next one waits for it.
    is_held_for: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Entries {
    /// From the front to the back.
    coming: Vec<Entry>,
    turns: Vec<Turn>,
    /// Since when some wait.
    began: Duration,
    /// The first app is not waited for any more.
    is_first_past: bool,
}

/// The windows that went a moment ago, the last one last.
#[derive(Clone, Debug, Default)]
pub struct Went(Vec<(Duration, Entry)>);

impl Went {
    /// One more. An app with its share full loses its own first one, and with no room
    /// at all it is the new one that is left out: none goes for another app's.
    pub fn push(&mut self, entry: Entry, now: Duration) {
        self.0.retain(|(at, e)| now < *at + GOES && !e.is_same(&entry.app, entry.name.as_ref()));
        if !entry.is_sane() {
            return;
        }
        if self.0.iter().filter(|(_, e)| e.app == entry.app).count() >= AN_APP
            && let Some(first) = self.0.iter().position(|(_, e)| e.app == entry.app)
        {
            self.0.remove(first);
        }
        if self.0.len() < ALL {
            self.0.push((now, entry));
        }
    }

    /// Those that do not count after all.
    pub fn leave(&mut self, goes: impl Fn(&Entry) -> bool) {
        self.0.retain(|(_, e)| !goes(e));
    }

    /// A window shows: one of the same name that went before is not missed.
    pub fn comes(&mut self, app: &str, name: Option<&Name>) {
        self.leave(|e| e.is_same(app, name));
    }

    /// Those of now, the last one first.
    pub fn at(&self, now: Duration) -> impl Iterator<Item = &Entry> {
        self.0.iter().rev().filter(move |(at, _)| now < *at + GOES).map(|(_, e)| e)
    }
}

/// Each app once with one name, and with none only if it names no window; each app
/// and all together within their share, and nothing that the reader of the file
/// would not take.
fn fitted(all: impl IntoIterator<Item = Entry>) -> Vec<Entry> {
    let all: Vec<Entry> = all.into_iter().collect();
    let named: HashSet<String> = all.iter().filter(|e| e.name.is_some()).map(|e| e.app.clone()).collect();
    let mut kept: Vec<Entry> = Vec::new();
    for e in all.into_iter().filter(|e| e.name.is_some() || !named.contains(&e.app)) {
        let is_there = kept.iter().any(|k| k.is_same(&e.app, e.name.as_ref()));
        let its = kept.iter().filter(|k| k.app == e.app).count();
        if !is_there && its < AN_APP && kept.len() < ALL && e.is_sane() {
            kept.push(e);
        }
    }
    kept
}

impl Entries {
    /// Those of the last session. `date` is in seconds since 1970, `now` the
    /// compositor's own time, as everywhere here. (What was set aside at a later date
    /// than today's was by a wrong clock.)
    pub fn from_disk(all: Vec<Entry>, verdict: Verdict, date: u64, now: Duration) -> Self {
        let mut its = Entries { coming: fitted(all), began: now, ..Entries::default() };
        for e in &mut its.coming {
            e.aside = e.aside.map(|since| since.min(date));
        }
        if verdict == Verdict::SetAside {
            its.set_aside(date);
        }
        its.drop_the_old(date);
        its
    }

    /// Another word comes of an end that was told already: what was open `then` stays,
    /// whatever went since, and what opened since is added.
    pub fn joined(then: Vec<Entry>, open: Vec<Entry>) -> Vec<Entry> {
        let is_new = |o: &Entry| !then.iter().any(|t| t.is_same(&o.app, o.name.as_ref()));
        let new = open.into_iter().filter(is_new).collect();
        Entries { coming: then, ..Entries::default() }.kept(new)
    }

    /// All that are not here, whatever is to become of them.
    pub fn all(&self) -> &[Entry] {
        &self.coming
    }

    /// What is written: the open windows, from the front to the back, and then
    /// those that are not here. One of them has the keyboard, and an open one before
    /// another.
    pub fn kept(&self, open: Vec<Entry>) -> Vec<Entry> {
        let is_open = |e: &Entry| open.iter().any(|o| o.is_same(&e.app, e.name.as_ref()));
        let waits = self.coming.iter().filter(|e| !is_open(e));
        let mut its = fitted(waits.chain(&open).cloned());
        its.sort_by_key(|e| !is_open(e));
        for e in its.iter_mut().filter(|e| e.had_keyboard).skip(1) {
            e.had_keyboard = false;
        }
        its
    }

    /// The first can be started from now on.
    pub fn begins(&mut self, now: Duration) {
        self.began = now;
    }

    /// Whether some are still to come back by themselves.
    pub fn is_under_way(&self) -> bool {
        self.coming.iter().any(|e| !e.is_aside())
    }

    /// The apps that are to be started now, those whose turn came first ahead.
    pub fn starts(&self) -> Vec<&str> {
        self.turns.iter().filter(|t| t.started.is_none()).map(|t| t.app.as_str()).collect()
    }

    /// The desktop's program has started an app whose turn it is.
    pub fn is_started(&mut self, app: &str, now: Duration) -> bool {
        let Some(turn) = self.turns.iter_mut().find(|t| t.app == app && t.started.is_none()) else { return false };
        turn.started = Some(now);
        true
    }

    /// The apps that are offered, from the front to the back.
    pub fn offered(&self) -> Vec<&str> {
        let mut apps: Vec<&str> = Vec::new();
        for e in self.coming.iter().filter(|e| e.is_aside()) {
            if !apps.contains(&e.app.as_str()) {
                apps.push(&e.app);
            }
        }
        apps
    }

    /// What time brings. Whether anything changed.
    pub fn follow(&mut self, now: Duration, date: u64) -> bool {
        let mut is_changed = self.drop_the_old(date);
        for t in self.turns.iter_mut().filter(|t| t.is_held_for && t.started.is_some_and(|since| now >= since + HOLDS)) {
            (t.is_held_for, self.is_first_past) = (false, true);
        }
        let late: Vec<String> = self.turns.iter().filter(|t| t.started.is_some_and(|since| now >= since + OPENS)).map(|t| t.app.clone()).collect();
        for app in late {
            is_changed |= self.is_over(&app);
        }
        if now >= self.began + TURN && self.is_any_not_started() {
            let turns = &self.turns;
            for e in self.coming.iter_mut().filter(|e| !turns.iter().any(|t| t.app == e.app && t.started.is_some())) {
                e.is_put_aside(date);
            }
            self.tidy();
            is_changed = true;
        }
        while let Some(app) = self.next_app() {
            self.turns.push(Turn { app, started: None, is_held_for: true });
            is_changed = true;
        }
        is_changed
    }

    /// The next look at the time that can change something.
    pub fn due(&self) -> Option<Duration> {
        let of_turn = |t: &Turn| t.started.map(|since| since + if t.is_held_for { HOLDS } else { OPENS });
        self.turns.iter().filter_map(of_turn).chain(self.is_any_not_started().then_some(self.began + TURN)).min()
    }

    fn is_any_not_started(&self) -> bool {
        self.coming.iter().any(|e| !e.is_aside() && !self.turns.iter().any(|t| t.app == e.app && t.started.is_some()))
    }

    /// The app whose turn is next, if it has come.
    fn next_app(&mut self) -> Option<String> {
        let held_for = self.turns.iter().filter(|t| t.is_held_for).count();
        if held_for >= if self.is_first_past { AT_ONCE } else { 1 } {
            return None;
        }
        let waits = |e: &&Entry| !e.is_aside() && !self.turns.iter().any(|t| t.app == e.app);
        let first = self.coming.iter().filter(waits).find(|e| e.had_keyboard);
        first.or_else(|| self.coming.iter().find(waits)).map(|e| e.app.clone())
    }

    /// An app asks which windows of its session wait. It has its turn by that.
    pub fn asked(&mut self, app: &str, session: &str, now: Duration) -> Vec<String> {
        let waits = self.coming.iter().filter(|e| !e.is_aside() && e.is_of(app, session, None));
        let its: Vec<String> = waits.filter_map(|e| Some(e.name.as_ref()?.name.clone())).collect();
        if !its.is_empty() {
            self.runs(app, now);
        }
        its
    }

    /// The app has brought what it brings: what it was `told` of by this answer and is not
    /// made (`is_made`, by name) does not come. Whether there was any.
    pub fn answered(&mut self, app: &str, session: &str, told: &[String], is_made: impl Fn(&str) -> bool) -> bool {
        let is_over = |name: &String| !is_made(name);
        self.drop_those(|e| !e.is_aside() && told.iter().any(|name| e.is_of(app, session, Some(name)) && is_over(name)))
    }

    /// An app runs: it has its turn, if anything of its is still to come.
    fn runs(&mut self, app: &str, now: Duration) {
        let waits = self.coming.iter().any(|e| e.app == app && !e.is_aside());
        if waits && !self.turns.iter().any(|t| t.app == app) {
            self.turns.push(Turn { app: app.into(), started: None, is_held_for: false });
        }
        self.is_started(app, now);
    }

    /// A window shows: its entry, if it has one, which is over. Its app runs, and nobody
    /// waits for it any more.
    pub fn is_here(&mut self, app: &str, name: Option<&Name>, now: Duration) -> Option<Entry> {
        self.runs(app, now);
        for t in self.turns.iter_mut().filter(|t| t.app == app && t.is_held_for) {
            (t.is_held_for, self.is_first_past) = (false, true);
        }
        let n = self.coming.iter().position(|e| e.is_same(app, name))?;
        let its = self.coming.remove(n);
        self.tidy();
        Some(its)
    }

    /// The record came after these windows. An app that could not ask for them in the
    /// session that it had has another one now: what is not found by both of its names is
    /// known by its own alone. Each is one window all the same.
    pub fn are_here(&mut self, open: &[Entry], now: Duration) {
        let others: Vec<&Entry> = open.iter().filter(|o| self.is_here(&o.app, o.name.as_ref(), now).is_none()).collect();
        let own = |e: &Entry| e.name.as_ref().map(|n| n.name.clone());
        for o in others {
            if let Some(n) = self.coming.iter().position(|e| e.app == o.app && own(e) == own(o)) {
                self.coming.remove(n);
            }
        }
        self.tidy();
    }

    /// The app takes too long: what of its is still to come does not. Whether there was
    /// any.
    fn is_over(&mut self, app: &str) -> bool {
        self.drop_those(|e| !e.is_aside() && e.app == app)
    }

    /// The app ended, or could not be started: what of its was still to come, which is over.
    pub fn ended(&mut self, app: &str) -> Vec<Entry> {
        let its = self.coming.iter().filter(|e| !e.is_aside() && e.app == app).cloned().collect();
        self.is_over(app);
        its
    }

    /// The app has it forgotten (sessions.rs), or takes its session away
    /// (`name` is None).
    pub fn forget(&mut self, app: &str, session: &str, name: Option<&str>) -> bool {
        self.drop_those(|e| e.is_of(app, session, name))
    }

    /// The app calls a window of its by another name from now on.
    pub fn rename(&mut self, app: &str, session: &str, old: &str, name: &str) {
        let its = self.coming.iter_mut().filter(|e| e.is_of(app, session, Some(old)));
        for n in its.filter_map(|e| e.name.as_mut()) {
            name.clone_into(&mut n.name);
        }
    }

    /// The session was to end and has not: of those that were open then, what is
    /// neither `open` now nor still to come is offered.
    pub fn went(&mut self, were: Vec<Entry>, open: &[Entry], date: u64) {
        let is_gone = |e: &Entry| !open.iter().chain(&self.coming).any(|o| o.is_same(&e.app, e.name.as_ref()));
        let gone: Vec<Entry> = were.into_iter().filter(is_gone).map(|e| Entry { aside: Some(date), is_taken: false, ..e }).collect();
        self.coming = fitted(std::mem::take(&mut self.coming).into_iter().chain(gone));
    }

    /// Nothing more comes back by itself. Whether anything would have.
    pub fn set_aside(&mut self, date: u64) -> bool {
        let is_changed = self.is_under_way();
        for e in &mut self.coming {
            e.is_put_aside(date);
        }
        self.turns.clear();
        is_changed
    }

    /// Nothing comes back by itself any more but what the person asked for (disk.rs).
    /// Whether anything else would have.
    pub fn set_aside_but_taken(&mut self, date: u64) -> bool {
        let is_changed = self.coming.iter().any(|e| e.aside.is_none());
        for e in self.coming.iter_mut().filter(|e| !e.is_taken) {
            e.is_put_aside(date);
        }
        self.tidy();
        is_changed
    }

    /// The person takes the offer. Whether there was any.
    pub fn take_offer(&mut self, now: Duration) -> bool {
        // (One that runs already is started again for them, and has its time from then on;
        // but not for what was taken before.)
        self.turns.retain(|t| !self.coming.iter().any(|e| e.is_aside() && e.app == t.app));
        if self.offered().is_empty() {
            return false;
        }
        self.is_first_past &= self.is_under_way();
        for e in &mut self.coming {
            e.is_taken = e.aside.is_some();
        }
        self.began = now;
        true
    }

    /// The person wants none of it.
    pub fn dismiss_offer(&mut self) -> bool {
        self.drop_those(Entry::is_aside)
    }

    fn drop_the_old(&mut self, date: u64) -> bool {
        self.drop_those(|e| !e.is_taken && e.aside.is_some_and(|since| date.saturating_sub(since) >= OFFERED))
    }

    fn drop_those(&mut self, goes: impl Fn(&Entry) -> bool) -> bool {
        let before = self.coming.len();
        self.coming.retain(|e| !goes(e));
        self.tidy();
        self.coming.len() != before
    }

    /// An app with nothing to come has no turn.
    fn tidy(&mut self) {
        let (coming, is_first_past) = (&self.coming, &mut self.is_first_past);
        self.turns.retain(|t| {
            let stays = coming.iter().any(|e| e.app == t.app && !e.is_aside());
            *is_first_past |= t.is_held_for && !stays;
            stays
        });
    }
}

/// As many as are kept, each as long as it may be (record.rs).
#[cfg(test)]
pub fn longest() -> Vec<Entry> {
    let of = |k: &crate::places::Known| Entry {
        app: k.app.0.clone().unwrap(),
        name: Some(Name { session: k.session.clone(), name: k.name.clone() }),
        place: k.place.clone(),
        desktop: usize::MAX,
        had_keyboard: false,
        picture: None,
        aside: Some(u64::MAX),
        is_taken: false,
    };
    crate::places::longest().all().iter().map(of).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::Screen;

    const DATE: u64 = 1_800_000_000;

    fn s(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    fn place() -> Place {
        Place { rect: Some([1, 2, 300, 200]), room: [0, 30, 1280, 770], is_maximized: false, is_fullscreen: false, screen: Screen::default() }
    }

    fn name(name: &str) -> Name {
        Name { session: "s".into(), name: name.into() }
    }

    /// `app/window`, with a star behind it: it had the keyboard.
    fn entry(of: &str) -> Entry {
        let (app, window) = of.trim_end_matches('*').split_once('/').unwrap();
        Entry { app: app.into(), name: Some(name(window)), place: place(), desktop: 0, had_keyboard: of.ends_with('*'), aside: None, is_taken: false, picture: None }
    }

    fn all(of: &[&str]) -> Vec<Entry> {
        of.iter().map(|e| entry(e)).collect()
    }

    fn back(of: &[&str]) -> Entries {
        Entries::from_disk(all(of), Verdict::ComesBack, DATE, s(0))
    }

    /// Those that are to be started, and then are.
    fn starts(e: &mut Entries, now: Duration) -> Vec<String> {
        let apps: Vec<String> = e.starts().iter().map(|a| a.to_string()).collect();
        assert!(apps.iter().all(|a| e.is_started(a, now) && !e.is_started(a, now)) && e.starts().is_empty());
        apps
    }

    fn left(e: &Entries) -> Vec<String> {
        e.kept(Vec::new()).iter().map(|e| format!("{}/{}", e.app, e.name.as_ref().map_or("", |n| &n.name))).collect()
    }

    #[test]
    fn the_app_in_front_comes_first_and_alone_and_the_others_two_at_a_time() {
        let mut e = back(&["a/1", "b/1", "b/2*", "c/1", "d/1", "f/1"]);
        assert!(e.starts().is_empty() && e.follow(s(0), DATE));
        assert_eq!(starts(&mut e, s(0)), ["b"]);
        assert!(!e.follow(s(1), DATE));
        // One window of its is enough.
        assert!(e.is_here("b", Some(&name("1")), s(1)).is_some());
        assert!(e.follow(s(1), DATE));
        assert_eq!(starts(&mut e, s(1)), ["a", "c"]);
        assert!(e.is_here("a", Some(&name("1")), s(1)).is_some() && e.follow(s(2), DATE));
        assert_eq!(starts(&mut e, s(2)), ["d"]);
        // One that is over makes room as well.
        assert!(e.is_over("c") && e.follow(s(2), DATE));
        assert_eq!(starts(&mut e, s(2)), ["f"]);
        assert_eq!(left(&e), ["b/2", "d/1", "f/1"]);
    }

    #[test]
    fn one_that_hangs_holds_up_the_others_for_a_moment_and_is_given_up_in_the_end() {
        let mut e = back(&["a/1", "b/1", "c/1", "d/1"]);
        e.follow(s(0), DATE);
        assert_eq!((starts(&mut e, s(0)), e.due()), (vec!["a".to_string()], Some(HOLDS)));
        assert!(e.follow(HOLDS, DATE));
        assert_eq!(starts(&mut e, HOLDS), ["b", "c"]);
        assert!(e.follow(HOLDS * 2, DATE));
        assert_eq!((starts(&mut e, HOLDS * 2), e.due()), (vec!["d".to_string()], Some(HOLDS * 3)));
        assert!(!e.follow(HOLDS * 3, DATE));
        assert_eq!(e.due(), Some(OPENS));
        assert!(e.follow(OPENS, DATE));
        assert_eq!(left(&e), ["b/1", "c/1", "d/1"]);
        assert!(e.follow(OPENS + HOLDS * 2, DATE));
        assert_eq!((left(&e).len(), e.due(), e.is_under_way()), (0, None, false));
    }

    #[test]
    fn an_app_that_asks_has_its_turn_and_says_what_it_brought() {
        let mut e = back(&["a/1", "b/1", "b/2", "b/3", "c/1"]);
        e.follow(s(0), DATE);
        assert_eq!((e.asked("b", "another", s(1)), e.asked("d", "s", s(1))), (vec![], vec![]));
        assert_eq!(e.asked("b", "s", s(1)), ["1", "2", "3"]);
        // It runs, so nobody starts it, and nobody waits for it.
        assert!(!e.follow(s(1), DATE));
        assert_eq!(starts(&mut e, s(1)), ["a"]);
        assert!(e.is_here("b", Some(&name("2")), s(1)).is_some());
        // (One that is made shows in a moment.)
        let told = ["1", "2", "3"].map(String::from);
        assert!(!e.answered("b", "another", &told, |_| false) && e.answered("b", "s", &told, |n| n == "3"));
        assert_eq!(left(&e), ["a/1", "b/3", "c/1"]);
        // What it was not told of by this answer it cannot answer for.
        assert!(!e.answered("b", "s", &told[..2], |_| false) && !e.answered("a", "s", &[], |_| false) && left(&e).len() == 3);
    }

    #[test]
    fn one_that_comes_by_itself_leaves_the_first_alone() {
        let mut e = back(&["a/1", "b/1", "c/1", "d/1", "f/1"]);
        // Before anything was started, and while the first is waited for.
        e.asked("d", "s", s(0));
        e.follow(s(0), DATE);
        assert_eq!(starts(&mut e, s(0)), ["a"]);
        e.asked("c", "s", s(1));
        assert!(e.is_here("c", Some(&name("1")), s(1)).is_some() && e.is_over("d"));
        assert!(!e.follow(s(1), DATE) && e.starts().is_empty());
        assert!(e.is_here("a", Some(&name("1")), s(1)).is_some() && e.follow(s(1), DATE));
        assert_eq!(starts(&mut e, s(1)), ["b", "f"]);
    }

    #[test]
    fn a_turn_that_never_comes_is_an_offer_in_the_end() {
        let mut e = back(&["a/1", "b/1", "c/1"]);
        e.follow(s(0), DATE);
        e.asked("b", "s", TURN - s(1));
        // Nobody starts the first, and it is not taken for one that hangs.
        assert!(!e.follow(TURN - s(1), DATE));
        assert_eq!((e.starts(), e.due()), (vec!["a"], Some(TURN)));
        assert!(e.follow(TURN, DATE));
        assert_eq!((e.offered(), e.starts().len(), e.due()), (vec!["a", "c"], 0, Some(TURN - s(1) + OPENS)));
    }

    #[test]
    fn what_is_set_aside_is_offered_until_it_is_taken_or_old() {
        let mut e = Entries::from_disk(all(&["a/1", "a/2", "b/1"]), Verdict::SetAside, DATE, s(0));
        assert!(!e.follow(s(0), DATE) && !e.is_under_way());
        assert!(e.starts().is_empty() && e.asked("a", "s", s(1)).is_empty());
        assert_eq!(e.offered(), ["a", "b"]);
        // The person opens one of them themselves.
        assert!(e.is_here("b", Some(&name("1")), s(1)).is_some());
        assert_eq!(e.offered(), ["a"]);
        // It is the same offer at the next sign-in, and goes by its first day.
        let next = |date| Entries::from_disk(e.kept(Vec::new()), Verdict::ComesBack, date, s(0));
        assert_eq!(next(DATE + OFFERED - 1).offered(), ["a"]);
        assert!(next(DATE + OFFERED).offered().is_empty());
        let mut late = next(DATE + 1);
        assert!(!late.follow(s(0), DATE + OFFERED - 1) && late.follow(s(0), DATE + OFFERED) && late.offered().is_empty());
        // By a clock that was ahead as it was set aside: it counts as of today.
        let ahead = next(DATE - 9);
        assert_eq!((ahead.offered(), ahead.kept(Vec::new())[0].aside), (vec!["a"], Some(DATE - 9)));
        assert!(e.take_offer(s(500)) && !e.take_offer(s(500)) && e.follow(s(500), DATE));
        assert_eq!((starts(&mut e, s(500)), e.offered().len()), (vec!["a".to_string()], 0));
        assert!(e.set_aside(DATE) && !e.set_aside(DATE) && e.dismiss_offer() && !e.dismiss_offer());
        assert!(left(&e).is_empty());
    }

    #[test]
    fn an_offer_that_was_taken_is_written_as_one_until_it_is_here() {
        let mut e = Entries::from_disk(all(&["a/1", "a/2", "b/1"]), Verdict::SetAside, DATE, s(0));
        e = Entries::from_disk(e.kept(Vec::new()), Verdict::ComesBack, DATE + OFFERED - 60, s(0));
        assert!(e.take_offer(s(0)) && e.is_under_way() && e.offered().is_empty() && !e.dismiss_offer());
        e.follow(s(0), DATE);
        assert_eq!((starts(&mut e, s(0)), e.asked("a", "s", s(0))), (vec!["a".to_string()], vec!["1".to_string(), "2".into()]));
        assert!(!e.is_here("a", Some(&name("1")), s(1)).unwrap().is_aside());
        let kept = e.kept(all(&["a/1"]));
        assert_eq!(kept.iter().map(|e| (e.aside, e.is_taken)).collect::<Vec<_>>(), [(None, false), (Some(DATE), true), (Some(DATE), true)]);
        // It is not old while it comes, and what nobody starts is offered again, by its first day.
        let old = DATE + OFFERED + 60;
        assert!(e.follow(TURN, old) && e.offered() == ["b"]);
        assert!(e.follow(TURN, old) && left(&e).is_empty());
    }

    #[test]
    fn a_record_that_comes_after_an_apps_windows_knows_them_by_their_own_names() {
        let mut e = Entries::from_disk(all(&["a/1", "a/2", "b/1"]), Verdict::SetAside, DATE, s(0));
        let elsewhere = |of: &str| Entry { name: Some(Name { session: "t".into(), ..entry(of).name.unwrap() }), ..entry(of) };
        e.are_here(&[elsewhere("a/2"), elsewhere("c/1"), Entry { name: None, ..entry("b/") }], s(0));
        assert_eq!(left(&e), ["a/1", "b/1"]);
        // One window is one of them, and that of its own session if there is one.
        e = Entries::from_disk(vec![entry("a/1"), elsewhere("a/1"), elsewhere("a/2")], Verdict::ComesBack, DATE, s(0));
        e.are_here(&[elsewhere("a/1")], s(0));
        assert_eq!(e.kept(Vec::new()), [entry("a/1"), elsewhere("a/2")]);
        let third = Entry { name: Some(Name { session: "u".into(), name: "1".into() }), ..entry("a/1") };
        e = Entries::from_disk(vec![entry("a/1"), elsewhere("a/1"), entry("a/3")], Verdict::ComesBack, DATE, s(0));
        e.are_here(&[third], s(0));
        assert_eq!(e.kept(Vec::new()), [elsewhere("a/1"), entry("a/3")]);
        // Its app runs, so it is not started for the others.
        assert!(!e.follow(s(0), DATE) && e.starts().is_empty());
    }

    #[test]
    fn an_app_that_shows_a_window_before_its_turn_is_not_started_again() {
        let mut e = back(&["a/1", "a/2", "b/1", "b/2", "c/1", "d/1"]);
        e.follow(s(0), DATE);
        assert_eq!(e.starts(), ["a"]);
        assert!(e.is_here("b", Some(&name("1")), s(1)).is_some() && e.is_here("c", None, s(1)).is_none());
        // Nor the one whose turn it is.
        assert!(e.is_here("a", Some(&name("1")), s(1)).is_some() && e.starts().is_empty());
        assert!(e.follow(s(1), DATE));
        assert_eq!((starts(&mut e, s(2)), left(&e)), (vec!["d".to_string()], ["a/2", "b/2", "c/1", "d/1"].map(String::from).to_vec()));
        // They have a minute from then on.
        assert!(e.follow(s(1) + OPENS, DATE));
        assert_eq!(left(&e), ["d/1"]);
    }

    #[test]
    fn an_app_that_runs_has_a_new_turn_for_the_offer_that_is_taken() {
        let mut e = Entries::from_disk(vec![entry("a/1"), Entry { aside: Some(DATE), ..entry("a/2") }], Verdict::ComesBack, DATE, s(0));
        e.follow(s(0), DATE);
        assert_eq!(starts(&mut e, s(0)), ["a"]);
        assert!(e.take_offer(s(50)) && e.follow(s(50), DATE));
        assert_eq!(starts(&mut e, s(50)), ["a"]);
        e.follow(OPENS, DATE);
        assert_eq!(left(&e), ["a/1", "a/2"]);
        assert!(e.follow(s(50) + OPENS, DATE) && left(&e).is_empty());
    }

    #[test]
    fn an_offer_that_is_taken_twice_starts_nobody_twice() {
        let mut e = Entries::from_disk(all(&["a/1", "b/1"]), Verdict::SetAside, DATE, s(0));
        assert!(e.take_offer(s(0)) && e.follow(s(0), DATE));
        assert_eq!(starts(&mut e, s(0)), ["a"]);
        assert!(!e.take_offer(s(1)) && !e.follow(s(1), DATE) && e.starts().is_empty());
        // Nor is it for one that is offered since.
        e.went(all(&["c/1"]), &[], DATE);
        assert!(e.take_offer(s(2)) && !e.follow(s(2), DATE) && e.starts().is_empty());
        assert!(e.follow(HOLDS, DATE));
        assert_eq!(starts(&mut e, HOLDS), ["b", "c"]);
    }

    #[test]
    fn one_app_of_an_offer_is_started_first_beside_another_on_its_way_or_alone() {
        for others in [&["a/1"][..], &["a/1", "x/1"]] {
            let mut e = back(others);
            e.follow(s(0), DATE);
            assert_eq!(starts(&mut e, s(0)), ["a"]);
            assert!(e.is_here("a", Some(&name("1")), s(1)).is_some());
            e.follow(s(1), DATE);
            starts(&mut e, s(1));
            e.went(all(&["b/1", "c/1"]), &[], DATE);
            assert!(e.take_offer(s(2)) && e.follow(s(2), DATE));
            assert_eq!(starts(&mut e, s(2)), ["b"], "{others:?}");
        }
    }

    #[test]
    fn one_window_alone_had_the_keyboard() {
        let e = back(&["a/1*", "b/1"]);
        let had = |open: &[&str]| e.kept(all(open)).iter().filter(|e| e.had_keyboard).map(|e| e.app.clone()).collect::<Vec<_>>();
        assert_eq!(had(&["c/1", "d/1*"]), ["d"]);
        assert_eq!(had(&["c/1"]), ["a"]);
        // (Two that went one after the other each had it as they did.)
        assert_eq!(had(&["c/1*", "d/1*"]), ["c"]);
    }

    #[test]
    fn another_word_of_an_end_adds_what_opened_since_and_nothing_else() {
        let then = all(&["a/1*", "b/1"]);
        let moved = Entry { place: Place { rect: Some([9, 9, 9, 9]), ..place() }, ..entry("b/1") };
        assert_eq!(Entries::joined(then.clone(), vec![entry("c/1*"), moved]), all(&["c/1*", "a/1", "b/1"]));
        assert_eq!(Entries::joined(then.clone(), Vec::new()), then);
        let many = (0..ALL).map(|n| entry(&format!("c{}/{n}", n / 9))).collect();
        assert_eq!(Entries::joined(then.clone(), many)[ALL - 2..], then);
    }

    #[test]
    fn what_was_to_come_of_an_app_that_ended_is_known_and_over() {
        let mut e = Entries::from_disk(vec![entry("a/1"), Entry { aside: Some(DATE), ..entry("a/2") }, entry("b/1")], Verdict::ComesBack, DATE, s(0));
        assert_eq!((e.ended("a"), e.ended("a")), (vec![entry("a/1")], vec![]));
        assert_eq!(left(&e), ["a/2", "b/1"]);
    }

    #[test]
    fn what_waits_has_its_room_before_what_is_open() {
        let e = back(&["a/1", "b/1"]);
        let open = |n| (0..n).map(|n| entry(&format!("a/new{n}"))).collect::<Vec<_>>();
        let its = e.kept(open(AN_APP));
        assert_eq!((&its[..AN_APP - 1], &its[AN_APP - 1..]), (&open(AN_APP - 1)[..], &all(&["a/1", "b/1"])[..]));
        let its = e.kept((0..ALL).map(|n| entry(&format!("c{}/{n}", n / 9))).collect());
        assert_eq!((its.len(), &its[ALL - 2..]), (ALL, &all(&["a/1", "b/1"])[..]));
    }

    #[test]
    fn what_went_a_moment_ago_is_bounded_and_no_apps_flood_is_anothers_loss() {
        let of = |app: usize, n: usize| entry(&format!("{app}/{n}"));
        let mut went = Went::default();
        went.push(entry("mine/1"), s(0));
        for n in 0..AN_APP * 9 {
            went.push(of(0, n), s(1));
        }
        let its: Vec<Entry> = went.at(s(1)).cloned().collect();
        assert_eq!((its.len(), &its[0], &its[AN_APP]), (AN_APP + 1, &of(0, AN_APP * 9 - 1), &entry("mine/1")));
        // One that goes twice counts once, and one that is not kept anywhere not at all.
        went.push(entry("mine/1"), s(2));
        went.push(Entry { app: "x".repeat(300), ..of(0, 0) }, s(2));
        assert_eq!((went.at(s(2)).count(), went.at(s(2)).next()), (AN_APP + 1, Some(&entry("mine/1"))));
        for n in 0..ALL * 2 {
            went.push(of(n / 9, n), s(2));
        }
        assert!(went.at(s(2)).count() == ALL && went.at(s(2)).any(|e| *e == entry("mine/1")));
        assert_eq!((went.at(s(1) + GOES).count() < ALL, went.at(s(2) + GOES).count()), (true, 0));
        went.push(of(1, 1), s(9));
        assert_eq!(went.0.len(), 1);
        // One that is forgotten does not count, nor one that is shown again.
        for goes in [|w: &mut Went| w.leave(|e| e.is_of("mine", "s", Some("1"))), |w: &mut Went| w.comes("mine", Some(&name("1")))] {
            went.push(entry("mine/1"), s(9));
            went.push(entry("mine/2"), s(9));
            goes(&mut went);
            assert_eq!(went.at(s(9)).collect::<Vec<_>>(), [&entry("mine/2"), &of(1, 1)]);
        }
    }

    #[test]
    fn what_went_with_an_end_that_did_not_come_is_offered() {
        let mut e = back(&["a/1", "b/1"]);
        e.went(all(&["c/1", "c/2*", "a/1", "d/1"]), &all(&["c/1"]), DATE);
        assert_eq!((left(&e), e.offered()), (["a/1", "b/1", "c/2", "d/1"].map(String::from).to_vec(), vec!["c", "d"]));
        assert!(e.is_under_way());
    }

    #[test]
    fn an_app_that_names_no_window_has_one_entry() {
        let unnamed = |had_keyboard| Entry { name: None, had_keyboard, ..entry("x/") };
        let mut e = back(&["a/1"]);
        let kept = e.kept(vec![unnamed(true), unnamed(false), entry("a/2")]);
        assert_eq!(kept, [unnamed(true), entry("a/2"), entry("a/1")]);
        // A window beside the named ones of its app is none of them.
        assert_eq!(e.kept(vec![Entry { name: None, ..entry("a/") }]), [entry("a/1")]);
        e = Entries::from_disk(kept, Verdict::ComesBack, DATE, s(0));
        e.follow(s(0), DATE);
        assert_eq!(e.starts(), ["x"]);
        assert_eq!((e.is_here("x", None, s(1)), e.is_here("x", None, s(1))), (Some(unnamed(true)), None));
        assert_eq!(left(&e), ["a/2", "a/1"]);
    }

    #[test]
    fn a_window_that_is_open_counts_once_and_one_that_is_forgotten_not_at_all() {
        let mut e = back(&["a/1", "a/2", "a/3", "b/1"]);
        assert_eq!(e.kept(all(&["a/2*"])).len(), 4);
        assert!(e.kept(all(&["a/2*"]))[0].had_keyboard);
        assert!(e.forget("a", "s", Some("1")) && !e.forget("a", "s", Some("1")) && !e.forget("a", "t", None));
        assert_eq!(left(&e), ["a/2", "a/3", "b/1"]);
        assert!(e.forget("a", "s", None));
        assert_eq!(left(&e), ["b/1"]);
    }

    #[test]
    fn a_window_that_its_app_renames_before_it_shows_is_the_same() {
        let mut e = back(&["a/1", "a/2", "b/1"]);
        e.rename("a", "s", "1", "new");
        e.rename("a", "another", "2", "new");
        assert_eq!(left(&e), ["a/new", "a/2", "b/1"]);
        assert!(e.is_here("a", Some(&name("new")), s(1)).is_some());
    }

    #[test]
    fn no_app_and_not_all_together_have_more_than_their_share() {
        let of = |app: usize, n: usize| entry(&format!("{app}/{n}"));
        let e = Entries::default();
        let one: Vec<Entry> = e.kept((0..AN_APP + 9).map(|n| of(0, n)).collect());
        assert!(one.len() == AN_APP && one[0] == of(0, 0));
        assert_eq!(e.kept((0..ALL + 9).map(|n| of(n / 9, n)).collect()).len(), ALL);
        let odd = Entry { app: "x".repeat(300), ..of(0, 0) };
        assert_eq!(e.kept(vec![odd.clone(), of(1, 1)]), [of(1, 1)]);
        assert_eq!(Entries::from_disk(vec![odd, of(1, 1)], Verdict::ComesBack, DATE, s(0)).kept(Vec::new()), [of(1, 1)]);
        assert_eq!(fitted(longest()).len(), ALL);
    }
}
