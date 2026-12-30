// SPDX-License-Identifier: GPL-3.0-only
//! The empty battery (spec 22, promise P6): what the battery says, when the
//! computer is turned off, and when it wakes from a sleep to look. The numbers
//! and the reasons: ../README.md, "The empty battery".

use std::fs;
use std::path::Path;

/// Percent at which the desktop warns, and the minutes left that do too.
pub const LOW: f64 = 10.0;
const LOW_MINUTES: u64 = 15;
/// Percent at which an awake computer is turned off; also with this little
/// time left, where the percent is already low.
pub const OFF: f64 = 3.0;
const OFF_MINUTES: u64 = 3;
/// Percent at which a computer that woke by itself does not go back to sleep.
pub const ASLEEP_OFF: f64 = 5.0;
/// An empty reading counts only when it still is one after this long (µs).
const CONFIRM: u64 = 10_000_000;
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
    /// Until empty, where the battery says how fast it drains.
    pub minutes: Option<u64>,
}

impl Charge {
    pub fn is_low(&self) -> bool {
        self.percent <= LOW || self.minutes.is_some_and(|m| m <= LOW_MINUTES && self.percent <= 3.0 * LOW)
    }

    fn is_empty(&self, at: f64) -> bool {
        self.percent <= at || self.percent <= LOW && self.minutes.is_some_and(|m| m <= OFF_MINUTES)
    }
}

/// One battery: what it holds and can hold in µWh (or µAh), how fast that
/// goes, and its percent.
struct Cell {
    percent: f64,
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
    Some(Cell { percent, energy, charge })
}

/// The charge of the computer's own batteries, together. None where there is
/// none, where one is charging or full, or where one cannot be read: nothing is
/// done on a value that is not there.
pub fn charge(supplies: &Path) -> Option<Charge> {
    let mut cells = Vec::new();
    for entry in fs::read_dir(supplies).ok()? {
        let dir = entry.ok()?.path();
        let text = |f: &str| fs::read_to_string(dir.join(f)).map(|t| t.trim().to_string()).unwrap_or_default();
        // A mouse's, a UPS (its type says so): not a battery of the computer.
        if text("scope") == "Device" || text("type") != "Battery" || text("present") == "0" {
            continue;
        }
        if ["Charging", "Full"].contains(&text("status").as_str()) {
            // Another may be draining: it is judged alone only if all do.
            continue;
        }
        cells.push(cell(&dir)?);
    }
    if cells.is_empty() {
        return None;
    }
    // Weighted by what each holds, where all say it in one unit.
    let unit = [|c: &Cell| c.energy, |c: &Cell| c.charge].into_iter().find(|u| cells.iter().all(|c| u(c).is_some()));
    let (mut percent, mut full, mut now, mut rate) = (0.0, 0.0, 0.0, Some(0.0));
    for c in &cells {
        let (n, f, r) = unit.and_then(|u| u(c)).unwrap_or((0.0, 1.0, None));
        percent += c.percent * f;
        full += f;
        now += n;
        rate = rate.zip(r).map(|(a, b)| a + b);
    }
    let minutes = rate.filter(|r| *r > 0.0).map(|r| (now / r * 60.0) as u64);
    Some(Charge { percent: percent / full, minutes })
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
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Step {
    /// Look again in so many microseconds, at the latest.
    Stay(u64),
    Sleep,
    PowerOff,
}

#[derive(Debug)]
pub struct Rule {
    pub drain: f64,
    empty_since: Option<u64>,
    woke: Option<Woke>,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule { drain: FIRST_DRAIN, empty_since: None, woke: None }
    }
}

impl Rule {
    pub fn woke(&mut self, now: u64, ours: bool) {
        self.woke = Some(Woke { at: now, ours });
    }

    /// Plugged in, no battery, or one that cannot be read.
    pub fn forget(&mut self) {
        self.empty_since = None;
        self.woke = None;
    }

    /// `closed`: the lid. `idle`: the desktop says nobody is there, which it
    /// also says at a wake by hand until something is touched, so it counts
    /// only at a wake by our own alarm.
    pub fn step(&mut self, charge: Charge, now: u64, closed: bool, idle: bool) -> Step {
        let nobody = closed || idle && self.woke.is_some_and(|w| w.ours);
        let dark = self.woke.is_some() && nobody;
        if charge.is_empty(if dark { ASLEEP_OFF } else { OFF }) {
            let since = *self.empty_since.get_or_insert(now);
            return match now.saturating_sub(since) {
                t if t >= CONFIRM => Step::PowerOff,
                t => Step::Stay(CONFIRM - t),
            };
        }
        self.empty_since = None;
        if let Some(woke) = self.woke {
            let t = now.saturating_sub(woke.at);
            if t < SETTLE {
                return Step::Stay(SETTLE - t);
            }
            self.woke = None;
            if woke.ours && nobody {
                return Step::Sleep;
            }
        }
        Step::Stay(if charge.percent <= 15.0 { 60_000_000 } else { 300_000_000 })
    }
}

#[cfg(test)]
mod tests;
