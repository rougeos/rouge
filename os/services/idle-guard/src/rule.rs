// SPDX-License-Identifier: MIT
//! What is decided, apart from the bus: who keeps the computer awake, the
//! times, and whether it is on battery.

use std::fs;
use std::path::Path;

/// Whether "never" may be the setting's time on battery too (the owner's
/// question). The image's own files may say it either way (TEST images).
const BATTERY_MAY_BE_NEVER: bool = false;

pub struct Session {
    pub class: String,
    pub kind: String,
    pub state: String,
    pub remote: bool,
}

impl Session {
    /// One that could not be read.
    pub fn unknown() -> Session {
        Session { class: "user".into(), kind: "unspecified".into(), state: "active".into(), remote: false }
    }
}

/// Unless somebody has a graphical session and nobody has another kind, the
/// computer stays awake. Only the classes that logind asks whether they are
/// idle count (a person's service manager or a cron job is none of them), and
/// a session that is closing has nobody at it.
pub fn keeps_awake(sessions: &[Session]) -> bool {
    let counted = sessions
        .iter()
        .filter(|s| ["user", "user-early", "user-early-light", "user-light", "greeter"].contains(&s.class.as_str()))
        .filter(|s| s.state != "closing");
    let mut graphical = false;
    for s in counted {
        if s.remote || !["wayland", "x11", "mir"].contains(&s.kind.as_str()) {
            return true;
        }
        graphical = true;
    }
    !graphical
}

/// Seconds without input until the computer sleeps; None is never.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Times {
    pub battery: Option<u64>,
    pub plugged: Option<u64>,
}

const NEVER: Times = Times { battery: None, plugged: None };

/// What may be set, in seconds: 0 is never.
pub fn may_be_set(battery: u64, plugged: u64) -> Option<Times> {
    let time = |seconds: u64, never: bool| match seconds {
        0 => never.then_some(None),
        180..=86_400 => Some(Some(seconds)),
        _ => None,
    };
    Some(Times { battery: time(battery, BATTERY_MAY_BE_NEVER)?, plugged: time(plugged, true)? })
}

impl Times {
    /// `battery=600` and `plugged=1800`, both, nothing else; `never` for a time.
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

    /// As the setting's file holds it.
    pub fn file(&self) -> String {
        let text = |t: Option<u64>| t.map_or("never".into(), |t| t.to_string());
        format!("battery={}\nplugged={}\n", text(self.battery), text(self.plugged))
    }

    /// The setting where there is one that makes sense, else the image's file
    /// that sorts last, else never.
    pub fn read(setting: &Path, defaults: &Path) -> Times {
        let set = fs::read_to_string(setting).ok().and_then(|t| Times::parse(&t));
        if let Some(times) = set.filter(|t| BATTERY_MAY_BE_NEVER || t.battery.is_some()) {
            return times;
        }
        let mut files: Vec<_> = fs::read_dir(defaults).into_iter().flatten().flatten().map(|e| e.path()).collect();
        files.sort();
        let image = files.last().and_then(|f| fs::read_to_string(f).ok());
        image.and_then(|t| Times::parse(&t)).unwrap_or(NEVER)
    }

    /// The compositor's line: the time less logind's own wait, at least 1.
    pub fn wait(&self, on_battery: bool, logind_wait: u64) -> String {
        match if on_battery { self.battery } else { self.plugged } {
            Some(time) => format!("{}\n", time.saturating_sub(logind_wait).max(1)),
            None => "never\n".into(),
        }
    }
}

/// A battery of the computer's own and no mains or USB supply that is online:
/// as the sleep record reads it (files/sleep/rouge-sleep-record). With no
/// battery the computer is plugged in.
pub fn on_battery(supplies: &Path) -> bool {
    let (mut battery, mut online) = (false, false);
    for dir in fs::read_dir(supplies).into_iter().flatten().flatten().map(|e| e.path()) {
        let get = |f: &str| fs::read_to_string(dir.join(f)).map(|s| s.trim().to_string()).unwrap_or_default();
        let kind = get("type");
        if kind == "Mains" || kind.starts_with("USB") {
            online |= get("online") == "1";
        } else if kind == "Battery" {
            battery |= get("scope") != "Device" && get("present") != "0";
        }
    }
    battery && !online
}

#[cfg(test)]
mod tests;
