//! What the screen does when nobody uses the machine (T2205; README, "Nobody at the screen").
//!
//! - **After the person's time** (ten minutes, or what `screen.json` says) the screen locks and
//!   goes dark, and it dims `DIM_BEFORE` that. Both are held by whatever keeps the screen on
//!   (awake.rs). Where the password cannot be checked it goes dark all the same, not locked.
//! - **A locked screen** goes dark `DARK_LOCKED` after the last input, however it was locked.
//! - **Dark** is every screen off with its place on the card kept (`light::inactive`), once the
//!   cover is what is on it, or the picture without the time of the program that draws the locked
//!   screen, which rests from then on (lock_program.rs). Nothing is drawn meanwhile.
//! - **For a sleep** the screens are put out before it (lock.rs, `sleep_turn`): the kernel wakes
//!   them as they were, and a wake by the computer's own clock is to show nothing (T2683). A
//!   person's wake, and a sleep that was called off, light them at the login service's word, or at
//!   the person's input if that is read first. Until then only the person lights them: a screen
//!   that comes is put out with the others.
//! - **The first input on a dark screen only lights it** (`Unused::only_lights`, asked by each
//!   way an input takes), at the lock too (T2772): the key is not typed. Only the first: the keys
//!   after it are typed, also before the picture is there.
//! - **The key that woke the computer** may be read after the login service's word has lit the
//!   screens (`Unused::takes_wake_key`): it is told by the time it was pressed, which is before
//!   anybody had seen the picture.
//!
//! All three times are askers of the one timer (idle.rs). The log says "dark" and "lit", never how
//! long the person was away (D184).

use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use smithay::{
    backend::renderer::{element::Id, utils::CommitCounter},
    reexports::calloop::{
        RegistrationToken,
        channel::{Event, channel},
    },
};

use crate::{idle::Due, shortcut_key, state::Comp};

const NAME: &str = "screen.json";
const DEFAULT: Duration = Duration::from_secs(600);
/// The person's time is one of these, or "never".
const LEAST: u64 = 30;
const MOST: u64 = 24 * 60 * 60;
const DIM_BEFORE: u32 = 15;
const DARK_LOCKED: u32 = 60;
/// How long the dim takes to come. It goes at once.
const FADE: Duration = Duration::from_secs(1);
/// How much black is over the screen.
const DIM: f32 = 0.5;
/// How long the screen waits for what may stay on it (`Lock::is_calm`) before it goes dark all the same.
const DARK_AT_MOST: Duration = Duration::from_secs(2);
/// How long after the screens went out for a sleep an input lights nothing while the machine has
/// not slept yet: lit then, it would wake lit, at a wake by its clock too. The login service gives
/// the others 5 s; a word that a sleep was called off lights them at once.
const GOING: Duration = Duration::from_secs(10);
/// A key pressed sooner than this after the first picture was on a screen was not pressed because
/// the picture was seen: a person takes about that long to see and to press. It is the key that woke
/// the computer, or one as blind as that.
const SEEN: Duration = Duration::from_millis(200);

pub struct Unused {
    /// The person's choice; None: never.
    after: Option<Duration>,
    /// How long a second of these times is: the check's are shorter.
    second: Duration,
    /// What was asked of the timer: the dim, the lock, the locked screen's dark.
    asked: [Option<Duration>; 3],
    dim_since: Option<Instant>,
    dim: Dim,
    is_off: bool,
    /// Dark for a sleep, and since when: only the person lights it.
    for_sleep: Option<Instant>,
    /// The screens were lit as the last sleep was told.
    was_lit: bool,
    /// The screens were dark, and since then no key was pressed and nothing else of the person's
    /// lit them: the next key's press may be the one that only lights.
    is_key_owed: bool,
    /// When a picture was first on a screen since they were lit, in µs on the input events' clock.
    shown: Option<u64>,
    /// Dark is due, and what is on the screens may not stay there yet.
    wait: Option<RegistrationToken>,
    /// The input at hand found the screen dark: it lights it, and reaches nothing.
    pub only_lights: bool,
    /// The fingers' scroll, or the touchpad whose gesture, began so.
    pub is_scroll_swallowed: bool,
    pub swallowed_gesture: Option<String>,
}

/// The black over a pass (render.rs).
#[derive(Clone)]
pub struct Dim {
    pub id: Id,
    pub commit: CommitCounter,
    pub strength: f32,
}

impl Unused {
    pub fn new() -> Self {
        Unused {
            after: Some(DEFAULT),
            second: Duration::from_secs(1),
            asked: [None; 3],
            dim_since: None,
            dim: Dim { id: Id::new(), commit: CommitCounter::default(), strength: 0.0 },
            is_off: false,
            for_sleep: None,
            was_lit: false,
            is_key_owed: false,
            shown: None,
            wait: None,
            only_lights: false,
            is_scroll_swallowed: false,
            swallowed_gesture: None,
        }
    }

    pub fn seconds(&self, n: u32) -> Duration {
        self.second * n
    }

    pub fn is_off(&self) -> bool {
        self.is_off
    }

    pub fn is_for_sleep(&self) -> bool {
        self.for_sleep.is_some()
    }

    /// Whether this key press is the one that only lights the screen, and so reaches nothing:
    /// it found the screen dark (`only_lights`), or was pressed (`at`, µs) before the picture had
    /// been seen. Asked once of each press; after the first it is no.
    pub fn takes_wake_key(&mut self, at: u64) -> bool {
        let seen = SEEN.as_micros() as u64;
        std::mem::take(&mut self.is_key_owed) && (self.only_lights || self.shown.is_none_or(|shown| at < shown.saturating_add(seen)))
    }

    /// Whether nobody sees the screen, or soon will not.
    pub fn rests(&self) -> bool {
        self.is_off || self.is_due()
    }

    /// Whether the screen goes dark as soon as it can.
    pub fn is_due(&self) -> bool {
        self.wait.is_some()
    }

    /// The black as the next frame has it.
    pub fn prepare(&mut self, is_motion_reduced: bool) {
        let strength = self.dim_since.map_or(0.0, |since| {
            let ran = if is_motion_reduced { 1.0 } else { (since.elapsed().as_secs_f32() / FADE.as_secs_f32()).min(1.0) };
            DIM * ran
        });
        if self.dim.strength != strength {
            self.dim.strength = strength;
            self.dim.commit.increment();
        }
    }

    pub fn dim(&self) -> Option<&Dim> {
        (self.dim.strength > 0.0).then_some(&self.dim)
    }

    /// Whether the next frame differs from this one by the dim.
    pub fn moves(&self) -> bool {
        self.dim_since.is_some() && self.dim.strength < DIM
    }

    /// The control socket's `test_idle`.
    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "after": self.after.map(|d| d.as_secs()), "dim": self.dim.strength, "is_off": self.is_off,
        })
    }
}

/// What `file` says of the time without input: never, or so long. Anything that is not plainly one
/// of the two is ten minutes, never "off".
fn chosen(file: &Path) -> Option<Option<Duration>> {
    let said = shortcut_key::object(file).ok().flatten().and_then(|file| file.get("lockAfter").cloned());
    Some(match said {
        Some(serde_json::Value::String(word)) if word == "never" => None,
        said => Some(said.and_then(|s| s.as_u64()).filter(|s| (LEAST..=MOST).contains(s)).map_or(DEFAULT, Duration::from_secs)),
    })
}

/// Takes the file's word from a thread, as shortcut_key.rs does, and asks for the times.
/// `second`: how long the check's second is.
pub fn start(state: &mut Comp, folder: Option<OsString>, wait: Duration, second: Option<Duration>) -> io::Result<()> {
    if let Some(second) = second {
        state.unused.second = second;
    }
    state.idle_ask_ours();
    state.unused_times(true);
    let folder = match folder {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?).join("config/desktop"),
    };
    let (tell, told) = channel();
    state
        .handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(after) = event
                && after != state.unused.after
            {
                state.unused.after = after;
                tracing::info!("the screen locks by itself: {}", if after.is_some() { "after the chosen time" } else { "never" });
                state.unused_times(false);
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    thread::Builder::new().name("screen-choice".into()).spawn(move || shortcut_key::follow(&folder, NAME, wait, &tell, chosen))?;
    Ok(())
}

impl Comp {
    /// The times as they are now asked for. `is_anew`: each counts from now, told or not.
    pub fn unused_times(&mut self, is_anew: bool) {
        let u = &self.unused;
        let is_locked = self.lock.is_shut();
        let of = |seconds: u64| u.second * u32::try_from(seconds).unwrap_or(u32::MAX);
        let after = u.after.filter(|_| !u.is_off && !is_locked).map(|d| d.as_secs());
        let times = [
            after.map(|s| of(s - u64::from(DIM_BEFORE))),
            after.map(of),
            (is_locked && !u.is_off).then(|| u.second * DARK_LOCKED),
        ];
        for (i, due) in [Due::Dim, Due::Lock, Due::Dark].into_iter().enumerate() {
            if is_anew || self.unused.asked[i] != times[i] {
                self.unused.asked[i] = times[i];
                self.idle_again(due, times[i]);
            }
        }
    }

    /// One of them is due, or (`is_idle` false) the person is back.
    pub fn unused_due(&mut self, due: Due, is_idle: bool) {
        if !is_idle {
            if due == Due::Dim {
                self.undim();
            }
            return;
        }
        // Behind another session the screens are not ours.
        if self.is_behind() {
            return;
        }
        match due {
            Due::Dim if !self.unused.is_off && !self.lock.is_shut() => {
                self.unused.dim_since = Some(Instant::now());
                self.schedule_redraw();
            }
            Due::Lock if !self.lock.is_shut() => {
                if self.can_lock() {
                    self.lock_on(crate::lock::Event::Unused, "nobody is using it");
                } else {
                    tracing::warn!("the screen goes dark and is not locked: the password cannot be checked now, so nothing could open it again");
                }
                self.darken();
            }
            Due::Dark if self.lock.is_shut() => self.darken(),
            _ => {}
        }
    }

    fn undim(&mut self) {
        if self.unused.dim_since.take().is_some() {
            self.schedule_redraw();
        }
    }

    /// Something began to keep the screen on: the dim is not to stay through it.
    pub fn unused_kept_on(&mut self) {
        if self.unused.dim_since.is_some() {
            self.undim();
            self.idle_again(Due::Dim, self.unused.asked[0]);
        }
    }

    /// The lock shut or opened.
    pub fn unused_lock_moved(&mut self) {
        if self.lock.is_shut() {
            self.undim();
        } else if self.is_holding() {
            // What is shown now is for a person to use (held_screens.rs). (After the lock's own work.)
            self.soon(|state| state.held_over());
        }
        self.unused_times(false);
    }

    /// Dark now, or as soon as the screens have what may stay there.
    fn darken(&mut self) {
        if self.unused.is_off || self.unused.wait.is_some() {
            return;
        }
        if self.lock.is_shut() && !(self.lock.is_said() && self.lock.is_calm()) {
            self.unused.wait = self.after(DARK_AT_MOST, |state| {
                state.unused.wait = None;
                state.screens_dark();
            });
            if self.unused.wait.is_some() {
                return self.lock_settles_soon();
            }
        }
        self.screens_dark();
    }

    /// A frame is on a screen (the backends), or was not needed (render.rs).
    pub fn unused_shown(&mut self) {
        if !self.unused.is_off && self.unused.is_key_owed && self.unused.shown.is_none() {
            self.unused.shown = Some(Duration::from(self.clock.now()).as_micros() as u64);
        }
        if self.unused.is_due() && self.lock.is_said() && self.lock.is_calm() {
            self.stop_waiting();
            self.screens_dark();
        }
    }

    fn stop_waiting(&mut self) {
        if let Some(t) = self.unused.wait.take() {
            self.handle.remove(t);
        }
    }

    fn screens_dark(&mut self) {
        self.switcher_cancel();
        self.undim();
        self.unused.is_off = true;
        self.unused.is_key_owed = true;
        self.memory_rests();
        tracing::info!("dark");
        self.held_dark();
        self.backend.set_screens_on(false);
        self.unused_times(false);
    }

    /// Every screen out, for a sleep that comes or a wake that nobody asked for. (Behind another
    /// session the screens are not ours.) A card that refused is asked again.
    pub fn unused_for_sleep(&mut self) {
        if self.is_behind() {
            return;
        }
        self.stop_waiting();
        self.unused.for_sleep = Some(Instant::now());
        self.unused.is_key_owed = true;
        if self.unused.is_off {
            self.backend.set_screens_on(false);
        } else {
            self.screens_dark();
        }
    }

    pub fn unused_sleep_told(&mut self) {
        self.unused.was_lit = !self.unused.is_off;
    }

    /// No word comes of how the sleep ends: what was lit before it is lit again, and what was
    /// dark stays so until the person does something.
    pub fn unused_sleep_unheard(&mut self) {
        if self.unused.was_lit && self.unused.for_sleep.is_some() {
            self.unused_wake();
        }
        self.unused.for_sleep = None;
    }

    fn screens_lit(&mut self) {
        self.stop_waiting();
        // (A monitor that was plugged while they were dark for a sleep has waited.)
        if self.unused.for_sleep.take().is_some() {
            self.soon(|state| state.sync_screens(false));
        }
        self.lock_program_is_back();
        if !std::mem::take(&mut self.unused.is_off) {
            return self.memory_waits();
        }
        tracing::info!("lit");
        self.unused.shown = None;
        self.backend.set_screens_on(true);
        self.backend.redraw_all();
        self.schedule_redraw();
        self.held_lit();
        self.memory_waits();
    }

    /// The computer is awake after a sleep and nothing of the person's was read since: the key
    /// that woke it may still come. (Also where the pointer moved on the way to sleep.)
    pub fn unused_owes_key(&mut self) {
        self.unused.is_key_owed = true;
    }

    /// The person did something (idle.rs, `person_input`). `is_key`: with a keyboard; anything else
    /// that lights the screens leaves the next key to be typed.
    pub fn unused_input(&mut self, is_key: bool) {
        self.unused.only_lights = self.unused.is_off;
        self.unused.is_key_owed &= is_key;
        let was_off = self.unused.is_off;
        if was_off && self.unused.for_sleep.is_some_and(|since| since.elapsed() < GOING) && !self.away.has_slept(self.start.elapsed()) {
            return;
        }
        self.screens_lit();
        if was_off {
            self.unused_times(true);
        }
        self.stop_waiting();
    }

    /// A screen came: lit with the others, unless they are dark for a sleep, which it joins.
    pub fn unused_screen_came(&mut self) {
        if self.unused.is_for_sleep() {
            self.backend.set_screens_on(false);
        } else {
            self.unused_wake();
        }
    }

    /// Lit, with no input: the machine woke, a screen came, the session is in front again. The
    /// times count from now.
    pub fn unused_wake(&mut self) {
        self.screens_lit();
        self.undim();
        self.unused_times(true);
    }

    /// The session goes behind: what the screens show is no longer ours to say.
    pub fn unused_away(&mut self) {
        self.stop_waiting();
        (self.unused.is_off, self.unused.for_sleep, self.unused.is_key_owed) = (false, None, false);
        self.undim();
        self.held_drop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_is_not_plain_is_ten_minutes() {
        let file = std::env::temp_dir().join(format!("rouge-screen-{}", std::process::id()));
        for (text, after) in [
            (r#"{"lockAfter":"never"}"#, None),
            (r#"{"lockAfter":30}"#, Some(Duration::from_secs(30))),
            (r#"{"lockAfter":3600,"later":1}"#, Some(Duration::from_secs(3600))),
            (r#"{"lockAfter":29}"#, Some(DEFAULT)),
            (r#"{"lockAfter":86401}"#, Some(DEFAULT)),
            (r#"{"lockAfter":18446744073709551615}"#, Some(DEFAULT)),
            (r#"{"lockAfter":-1}"#, Some(DEFAULT)),
            (r#"{"lockAfter":60.5}"#, Some(DEFAULT)),
            (r#"{"lockAfter":"off"}"#, Some(DEFAULT)),
            ("{}", Some(DEFAULT)),
            ("{", Some(DEFAULT)),
            ("never", Some(DEFAULT)),
        ] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(chosen(&file), Some(after), "{text}");
        }
        std::fs::remove_file(&file).unwrap();
        assert_eq!(chosen(&file), Some(Some(DEFAULT)));
    }
}
