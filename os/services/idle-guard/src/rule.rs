// SPDX-License-Identifier: GPL-3.0-only
//! What is decided, apart from the bus: who keeps the computer awake, the
//! times, and whether it is on battery.

use std::fs;
use std::io;
use std::path::Path;

/// Whether "never" may be the setting's time on battery too (the owner's
/// question). The image's own files may say it either way (TEST images).
const BATTERY_MAY_BE_NEVER: bool = false;

pub struct Session {
    pub class: String,
    pub kind: String,
    pub state: String,
    pub remote: bool,
    /// Its own IdleHint.
    pub idle: bool,
}

/// The classes that are nobody: a person's service manager, a cron job.
const NOBODY: [&str; 4] = ["background", "background-light", "manager", "manager-early"];
/// The classes of somebody who says, through a graphical session, whether they
/// are there.
const SOMEBODY: [&str; 5] = ["user", "user-early", "user-early-light", "user-light", "greeter"];

/// Somebody is there, by their sessions alone: at a console, from elsewhere, or
/// at a session that is not known here. A session that is closing has nobody at
/// it.
pub fn somebody_else(sessions: &[Session]) -> bool {
    sessions.iter().any(|s| {
        let known = SOMEBODY.contains(&s.class.as_str()) && ["online", "active"].contains(&s.state.as_str());
        let graphical = GRAPHICAL.contains(&s.kind.as_str());
        !(s.state == "closing" || NOBODY.contains(&s.class.as_str())) && (!known || s.remote || !graphical)
    })
}

/// Something was touched at a graphical session: its own word, which an
/// inhibitor of idle does not change.
pub fn touched(sessions: &[Session]) -> bool {
    sessions.iter().any(|s| !s.idle && s.state != "closing" && SOMEBODY.contains(&s.class.as_str()) && GRAPHICAL.contains(&s.kind.as_str()))
}

/// Whether the system's own (root's) full block on `what` is in logind's list
/// of inhibitors, and whose.
pub fn system_holds<'a>(held: &'a [Inhibitor], what: &str) -> Option<&'a str> {
    held.iter().find(|(w, _, _, mode, uid, _)| holds(w, what) && mode == "block" && *uid == 0).map(|i| i.1.as_str())
}

/// What, who, why, mode, user, process.
pub type Inhibitor = (String, String, String, String, u32, u32);

/// The session types that have a desktop.
const GRAPHICAL: [&str; 3] = ["wayland", "x11", "mir"];

/// Unless somebody has a graphical session and nobody has another kind, the
/// computer stays awake.
pub fn keeps_awake(sessions: &[Session]) -> bool {
    let graphical = sessions.iter().any(|s| s.state != "closing" && !NOBODY.contains(&s.class.as_str()));
    !graphical || somebody_else(sessions)
}

/// Whether a list of logind's inhibitors (BlockInhibited, BlockWeakInhibited)
/// holds `what`.
pub fn holds(list: &str, what: &str) -> bool {
    list.split(':').any(|held| held == what)
}

/// Whether such a list forbids a sleep: somebody holds idle or sleep.
pub fn blocked(list: &str) -> bool {
    holds(list, "idle") || holds(list, "sleep")
}

/// When the sleep is due, on the monotonic clock in microseconds: logind's wait
/// after the moment since which everything has allowed it without a break, or
/// after logind's own idle time where that began later.
pub fn due(since: u64, quiet: u64, wait: u64) -> u64 {
    since.max(quiet).saturating_add(wait)
}

/// logind's `IdleActionSec=infinity`: no sleep of any kind.
pub const NO_SLEEP: u64 = u64::MAX;

/// The desktop's wait where no sleep follows from it: the plugged-in time less
/// the two minutes, as an open app is updated only once nobody is there.
const WAIT_WITHOUT_SLEEP: u64 = 1680;

/// The desktop's line: the time in force less logind's own wait (in
/// microseconds), at least 1; always a number.
pub fn line(time: Option<u64>, logind_wait: u64) -> String {
    let seconds = match time {
        Some(time) if logind_wait != NO_SLEEP => time.saturating_sub(logind_wait / 1_000_000).max(1),
        _ => WAIT_WITHOUT_SLEEP,
    };
    format!("{seconds}\n")
}

/// How long after a wake the desktop's "nobody there" is about that wake.
pub const SAID_AT_WAKE: u64 = 30_000_000;

/// A wake, on the monotonic clock: when its sleep was heard of, and itself.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Wake {
    pub from: u64,
    pub at: u64,
}

/// The record's word for a sleep the guard orders: `nobody` where nobody has
/// been there since the last wake, which the desktop says at that wake.
pub fn why(since: u64, wake: Option<Wake>) -> &'static str {
    // Five seconds: the word may reach logind before the wake is heard here.
    match wake {
        Some(w) if since.saturating_add(5_000_000) >= w.from && since <= w.at.saturating_add(SAID_AT_WAKE) => "nobody",
        _ => "idle",
    }
}

/// Seconds without input until the computer sleeps; None is never.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Times {
    pub battery: Option<u64>,
    pub plugged: Option<u64>,
}

const NEVER: Times = Times { battery: None, plugged: None };

/// The setting's file in its folder, and what it may hold at most.
pub const SETTING: &str = "times";
pub const SETTING_MAX: usize = 4096;

/// What somebody has set: a time, or both. None is not set.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct Stored {
    pub battery: Option<Option<u64>>,
    pub plugged: Option<Option<u64>>,
}

/// What may be set, in seconds: 0 is never.
fn may_be_set(seconds: u64, never: bool) -> Option<Option<u64>> {
    match seconds {
        0 => never.then_some(None),
        180..=86_400 => Some(Some(seconds)),
        _ => None,
    }
}

impl Stored {
    /// The call's two numbers. None where one is out of its bounds, or there is
    /// none.
    pub fn called(battery: Option<u64>, plugged: Option<u64>) -> Option<Stored> {
        let one = |given: Option<u64>, never| match given {
            Some(seconds) => may_be_set(seconds, never).map(Some),
            None => Some(None),
        };
        let set = Stored { battery: one(battery, BATTERY_MAY_BE_NEVER)?, plugged: one(plugged, true)? };
        (set != Stored::default()).then_some(set)
    }

    /// The times named in `new` replaced.
    pub fn with(self, new: Stored) -> Stored {
        Stored { battery: new.battery.or(self.battery), plugged: new.plugged.or(self.plugged) }
    }

    /// Lines `battery=600`, `plugged=never`, within the same bounds.
    fn parse(text: &str) -> Option<Stored> {
        let mut set = Stored::default();
        for line in text.lines() {
            let (key, value) = line.split_once('=')?;
            let (slot, never) = match key {
                "battery" => (&mut set.battery, BATTERY_MAY_BE_NEVER),
                "plugged" => (&mut set.plugged, true),
                _ => return None,
            };
            let seconds = if value == "never" { 0 } else { value.parse().ok().filter(|n| *n != 0)? };
            if slot.replace(may_be_set(seconds, never)?).is_some() {
                return None;
            }
        }
        (set != Stored::default()).then_some(set)
    }

    /// As the file holds it.
    pub fn file(&self) -> String {
        let line = |key: &str, time: Option<Option<u64>>| match time {
            Some(Some(seconds)) => format!("{key}={seconds}\n"),
            Some(None) => format!("{key}=never\n"),
            None => String::new(),
        };
        line("battery", self.battery) + &line("plugged", self.plugged)
    }

    /// Nothing set where there is no file; `InvalidData` for one that makes no
    /// sense or is too long, another error for one that cannot be read.
    pub fn load(folder: &Path) -> io::Result<Stored> {
        let Some(bytes) = rouge_peer::state::load(folder, SETTING, SETTING_MAX)? else {
            return Ok(Stored::default());
        };
        let set = std::str::from_utf8(&bytes).ok().and_then(Stored::parse);
        set.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "the setting makes no sense"))
    }
}

impl Times {
    /// The image's own file: `battery=600` and `plugged=1800`, both; `never` for a
    /// time.
    fn parse(text: &str) -> Option<Times> {
        let (mut battery, mut plugged) = (None, None);
        for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (key, value) = line.split_once('=')?;
            let time = match value {
                "never" => None,
                n => Some(n.parse::<u64>().ok().filter(|n| (1..=604_800).contains(n))?),
            };
            let slot = match key {
                "battery" => &mut battery,
                "plugged" => &mut plugged,
                _ => return None,
            };
            if slot.replace(time).is_some() {
                return None;
            }
        }
        Some(Times { battery: battery?, plugged: plugged? })
    }

    /// The image's times with the ones somebody has set in their place.
    fn with(mut self, set: Stored) -> Times {
        self.battery = set.battery.unwrap_or(self.battery);
        self.plugged = set.plugged.unwrap_or(self.plugged);
        self
    }

    /// The image's file that sorts last, else never.
    fn image(defaults: &Path) -> Times {
        let mut files: Vec<_> = fs::read_dir(defaults).into_iter().flatten().flatten().map(|e| e.path()).collect();
        files.sort();
        let image = files.last().and_then(|f| fs::read_to_string(f).ok());
        image.and_then(|t| Times::parse(&t)).unwrap_or(NEVER)
    }

    /// The times in force: the image's, with the setting's. A setting that is
    /// there and cannot be read, or makes no sense, is never on both, and
    /// why it is.
    pub fn read(folder: &Path, defaults: &Path) -> (Times, Option<String>) {
        match Stored::load(folder) {
            Ok(set) => (Times::image(defaults).with(set), None),
            Err(e) => (NEVER, Some(e.to_string())),
        }
    }

    /// The time in force; None is never.
    pub fn in_force(&self, on_battery: bool) -> Option<u64> {
        if on_battery { self.battery } else { self.plugged }
    }
}

/// A battery of the computer's own and no mains or USB supply that is online:
/// as the sleep record reads it (files/sleep/rouge-sleep-record). With no
/// battery the computer is plugged in. A file or a supply that is not there is
/// nothing; any other failure to read is an error.
///
/// rouge-apps has a copy (os/services/apps/src/hold.rs): the two belong
/// together, and a change of one is made in the other.
pub fn on_battery(supplies: &Path) -> io::Result<bool> {
    let entries = match fs::read_dir(supplies) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    let (mut battery, mut online) = (false, false);
    for entry in entries {
        let dir = entry?.path();
        let get = |f: &str| match fs::read_to_string(dir.join(f)) {
            Ok(text) => Ok(text.trim().to_string()),
            // A supply that has just gone answers "no such device".
            Err(e) if e.kind() == io::ErrorKind::NotFound || e.raw_os_error() == Some(libc::ENODEV) => Ok(String::new()),
            Err(e) => Err(e),
        };
        // A mouse's or a keyboard's.
        if get("scope")? == "Device" {
            continue;
        }
        let kind = get("type")?;
        if kind == "Mains" || kind.starts_with("USB") {
            online |= get("online")? == "1";
        } else if kind == "Battery" {
            battery |= get("present")? != "0";
        }
    }
    Ok(battery && !online)
}

#[cfg(test)]
mod tests;
