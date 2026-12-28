//! The hold on the computer's idle sleep while an update that the service
//! began itself runs (T1722): when there is one. The hold itself is a unit of
//! its own (units/rouge-apps-hold@.service), there for as long as the
//! connection to it is open.

use std::fs;
use std::io;
use std::path::Path;

/// The longest a hold lasts, in microseconds. The unit ends a little later by
/// itself.
const LONGEST: u64 = 300_000_000;
/// How long after a wake "not idle" is about that wake, not about a person.
/// The idle guard's own (os/services/idle-guard/src/rule.rs): they belong
/// together.
const SAID_AT_WAKE: u64 = 30_000_000;
/// The two clocks are read one after the other: less than this is no sleep.
const NO_SLEEP: u64 = 1_000_000;

/// Both of the kernel's clocks, in microseconds: `total` goes on in a sleep.
#[derive(Debug, Clone, Copy)]
pub struct Clocks {
    pub awake: u64,
    pub total: u64,
}

impl Clocks {
    pub fn now() -> Clocks {
        let read = |clock| {
            let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            // SAFETY: fills one timespec.
            unsafe { libc::clock_gettime(clock, &mut t) };
            t.tv_sec as u64 * 1_000_000 + t.tv_nsec as u64 / 1_000
        };
        Clocks { awake: read(libc::CLOCK_MONOTONIC), total: read(libc::CLOCK_BOOTTIME) }
    }

    /// Whether the computer has slept from `before` to this.
    pub fn slept_since(self, before: Clocks) -> bool {
        self.total.saturating_sub(self.awake) > before.total.saturating_sub(before.awake) + NO_SLEEP
    }
}

/// One hold for each time that nobody is there, and none after a wake until
/// somebody has been: the computer sleeps two minutes after such a wake, always
/// (D430).
pub struct Rule {
    last: Clocks,
    /// The last wake, or the start, while nobody has been seen since.
    woke: Option<u64>,
    /// Somebody has been there since the last hold and the last wake.
    may: bool,
    /// When the hold that there is ends.
    until: Option<u64>,
}

impl Rule {
    /// A start counts as a wake: what came before is not known.
    pub fn new(now: Clocks) -> Rule {
        Rule { last: now, woke: Some(now.awake), may: false, until: None }
    }

    fn see(&mut self, now: Clocks) {
        if now.slept_since(self.last) {
            (self.woke, self.may, self.until) = (Some(now.awake), false, None);
        }
        self.last = now;
    }

    /// What the login service says of the person, when it was asked.
    pub fn said(&mut self, now: Clocks, is_idle: Option<bool>) {
        self.see(now);
        if is_idle == Some(false) && self.woke.is_none_or(|woke| now.awake >= woke + SAID_AT_WAKE) {
            (self.woke, self.may) = (None, true);
        }
    }

    /// Whether there is a hold now. `is_busy`: an update of the service's own
    /// is under way. `is_plugged`: the computer is known not to be on battery.
    pub fn holds(&mut self, now: Clocks, is_busy: bool, is_plugged: bool) -> bool {
        self.see(now);
        if !is_busy || !is_plugged {
            self.until = None;
        } else if let Some(until) = self.until {
            if now.awake >= until {
                self.until = None;
            }
        } else if std::mem::take(&mut self.may) {
            self.until = Some(now.awake + LONGEST);
        }
        self.until.is_some()
    }
}

/// A battery of the computer's own and no mains or USB supply that is online.
/// With no battery the computer is plugged in. A file or a supply that is not
/// there is nothing; any other failure to read is an error.
///
/// A copy of `on_battery` in os/services/idle-guard/src/rule.rs, with its test:
/// the two belong together, and a change of one is made in the other.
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
mod tests {
    use super::*;

    const S: u64 = 1_000_000;

    fn at(awake: u64, asleep: u64) -> Clocks {
        Clocks { awake: awake * S, total: (awake + asleep) * S }
    }

    #[test]
    fn one_hold_of_five_minutes_each_time_nobody_is_there() {
        let mut rule = Rule::new(at(0, 0));
        assert!(!rule.holds(at(10, 0), true, true), "nobody was ever seen");
        rule.said(at(20, 0), Some(false));
        assert!(!rule.holds(at(21, 0), true, true), "that is the start's");
        rule.said(at(40, 0), None);
        rule.said(at(41, 0), Some(true));
        assert!(!rule.holds(at(42, 0), true, true), "nor is one seen in these");
        rule.said(at(100, 0), Some(false));
        assert!(!rule.holds(at(101, 0), false, true), "nothing runs");
        assert!(!rule.holds(at(102, 0), true, false), "on battery");
        assert!(rule.holds(at(103, 0), true, true));
        rule.said(at(200, 0), Some(true));
        assert!(rule.holds(at(402, 0), true, true));
        assert!(!rule.holds(at(403, 0), true, true), "five minutes");
        assert!(!rule.holds(at(500, 0), true, true), "once");
        rule.said(at(600, 0), Some(false));
        assert!(rule.holds(at(601, 0), true, true), "somebody was back");
        assert!(!rule.holds(at(602, 0), false, true));
        assert!(!rule.holds(at(603, 0), true, true), "once, however soon it ended");
    }

    #[test]
    fn after_a_wake_that_nobody_follows_there_is_none() {
        let mut rule = Rule::new(at(0, 0));
        rule.said(at(100, 0), Some(false));
        // An hour of sleep, and the desktop's word anew at the wake.
        assert!(!rule.holds(at(110, 3600), true, true));
        rule.said(at(112, 3600), Some(false));
        rule.said(at(115, 3600), Some(true));
        assert!(!rule.holds(at(120, 3600), true, true));
        rule.said(at(141, 3600), Some(false));
        assert!(rule.holds(at(142, 3600), true, true), "somebody, well after it");
        assert!(!rule.holds(at(150, 7200), true, true), "a sleep ends a hold");
    }

    #[test]
    fn battery_or_mains() {
        let dir = std::env::temp_dir().join(format!("rouge-apps-power-{}", std::process::id()));
        let write = |file: &str, text: &str| {
            fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
            fs::write(dir.join(file), text).unwrap();
        };
        assert!(!on_battery(&dir).unwrap(), "a desktop");
        write("hidpp/type", "Battery\n");
        write("hidpp/scope", "Device\n");
        assert!(!on_battery(&dir).unwrap(), "a mouse's battery");
        write("BAT0/type", "Battery\n");
        assert!(on_battery(&dir).unwrap());
        write("AC/type", "Mains\n");
        write("AC/online", "0\n");
        assert!(on_battery(&dir).unwrap());
        write("ucsi/type", "USB\n");
        write("ucsi/online", "1\n");
        assert!(!on_battery(&dir).unwrap());
        write("ucsi/scope", "Device\n");
        assert!(on_battery(&dir).unwrap(), "a device's supply of any kind");
        fs::create_dir_all(dir.join("broken/type")).unwrap();
        assert!(on_battery(&dir).is_err(), "what cannot be read is not guessed");
        fs::remove_dir_all(&dir).unwrap();
    }
}
