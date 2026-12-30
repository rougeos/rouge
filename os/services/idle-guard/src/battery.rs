// SPDX-License-Identifier: GPL-3.0-only
//! The empty battery (spec 22, promise P6): what the battery says, when the
//! computer is turned off, and when it wakes from a sleep to look. The numbers
//! and the reasons: ../README.md, "The empty battery".

use std::fs;
use std::path::Path;

/// Percent at which the desktop warns, and the minutes left that do too.
pub const LOW: f64 = 10.0;
const LOW_MINUTES: u64 = 15;
/// Percent at which an awake computer is turned off.
pub const OFF: f64 = 3.0;
/// Percent at which a computer that woke by itself does not go back to sleep.
pub const ASLEEP_OFF: f64 = 5.0;
/// An empty reading counts only when it still is one after this long (µs).
const CONFIRM: u64 = 10_000_000;
/// The same with a charger online: a controller may go on saying that the
/// battery drains for a while after one is plugged in.
const CONFIRM_CHARGER: u64 = 60_000_000;
/// How far over the percent at which `low` turned true it must be to turn false.
const CLEAR: f64 = 3.0;
/// How long after a wake of our own alarm the computer sleeps again (µs).
const SETTLE: u64 = 10_000_000;
/// The drain, percent an hour: assumed before a sleep has shown it, and the
/// least that is ever believed (promise P3).
const FIRST_DRAIN: f64 = 5.0;
const LEAST_DRAIN: f64 = 0.3;
/// A sleep shorter than this says nothing of the drain (seconds).
const TELLS: u64 = 1800;
/// The least and the most time until the alarm (seconds).
const ALARM: (f64, f64) = (600.0, 86_400.0);

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Charge {
    pub percent: f64,
    /// Until the computer turns itself off (OFF), where the battery says how
    /// fast it drains.
    pub minutes: Option<u64>,
    /// A charger is online and the battery drains all the same.
    pub charger: bool,
    /// A battery says Discharging: without that, none is empty.
    pub drains: bool,
}

impl Charge {
    pub fn is_low(&self) -> bool {
        self.percent <= LOW || self.minutes.is_some_and(|m| m <= LOW_MINUTES && self.percent <= 3.0 * LOW)
    }

}

/// One battery: what it holds and can hold in µWh (or µAh), how fast that
/// goes, and its percent.
struct Cell {
    percent: f64,
    /// Says Discharging; and at a rate that is not 0.
    discharging: bool,
    draws: bool,
    energy: Option<(f64, f64, Option<f64>)>,
    charge: Option<(f64, f64, Option<f64>)>,
}

fn number(dir: &Path, file: &str) -> Option<f64> {
    let n: f64 = fs::read_to_string(dir.join(file)).ok()?.trim().parse().ok()?;
    Some(n)
}

fn cell(dir: &Path) -> Option<Cell> {
    let pair = |now: &str, full: &str, rate: &str| {
        let (now, full) = (number(dir, now)?, number(dir, full)?);
        (now >= 0.0 && full > 0.0).then(|| (now.min(full), full, number(dir, rate).map(f64::abs).filter(|r| *r > 0.0)))
    };
    let energy = pair("energy_now", "energy_full", "power_now");
    let charge = pair("charge_now", "charge_full", "current_now");
    let said = number(dir, "capacity").filter(|c| (0.0..=100.0).contains(c));
    let counted = energy.or(charge).map(|(now, full, _)| 100.0 * now / full);
    // The higher of the two: a battery that lies low must not turn off a
    // computer that has charge.
    let percent = said.into_iter().chain(counted).reduce(f64::max)?;
    let discharging = text(dir, "status") == "Discharging";
    let draws = discharging && ["power_now", "current_now"].iter().any(|f| number(dir, f).is_some_and(|r| r != 0.0));
    Some(Cell { percent, discharging, draws, energy, charge })
}

fn text(dir: &Path, file: &str) -> String {
    fs::read_to_string(dir.join(file)).map(|t| t.trim().to_string()).unwrap_or_default()
}

/// The computer's own batteries. A mouse's is a device's, a UPS says so.
fn batteries(supplies: &Path) -> Option<Vec<std::path::PathBuf>> {
    let mut all = Vec::new();
    for entry in fs::read_dir(supplies).ok()? {
        let dir = entry.ok()?.path();
        // One that does not say what it is: nothing is known.
        let kind = fs::read_to_string(dir.join("type")).ok()?;
        if text(&dir, "scope") != "Device" && kind.trim() == "Battery" && text(&dir, "present") != "0" {
            all.push(dir);
        }
    }
    Some(all)
}

pub fn present(supplies: &Path) -> bool {
    batteries(supplies).is_some_and(|b| !b.is_empty())
}

/// The charge of the computer's own batteries, together, a full one that
/// waits for its turn included. None where there is none, where one is
/// charging, or where one cannot be read: nothing is done on a value that is not
/// there. With a `charger` online, also None unless a battery says Discharging
/// at a rate that is not 0.
pub fn charge(supplies: &Path, charger: bool) -> Option<Charge> {
    let mut cells = Vec::new();
    for dir in batteries(supplies)? {
        // Whatever the supplies say, there is a charger.
        if text(&dir, "status") == "Charging" {
            return None;
        }
        cells.push(cell(&dir)?);
    }
    if cells.is_empty() || charger && !cells.iter().any(|c| c.draws) {
        return None;
    }
    // Weighted by what each holds, where all say it in one unit.
    let unit = [|c: &Cell| c.energy, |c: &Cell| c.charge].into_iter().find(|u| cells.iter().all(|c| u(c).is_some()));
    let (mut percent, mut full, mut rate) = (0.0, 0.0, 0.0);
    // A battery that drains and does not say how fast leaves the time unknown.
    let mut unknown = false;
    for c in &cells {
        let (_, f, r) = unit.and_then(|u| u(c)).unwrap_or((0.0, 1.0, None));
        percent += c.percent * f;
        full += f;
        rate += r.unwrap_or(0.0);
        unknown |= c.discharging && r.is_none();
    }
    // What is over OFF, at this drain.
    let left = (percent - OFF * full).max(0.0) / 100.0;
    let minutes = (!unknown && rate > 0.0).then(|| (left / rate * 60.0).round() as u64);
    Some(Charge { percent: percent / full, minutes, charger, drains: cells.iter().any(|c| c.discharging) })
}

/// Whether what was read still says to turn off at `at`: asked at the last
/// moment before it is done.
pub fn still_empty(charge: Option<Charge>, at: f64) -> bool {
    charge.is_some_and(|c| c.drains && c.percent <= at)
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Clock {
    /// Set for this charge.
    Set(f64),
    Keep,
    Stop,
}

/// The alarm stands wherever there is a charge to judge, and stays where the
/// battery cannot be read just now; it goes when plugged in or with no battery.
pub fn clock(on_battery: Option<bool>, charge: Option<Charge>) -> Clock {
    match charge {
        Some(c) => Clock::Set(c.percent),
        None if on_battery == Some(false) => Clock::Stop,
        None => Clock::Keep,
    }
}

/// Seconds from now until the clock wakes a sleeping computer: half the time
/// until ASLEEP_OFF at this drain.
pub fn alarm_after(percent: f64, drain: f64) -> u64 {
    let hours = (percent - ASLEEP_OFF).max(0.0) / (2.0 * drain);
    (hours * 3600.0).clamp(ALARM.0, ALARM.1) as u64
}

/// The drain a sleep of `seconds` showed, or None where it cannot tell.
pub fn drain(before: f64, after: f64, seconds: u64) -> Option<f64> {
    // One percent more: a battery counts in whole ones.
    (seconds >= TELLS && after <= before).then(|| ((before - after + 1.0) / (seconds as f64 / 3600.0)).max(LEAST_DRAIN))
}

/// A wake from a sleep on battery.
#[derive(Debug, Clone, Copy)]
struct Woke {
    at: u64,
    /// By our own alarm: it sleeps again where there is enough.
    ours: bool,
    /// The lid was closed, as the sleep began or at a look since: opened, that
    /// is somebody.
    closed: bool,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Step {
    /// Look again in so many microseconds, at the latest.
    Stay(u64),
    Sleep,
    /// And the percent at which it was judged empty.
    PowerOff(f64),
}

#[derive(Debug)]
pub struct Rule {
    pub drain: f64,
    /// Since when, whether with a charger, and whether with nobody there.
    empty_since: Option<(u64, bool, bool)>,
    woke: Option<Woke>,
    /// The percent at which `low` turned true.
    low_at: Option<f64>,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule { drain: FIRST_DRAIN, empty_since: None, woke: None, low_at: None }
    }
}

impl Rule {
    /// A wake. `slept` is the percent and the boot clock as the sleep began,
    /// `percent` and `boot` now; each None with a charger or no reading.
    pub fn woke(&mut self, now: u64, ours: bool, closed: bool, slept: Option<(f64, u64)>, percent: Option<f64>, boot: u64) {
        if let Some(((before, from), after)) = slept.zip(percent) {
            self.drain = drain(before, after, boot.saturating_sub(from) / 1_000_000).unwrap_or(self.drain);
        }
        self.empty_since = None;
        self.woke = Some(Woke { at: now, ours, closed });
    }

    /// Whether it is time to warn. Once true it stays so until a charger is
    /// there or the charge is clearly over what it was then.
    pub fn low(&mut self, charge: Charge) -> bool {
        if self.low_at.is_some_and(|at| charge.percent > at.max(LOW) + CLEAR) {
            self.low_at = None;
        }
        if charge.is_low() {
            self.low_at.get_or_insert(charge.percent);
        }
        self.low_at.is_some()
    }

    /// A charger that does its work: the warning is over.
    pub fn charging(&mut self) {
        self.low_at = None;
    }

    /// Plugged in or without a battery.
    pub fn forget(&mut self) {
        self.empty_since = None;
        self.woke = None;
    }

    /// A battery that cannot be read just now. The moment to try again where a
    /// wake is still to be judged.
    pub fn unread(&mut self) -> Option<u64> {
        self.empty_since = None;
        self.woke.map(|_| SETTLE)
    }

    /// A sleep begins. What an earlier one showed of the drain holds only where
    /// this one is that one going on (asleep again after our alarm).
    pub fn new_sleep(&mut self, again: bool) {
        if !again {
            self.drain = FIRST_DRAIN;
        }
    }

    /// Whether a wake is still to be judged.
    pub fn after_wake(&self) -> bool {
        self.woke.is_some()
    }

    /// `seen`, read after a wake: whether the lid is closed, and whether a
    /// graphical session says that something was touched. None where it could
    /// not be read.
    pub fn step(&mut self, charge: Charge, now: u64, seen: Option<(bool, bool)>) -> Step {
        // A charger ends what a wake began.
        if charge.charger {
            self.woke = None;
        }
        // Somebody seen once, by a touch or by opening the lid, ends it.
        if let (Some(woke), Some((closed, touched))) = (&mut self.woke, seen) {
            if touched || woke.closed && !closed {
                self.woke = None;
            } else {
                woke.closed |= closed;
            }
        }
        // Nobody: untouched since our own alarm, or since a wake with the lid closed.
        let dark = self.woke.zip(seen).is_some_and(|(w, (closed, _))| closed || w.ours);
        let at = if dark { ASLEEP_OFF } else { OFF };
        if charge.drains && charge.percent <= at {
            // A charger that came or went, or somebody, starts the reading again.
            let since = match self.empty_since {
                Some((since, charger, was)) if charger == charge.charger && was == dark => since,
                _ => now,
            };
            self.empty_since = Some((since, charge.charger, dark));
            let confirm = if charge.charger { CONFIRM_CHARGER } else { CONFIRM };
            return match now.saturating_sub(since) {
                t if t >= confirm => Step::PowerOff(at),
                t => Step::Stay(confirm - t),
            };
        }
        self.empty_since = None;
        if let Some(woke) = self.woke {
            if seen.is_none() {
                return Step::Stay(SETTLE);
            }
            let t = now.saturating_sub(woke.at);
            if t < SETTLE {
                return Step::Stay(SETTLE - t);
            }
            // Said until the sleep begins, or somebody is there.
            if woke.ours && dark {
                return Step::Sleep;
            }
            self.woke = None;
        }
        Step::Stay(if charge.percent <= 15.0 { 60_000_000 } else { 300_000_000 })
    }
}

#[cfg(test)]
mod tests;
