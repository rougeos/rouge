//! The windows of the last session come back (T426, D242;
//! kit/docs/proposals/restoring-apps.md, "Coming back" and "When the session
//! ends"). Which ones, and when, is entries.rs's; here is what the compositor
//! does with that: it reads the last record before its first picture, tells the
//! desktop's program which apps to start (feed.rs), puts each window back into
//! its order, and has it all written, for the last time as the session ends.
//!
//! - **The record is waited for** `FIRST` before the first picture. One that comes
//!   later gives its places, and its windows are set aside: nothing comes back into
//!   the middle of what the person has begun.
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
//!   that opens. No window that comes back asks for attention. What the person's own press opened comes forward as ever.
//! - **An end that is told** (ending.rs): what is open is written there and then,
//!   and whoever told it is answered once it is on the disk. From then on nothing
//!   changes in it, whatever goes, and no app is started. If the compositor is still
//!   there `STAYS` after a word that cannot be taken back, it goes on, and sets aside
//!   the windows that went meanwhile.
//! - **An end that nobody told** (the compositor alone is asked to stop): an app that
//!   went in the last `GOES` counts as open, unless the person was seen to close its
//!   window. One that they quit themselves by its own menu comes back once, by that.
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
    entries::{Entries, Entry, Name, Verdict},
    guard::Guard,
    record::{self, Kept, Opened},
    sessions,
    state::Comp,
};

/// How long the first picture waits for the record.
pub const FIRST: Duration = Duration::from_millis(100);
/// How long after the last window came back a fault is still one of the restore.
const SETTLES: Duration = Duration::from_secs(60);
const GOES: Duration = Duration::from_secs(5);
const STAYS: Duration = Duration::from_secs(10);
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
    open: Vec<Entry>,
    answers: Vec<Answer>,
    /// When it is over by itself. None: it can be taken back.
    until: Option<Duration>,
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
    went: Vec<(Duration, Entry)>,
    /// The person's presses that asked for something, up to when this began.
    commands: u64,
    /// The window that is to have the keyboard once no key is down.
    keyboard_for: Option<Window>,
    pause: Option<Pause>,
    timer: Option<(Duration, RegistrationToken)>,
    /// Something of it changed in this turn of the loop.
    is_changed: bool,
    /// What the desktop's program was told last.
    told: serde_json::Value,
    /// Shift was down as the person signed in.
    pub is_held_off: bool,
    /// How many times faster than the clock its time runs: 1 but in the check.
    pub speed: Option<u32>,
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
        match self.sessions.opened(FIRST) {
            Some(opened) => self.record_opened(opened, false),
            None if self.sessions.is_kept() => {
                tracing::warn!("the last session's record is not read after {} ms: no app is opened by itself this time", FIRST.as_millis());
            }
            None => {}
        }
    }

    /// The thread of the record says that it has read or written something.
    pub fn record_told(&mut self) {
        if self.restore.has_begun
            && let Some(opened) = self.sessions.opened(Duration::ZERO)
        {
            self.record_opened(opened, true);
        }
        self.end_answered();
        self.restore.is_changed = true;
    }

    fn record_opened(&mut self, Opened { kept, verdict, guard }: Opened, is_late: bool) {
        let Kept { places, entries, is_on } = kept;
        self.sessions.places_read(places);
        let r = &mut self.restore;
        let verdict = if is_late || r.is_held_off { Verdict::SetAside } else { verdict };
        let is_on = *r.is_on.get_or_insert(is_on);
        r.order = entries.iter().map(|e| (e.app.clone(), e.name.clone())).collect();
        r.entries = Entries::from_disk(if is_on { entries } else { Vec::new() }, verdict, date(), r.now());
        // (With nothing to come back the mark goes at once.)
        (r.guard, r.settles, r.commands) = (guard, Some(r.now()), self.activation.presses.commands());
        if r.entries.is_under_way() {
            tracing::info!("the apps of the last session come back");
        } else if !r.entries.offered().is_empty() {
            tracing::info!("the apps of the last session are offered");
        }
        // (The session ends already: what is open could not be written before.)
        if self.restore.pause.is_some() {
            let kept = self.kept_at_end(false);
            self.sessions.write(kept);
        }
        self.restore_follow();
    }

    /// After each turn of the loop.
    pub fn restore_turn(&mut self) {
        if std::mem::take(&mut self.restore.is_changed) {
            self.restore_follow();
        }
        let Some(w) = self.restore.keyboard_for.take() else { return };
        if !self.may_have_keyboard(&w) {
            return;
        }
        if self.is_key_down() {
            self.restore.keyboard_for = Some(w);
        } else {
            self.focus_window(&w);
        }
    }

    fn restore_follow(&mut self) {
        let r = &mut self.restore;
        let now = r.now();
        if r.pause.as_ref().is_some_and(|p| p.until.is_some_and(|until| now >= until)) {
            tracing::warn!("the session was to end and has not: what is open is kept again");
            return self.end_is_over(true);
        }
        if r.pause.is_none() && r.entries.follow(now, date()) {
            self.sessions.changed();
        }
        let r = &mut self.restore;
        r.settles = if r.entries.is_under_way() { None } else { r.settles.or(Some(now + SETTLES)) };
        let is_restoring = r.settles.is_none_or(|at| now < at);
        if let Some(g) = &mut r.guard
            && g.restores(is_restoring)
        {
            self.sessions.guard_written(g);
        }
        let ends = r.pause.as_ref().map(|p| p.until);
        let due = match ends {
            Some(until) => until,
            None => [r.entries.due(), r.settles.filter(|at| now < *at)].into_iter().flatten().min(),
        };
        self.restore_waits(due, now);
        let told = self.restore_told();
        if told != self.restore.told {
            self.restore.told = told;
            self.feed_restore();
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

    /// For the state line of the piece that starts them. No app is started while
    /// the guard for it is not on the disk.
    pub fn restore_told(&self) -> serde_json::Value {
        let r = &self.restore;
        let is_held = r.pause.is_some() || !self.sessions.is_guarded();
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
        for s in said {
            // (As the session ends nothing changes; the setting is for the next one.)
            let is_ending = r.pause.is_some();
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
        if entry.aside.is_some() {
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
        Some(Entry { app, name, place: self.place_now(w)?, had_keyboard, aside: None })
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
        self.restore.went.retain(|(at, _)| now < *at + GOES);
        self.restore.keyboard_for.take_if(|k| k == w);
        let Some((name, closed)) = sessions::with(w, |s| (s.last_name(), s.closed)) else { return };
        let had_keyboard = self.window_with_keyboard().as_ref() == Some(w);
        if closed.is_none_or(|at| now >= at + CLOSES)
            && let Some(entry) = self.entry_of(w, name, had_keyboard)
        {
            self.restore.went.push((now, entry));
        }
    }

    /// The session ends, and this is told before anything of it does. `is_final`:
    /// the word cannot be taken back.
    pub fn end_told(&mut self, by: &str, is_final: bool, answer: Answer) {
        let now = self.restore.now();
        if self.restore.pause.is_none() {
            tracing::info!("the session ends, by {by}: what is open is written");
            let kept = self.kept_at_end(false);
            self.restore.pause = Some(Pause { open: kept.entries.clone(), answers: Vec::new(), until: None });
            self.sessions.write(kept);
        }
        if let Some(p) = &mut self.restore.pause {
            if is_final {
                p.until.get_or_insert(now + STAYS);
            }
            p.answers.push(answer);
        }
        self.restore.is_changed = true;
        self.end_answered();
    }

    /// The word is taken back: nothing was ended by it.
    pub fn end_taken_back(&mut self) {
        // (A word that cannot be taken back came too.)
        if self.restore.pause.as_ref().is_some_and(|p| p.until.is_none()) {
            tracing::info!("the session goes on");
            self.end_is_over(false);
        }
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
        self.restore.keeps_open = None;
        let open = self.entries_open();
        let r = &mut self.restore;
        for e in &open {
            r.entries.is_here(&e.app, e.name.as_ref());
        }
        if goes_on && r.is_on() {
            r.entries.went(p.open, &open, date());
        }
        r.is_changed = true;
        self.sessions.changed();
    }

    /// `is_untold`: the compositor itself was asked to stop, and knew of no end.
    fn kept_at_end(&mut self, is_untold: bool) -> Kept {
        self.places_noted(true);
        let now = self.restore.now();
        let is_gone = |e: &Entry| !self.is_app_there(&e.app);
        let went = self.restore.went.iter().rev().filter(|(at, e)| is_untold && now < *at + GOES && is_gone(e)).map(|(_, e)| e.clone());
        let mut kept = self.kept_now(went);
        if self.restore.keeps_open == Some(false) {
            kept.entries.clear();
        }
        kept
    }

    /// The compositor ends. `is_asked`: it was told to, and has no fault.
    pub fn restore_ends(&mut self, is_asked: bool) {
        // (A record that is not read yet: it would be written over.)
        if let Some(opened) = self.sessions.opened(record::LAST) {
            self.record_opened(opened, true);
        }
        if self.restore.pause.is_none() {
            let kept = self.kept_at_end(is_asked);
            self.sessions.write(kept);
        }
        if let Some(g) = self.restore.guard.as_mut().filter(|_| is_asked) {
            g.ends();
            self.sessions.guard_written(g);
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
