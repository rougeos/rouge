//! When each player is read, and the list of them, and which players are followed: one table with a
//! place for each connection.
//!
//! A connection is read once at a time, and no sooner than a gap after its last read began. One that
//! asks for more than a few in a row is read twice a second from then on. Those waiting go in the
//! order they came, and what waits is one mark a connection, however often it asks. So a program that
//! speaks without end, or that comes and goes, slows its own reads and holds up nobody's.
//!
//! A player is followed by a rule of its own on the bus, asked for as a read of it begins. One that
//! speaks more often than a person could see is muted: its rule is taken away, so that the bus sends
//! nothing of it, and it is read twice a second instead. After a pause the next read follows it again;
//! one that goes over once more is muted twice as long. What a connection has said, and its pauses,
//! outlast its name: giving up a name and taking it again earns nothing.
use std::collections::HashMap;
use std::time::Duration;

use tokio::time::Instant;

use crate::player::BUS;

/// The least time between two reads of a connection, as between two lines to the app.
const GAP: Duration = Duration::from_millis(100);
/// Each connection has this many reads with only the gap between, and one more each EACH. Those that
/// come back while the first are used up make them twelve, and then it is one each EACH.
const AT_ONCE: u32 = 10;
const EACH: Duration = Duration::from_millis(500);
/// How many signals a player may send at once. A change is one, or two with a seek: a track's start,
/// or a person dragging its position, stays far under this.
const HEARD_AT_ONCE: u32 = 200;
/// And how often from then on, one each this: 100 a second, more than a screen shows.
const HEARD_EACH: Duration = Duration::from_millis(10);
/// How long a player is muted the first time: long enough for what it has sent to have arrived.
const FIRST_PAUSE: Duration = Duration::from_secs(1);
/// The longest it is muted, so that one that has mended is followed again soon; and how long after a
/// pause it must have behaved for the next to be a first one again.
const LAST_PAUSE: Duration = Duration::from_secs(32);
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
    /// Whether the bus has its rule.
    is_followed: bool,
    /// The moment by which its signals so far are paid for, at one each HEARD_EACH.
    heard_by: Instant,
    /// It is muted: not followed, and read by the clock.
    is_muted: bool,
    /// The end of its last pause, and that pause's length.
    muted: Option<(Instant, Duration)>,
}

/// What to do with a signal of a connection.
#[derive(Debug, PartialEq, Eq)]
pub enum Said {
    Take,
    /// It is muted: nothing of it is looked at.
    PassOver,
    /// It has just gone over: it is muted, and its rule is to be taken from the bus.
    Mute,
}

impl Reads {
    /// `owner` is to be read: by a read that begins from now on, never by one under way.
    pub fn want(&mut self, owner: &str, now: Instant) {
        let new = Place { wanted: None, is_under_way: false, from: now, paid_by: now, is_followed: false, heard_by: now, is_muted: false, muted: None };
        self.places.entry(owner.to_string()).or_insert(new).wanted.get_or_insert(now);
    }

    /// Whether it has said something that the read under way may not have. A muted one says nothing
    /// that is heard: each answer of it is the last word.
    pub fn is_wanted(&self, owner: &str) -> bool {
        self.places.get(owner).is_some_and(|place| place.wanted.is_some() && !place.is_muted)
    }

    /// It is no player any more. A read of it under way still ends, and what it was read counts
    /// if it comes back. Whether its rule is to be taken from the bus.
    pub fn forget(&mut self, owner: &str) -> bool {
        self.places.get_mut(owner).is_some_and(|place| {
            place.wanted = None;
            std::mem::take(&mut place.is_followed)
        })
    }

    /// A signal of `owner`, counted against what it may send.
    pub fn said(&mut self, owner: &str, now: Instant) -> Said {
        let Some(place) = self.places.get_mut(owner) else { return Said::Take };
        if place.is_muted {
            return Said::PassOver;
        }
        if !place.is_followed {
            return Said::Take;
        }
        place.heard_by = place.heard_by.max(now) + HEARD_EACH;
        if place.heard_by <= now + HEARD_EACH * HEARD_AT_ONCE {
            return Said::Take;
        }
        let pause = match place.muted {
            Some((until, pause)) if now < until + LAST_PAUSE => (pause * 2).min(LAST_PAUSE),
            _ => FIRST_PAUSE,
        };
        place.muted = Some((now + pause, pause));
        (place.is_muted, place.is_followed, place.heard_by) = (true, false, now);
        place.wanted.get_or_insert(now);
        Said::Mute
    }

    /// Its read ended, answered or not.
    pub fn ended(&mut self, owner: &str) {
        if let Some(place) = self.places.get_mut(owner) {
            place.is_under_way = false;
        }
    }

    /// Those whose read begins now, the one that waits the longest first; and for each, whether its
    /// rule is to be asked of the bus before.
    pub fn begin(&mut self, now: Instant) -> Vec<(String, bool)> {
        self.places.retain(|_, place| {
            let is_owing = place.from.max(place.paid_by).max(place.heard_by) > now || place.muted.is_some_and(|(until, _)| until + LAST_PAUSE > now);
            place.wanted.is_some() || place.is_under_way || place.is_followed || is_owing
        });
        let room = MAX_UNDER_WAY.saturating_sub(self.under_way());
        let mut next: Vec<(Instant, String)> = self.waiting().filter(|(_, place)| place.from <= now).filter_map(|(owner, place)| Some((place.wanted?, owner.clone()))).collect();
        next.sort();
        next.truncate(room);
        let mut begun = Vec::new();
        for (_, owner) in next {
            let Some(place) = self.places.get_mut(&owner) else { continue };
            place.wanted = None;
            place.is_under_way = true;
            place.paid_by = place.paid_by.max(now) + EACH;
            place.from = (now + GAP).max(place.paid_by.checked_sub(EACH * (AT_ONCE - 1)).unwrap_or(now));
            place.is_muted &= place.muted.is_some_and(|(until, _)| until > now);
            let is_to_follow = !place.is_muted && !place.is_followed && owner != BUS;
            place.is_followed |= is_to_follow;
            // A muted one is wanted again at once: by the clock, until a read follows it.
            if place.is_muted {
                place.wanted = Some(now);
                place.from = place.from.max(now + EACH);
            }
            begun.push((owner, is_to_follow));
        }
        begun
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

    fn names(reads: &mut Reads, now: Instant) -> Vec<String> {
        reads.begin(now).into_iter().map(|(owner, _)| owner).collect()
    }

    #[test]
    fn a_read_wanted_while_one_is_under_way_follows_it() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        reads.want("a", t);
        assert_eq!(names(&mut reads, t), ["a"]);
        assert!(!reads.is_wanted("a"));
        reads.want("a", t);
        reads.want("a", t);
        assert!(reads.begin(t + 500 * MS).is_empty(), "one at a time");
        assert!(reads.is_wanted("a") && reads.next().is_none());
        reads.ended("a");
        assert_eq!(names(&mut reads, t + 500 * MS), ["a"], "once, however often it was wanted");
        reads.ended("a");
        assert_eq!((reads.begin(t + 900 * MS).len(), reads.next()), (0, None));
        // Its rule taken, nothing is kept of it.
        assert!(reads.forget("a"));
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
            for owner in names(&mut reads, now) {
                begun.push(ms);
                reads.ended(&owner);
            }
        }
        assert_eq!(begun, [0, 100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1500, 2000, 2500, 3000, 3500, 4000, 4500]);
        // Quiet for a while, it is as at first.
        let now = t + 60_000 * MS;
        reads.want("a", now);
        assert_eq!(names(&mut reads, now), ["a"]);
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
        assert_eq!(names(&mut reads, t + 4 * MS), ["a"]);
    }

    #[test]
    fn the_next_moment_is_the_first_that_may_begin() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        for (owner, ms) in [("a", 0), ("b", 30)] {
            reads.want(owner, t + ms * MS);
            assert_eq!(names(&mut reads, t + ms * MS), [owner]);
            reads.ended(owner);
        }
        reads.want("b", t + 40 * MS);
        reads.want("a", t + 50 * MS);
        assert_eq!(reads.next(), Some(t + 100 * MS));
        assert_eq!(names(&mut reads, t + 100 * MS), ["a"]);
        assert_eq!(reads.next(), Some(t + 130 * MS));
    }

    #[test]
    fn one_that_says_more_than_a_person_sees_is_muted_and_followed_again() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        reads.want("a", t);
        assert_eq!(reads.begin(t), [("a".to_string(), true)]);
        reads.ended("a");
        for _ in 0..HEARD_AT_ONCE {
            assert_eq!(reads.said("a", t), Said::Take);
        }
        assert_eq!(reads.said("a", t), Said::Mute);
        assert_eq!(reads.said("a", t), Said::PassOver);
        assert!(!reads.is_wanted("a"));
        // Read by the clock, without its rule, until the pause is over.
        assert_eq!(reads.begin(t + 100 * MS), [("a".to_string(), false)]);
        reads.ended("a");
        assert_eq!(reads.next(), Some(t + 600 * MS));
        assert_eq!(reads.begin(t + 600 * MS), [("a".to_string(), false)]);
        reads.ended("a");
        assert_eq!(reads.begin(t + 1100 * MS), [("a".to_string(), true)]);
        reads.ended("a");
        assert_eq!(reads.next(), None, "no clock once it is followed");
    }

    #[test]
    fn what_a_real_player_says_never_mutes_it() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        reads.want("a", t);
        reads.begin(t);
        assert!((0..100_000).all(|i| reads.said("a", t + i * HEARD_EACH) == Said::Take));
    }

    #[test]
    fn each_pause_is_twice_the_last_and_the_name_earns_nothing() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        let mut now = t;
        let mut pauses = Vec::new();
        for _ in 0..8 {
            // It comes, is followed, and says too much.
            reads.want("a", now);
            assert_eq!(reads.begin(now), [("a".to_string(), true)]);
            reads.ended("a");
            while reads.said("a", now) == Said::Take {}
            let (until, pause) = reads.places["a"].muted.unwrap();
            pauses.push(pause.as_secs());
            // Gone and back within the pause: not followed for it.
            assert!(!reads.forget("a"), "its rule is gone already");
            reads.want("a", now + 100 * MS);
            assert_eq!(reads.begin(now + 100 * MS), [("a".to_string(), false)]);
            reads.ended("a");
            reads.forget("a");
            now = until;
        }
        assert_eq!(pauses, [1, 2, 4, 8, 16, 32, 32, 32]);
        // Behaved for as long as the longest pause: a first one again.
        now += LAST_PAUSE;
        reads.want("a", now);
        reads.begin(now);
        while reads.said("a", now) == Said::Take {}
        assert_eq!(reads.places["a"].muted.unwrap().1, FIRST_PAUSE);
    }

    #[test]
    fn a_followed_one_that_goes_has_its_rule_taken_once() {
        let (mut reads, t) = (Reads::default(), Instant::now());
        reads.want("a", t);
        reads.want(BUS, t);
        assert_eq!(reads.begin(t), [("a".to_string(), true), (BUS.to_string(), false)]);
        assert!(reads.forget("a"));
        assert!(!reads.forget("a") && !reads.forget("nobody"));
    }
}
