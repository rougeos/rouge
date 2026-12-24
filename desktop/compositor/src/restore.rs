//! The windows of the last session come back (T426, D242;
//! kit/docs/proposals/restoring-apps.md, "Coming back" and "When the session
//! ends"). Which ones, and when, is entries.rs's; here is what the compositor
//! does with that: it reads the last record before its first picture, tells the
//! desktop's program which apps to start (feed.rs), puts each window back into
//! its order, and has it all written, for the last time as the session ends.
//!
//! - **The record is waited for** `FIRST` before the first picture. One that comes
//!   later is as good, for `LATE` and as long as the person has done nothing: no
//!   window is open, and no key or button asked for anything. After that it gives its
//!   places, and its windows are set aside: nothing comes back into the middle of what
//!   the person has begun. If the session ends before it is read, it stays as it was.
//! - **Not before the session is in front** once, with its input devices open
//!   (udev.rs): after a sign-in it starts behind the sign-in screen. That is also when
//!   it is seen whether Shift is held, which sets aside all of it, at a sign-in alone.
//! - **Who an app is** is taken as its window shows (apps.rs, `Which`), and stays
//!   so. A program that is no installed app's is not started again. Whether an app
//!   can be started is the desktop's program's to find out.
//! - **An app without names for its windows** (sessions.rs) has one place for the
//!   one it shows first, and never a size: that one may be another than the one that
//!   was there.
//! - **The order:** a window that comes back goes under those that were in front of
//!   it, and under all that the person has opened or used since.
//! - **The keyboard** goes to the one that had it and to no other, if nobody has it
//!   and the person has not gone elsewhere (a button pressed, or a key that asks for
//!   something), and only with no key down. Under the lock (lock.rs) it has it as
//!   that opens. No window that comes back asks for attention. What the person's own
//!   press opened comes forward as ever.
//! - **An end that is told** (ending.rs, login.rs): what is open is written there and
//!   then, and that the end was on purpose (guard.rs), and whoever told it is answered
//!   once both are on the disk. From then on nothing changes in it, whatever goes, and
//!   no app is started. Only the person's own word on it still counts. If the
//!   compositor is still there `STAYS` later, it goes on, puts the guard's marks back,
//!   and sets aside the windows that went meanwhile.
//! - **An end that nobody told** (the compositor alone is asked to stop): an app that
//!   went in the last `GOES` counts as open, unless the person was seen to close its
//!   window. One that they quit themselves by its own menu comes back once, by that.
//!   (An end of ours is always told, or is the compositor's alone. In one that is
//!   neither, and takes longer than the time between two writes, what went early is
//!   written as gone.)
//! - **An end by a fault** leaves the guard as it is (guard.rs), and the record as at
//!   any other write.
//! - **The desktop's program says back** (`Say`) which app it has started and which
//!   it could not, and what the person wants: the offer opened or dismissed, the
//!   setting, and whether the end that is coming keeps the open windows. That last
//!   word stands until another, or until an end is taken back.

use std::time::{Duration, SystemTime};

use smithay::{
    desktop::Window,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::Resource,
    },
    utils::Rectangle,
};

use crate::{
    apps::{self, Which},
    dialogs,
    entries::{Entries, Entry, Name, Verdict, Went},
    guard::Guard,
    record::{self, Kept, Opened},
    sessions,
    state::Comp,
};

/// How long the first picture waits for the record.
pub const FIRST: Duration = Duration::from_millis(100);
/// How long after the session came to the front it may still come.
const LATE: Duration = Duration::from_secs(5);
/// How long after the last window came back a fault is still one of the restore.
const SETTLES: Duration = Duration::from_secs(60);
/// How long an end that was told may take. All of a person's programs have 30 s
/// together to end (specs/34-session.md, section 5), and before that the login
/// service waits for 5 s at the most: past both there is none.
const STAYS: Duration = Duration::from_secs(45);
/// For how long a window counts as closed by the person after they asked for it:
/// its app may ask them something first.
const CLOSES: Duration = Duration::from_secs(60);

/// What the desktop's program says back on its feed (feed.rs), one line each.
#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(try_from = "Line")]
pub enum Say {
    /// `{"restore":"started","id":"…"}`: an app that was to be started is.
    Started(String),
    /// `{"restore":"failed","id":"…"}`: it could not be, or has ended.
    Failed(String),
    /// `{"restore":"open"}`: the person takes the offer.
    Open,
    /// `{"restore":"dismiss"}`: they want none of it.
    Dismiss,
    /// `{"restore":"setting","on":true}`
    Setting(bool),
    /// `{"restore":"end","on":false}`: for the end that is coming alone.
    End(bool),
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    restore: Word,
    id: Option<String>,
    on: Option<bool>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Word {
    Started,
    Failed,
    Open,
    Dismiss,
    Setting,
    End,
}

impl TryFrom<Line> for Say {
    type Error = &'static str;

    fn try_from(l: Line) -> Result<Self, Self::Error> {
        match (l.restore, l.id, l.on) {
            (Word::Started, Some(id), None) => Ok(Say::Started(id)),
            (Word::Failed, Some(id), None) => Ok(Say::Failed(id)),
            (Word::Open, None, None) => Ok(Say::Open),
            (Word::Dismiss, None, None) => Ok(Say::Dismiss),
            (Word::Setting, None, Some(on)) => Ok(Say::Setting(on)),
            (Word::End, None, Some(on)) => Ok(Say::End(on)),
            _ => Err("not a word on what comes back"),
        }
    }
}

/// Whoever told the end waits for this.
pub type Answer = Box<dyn FnOnce()>;

/// The session is ending: what was open then is written.
struct Pause {
    /// All of it, whatever the person's word on this end is.
    kept: Kept,
    answers: Vec<Answer>,
    /// When it is over by itself.
    until: Duration,
    /// It cannot be taken back.
    is_final: bool,
}

#[derive(Default)]
pub struct Restore {
    entries: Entries,
    /// None: it is not read, or cannot be written.
    guard: Option<Guard>,
    /// The person's setting. None: nobody has said it yet.
    is_on: Option<bool>,
    /// Their word on the end that is coming.
    keeps_open: Option<bool>,
    /// The last session's windows, from the front to the back.
    order: Vec<(String, Option<Name>)>,
    /// The first picture has not waited any longer.
    has_begun: bool,
    /// When the guard's first mark goes. None: a restore is under way.
    settles: Option<Duration>,
    went: Went,
    /// The session has been in front, and its input devices open.
    is_in_front: bool,
    /// Since when.
    began: Duration,
    /// The person's presses that asked for something, up to then.
    commands: u64,
    /// The window that is to have the keyboard once no key is down.
    keyboard_for: Option<Window>,
    pause: Option<Pause>,
    timer: Option<(Duration, RegistrationToken)>,
    /// Something of it changed in this turn of the loop.
    is_changed: bool,
    /// What the desktop's program was told last.
    told: serde_json::Value,
    /// The person has just signed in.
    pub is_sign_in: bool,
    /// Shift was down as they did.
    is_held_off: bool,
    /// How many times faster than the clock its time runs: 1 but in the check.
    pub speed: Option<u32>,
    /// For the check: Shift, and a session that starts behind another.
    pub test_shift: bool,
    pub test_behind: bool,
}

impl Restore {
    fn now(&self) -> Duration {
        apps::now() * self.speed.unwrap_or(1)
    }

    fn is_on(&self) -> bool {
        self.is_on.unwrap_or(true)
    }

    fn rank(&self, app: &str, name: Option<&Name>) -> Option<usize> {
        self.order.iter().position(|(a, n)| a == app && n.as_ref() == name)
    }
}

/// In seconds since 1970.
pub fn date() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Comp {
    /// Before the first picture.
    pub fn restore_begins(&mut self) {
        self.restore.has_begun = true;
        if self.backend.has_input() && !self.restore.test_behind {
            self.restore_in_front();
        }
        match self.sessions.opened(FIRST) {
            Some(opened) => {
                self.record_opened(opened, false);
                self.restore_follow();
            }
            None if self.sessions.is_kept() => tracing::warn!("the last session's record is not read after {} ms", FIRST.as_millis()),
            None => {}
        }
    }

    /// The session is in front, and its input devices are open. The first time.
    pub fn restore_in_front(&mut self) {
        if std::mem::replace(&mut self.restore.is_in_front, true) {
            return;
        }
        let is_shift_down = self.backend.is_shift_down() || self.restore.test_shift;
        let commands = self.activation.presses.commands();
        let r = &mut self.restore;
        r.is_held_off = r.is_sign_in && is_shift_down;
        (r.began, r.commands) = (r.now(), commands);
        r.is_changed |= self.sessions.is_kept();
        r.entries.begins(r.began);
        if !r.is_held_off {
            return;
        }
        tracing::info!("Shift is held at the sign-in: no app is opened by itself this time");
        if r.entries.set_aside(date()) {
            self.sessions.changed();
        }
    }

    /// The thread of the record says that it has read or written something.
    pub fn record_told(&mut self) {
        if self.restore.has_begun
            && let Some(opened) = self.sessions.opened(Duration::ZERO)
        {
            self.record_opened(opened, false);
        }
        self.end_answered();
        self.restore.is_changed = true;
    }

    /// `is_last`: the compositor ends.
    fn record_opened(&mut self, Opened { kept, verdict, guard }: Opened, is_last: bool) {
        let Kept { places, entries, is_on } = kept;
        self.sessions.places_read(places);
        let is_nothing_done = self.space.elements().next().is_none() && self.activation.presses.commands() == self.restore.commands;
        let r = &mut self.restore;
        let now = r.now();
        let is_in_time = !r.is_in_front || (is_nothing_done && now < r.began + LATE);
        // (As the session ends nothing is set aside that was not.)
        let is_as_it_was = is_last || r.pause.is_some() || (is_in_time && !r.is_held_off);
        let is_on = *r.is_on.get_or_insert(is_on);
        r.order = entries.iter().map(|e| (e.app.clone(), e.name.clone())).collect();
        r.entries = Entries::from_disk(if is_on { entries } else { Vec::new() }, if is_as_it_was { verdict } else { Verdict::SetAside }, date(), now);
        // (With nothing to come back the mark goes at once.)
        (r.guard, r.settles) = (guard, Some(now));
        let open = self.entries_open();
        let r = &mut self.restore;
        r.entries.are_here(&open);
        if r.entries.is_under_way() {
            tracing::info!("the apps of the last session come back");
        } else if !r.entries.offered().is_empty() {
            tracing::info!("the apps of the last session are offered");
        }
        // (The session ends already: what is open could not be written before.)
        if r.pause.is_some() {
            let kept = self.kept_at_end(false);
            if let Some(p) = &mut self.restore.pause {
                p.kept = kept;
            }
            self.end_written();
        }
    }

    /// After each turn of the loop.
    pub fn restore_turn(&mut self) {
        if std::mem::take(&mut self.restore.is_changed) {
            self.restore_follow();
        }
        let Some(w) = self.restore.keyboard_for.take() else { return };
        // (Its app may have hidden it again.)
        if self.space.element_location(&w).is_none() || !self.may_have_keyboard(&w) {
            return;
        }
        if self.is_key_down() {
            self.restore.keyboard_for = Some(w);
        } else {
            self.focus_window(&w);
        }
    }

    fn restore_follow(&mut self) {
        let now = self.restore.now();
        if self.restore.pause.as_ref().is_some_and(|p| now >= p.until) {
            tracing::warn!("the session was to end and has not: what is open is kept again");
            self.end_is_over(true);
        }
        let r = &mut self.restore;
        if r.pause.is_none() && r.is_in_front && r.entries.follow(now, date()) {
            self.sessions.changed();
        }
        self.guard_follows(now);
        let r = &self.restore;
        let due = match &r.pause {
            Some(p) => Some(p.until),
            None => [r.entries.due().filter(|_| r.is_in_front), r.settles.filter(|at| now < *at)].into_iter().flatten().min(),
        };
        self.restore_waits(due, now);
        let told = self.restore_told();
        if told != self.restore.told {
            self.restore.told = told;
            self.feed_restore();
        }
    }

    /// The guard's first mark, as it is to be now. As the session ends, its end is
    /// written.
    fn guard_follows(&mut self, now: Duration) {
        let r = &mut self.restore;
        if r.pause.is_some() || r.guard.is_none() {
            return;
        }
        r.settles = if r.entries.is_under_way() { None } else { r.settles.or(Some(now + SETTLES)) };
        let is_restoring = r.settles.is_none_or(|at| now < at);
        if r.guard.as_mut().is_some_and(|g| g.restores(is_restoring)) {
            // (It goes once the record says what was set aside: record.rs.)
            if !is_restoring {
                let kept = self.kept_now([]);
                self.sessions.write(kept);
            }
            self.guard_given();
        }
    }

    fn guard_given(&self) {
        if let Some(g) = &self.restore.guard {
            self.sessions.guard_written(g);
        }
    }

    /// What could not be written, with the record's next write (sessions.rs).
    pub fn guard_given_again(&self) {
        if self.sessions.has_failed() {
            self.guard_given();
        }
    }

    /// The next look at the time.
    fn restore_waits(&mut self, due: Option<Duration>, now: Duration) {
        if self.restore.timer.as_ref().map(|(at, _)| *at) == due {
            return;
        }
        if let Some((_, timer)) = self.restore.timer.take() {
            self.handle.remove(timer);
        }
        let Some(at) = due else { return };
        // (Rounded up: a look too early would only be made again.)
        let left = at.saturating_sub(now) / self.restore.speed.unwrap_or(1) + Duration::from_millis(1);
        let timer = self.handle.insert_source(Timer::from_duration(left), |_, _, state| {
            state.restore.timer = None;
            state.restore.is_changed = true;
            TimeoutAction::Drop
        });
        match timer {
            Ok(timer) => self.restore.timer = Some((at, timer)),
            Err(e) => tracing::warn!("no timer for the apps that come back: {e}"),
        }
    }

    /// For the state line of the piece that starts them. No app is started while the
    /// guard for it is being written. If that fails nothing comes back by itself
    /// (guard.rs), but what the person asked for does: the offer that they took is
    /// written as one until its windows are here (entries.rs).
    pub fn restore_told(&self) -> serde_json::Value {
        let r = &self.restore;
        let is_held = r.pause.is_some() || !r.is_in_front || !self.sessions.is_guarded();
        let starts = if is_held { Vec::new() } else { r.entries.starts() };
        serde_json::json!({ "on": r.is_on(), "start": starts, "offer": r.entries.offered() })
    }

    /// For the check (control.rs, `places`).
    pub fn restore_report(&self) -> serde_json::Value {
        let r = &self.restore;
        serde_json::json!({
            "told": self.restore_told(),
            "guard": r.guard,
            "coming": r.entries.kept(Vec::new()),
            "ends": r.pause.is_some(),
        })
    }

    /// What the desktop's program said.
    pub fn restore_said(&mut self, said: Vec<Say>) {
        if said.is_empty() {
            return;
        }
        let commands = self.activation.presses.commands();
        let r = &mut self.restore;
        let now = r.now();
        // (As the session ends nothing changes but by the person's word on that, and by
        // the setting, which is for the next one.)
        let is_ending = r.pause.is_some();
        for s in said {
            match s {
                Say::Setting(on) => {
                    r.is_on = Some(on);
                    if !on {
                        r.entries = Entries::default();
                    }
                }
                Say::End(on) => r.keeps_open = Some(on),
                _ if is_ending => {}
                Say::Started(id) => _ = r.entries.is_started(&id, now),
                Say::Failed(id) => _ = r.entries.is_over(&id),
                Say::Open => {
                    r.entries.take_offer(now);
                    r.commands = commands;
                }
                Say::Dismiss => _ = r.entries.dismiss_offer(),
            }
        }
        r.is_changed = true;
        if is_ending {
            self.end_written();
        }
        self.sessions.changed();
    }

    /// An app asks which windows of its session are to come back (waiting.rs).
    pub fn restore_asked(&mut self, app: &str, session: &str) -> Vec<String> {
        let r = &mut self.restore;
        if r.pause.is_some() {
            return Vec::new();
        }
        r.is_changed = true;
        r.entries.asked(app, session, r.now())
    }

    /// It has brought those that it brings.
    pub fn restore_answered(&mut self, app: &str, session: &str) {
        let is_made = |name: &str| self.sessions.has_window(session, name);
        if self.restore.pause.is_none() && self.restore.entries.answered(app, session, is_made) {
            self.restore.is_changed = true;
            self.sessions.changed();
        }
    }

    /// The app has a window of its forgotten, or (`name` is None) a session.
    pub fn restore_forgets(&mut self, app: &str, session: &str, name: Option<&str>) {
        self.restore.is_changed |= self.restore.entries.forget(app, session, name);
    }

    /// A window is about to show: its entry, if it is one that comes back by
    /// itself. One that the person had set aside and opens is like any other.
    pub fn restore_comes(&mut self, w: &Window) -> Option<Entry> {
        let app = self.app_of_window(w);
        sessions::with(w, |s| s.app.clone_from(&app));
        if self.restore.pause.is_some() || dialogs::parent_of(w).is_some() {
            return None;
        }
        let app = app?;
        let name = sessions::name_of(w);
        self.restore.is_changed = true;
        let entry = self.restore.entries.is_here(&app, name.as_ref())?;
        if name.is_none()
            && let Some([x, y, ..]) = entry.place.rect
        {
            let rect = Rectangle::new((x, y).into(), crate::shape::geometry(w).size);
            self.returns_home(w, rect, sessions::rect_from(entry.place.room));
            sessions::with(w, |s| s.is_returned = true);
        }
        if entry.is_aside() {
            return None;
        }
        let rank = self.restore.rank(&app, name.as_ref());
        sessions::with(w, |s| s.rank = rank);
        Some(entry)
    }

    /// Whether such a window takes the keyboard as it shows.
    pub fn restore_takes_keyboard(&mut self, w: &Window, entry: &Entry) -> bool {
        if !entry.had_keyboard || !self.may_have_keyboard(w) {
            return false;
        }
        let is_key_down = self.is_key_down();
        if is_key_down {
            self.restore.keyboard_for = Some(w.clone());
        }
        !is_key_down
    }

    fn may_have_keyboard(&self, w: &Window) -> bool {
        let is_elsewhere = self.activation.presses.commands() != self.restore.commands;
        w.toplevel().is_some_and(|t| t.alive()) && !is_elsewhere && matches!(self.keyboard_window(), Ok(None))
    }

    fn is_key_down(&self) -> bool {
        self.seat.get_keyboard().is_some_and(|k| !k.pressed_keys().is_empty())
    }

    /// A window that came back goes directly under the lowest of those that were in
    /// front of it, or that the person has opened or used since. A dialog goes by
    /// its window.
    pub fn restore_stack(&mut self, w: &Window) {
        let rank_of = |w: &Window| sessions::with(&dialogs::root_of(w), |s| s.rank).flatten();
        let Some(rank) = rank_of(w) else { return };
        let others: Vec<Window> = self.space.elements().filter(|o| *o != w).cloned().collect();
        let Some(above) = others.iter().position(|o| rank_of(o).is_none_or(|r| r < rank)) else { return };
        match others[..above].last() {
            Some(under) => self.space.raise_element_above(w, under, false),
            None => self.space.lower_element(w),
        }
    }

    /// The app that a window is of, for the person; None: a program by itself.
    fn app_of_window(&self, w: &Window) -> Option<String> {
        match self.which_of(w.toplevel()?.wl_surface())? {
            Which::App(id) => Some(id),
            Which::Program(_) => None,
        }
    }

    /// What is written of a window: None of a dialog, of what is no app's, and of
    /// one without a name if its app names others.
    fn entry_of(&self, w: &Window, name: Option<Name>, had_keyboard: bool) -> Option<Entry> {
        let app = sessions::with(w, |s| s.app.clone()).flatten()?;
        // (Its program may have ended already, and its connection with it.)
        let client = w.toplevel()?.wl_surface().client();
        if name.is_none() && client.is_some_and(|c| self.sessions.are_used_by(&c.id())) {
            return None;
        }
        Some(Entry { app, name, place: self.place_now(w)?, had_keyboard, aside: None, is_taken: false })
    }

    /// The window that has the keyboard, or gets it back: from the desktop's own
    /// question on the end, say, or from the lock.
    fn window_with_keyboard(&self) -> Option<Window> {
        let had = self.keyboard_had();
        let w = had.iter().chain(self.feed_focused()).find_map(|s| self.window_for_surface(s))?;
        Some(dialogs::root_of(&w))
    }

    /// The windows that are open, from the front to the back.
    fn entries_open(&self) -> Vec<Entry> {
        let focus = self.window_with_keyboard();
        self.space.elements().rev().filter_map(|w| self.entry_of(w, sessions::name_of(w), focus.as_ref() == Some(w))).collect()
    }

    /// What is to be written, with these beside the open ones.
    pub fn kept_now(&self, went: impl IntoIterator<Item = Entry>) -> Kept {
        let is_on = self.restore.is_on();
        let open = || self.entries_open().into_iter().chain(went).collect();
        let entries = if is_on { self.restore.entries.kept(open()) } else { Vec::new() };
        Kept { places: self.sessions.places().clone(), entries, is_on }
    }

    /// Nothing is written but by the end itself.
    pub fn is_ending(&self) -> bool {
        self.restore.pause.is_some()
    }

    /// The person asked for a window to be closed.
    pub fn closed_by_person(&mut self, w: &Window) {
        let now = self.restore.now();
        sessions::with(w, |s| s.closed = Some(now));
    }

    /// A window goes for good, while it is still in the list of those shown.
    pub fn restore_window_goes(&mut self, w: &Window) {
        let now = self.restore.now();
        self.restore.keyboard_for.take_if(|k| k == w);
        let Some((app, name, closed)) = sessions::with(w, |s| (s.app.clone(), s.last_name(), s.closed)) else { return };
        let had_keyboard = self.window_with_keyboard().as_ref() == Some(w);
        if closed.is_some_and(|at| now < at + CLOSES) {
            // (One that came as the session was to end has its entry still.)
            if let Some(app) = app {
                self.restore.entries.is_here(&app, name.as_ref());
            }
        } else if let Some(entry) = self.entry_of(w, name, had_keyboard) {
            self.restore.went.push(entry, now);
        }
    }

    /// The session ends, and this is told before anything of it does. `is_final`:
    /// the word cannot be taken back.
    pub fn end_told(&mut self, by: &str, is_final: bool, answer: Answer) {
        let now = self.restore.now();
        if self.restore.pause.is_none() {
            tracing::info!("the session ends, by {by}: what is open is written");
            let kept = self.kept_at_end(false);
            self.restore.pause = Some(Pause { kept, answers: Vec::new(), until: now + STAYS, is_final });
            self.end_written();
        }
        if let Some(p) = &mut self.restore.pause {
            if is_final && !p.is_final {
                (p.until, p.is_final) = (now + STAYS, true);
            }
            p.answers.push(answer);
        }
        self.restore.is_changed = true;
        self.end_answered();
    }

    /// The word is taken back: nothing was ended by it.
    pub fn end_taken_back(&mut self) {
        // (A word that cannot be taken back came too.)
        if self.restore.pause.as_ref().is_some_and(|p| !p.is_final) {
            tracing::info!("the session goes on");
            self.end_is_over(false);
        }
    }

    /// The end that was told: what is open, and then that it was on purpose, while
    /// there is time for it.
    fn end_written(&mut self) {
        let Some(p) = &self.restore.pause else { return };
        let mut kept = self.as_wanted(p.kept.clone());
        kept.is_on = self.restore.is_on();
        self.sessions.write(kept);
        self.guard_ends();
    }

    fn guard_ends(&self) {
        if self.restore.guard.is_some() {
            self.sessions.guard_written(&Guard::at_end());
        }
    }

    /// By the person's setting, and their word on this end.
    fn as_wanted(&self, mut kept: Kept) -> Kept {
        if self.restore.keeps_open == Some(false) || !self.restore.is_on() {
            kept.entries.clear();
        }
        kept
    }

    /// Whoever told the end is answered once all of it is on the disk.
    fn end_answered(&mut self) {
        if let Some(p) = &mut self.restore.pause
            && !self.sessions.is_writing()
        {
            p.answers.drain(..).for_each(|answer| answer());
        }
    }

    /// The end did not come, or was taken back. `goes_on`: some windows went.
    fn end_is_over(&mut self, goes_on: bool) {
        let Some(p) = self.restore.pause.take() else { return };
        let open = self.entries_open();
        let were = self.as_wanted(p.kept).entries;
        let r = &mut self.restore;
        r.keeps_open = None;
        // (Nobody could be started meanwhile.)
        r.entries.begins(r.now());
        for e in &open {
            r.entries.is_here(&e.app, e.name.as_ref());
        }
        if goes_on {
            r.entries.went(were, &open, date());
        }
        r.is_changed = true;
        // It runs on: the marks are there again.
        self.guard_given();
        self.sessions.changed();
    }

    /// `is_untold`: the compositor itself was asked to stop, and knew of no end.
    fn kept_at_end(&mut self, is_untold: bool) -> Kept {
        self.places_noted(true);
        let (now, is_there) = (self.restore.now(), self.apps_there());
        let went = self.restore.went.at(now).filter(|e| is_untold && !is_there(&e.app)).cloned();
        let mut kept = self.kept_now(went);
        // (What is still to come of an offer that they took comes back like the rest.)
        for e in kept.entries.iter_mut().filter(|e| e.is_taken) {
            (e.aside, e.is_taken) = (None, false);
        }
        kept
    }

    /// The compositor ends. `is_asked`: it was told to, and has no fault.
    pub fn restore_ends(&mut self, is_asked: bool) {
        // (A record that is not read yet: it would be written over.)
        if let Some(opened) = self.sessions.opened(record::LAST) {
            self.record_opened(opened, true);
        }
        if self.restore.pause.is_some() {
            // (An end that was told is written, unless that failed.)
            if self.sessions.has_failed() {
                self.end_written();
            }
        } else {
            let kept = self.kept_at_end(is_asked);
            let kept = self.as_wanted(kept);
            self.sessions.write(kept);
            if is_asked {
                self.guard_ends();
            }
        }
        self.sessions.end();
        if let Some(p) = self.restore.pause.take() {
            p.answers.into_iter().for_each(|answer| answer());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_has_six_words() {
        let said = |line: &str| serde_json::from_str::<Say>(line).ok();
        assert_eq!(said(r#"{"restore":"started","id":"a.b"}"#), Some(Say::Started("a.b".into())));
        assert_eq!(said(r#"{"restore":"failed","id":"a.b"}"#), Some(Say::Failed("a.b".into())));
        assert_eq!(said(r#"{"restore":"open"}"#), Some(Say::Open));
        assert_eq!(said(r#"{"restore":"dismiss"}"#), Some(Say::Dismiss));
        assert_eq!(said(r#"{"restore":"setting","on":false}"#), Some(Say::Setting(false)));
        assert_eq!(said(r#"{"restore":"end","on":true}"#), Some(Say::End(true)));
        for bad in [
            r#"{"restore":"started"}"#,
            r#"{"restore":"open","id":"a.b"}"#,
            r#"{"restore":"dismiss","on":true}"#,
            r#"{"restore":"setting"}"#,
            r#"{"restore":"end","on":1}"#,
            r#"{"restore":"end","id":"a.b","on":true}"#,
            r#"{"restore":"now"}"#,
            r#"{"id":"a.b","on":true}"#,
        ] {
            assert_eq!(said(bad), None, "{bad}");
        }
    }
}
