//! The machine may sleep (T1552, D430; README, "When nobody is using the machine"):
//! the login service is told that nobody is there, and puts the machine to sleep a
//! while after that. What counts as the person, and as something that keeps the
//! screen on, is idle.rs's.
//!
//! - **After how long** is the base system's to say, in a file of one line (`FILE`):
//!   a whole number of seconds without input, or `never`. It is replaced as a whole
//!   when the charger comes or goes or the setting changes, and the new time counts
//!   from then. No such file, or another word in it, is `never` and a line in the log.
//! - **After a wake that nobody follows** it is told at once, whatever the file says
//!   and whatever keeps the screen on: that someone is there, then that nobody is, so
//!   that its own time counts from the wake. A sleep that was called off is no wake.
//!   What tells them apart is the clock that goes on in a sleep: an input that is read
//!   before the word that the machine woke counts as well.
//! - **While another session is in front** it is told so from the start, whatever keeps the screen on,
//!   and who is in front says whether somebody is there. Back in front, the time counts from then.
//! - **A compositor that hangs** could not take its word back, and the machine would
//!   sleep under somebody's hands. So while it says that nobody is there, and only
//!   then, its unit is watched (`WATCHED`): the service manager ends it and starts it
//!   anew, and the first thing that is said is that someone is there. One that hangs
//!   at another time keeps the machine awake. (Our unit has no watch of its own. One for
//!   the whole time, D173, would take this one's place: we switch it off when somebody
//!   comes.)
//! - **Only in a session** (login.rs).

use std::{
    ffi::OsString,
    fs::File,
    io::{self, Read},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{ffi::OsStrExt, fs::MetadataExt},
    },
    path::{Path, PathBuf},
    time::Duration,
};

use smithay::reexports::calloop::{
    Interest, Mode, PostAction, RegistrationToken,
    generic::Generic,
    timer::{TimeoutAction, Timer},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{lock::since_boot, login::Say, state::Comp};

const FILE: &str = "/run/rouge/sleep/idle-after";
/// How long our unit waits for a sign of life while nobody is there, and how often it gets one.
/// Its end takes every window along, so there is room for a machine that is slow to come out of a
/// sleep: programs are held up around it, and the service manager's clock goes on.
const WATCHED: Duration = Duration::from_secs(300);
const ALIVE: Duration = Duration::from_secs(60);
/// Shorter than this it was no sleep.
const SLEPT: Duration = Duration::from_millis(100);

pub struct Away {
    /// To the login service (login.rs): whether nobody is there.
    login: Option<UnboundedSender<Say>>,
    /// The next sign of life, and the time between two (shorter for the check).
    alive: Option<RegistrationToken>,
    pub alive_every: Duration,
    /// How long the machine had slept at the last input.
    slept: Duration,
    /// As if it had slept that much longer (the check's).
    pub test_slept: Duration,
}

impl Away {
    pub fn new() -> Self {
        Away { login: None, alive: None, alive_every: ALIVE, slept: Duration::ZERO, test_slept: Duration::ZERO }
    }

    /// How long the machine has slept, from any fixed beginning. `now`: since our start.
    fn slept(&self, now: Duration) -> Duration {
        since_boot().saturating_sub(now) + self.test_slept
    }

    pub fn input(&mut self, now: Duration) {
        if self.login.is_some() {
            self.slept = self.slept(now);
        }
    }
}

/// The time in the file. None: never.
fn time_in(text: &str) -> Result<Option<Duration>, String> {
    let line = text.strip_suffix('\n').unwrap_or(text);
    if line == "never" {
        return Ok(None);
    }
    match line.parse::<u32>() {
        Ok(seconds) if seconds > 0 && line.bytes().all(|b| b.is_ascii_digit()) => Ok(Some(Duration::from_secs(seconds.into()))),
        _ => Err(format!("{line:?} is neither a number of seconds nor `never`")),
    }
}

/// What a look at the file found.
#[derive(PartialEq)]
enum Found {
    /// Which one it was.
    This(u64, i64, i64),
    /// None that can be read, and why.
    Not(String),
}

struct Times {
    file: PathBuf,
    /// None: we have not looked yet.
    seen: Option<Found>,
}

impl Times {
    /// None: nothing else than the last time.
    fn look(&mut self) -> Option<Option<Duration>> {
        let read = || -> io::Result<_> {
            let file = File::open(&self.file)?;
            let m = file.metadata()?;
            let mut text = String::new();
            file.take(64).read_to_string(&mut text)?;
            // Not when it was last changed: being put in its place may count as that, a moment
            // after it can be read.
            Ok((Found::This(m.ino(), m.mtime(), m.mtime_nsec()), text))
        };
        let (found, time) = match read() {
            Ok((this, text)) => (this, time_in(&text)),
            Err(e) => (Found::Not(e.to_string()), Err(e.to_string())),
        };
        if self.seen.as_ref() == Some(&found) {
            return None;
        }
        self.seen = Some(found);
        Some(time.unwrap_or_else(|e| {
            tracing::warn!("{}: {e}: the machine does not sleep by itself, but after a wake that nobody follows", self.file.display());
            None
        }))
    }
}

/// Tells of each change in a folder.
fn watch(folder: &Path) -> io::Result<OwnedFd> {
    let path = std::ffi::CString::new(folder.as_os_str().as_bytes())?;
    // SAFETY: plain libc calls; the path is NUL-terminated.
    unsafe {
        let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let fd = OwnedFd::from_raw_fd(fd);
        match libc::inotify_add_watch(fd.as_raw_fd(), path.as_ptr(), libc::IN_MOVED_TO | libc::IN_CLOSE_WRITE | libc::IN_DELETE) {
            0.. => Ok(fd),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

impl Comp {
    /// `file`: instead of the base system's (the check's).
    pub fn away_start(&mut self, login: UnboundedSender<Say>, file: Option<OsString>) {
        self.away.login = Some(login);
        self.away.input(self.start.elapsed());
        // One before us may have ended while it said that nobody is there.
        self.away_say(false);
        let mut times = Times { file: file.map_or_else(|| FILE.into(), PathBuf::from), seen: None };
        let folder = watch(times.file.parent().unwrap_or(Path::new("/")));
        // Read once it is watched, so that no change is missed.
        let first = times.look().flatten();
        self.idle_system(first);
        if self.is_behind() {
            self.idle_behind();
        }
        let watched = folder.and_then(|fd| {
            self.handle
                .insert_source(Generic::new(fd, Interest::READ, Mode::Level), move |_, fd, state| {
                    let mut buf = [0u8; 4096];
                    // SAFETY: reading into a local buffer of its size; the events are not parsed.
                    while unsafe { libc::read(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) } > 0 {}
                    if let Some(time) = times.look() {
                        state.idle_system_change(time);
                    }
                    Ok(PostAction::Continue)
                })
                .map_err(|e| io::Error::other(e.to_string()))
        });
        if let Err(e) = watched {
            tracing::warn!("the folder that says when the machine may sleep is not watched: {e}");
        }
    }

    /// The machine is awake again, or its sleep was called off.
    pub fn away_woke(&mut self) {
        if self.away.slept(self.start.elapsed()).saturating_sub(self.away.slept) >= SLEPT {
            self.idle_system_woke();
        }
    }

    /// The login service is told whether nobody is there. Our unit is watched before
    /// that is said, and until after it is taken back. (If the service manager takes no
    /// word just then, it is as soon as it does: session.rs, `Manager`.)
    pub fn away_say(&mut self, is_nobody: bool) {
        let Some(login) = self.away.login.clone() else {
            return;
        };
        if is_nobody {
            self.unit_says(&[("WATCHDOG", "1"), ("WATCHDOG_USEC", &WATCHED.as_micros().to_string())]);
            let timer = Timer::from_duration(self.away.alive_every);
            match self.handle.insert_source(timer, |_, _, state| {
                state.unit_says(&[("WATCHDOG", "1")]);
                TimeoutAction::ToDuration(state.away.alive_every)
            }) {
                Ok(token) => self.away.alive = Some(token),
                // It would be ended for nothing.
                Err(e) => {
                    tracing::error!("no timer for the signs of life ({e}): the unit is not watched");
                    self.unit_says(&[("WATCHDOG_USEC", "0")]);
                }
            }
        }
        _ = login.send(Say::Nobody(is_nobody));
        if !is_nobody && let Some(token) = self.away.alive.take() {
            self.handle.remove(token);
            self.unit_says(&[("WATCHDOG_USEC", "0")]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_whole_seconds_or_never() {
        assert_eq!(time_in("480\n"), Ok(Some(Duration::from_secs(480))));
        assert_eq!(time_in("1680"), Ok(Some(Duration::from_secs(1680))));
        assert_eq!(time_in("never\n"), Ok(None));
        for wrong in ["", "\n", "0\n", "-5\n", "+5\n", "480 \n", "480\n\n", "8m\n", "4.5\n", "Never\n", "99999999999\n"] {
            assert!(time_in(wrong).is_err(), "{wrong:?}");
        }
    }

    /// The same file is read once, and a new one of the same name and words is new.
    #[test]
    fn a_file_put_in_its_place_is_another() {
        let folder = std::env::temp_dir().join(format!("rouge-away-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut times = Times { file: folder.join("idle-after"), seen: None };
        let put = |words: &str| {
            std::fs::write(folder.join("new"), words).unwrap();
            std::fs::rename(folder.join("new"), folder.join("idle-after")).unwrap();
        };
        assert_eq!(times.look(), Some(None), "none there: never");
        assert_eq!(times.look(), None, "it is told once");
        put("480\n");
        assert_eq!(times.look(), Some(Some(Duration::from_secs(480))));
        assert_eq!(times.look(), None);
        put("480\n");
        assert_eq!(times.look(), Some(Some(Duration::from_secs(480))));
        put("soon\n");
        assert_eq!(times.look(), Some(None));
        assert_eq!(times.look(), None);
        // It goes, and then something stands there that cannot be read: each is told once.
        std::fs::remove_file(folder.join("idle-after")).unwrap();
        assert_eq!((times.look(), times.look()), (Some(None), None), "missing");
        std::fs::create_dir(folder.join("idle-after")).unwrap();
        assert_eq!((times.look(), times.look()), (Some(None), None), "a folder");
        std::fs::remove_dir(folder.join("idle-after")).unwrap();
        assert_eq!((times.look(), times.look()), (Some(None), None), "missing again");
        put("480\n");
        assert_eq!((times.look(), times.look()), (Some(Some(Duration::from_secs(480))), None));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
