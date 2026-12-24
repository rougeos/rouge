//! When each player is read, and the list of them: one table with a place for each connection.
//!
//! A connection is read once at a time, and no sooner than a gap after its last read began. One that
//! asks for more than a few in a row is read twice a second from then on. Those waiting go in the
//! order they came, and what waits is one mark a connection, however often it asks. So a program that
//! speaks without end, or that comes and goes, slows its own reads and holds up nobody's.
use std::collections::HashMap;
use std::time::Duration;

use tokio::time::Instant;

/// The least time between two reads of a connection, as between two lines to the app.
const GAP: Duration = Duration::from_millis(100);
/// Each connection has this many reads with only the gap between, and one more each EACH. Those that
/// come back while the first are used up make them twelve, and then it is one each EACH.
const AT_ONCE: u32 = 10;
const EACH: Duration = Duration::from_millis(500);
/// The most reads under way, those of connections that are no player any more among them.
const MAX_UNDER_WAY: usize = 64;

#[derive(Default)]
pub struct Reads {
    /// By the connection's unique name.
    places: HashMap<String, Place>,
}

struct Place {
    /// Since when it waits.
    wanted: Option<Instant>,
    is_under_way: bool,
    /// When it may be read again.
    from: Instant,
    /// The moment by which its reads so far are paid for, at one each EACH.
    paid_by: Instant,
}

impl Reads {
    /// `owner` is to be read: by a read that begins from now on, never by one under way.
    pub fn want(&mut self, owner: &str, now: Instant) {
        let new = Place { wanted: None, is_under_way: false, from: now, paid_by: now };
        self.places.entry(owner.to_string()).or_insert(new).wanted.get_or_insert(now);
    }

    pub fn is_wanted(&self, owner: &str) -> bool {
        self.places.get(owner).is_some_and(|place| place.wanted.is_some())
    }

    /// It is no player any more. A read of it under way still ends, and what it was read counts
    /// if it comes back.
    pub fn forget(&mut self, owner: &str) {
        if let Some(place) = self.places.get_mut(owner) {
            place.wanted = None;
        }
    }

    /// Its read ended, answered or not.
    pub fn ended(&mut self, owner: &str) {
        if let Some(place) = self.places.get_mut(owner) {
            place.is_under_way = false;
        }
    }

    /// Those whose read begins now, the one that waits the longest first.
    pub fn begin(&mut self, now: Instant) -> Vec<String> {
        self.places.retain(|_, place| place.wanted.is_some() || place.is_under_way || place.from.max(place.paid_by) > now);
        let room = MAX_UNDER_WAY.saturating_sub(self.under_way());
        let mut next: Vec<(Instant, String)> = self.waiting().filter(|(_, place)| place.from <= now).filter_map(|(owner, place)| Some((place.wanted?, owner.clone()))).collect();
        next.sort();
        next.truncate(room);
        for (_, owner) in &next {
            let Some(place) = self.places.get_mut(owner) else { continue };
            place.wanted = None;
            place.is_under_way = true;
            place.paid_by = place.paid_by.max(now) + EACH;
            place.from = (now + GAP).max(place.paid_by.checked_sub(EACH * (AT_ONCE - 1)).unwrap_or(now));
        }
        next.into_iter().map(|(_, owner)| owner).collect()
    }

    /// When the next may begin, if no read ends before. With no room it is the end of one.
    pub fn next(&self) -> Option<Instant> {
        self.waiting().map(|(_, place)| place.from).min().filter(|_| self.under_way() < MAX_UNDER_WAY)
    }

    fn waiting(&self) -> impl Iterator<Item = (&String, &Place)> {
        self.places.iter().filter(|(_, place)| place.wanted.is_some() && !place.is_under_way)
    }

    fn under_way(&self) -> usize {
        self.places.values().filter(|place| place.is_under_way).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn a_read_wanted_while_one_is_under_way_follows_it() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        reads.want("a", t);
        assert_eq!(reads.begin(t), ["a"]);
        assert!(!reads.is_wanted("a"));
        reads.want("a", t);
        reads.want("a", t);
        assert!(reads.begin(t + 500 * MS).is_empty(), "one at a time");
        assert!(reads.is_wanted("a") && reads.next().is_none());
        reads.ended("a");
        assert_eq!(reads.begin(t + 500 * MS), ["a"], "once, however often it was wanted");
        reads.ended("a");
        assert_eq!((reads.begin(t + 900 * MS).len(), reads.next()), (0, None));
        assert!(reads.begin(t + 60_000 * MS).is_empty() && reads.places.is_empty(), "nothing is kept of it");
    }

    #[test]
    fn one_that_speaks_without_end_is_read_twelve_times_then_twice_a_second() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        let mut begun = Vec::new();
        for ms in 0..5000 {
            let now = t + ms * MS;
            // It speaks each millisecond, and answers at once.
            reads.want("a", now);
            for owner in reads.begin(now) {
                begun.push(ms);
                reads.ended(&owner);
            }
        }
        assert_eq!(begun, [0, 100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1500, 2000, 2500, 3000, 3500, 4000, 4500]);
        // Quiet for a while, it is as at first.
        let now = t + 60_000 * MS;
        reads.want("a", now);
        assert_eq!(reads.begin(now), ["a"]);
        assert_eq!(reads.places["a"].from, now + GAP);
    }

    #[test]
    fn one_that_comes_and_goes_without_answering_has_one_read() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        let mut begun = 0;
        for ms in 0..1000 {
            reads.want("a", t + ms * MS);
            begun += reads.begin(t + ms * MS).len();
            reads.forget("a");
        }
        assert_eq!((begun, reads.under_way(), reads.places.len()), (1, 1, 1));
    }

    #[test]
    fn the_longest_waiting_goes_first_whoever_asks_meanwhile() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        for i in 0..MAX_UNDER_WAY {
            reads.want(&format!("silent {i}"), t);
        }
        assert_eq!(reads.begin(t).len(), MAX_UNDER_WAY);
        reads.want("a", t + MS);
        for i in 0..100 {
            reads.want(&format!("late {i}"), t + 2 * MS);
        }
        assert!(reads.begin(t + 3 * MS).is_empty() && reads.next().is_none());
        // The first to end makes room for it, not for one that came after.
        reads.ended("silent 7");
        assert_eq!(reads.begin(t + 4 * MS), ["a"]);
    }

    #[test]
    fn the_next_moment_is_the_first_that_may_begin() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        for (owner, ms) in [("a", 0), ("b", 30)] {
            reads.want(owner, t + ms * MS);
            assert_eq!(reads.begin(t + ms * MS), [owner]);
            reads.ended(owner);
        }
        reads.want("b", t + 40 * MS);
        reads.want("a", t + 50 * MS);
        assert_eq!(reads.next(), Some(t + 100 * MS));
        assert_eq!(reads.begin(t + 100 * MS), ["a"]);
        assert_eq!(reads.next(), Some(t + 130 * MS));
    }
}
