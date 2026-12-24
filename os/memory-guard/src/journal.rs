//! What goes to the journal when the rule acts, with a limit on how often.

use crate::cgroups::{Tree, Unit};
use crate::names;
use crate::read::mib;
use crate::rule::{Event, Why};
use std::time::Duration;

/// At most one "memory is short" line in this long.
const BETWEEN: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Journal {
    last: Option<Duration>,
    /// Whether the start of the shortage that is on was written.
    told: bool,
    unsaid: u32,
}

impl Journal {
    /// The line for what the rule said, if one is to be written. `largest`
    /// is asked only then.
    pub fn line(&mut self, at: Duration, event: Event, room: u64, stall: f64, pausing: bool, largest: impl FnOnce() -> String) -> Option<String> {
        let figures = format!("room {} MiB, full stall {:.0} %", mib(room), stall * 100.0);
        match event {
            Event::Short(why) => {
                if self.last.is_some_and(|l| at.saturating_sub(l) < BETWEEN) {
                    self.unsaid += 1;
                    return None;
                }
                self.last = Some(at);
                self.told = true;
                let skipped = match std::mem::take(&mut self.unsaid) {
                    0 => String::new(),
                    n => format!("; {n} times before this not written"),
                };
                let what = if pausing { "pausing apps" } else { "would pause apps" };
                let why = match why {
                    Why::Room => "little room",
                    Why::Stall => "stalled",
                };
                Some(format!("memory is short ({why}), {what}: {figures}; largest: {}{skipped}", largest()))
            }
            Event::Over => {
                if !std::mem::take(&mut self.told) {
                    return None;
                }
                let what = if pausing { "there is room again" } else { "would go on" };
                Some(format!("{what}: {figures}"))
            }
        }
    }
}

/// The three largest units of anybody, by app id or kind.
pub fn largest(tree: &Tree) -> String {
    let mut all: Vec<Unit> = tree.people().into_iter().flat_map(|u| tree.units(u)).collect();
    all.sort_by_key(|u| std::cmp::Reverse(u.bytes));
    if all.is_empty() {
        return "no app".into();
    }
    all.iter().take(3).map(|u| format!("{} {} MiB", names::for_journal(u.name()), mib(u.bytes))).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cgroups::fake;

    #[test]
    fn one_line_a_shortage_and_not_too_often() {
        let mut j = Journal::default();
        let s = Duration::from_secs;
        let short = Event::Short(Why::Room);
        assert!(j.line(s(1), short, 0, 0.0, false, || "x".into()).unwrap().contains("would pause"));
        assert!(j.line(s(2), Event::Over, 0, 0.0, false, String::new).unwrap().starts_with("would go on"));
        assert_eq!(j.line(s(3), short, 0, 0.0, false, || unreachable!()), None);
        assert_eq!(j.line(s(9), Event::Over, 0, 0.0, false, String::new), None);
        assert!(j.line(s(61), short, 0, 0.0, false, || "x".into()).unwrap().contains("1 times"));
    }

    #[test]
    fn units_are_told_by_app_or_kind_never_by_their_names() {
        let t = fake::tree("journal");
        fake::unit(&t, 1000, "app.slice/app-rouge-com.a.b-1.scope", 100);
        fake::unit(&t, 1000, "app.slice/secret-letter.service", 300);
        fake::unit(&t, 1000, "app.slice/c.scope", 1);
        fake::unit(&t, 1000, "app.slice/d.scope", 0);
        assert_eq!(largest(&t), "a service 300 MiB, com.a.b 100 MiB, a scope 1 MiB");
    }
}
