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
//! - **Where the windows were** is had as soon as it is read, before the guard is written:
//!   an app that names its windows waits for that alone (sessions.rs).
//! - **Not before the session is in front** once, with its input devices open
//!   (udev.rs): after a sign-in it starts behind the sign-in screen. That is also when
//!   it is seen whether Shift is held, which sets aside all of it, at a sign-in alone.
//! - **A window comes back if a person has seen it:** once in the session, `LEAST`
//!   points each way of it on a screen, in a picture that the display was given, and
//!   not covered by a window that says it is opaque, nor under the lock or at the sign-in screen. One that
//!   came back by itself and has not been seen since counts too, if it is that large:
//!   only what was seen got into the record. Whether a picture has anything to see
//!   in it is not asked: that would mean reading its pixels.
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
//! - **An app that asks which of its windows come back** (waiting.rs) is answered once
//!   that is decided: the record is read, and if anything is to come back the guard says
//!   so on the disk, which it does not before the session has been in front. It waits for
//!   `LATE` at the most, and is told of none then: the desktop's program starts it in its
//!   turn, and it can ask again.
//! - **An app that asks which of its windows may still come** (T1771), so that it can forget
//!   what it keeps for the others, is told all that are open, shown or not, and all that disk.rs
//!   says (`may_come`). It has no turn by that. "Nobody knows" is the answer for a session
//!   that was not known as the app came, too: its windows may be in a record that is
//!   somewhere else.
//! - **An end that is told** (ending.rs, login.rs): what is open is written there and
//!   then, and that the end was on purpose (guard.rs), and whoever told it is answered
//!   once both are on the disk, or once they wait no longer. From then on nothing
//!   changes in it, whatever goes, and no app is started. Only the person's own word on
//!   it still counts, and another word of an end, which adds what opened since. What the
//!   apps and the desktop's program say meanwhile is taken as ever, for the case that the
//!   session goes on. If the compositor is still there `STAYS` after the last word, it
//!   goes on, and sets aside the windows that went meanwhile.
//! - **An end that nobody told** (the compositor alone is asked to stop): an app that
//!   went in the last `GOES` counts as open, however it ended, with what of its was still
//!   to come, unless the person was seen to close its window. One that they quit
//!   themselves by its own menu, or that ended by a fault, comes back once, by that.
//!   (An end of ours is always told, or is the compositor's alone. In one that is
//!   neither, and takes longer than the time between two writes, what went early is
//!   written as gone.)
//! - **One clock:** the date is that of the start with our own time since, so that a
//!   clock that is set meanwhile changes nothing here.
//! - **What is written of all this,** and when, is disk.rs's.
//! - **The windows' pictures** (restart_pictures.rs) are taken as the login service says
//!   that the machine restarts or shuts down, and at no other end. No app is started
//!   before those of the last session are read and gone from the disk.
//! - **The desktop's program says back** (`Say`) which app it has started and which
//!   it could not, and what the person wants: the offer opened or dismissed, the
//!   setting, and whether the end that is coming keeps the open windows. That last
//!   word stands until another, until an end is taken back, or for `STAYS` if none comes.

use std::{
    collections::BTreeSet,
    sync::atomic::Ordering,
    time::{Duration, Instant, SystemTime},
};

use smithay::{
    backend::renderer::element::{Id, RenderElementStates},
    desktop::Window,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{Client, Resource},
    },
    utils::{Logical, Rectangle, Size},
    wayland::compositor::{TraversalAction, with_surface_tree_downward},
};

use crate::{
    apps::{self, Which},
    dialogs,
    disk::{self, Disk, End, State, Wanted},
    entries::{Entries, Entry, Name, Verdict, Went},
    guard::Started,
    record::{self, Kept, Opened, Record},
    screens::ScreenId,
    sessions,
    state::{ClientState, Comp},
    waiting::{self, HeldQuestion, Question},
};

/// How long the first picture waits for the record.
pub const FIRST: Duration = Duration::from_millis(100);
/// How long after the session came to the front it may still come.
pub const LATE: Duration = Duration::from_secs(5);
/// How long after the last window came back a fault is still one of the restore.
const SETTLES: Duration = Duration::from_secs(60);
/// How long an end that was told may take. All of a person's programs have 30 s
/// together to end (specs/34-session.md, section 5), and before that the login
/// service waits for 5 s at the most: past both there is none.
const STAYS: Duration = Duration::from_secs(45);
/// For how long a window counts as closed by the person after they asked for it:
/// its app may ask them something first.
const CLOSES: Duration = Duration::from_secs(60);
/// The least of a window, in points each way, that a person can use.
const LEAST: i32 = 50;

fn is_usable(size: Size<i32, Logical>) -> bool {
    size.w >= LEAST && size.h >= LEAST
}

/// Whether so much of a window is in sight: `on` is the part of it on a screen, by where it
/// stands, and `drawn` how many of the frame's pixels show its surfaces, which is less where
/// others cover them. (A pixel less each way: a scale may round down.)
fn is_in_sight(on: Size<i32, Logical>, drawn: usize, scale: f64) -> bool {
    let side = (f64::from(LEAST) * scale).floor();
    is_usable(on) && drawn as f64 >= side * side
}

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

#[derive(Default)]
pub struct Restore {
    entries: Entries,
    /// None: nothing is kept on the disk.
    record: Option<Record>,
    /// The date as the compositor started, in seconds since 1970, and when that was.
    started: (u64, Duration),
    disk: Disk,
    /// The person's setting. None: nobody has said it yet.
    is_on: Option<bool>,
    /// Their word on the end that is coming, and until when it has to come.
    keeps_open: Option<(Duration, bool)>,
    /// The last session's windows, from the front to the back.
    order: Vec<(String, Option<Name>)>,
    /// The first picture has not waited any longer.
    has_begun: bool,
    /// Apps come back, as this was last looked at, and when the last one has settled.
    is_under_way: bool,
    settles: Duration,
    went: Went,
    /// The session has been in front, and its input devices open.
    is_in_front: bool,
    /// Since when.
    began: Duration,
    /// The person's presses that asked for something, up to then.
    commands: u64,
    /// The window that is to have the keyboard once no key is down.
    keyboard_for: Option<Window>,
    end: End,
    /// Who told it, each with the time until which they wait.
    answers: Vec<(Duration, Answer)>,
    /// The apps that ask what comes back, each with the time until which it waits.
    questions: Vec<(Duration, Question)>,
    /// And those that ask what may still come.
    held_questions: Vec<(Duration, HeldQuestion)>,
    /// That was decided, as the session last went on.
    is_decided: bool,
    /// When it is over by itself.
    ends_until: Duration,
    /// An order of the desktop's stands (closing.rs): the end does not expire by itself.
    pub stands: bool,
    /// It cannot be taken back.
    is_final: bool,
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

    /// `date`: that of now.
    pub fn start(&mut self, record: Option<Record>, date: u64) {
        (self.record, self.started) = (record, (date, self.now()));
    }

    fn date_at(&self, now: Duration) -> u64 {
        self.started.0 + now.saturating_sub(self.started.1).as_secs()
    }

    /// Whether an app may start by itself, or has, and the last one has not settled.
    fn is_restoring(&self) -> bool {
        self.is_under_way || self.now() < self.settles
    }

    pub fn is_kept(&self) -> bool {
        self.record.is_some()
    }

    /// What is to be written is (sessions.rs has the timer for it).
    pub fn tries(&mut self) {
        self.disk.tries();
        self.is_changed = true;
    }

    /// Something is to be read or written yet.
    pub fn is_busy(&self) -> bool {
        self.is_kept() && (self.is_changed || self.disk.is_writing() || !self.disk.is_read())
    }

    pub fn is_ending(&self) -> bool {
        self.end != End::No
    }

    /// Whether it is decided what comes back, so that an app can be told of its own. As
    /// an end is told: whether it was.
    fn decides(&mut self) -> bool {
        if !self.is_ending() {
            let is_guarded = !self.entries.is_under_way() || self.disk.may_start(&End::No);
            self.is_decided = !self.is_kept() || (self.disk.is_read() && is_guarded);
        }
        self.is_decided
    }

    /// The app calls a window by another name (sessions.rs), and it may be one that is
    /// to come back.
    pub fn renames(&mut self, app: &str, session: &str, old: &str, name: &str) {
        self.entries.rename(app, session, old, name);
        let of_app = self.order.iter_mut().filter(|(a, _)| a == app).filter_map(|(_, n)| n.as_mut());
        for n in of_app.filter(|n| n.session == session && n.name == old) {
            name.clone_into(&mut n.name);
        }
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
        if self.record_opened(FIRST, false) {
            self.restore_follow();
        } else if self.restore.is_kept() {
            self.places_opened();
            tracing::warn!("the last session's record is not read after {} ms", FIRST.as_millis());
        }
        // (With no record, nothing names them: they go.)
        if !self.restore.is_kept() {
            self.restart_pictures.read(Vec::new(), (0, 0));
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
        r.is_changed |= r.is_kept();
        r.entries.begins(r.began);
        if !r.is_held_off {
            return;
        }
        tracing::info!("Shift is held at the sign-in: no app is opened by itself this time");
        if r.entries.set_aside(r.date_at(r.began)) {
            r.tries();
        }
    }

    /// The thread of the record says that it has read or written something.
    pub fn record_told(&mut self) {
        if self.restore.has_begun {
            self.places_opened();
            self.record_opened(Duration::ZERO, false);
        }
        self.record_wrote(Duration::ZERO);
        self.restore.is_changed = true;
    }

    /// What became of the last write. Whether nothing is being written any more.
    fn record_wrote(&mut self, within: Duration) -> bool {
        let r = &mut self.restore;
        if !r.disk.is_writing() {
            return true;
        }
        let Some(became) = r.record.as_ref().and_then(|record| record.wrote(within)) else { return false };
        r.disk.wrote(became);
        let date = r.date_at(r.now());
        if r.disk.is_unguarded() && r.entries.set_aside_but_taken(date) {
            self.sessions.changed();
        }
        true
    }

    /// Where the windows were, if that is read by now.
    fn places_opened(&mut self) {
        if let Some(places) = self.restore.record.as_ref().and_then(Record::places) {
            self.sessions.places_read(places);
        }
    }

    /// Whether the last session's record was had now: once, and if it is read by then.
    /// `is_last`: the compositor ends.
    fn record_opened(&mut self, within: Duration, is_last: bool) -> bool {
        let r = &self.restore;
        let Some(Opened { kept, is_lost, start }) = r.record.as_ref().filter(|_| !r.disk.is_read()).and_then(|record| record.opened(within)) else { return false };
        let Started { guard, is_written, verdict } = start;
        let Kept { entries, is_on, .. } = kept.clone().unwrap_or_default();
        self.places_opened();
        let is_nothing_done = self.windows().next().is_none() && self.activation.presses.commands() == self.restore.commands;
        let r = &mut self.restore;
        let now = r.now();
        let date = r.date_at(now);
        let is_in_time = !r.is_in_front || (is_nothing_done && now < r.began + LATE);
        // (As the session ends nothing is set aside that was not.)
        let is_as_it_was = is_last || (is_in_time && !r.is_held_off);
        let is_on = *r.is_on.get_or_insert(is_on);
        r.order = entries.iter().map(|e| (e.app.clone(), e.name.clone())).collect();
        let entries = if is_on { entries } else { Vec::new() };
        let mut of_last = Entries::from_disk(entries.clone(), verdict, date, now);
        r.entries = Entries::from_disk(entries, if is_as_it_was { verdict } else { Verdict::SetAside }, date, now);
        r.disk.opened(kept, guard, is_written);
        r.disk.is_lost = is_lost;
        r.tries();
        // Those that come back by themselves want their picture; the others' go. With Shift
        // held or the setting off that is none of them.
        let wanted = r.entries.all().iter().filter(|e| !e.is_aside() && !r.is_held_off).filter_map(|e| e.picture).collect();
        let most = self.picture_most();
        self.restart_pictures.read(wanted, most);
        let r = &mut self.restore;
        // (All of them, seen or not: each that is here is not to come again.)
        let open = self.entries_of(|_| true);
        let r = &mut self.restore;
        r.entries.are_here(&open, now);
        // (The session ends already: what was open then could not be written before, and
        // what the last one left comes back the next time.)
        if let End::Told(then) = &mut r.end {
            of_last.are_here(&then.entries, now);
            then.entries = of_last.kept(std::mem::take(&mut then.entries));
            then.places = self.sessions.places().clone();
        }
        if r.entries.is_under_way() {
            tracing::info!("the apps of the last session come back");
        } else if !r.entries.offered().is_empty() {
            tracing::info!("the apps of the last session are offered");
        }
        true
    }

    /// The pictures' thread has said something: what waits for it is looked at again.
    pub fn restore_changed(&mut self) {
        self.restore.is_changed = true;
    }

    /// Frees the pictures of the windows that are here, or will not come.
    pub fn pictures_follow(&mut self) {
        self.restart_pictures.follow(self.restore.entries.all());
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
        if self.restore.is_ending() && !self.restore.stands && now >= self.restore.ends_until {
            tracing::warn!("the session was to end and has not: what is open is kept again");
            self.end_is_over(true);
        }
        self.pictures_follow();
        self.questions_answered(now);
        self.held_answered(now);
        let r = &mut self.restore;
        let date = r.date_at(now);
        if !r.is_ending() && r.is_in_front {
            if r.entries.follow(now, date) {
                self.sessions.changed();
            }
            let is_under_way = r.entries.is_under_way();
            if is_under_way || r.is_under_way {
                r.settles = now + SETTLES;
            }
            r.is_under_way = is_under_way;
        }
        self.disk_follows(now);
        let r = &self.restore;
        let of_who_waits = r.answers.iter().map(|(until, _)| *until).chain(r.questions.iter().map(|(until, _)| *until));
        let of_who_waits = of_who_waits.chain(r.held_questions.iter().map(|(until, _)| *until));
        let of_its_own = if r.is_ending() {
            [(!r.stands).then_some(r.ends_until), None]
        } else {
            [r.entries.due().filter(|_| r.is_in_front), Some(r.settles).filter(|at| now < *at)]
        };
        let of_pictures = self.restart_pictures.due(Instant::now()).filter(|_| !r.answers.is_empty()).map(|at| now + at.saturating_duration_since(Instant::now()) * r.speed.unwrap_or(1));
        let due = of_who_waits.chain(of_its_own.into_iter().flatten()).chain(of_pictures).min();
        self.restore_waits(due, now);
        let told = self.restore_told();
        if told != self.restore.told {
            self.restore.told = told;
            self.feed_restore();
        }
    }

    /// What is so now, for what the disk should say (disk.rs).
    fn wanted(&self) -> Wanted {
        let r = &self.restore;
        let is_restoring = r.is_restoring();
        // (What an end that was told keeps is known.)
        let is_looked_at = !matches!(r.end, End::Told(_)) && r.disk.is_record_due(&r.end, is_restoring);
        disk::wanted(&State {
            places: self.sessions.places(),
            open: if is_looked_at { self.entries_open() } else { Vec::new() },
            entries: &r.entries,
            is_on: r.is_on(),
            keeps_open: r.keeps_open.map(|(_, on)| on),
            end: &r.end,
            is_restoring,
            disk: &r.disk,
        })
    }

    /// The next write, if there is one; and whoever told an end is answered once all of
    /// it is on the disk, or once they wait no longer.
    fn disk_follows(&mut self, now: Duration) {
        let is_told = if self.restore.is_kept() {
            let r = &self.restore;
            if !r.is_ending() && r.disk.is_record_due(&r.end, r.is_restoring()) {
                self.places_noted(false);
            }
            let wanted = self.wanted();
            self.disk_given(&wanted);
            self.restore.disk.says(&wanted)
        } else {
            true
        };
        let is_told = is_told && self.restart_pictures.due(Instant::now()).is_none();
        let r = &mut self.restore;
        for (_, answer) in r.answers.extract_if(.., |(until, _)| is_told || now >= *until) {
            answer();
        }
    }

    /// Whether anything is written now.
    fn disk_given(&mut self, wanted: &Wanted) -> bool {
        let r = &mut self.restore;
        let Some((record, write)) = r.record.as_ref().zip(r.disk.gives(wanted)) else { return false };
        record.write(write);
        true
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

    /// For the state line of the piece that starts them. No app is started before the
    /// guard for it is on the disk, or cannot be written (disk.rs).
    pub fn restore_told(&self) -> serde_json::Value {
        let r = &self.restore;
        // (No app before the last session's pictures are gone from the disk.)
        let may_start = r.is_in_front && r.disk.may_start(&r.end) && !self.restart_pictures.is_reading();
        let starts = if may_start { r.entries.starts() } else { Vec::new() };
        serde_json::json!({ "on": r.is_on(), "start": starts, "offer": r.entries.offered() })
    }

    /// For the check (control.rs, `places`).
    pub fn restore_report(&self) -> serde_json::Value {
        let r = &self.restore;
        serde_json::json!({
            "told": self.restore_told(),
            "guard": r.disk.guard(),
            "coming": r.entries.kept(Vec::new()),
            "ends": r.is_ending(),
        })
    }

    /// What the desktop's program said.
    pub fn restore_said(&mut self, said: Vec<Say>) {
        if said.is_empty() {
            return;
        }
        let commands = self.activation.presses.commands();
        // The setting off: no picture is wanted any more, on the disk or in memory. The box
        // without its tick, said after the end was: what was taken for it goes.
        if said.contains(&Say::Setting(false)) {
            self.restart_pictures.forget();
        }
        if self.restore.is_ending() && said.contains(&Say::End(false)) {
            self.restart_pictures.clear();
        }
        let r = &mut self.restore;
        let now = r.now();
        // (As the session ends there is no offer to be seen.)
        let is_ending = r.is_ending();
        for s in said {
            match s {
                Say::Setting(on) => {
                    r.is_on = Some(on);
                    if !on {
                        r.entries = Entries::default();
                    }
                }
                Say::End(on) => r.keeps_open = Some((now + STAYS, on)),
                Say::Started(id) => _ = r.entries.is_started(&id, now),
                Say::Failed(id) => {
                    // (The first of them goes last: `Went::at`.)
                    for e in r.entries.ended(&id).into_iter().rev() {
                        r.went.push(e, now);
                    }
                }
                Say::Open | Say::Dismiss if is_ending => {}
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
    pub fn restore_asked(&mut self, question: Question) {
        let r = &mut self.restore;
        let now = r.now();
        if r.decides() {
            waiting::answer(&question, |app, session| r.entries.asked(app, session, now));
        } else {
            r.questions.push((now + LATE, question));
        }
        r.is_changed = true;
    }

    fn questions_answered(&mut self, now: Duration) {
        let r = &mut self.restore;
        let is_decided = r.decides();
        r.questions.retain(|(_, q)| q.is_alive());
        for (_, question) in r.questions.extract_if(.., |(until, _)| is_decided || now >= *until) {
            waiting::answer(&question, |app, session| if is_decided { r.entries.asked(app, session, now) } else { Vec::new() });
        }
    }

    /// An app asks which windows of its session may still come (waiting.rs).
    pub fn restore_held_asked(&mut self, question: HeldQuestion) {
        let r = &mut self.restore;
        r.held_questions.push((r.now() + LATE, question));
        r.is_changed = true;
    }

    fn held_answered(&mut self, now: Duration) {
        let is_read = !self.restore.is_kept() || self.restore.disk.is_read();
        let all = std::mem::take(&mut self.restore.held_questions);
        for (until, question) in all.into_iter().filter(|(_, q)| q.is_alive()) {
            if is_read || now >= until {
                waiting::answer_held(&question, |app, session| self.held(app, session));
            } else {
                self.restore.held_questions.push((until, question));
            }
        }
    }

    /// The names of all windows of the session that the app may still be told of, now or
    /// after any later start, and of those that are open. None: nobody knows.
    fn held(&self, app: &str, session: &str) -> Option<BTreeSet<String>> {
        let r = &self.restore;
        if !self.sessions.was_known(app, session) {
            return None;
        }
        let may_come = disk::may_come(&r.entries, r.went.at(r.now()), &r.end, &r.disk)?;
        let its = may_come.into_iter().filter(|e| e.is_of(app, session, None)).filter_map(|e| e.name.as_ref());
        Some(its.map(|n| n.name.clone()).chain(self.session_names(app, session)).collect())
    }

    /// It has brought those that it brings, of those that it was told.
    pub fn restore_answered(&mut self, app: &str, session: &str, told: &[String]) {
        let is_made = |name: &str| self.sessions.has_window(session, name);
        if self.restore.entries.answered(app, session, told, is_made) {
            self.restore.is_changed = true;
            self.sessions.changed();
        }
    }

    /// The app has a window of its forgotten, or (`name` is None) a session.
    pub fn restore_forgets(&mut self, app: &str, session: &str, name: Option<&str>) {
        self.restore.went.leave(|e| e.is_of(app, session, name));
        self.restore.is_changed |= self.restore.entries.forget(app, session, name);
    }

    /// A window is about to show: its entry, if it is one that comes back by
    /// itself. One that the person had set aside and opens is like any other.
    pub fn restore_comes(&mut self, w: &Window) -> Option<Entry> {
        let app = self.app_of_window(w);
        sessions::with(w, |s| s.app.clone_from(&app));
        if dialogs::parent_of(w).is_some() {
            return None;
        }
        let app = app?;
        let (name, now) = (sessions::name_of(w), self.restore.now());
        self.restore.is_changed = true;
        self.restore.went.comes(&app, name.as_ref());
        let entry = self.restore.entries.is_here(&app, name.as_ref(), now)?;
        // (Before the frame that shows the window.)
        self.pictures_follow();
        // (One with a name has it back already, unless its place had to go for another's.)
        if sessions::with(w, |s| s.is_returned) != Some(true)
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
        sessions::with(w, |s| (s.rank, s.is_brought) = (rank, true));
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
        let others: Vec<Window> = self.space.of(self.space.away(w)).filter(|o| *o != w).cloned().collect();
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
    /// one without a name if its app has named another.
    fn entry_of(&self, w: &Window, name: Option<Name>, had_keyboard: bool) -> Option<Entry> {
        let app = sessions::with(w, |s| s.app.clone()).flatten()?;
        // (Its program may have ended already, and its connection with it.)
        let client = w.toplevel()?.wl_surface().client();
        let has_named = |c: &Client| c.get_data::<ClientState>().is_some_and(|c| c.has_named.load(Ordering::Relaxed));
        if name.is_none() && client.as_ref().is_some_and(has_named) {
            return None;
        }
        Some(Entry { app, name, place: self.place_now(w)?, desktop: self.desktop_position(w), had_keyboard, aside: None, is_taken: false, picture: None })
    }

    /// The window that has the keyboard, or gets it back: from the desktop's own
    /// question on the end, say, or from the lock.
    fn window_with_keyboard(&self) -> Option<Window> {
        let had = self.keyboard_had();
        let w = had.iter().chain(self.feed_focused()).find_map(|s| self.window_for_surface(s))?;
        Some(dialogs::root_of(&w))
    }

    /// The windows that are open and would come back, on every desktop, those in sight first,
    /// from the front to the back.
    fn entries_open(&self) -> Vec<Entry> {
        self.entries_of(is_to_come_back)
    }

    /// The same of those open windows that `which` takes.
    fn entries_of(&self, which: fn(&Window) -> bool) -> Vec<Entry> {
        let focus = self.window_with_keyboard();
        let name_of = |w: &Window| sessions::with(w, |s| s.last_name()).flatten();
        self.windows().rev().filter(|w| which(w)).filter_map(|w| self.entry_of(w, name_of(w), focus.as_ref() == Some(w))).collect()
    }

    /// A frame of `screen` with something new in it was given to the display: which windows a
    /// person sees in it for the first time. One that was seen is not asked about again.
    pub fn note_seen(&mut self, screen: ScreenId, states: &RenderElementStates) {
        // (While the desktops slide past, a window is not where it is said to stand.)
        if !self.restore.is_kept() || self.lock.is_shut() || self.lock.is_greeter || self.screens[screen].row.goes() {
            return;
        }
        let output = self.output_rect(screen);
        let scale = self.screens[screen].output.current_scale().fractional_scale();
        let mut is_new = false;
        for w in self.windows_shown(screen) {
            // (One that still grows into its place is drawn as a picture of itself, whatever
            // covers it: the frames at rest after that say.)
            if sessions::with(w, |s| s.is_seen) != Some(false) || self.entering.runs(crate::state::win_id(w)) {
                continue;
            }
            let (Some(loc), Some(toplevel)) = (self.space.element_location(w), w.toplevel()) else { continue };
            let rect = Rectangle::new(loc + self.mode_offset(w), crate::shape::geometry(w).size);
            let Some(on) = rect.intersection(output) else { continue };
            // Its own surfaces and its subsurfaces: no popup, and nothing of ours around it.
            let mut drawn = 0;
            with_surface_tree_downward(
                toplevel.wl_surface(),
                (),
                |_, _, _| TraversalAction::DoChildren(()),
                |s, _, _| drawn += states.element_render_state(Id::from_wayland_resource(s)).map_or(0, |e| e.visible_area),
                |_, _, _| true,
            );
            if is_in_sight(on.size, drawn, scale) {
                sessions::with(w, |s| s.is_seen = true);
                is_new = true;
            }
        }
        // (However many: the record is written once, a moment later.)
        if is_new {
            self.sessions.changed();
        }
    }

    /// The person asked for a window to be closed.
    pub fn closed_by_person(&mut self, w: &Window) {
        let now = self.restore.now();
        sessions::with(w, |s| s.closed = Some(now));
    }

    /// A window goes, for good or for now, while it is still in the list of those shown.
    pub fn restore_window_goes(&mut self, w: &Window) {
        let now = self.restore.now();
        self.restore.keyboard_for.take_if(|k| k == w);
        let Some((name, closed)) = sessions::with(w, |s| (s.last_name(), s.closed)) else { return };
        let had_keyboard = self.window_with_keyboard().as_ref() == Some(w);
        if closed.is_none_or(|at| now >= at + CLOSES)
            && is_to_come_back(w)
            && let Some(entry) = self.entry_of(w, name, had_keyboard)
        {
            self.restore.went.push(entry, now);
        }
    }

    /// The session ends, and this is told before anything of it does. `is_final`:
    /// the word cannot be taken back. `within`: for how long who tells it waits.
    pub fn end_told(&mut self, by: &str, is_final: bool, within: Duration, answer: Answer) {
        let now = self.restore.now();
        self.places_noted(true);
        let open = self.entries_open();
        // Only the login service's word can be taken back, and it alone is of a restart or a
        // shutdown (ending.rs has the sign-out's).
        let windows = if is_final { Vec::new() } else { self.entries_with_windows() };
        let (r, places) = (&mut self.restore, self.sessions.places());
        if let End::Told(then) = &mut r.end {
            then.entries = Entries::joined(std::mem::take(&mut then.entries), open);
            for k in places.all() {
                if then.places.get(&k.app, &k.session, &k.name).is_none() {
                    then.places.put(k.clone(), true, |_| false);
                }
            }
            r.is_final |= is_final;
        } else {
            tracing::info!("the session ends, by {by}: what is open is written");
            r.keeps_open.take_if(|(until, _)| now >= *until);
            r.end = End::Told(Kept { places: places.clone(), entries: r.entries.kept(open), is_on: true });
            r.is_final = is_final;
        }
        r.ends_until = now + STAYS;
        r.answers.push((now + within, answer));
        r.tries();
        if is_final || !self.restore.is_kept() {
            return;
        }
        let is_kept = self.restore.is_on() && self.restore.keeps_open.is_none_or(|(_, on)| on);
        let End::Told(mut then) = std::mem::take(&mut self.restore.end) else { return };
        if is_kept {
            self.pictures_take(&mut then.entries, &windows);
        } else {
            then.entries.iter_mut().for_each(|e| e.picture = None);
            self.restart_pictures.clear();
        }
        self.restore.end = End::Told(then);
    }

    /// The open windows that come back, each with its entry.
    fn entries_with_windows(&self) -> Vec<(Window, Entry)> {
        let name_of = |w: &Window| sessions::with(w, |s| s.last_name()).flatten();
        let all = self.windows().rev().filter(|w| is_to_come_back(w));
        all.filter_map(|w| Some((w.clone(), self.entry_of(w, name_of(w), false)?))).collect()
    }

    /// The word is taken back: nothing was ended by it.
    pub fn end_taken_back(&mut self) {
        // (A word that cannot be taken back came too.)
        if self.restore.is_ending() && !self.restore.is_final {
            tracing::info!("the session goes on");
            self.end_is_over(false);
        }
    }

    /// The end did not come, or was taken back. `goes_on`: some windows went.
    fn end_is_over(&mut self, goes_on: bool) {
        let open = self.entries_open();
        let r = &mut self.restore;
        let End::Told(then) = std::mem::take(&mut r.end) else { return };
        r.stands = false;
        let is_kept = r.keeps_open.take().is_none_or(|(_, on)| on) && r.is_on();
        // Called off: what was taken for it goes at once.
        self.restart_pictures.clear();
        // (Nobody could be started meanwhile.)
        let now = r.now();
        r.entries.begins(now);
        if goes_on && is_kept {
            let date = r.date_at(now);
            r.entries.went(then.entries, &open, date);
        }
        r.tries();
    }

    /// The compositor ends. `is_asked`: it was told to, and has no fault.
    pub fn restore_ends(&mut self, is_asked: bool) {
        let until = Instant::now() + record::LAST;
        let left = || until.saturating_duration_since(Instant::now());
        // (A record that is not read yet: it would be written over.)
        self.record_opened(left(), true);
        if !self.restore.is_ending() {
            self.places_noted(true);
            let (now, is_there) = (self.restore.now(), self.apps_there());
            self.restore.keeps_open.take_if(|(until, _)| now >= *until);
            let went = self.restore.went.at(now).filter(|e| !is_there(&e.app)).cloned().collect();
            self.restore.end = if is_asked { End::Untold(went) } else { End::Fault };
        }
        let mut is_over = self.record_wrote(left());
        self.restore.disk.tries();
        while is_over {
            let wanted = self.wanted();
            if !self.disk_given(&wanted) {
                break;
            }
            is_over = self.record_wrote(left());
        }
        if !is_over {
            tracing::warn!("windows' places: the last ones are not on the disk after {} ms", record::LAST.as_millis());
        }
        self.restore.record = None;
        for (_, answer) in self.restore.answers.drain(..) {
            answer();
        }
    }
}

/// Whether an open window comes back: a person has seen it, or it was brought back, which only
/// one that was seen is, and is still large enough to be.
fn is_to_come_back(w: &Window) -> bool {
    sessions::with(w, |s| s.is_seen || s.is_brought && s.size().is_some_and(is_usable)).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_in_sight_with_fifty_points_each_way_of_it_drawn() {
        let on = |w, h, drawn, scale| is_in_sight((w, h).into(), drawn, scale);
        assert!(on(50, 50, 2500, 1.0) && on(300, 200, 2500, 1.0));
        assert!(!on(49, 3000, 147_000, 1.0) && !on(3000, 49, 147_000, 1.0) && !on(20, 20, 400, 1.0));
        // Covered but for less than that.
        assert!(!on(300, 200, 2499, 1.0) && !on(300, 200, 0, 1.0));
        assert!(on(50, 50, 10_000, 2.0) && !on(50, 50, 9999, 2.0));
        // 62 and a half pixels may be drawn as 62.
        assert!(on(50, 50, 62 * 62, 1.25) && !on(50, 50, 62 * 62 - 1, 1.25));
    }

    #[test]
    fn the_date_is_that_of_the_start_with_our_own_time_since() {
        let r = Restore { started: (1_800_000_000, Duration::from_secs(5)), ..Restore::default() };
        let at = |s| r.date_at(Duration::from_secs(s));
        assert_eq!((at(0), at(5), at(65)), (1_800_000_000, 1_800_000_000, 1_800_000_060));
    }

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
