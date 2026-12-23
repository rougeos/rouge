//! The reads of players whole: one at a time for each player, and spaced for one that says
//! something during each of its own.
//!
//! A read is of a player by its number and not by its name on the bus alone: a player can leave and
//! come back on one connection, and is then another, with a read of its own.
use std::collections::HashMap;
use std::time::Duration;

use tokio::time::Instant;

/// A player is read this many times in a row; then once in each REST, until it has let one go by.
const IN_A_ROW: u32 = 4;
const REST: Duration = Duration::from_millis(500);
/// The most reads under way. Those of players that have gone count until they end, so that one
/// that comes and goes without end has no more than these.
const MAX_UNDER_WAY: usize = 64;

/// A player as a read names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Who {
    /// Its unique name on the bus.
    pub owner: String,
    /// Its number.
    pub id: u64,
}

#[derive(Default)]
pub struct Reads {
    /// The players read, until they go.
    players: HashMap<Who, Reading>,
    under_way: usize,
    /// The player to be read because it told the artwork program another song than it had told here;
    /// and whether the read under way is that one: one begun before may hold the song before.
    for_artwork: Option<(Who, bool)>,
}

#[derive(Default)]
struct Reading {
    is_under_way: bool,
    /// It said something during its read. The answer and a change can reach the loop in another
    /// order than the player sent them, so it is read once more after, which no change can then be
    /// older than.
    is_stale: bool,
    in_a_row: u32,
    ended: Option<Instant>,
    /// When the next is sent, for one that must wait.
    due: Option<Instant>,
}

/// What a read that ended was, and what follows it.
#[derive(Debug, PartialEq)]
pub struct Ended {
    pub is_for_artwork: bool,
    /// Another is to be sent now.
    pub is_again: bool,
}

impl Reads {
    /// A read of `who` is wanted: true to send it now. Else one follows, after the one under way or
    /// when `due` gives it.
    pub fn want(&mut self, who: &Who, now: Instant) -> bool {
        let is_full = self.under_way >= MAX_UNDER_WAY;
        let reading = self.players.entry(who.clone()).or_default();
        if reading.is_under_way {
            reading.is_stale = true;
            return false;
        }
        if reading.due.is_some() {
            return false;
        }
        let rested = reading.ended.map(|at| at + REST).filter(|at| *at > now);
        if rested.is_none() {
            reading.in_a_row = 0;
        }
        if is_full || reading.in_a_row >= IN_A_ROW {
            reading.due = Some(rested.unwrap_or(now + REST));
            return false;
        }
        self.begin(who);
        true
    }

    /// The same for the artwork: the first read to begin from now is it.
    pub fn want_for_artwork(&mut self, who: &Who, now: Instant) -> bool {
        self.for_artwork = Some((who.clone(), false));
        self.want(who, now)
    }

    pub fn is_under_way(&self, who: &Who) -> bool {
        self.players.get(who).is_some_and(|r| r.is_under_way)
    }

    /// The moment the first waiting one is due.
    pub fn next_due(&self) -> Option<Instant> {
        self.players.values().filter_map(|r| r.due).min()
    }

    /// Those due, to be sent now.
    pub fn due(&mut self, now: Instant) -> Vec<Who> {
        let mut due: Vec<Who> = self.players.iter().filter(|(_, r)| r.due.is_some_and(|at| at <= now)).map(|(who, _)| who.clone()).collect();
        let later = due.split_off(due.len().min(MAX_UNDER_WAY.saturating_sub(self.under_way)));
        for who in later {
            self.players.entry(who).or_default().due = Some(now + REST);
        }
        for who in &due {
            self.begin(who);
        }
        due
    }

    /// One ended, answered or not.
    pub fn ended(&mut self, who: &Who, now: Instant) -> Ended {
        self.under_way = self.under_way.saturating_sub(1);
        let is_for_artwork = self.for_artwork.take_if(|(w, is_begun)| *is_begun && w == who).is_some();
        let Some(reading) = self.players.get_mut(who) else { return Ended { is_for_artwork, is_again: false } };
        reading.is_under_way = false;
        reading.ended = Some(now);
        let is_stale = std::mem::take(&mut reading.is_stale);
        Ended { is_for_artwork, is_again: is_stale && self.want(who, now) }
    }

    /// The player has gone. A read of it under way is still told when it ends.
    pub fn forget(&mut self, who: &Who) {
        self.players.remove(who);
    }

    fn begin(&mut self, who: &Who) {
        let reading = self.players.entry(who.clone()).or_default();
        reading.is_under_way = true;
        reading.in_a_row = reading.in_a_row.saturating_add(1);
        reading.due = None;
        self.under_way += 1;
        if let Some((_, is_begun)) = self.for_artwork.as_mut().filter(|(w, _)| w == who) {
            *is_begun = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    fn who(id: u64) -> Who {
        Who { owner: ":1.1".into(), id }
    }

    const fn ended(is_for_artwork: bool, is_again: bool) -> Ended {
        Ended { is_for_artwork, is_again }
    }

    #[test]
    fn a_read_for_the_artwork_is_one_begun_after_it_was_wanted() {
        let (a, now) = (who(1), Instant::now());
        // With none under way, it is the one sent.
        let mut reads = Reads::default();
        assert!(reads.want_for_artwork(&a, now));
        assert_eq!(reads.ended(&a, now), ended(true, false));
        // With one under way, whose answer may hold the song before: the one after it.
        assert!(reads.want(&a, now));
        assert!(!reads.want_for_artwork(&a, now));
        assert_eq!(reads.ended(&a, now), ended(false, true));
        assert_eq!(reads.ended(&a, now), ended(true, false));
    }

    #[test]
    fn a_player_that_speaks_during_each_read_is_read_a_few_times_then_spaced() {
        let (a, t0) = (who(1), Instant::now());
        let mut reads = Reads::default();
        assert!(reads.want(&a, t0));
        // Each read takes 10 ms, and is stale at its end.
        let (mut now, mut begun) = (t0, vec![0]);
        while now < t0 + 3000 * MS {
            now += 10 * MS;
            assert!(!reads.want(&a, now));
            if !reads.ended(&a, now).is_again {
                let due = reads.next_due().expect("one more to come");
                assert!(due > now && reads.due(now).is_empty());
                now = due;
                assert_eq!(reads.due(now), [a.clone()]);
            }
            begun.push((now - t0).as_millis());
        }
        assert_eq!(begun, [0, 10, 20, 30, 540, 1050, 1560, 2070, 2580, 3090]);
        // Let one go by, and it is as at first.
        assert_eq!(reads.ended(&a, now), ended(false, false));
        assert_eq!(reads.next_due(), None);
        now += REST;
        for _ in 0..IN_A_ROW {
            assert!(reads.want(&a, now));
            assert_eq!(reads.ended(&a, now), ended(false, false));
        }
        assert!(!reads.want(&a, now));
    }

    #[test]
    fn a_player_that_comes_back_is_read_afresh() {
        let now = Instant::now();
        let mut reads = Reads::default();
        assert!(reads.want(&who(1), now));
        reads.forget(&who(1));
        // On the same connection, under another number: its own read, beside the one begun before.
        assert!(reads.want(&who(2), now));
        // Which ends for nobody, and leaves the new one's as it is.
        assert_eq!(reads.ended(&who(1), now), ended(false, false));
        assert!(!reads.is_under_way(&who(1)) && reads.is_under_way(&who(2)));
    }

    #[test]
    fn one_that_comes_and_goes_without_end_has_a_bounded_number() {
        let now = Instant::now();
        let mut reads = Reads::default();
        let mut sent = 0;
        for id in 0..1000 {
            sent += usize::from(reads.want(&who(id), now));
            if id < 999 {
                reads.forget(&who(id));
            }
        }
        assert_eq!((sent, reads.players.len()), (MAX_UNDER_WAY, 1));
        // The last waits; still full at its moment, it waits again, and is sent once one ends.
        assert!(reads.due(now + REST).is_empty());
        assert_eq!(reads.next_due(), Some(now + 2 * REST));
        reads.ended(&who(0), now + REST);
        assert_eq!(reads.due(now + 2 * REST), [who(999)]);
    }
}
