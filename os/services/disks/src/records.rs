// SPDX-License-Identifier: GPL-3.0-only
//! What is known of each disk: whether everything that was written is on it, and if not, whether
//! anybody was told. The next process of this service takes it over.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// What a disk has counted that it could not do. It counts more than lost
/// writing: an optical drive also each question that it does not know, and it is
/// asked some at every opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Count {
    /// What it answered with an error, and what it did not answer in time.
    Errors(u64, u64),
    /// This kind of disk does not count.
    Nothing,
    /// It cannot be read. So nobody can say later that nothing was lost.
    Unread,
}

impl Count {
    /// Whether it has counted more since, and nothing less.
    pub fn is_fewer(self, now: Count) -> bool {
        matches!((self, now), (Count::Errors(a, b), Count::Errors(c, d)) if a <= c && b <= d && self != now)
    }

    /// Whether it is certain that it has counted nothing since.
    pub fn is_same(self, now: Count) -> bool {
        self != Count::Unread && self == now
    }
}

/// One of these for each disk, and nothing beside it. "With that count": if the disk has the
/// same one still. `Unread` is never the same, not as another `Unread` either.
///
/// | | An opening to write begins from | An eject can end `done` | The next process finds |
/// | --- | --- | --- | --- |
/// | `Clean` | the count of now | yes | the same |
/// | `Written` | the count that it has | yes, with that count | the same |
/// | `Closing` | the count that it has, or that of now | yes, with that count | `Lost`; without a count the same |
/// | `Lost` | stays `Lost` | no | the same |
/// | `Told` | the count of now | no | the same |
/// | `Read` | the count of now | yes | the same |
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Account {
    /// Everything is on it, and nothing uses it but what is open here.
    Clean,
    /// Something was opened that can be written to. What the disk had counted before that.
    Written(Count),
    /// The same, and an opening, a rest or an eject is under way, or none has ended well since
    /// one began. Without a count: nothing was open that can be written to, so nothing can be
    /// lost, but something else may use the disk.
    Closing(Option<Count>),
    /// Something may be missing on it, and nobody was told. Two things alone end that: somebody
    /// is told, or the disk is gone.
    Lost,
    /// Somebody was told, and nothing was opened since.
    Told,
    /// Somebody was told, and since then only something was opened that cannot be written to.
    /// So no more can be lost.
    Read,
}

use Account::*;

impl Account {
    /// Nothing that nobody was told of can be lost: an opening to write begins a new count.
    pub fn is_even(self) -> bool {
        matches!(self, Clean | Closing(None) | Told | Read)
    }

    /// Everything that was written is on it.
    pub fn is_written(self) -> bool {
        matches!(self, Clean | Closing(None))
    }

    fn count(self) -> Option<Count> {
        match self {
            Written(count) | Closing(Some(count)) => Some(count),
            _ => None,
        }
    }
}

/// By the disk's `seq`, until the computer starts again: also of a disk that is not on the list
/// for a while. Each change is kept before udisks or the disk is asked anything for it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Records {
    of: BTreeMap<u64, Account>,
    /// Below this number, a disk that is not in here may have been.
    lost_below: u64,
    /// The volumes, by disk and place, of which a round of the writing out is under way.
    #[serde(default)]
    writing: BTreeSet<(u64, u32)>,
}

impl Records {
    const MOST: usize = 256;

    /// Of no disk, of those that are still to come neither.
    pub fn not_known() -> Records {
        Records { lost_below: u64::MAX, ..Records::default() }
    }

    /// As the next process takes them over. It does not know how far an opening or a closing has
    /// come: the kernel says once that it could not write something, and not again. Nor what a
    /// round of the writing out has heard, if one was under way.
    pub fn taken_over(mut self) -> Records {
        self.of.values_mut().filter(|a| matches!(a, Closing(Some(_)))).for_each(|a| *a = Lost);
        std::mem::take(&mut self.writing).into_iter().for_each(|(seq, _)| self.set(seq, Lost));
        self
    }

    /// A round of the writing out of a volume is about to begin, or has ended and its end is
    /// taken note of.
    pub fn writes(&mut self, seq: u64, place: u32, is_under_way: bool) {
        match is_under_way {
            true => self.writing.insert((seq, place)),
            false => self.writing.remove(&(seq, place)),
        };
    }

    /// Whether anything is known of it: nothing is of one that was never opened here.
    pub fn has(&self, seq: u64) -> bool {
        self.of.contains_key(&seq) || seq < self.lost_below
    }

    pub fn get(&self, seq: u64) -> Account {
        self.of.get(&seq).copied().unwrap_or(if seq < self.lost_below { Lost } else { Clean })
    }

    fn set(&mut self, seq: u64, account: Account) {
        self.of.insert(seq, account);
        while self.of.len() > Records::MOST {
            // Not the one that is wanted now, however old it is.
            let Some(oldest) = self.of.keys().copied().find(|s| *s != seq) else { break };
            self.of.remove(&oldest);
            self.lost_below = self.lost_below.max(oldest + 1);
        }
    }

    // ---- An opening ----

    /// Something is about to be opened. `now`: what the disk has counted. What was known before.
    pub fn opens(&mut self, seq: u64, can_be_written: bool, now: Count) -> Account {
        let before = self.get(seq);
        let account = match before {
            _ if !can_be_written => before,
            Written(count) => Closing(Some(count)),
            Closing(Some(_)) | Lost => before,
            Clean | Closing(None) | Told | Read => Closing(Some(now)),
        };
        self.set(seq, account);
        before
    }

    /// It is open, and can be written to.
    pub fn is_open_to_write(&mut self, seq: u64, before: Account) {
        if !matches!(before, Closing(Some(_))) {
            self.is_as_before(seq);
        }
    }

    /// It is open to be read alone.
    pub fn is_open_to_read(&mut self, seq: u64, before: Account) {
        self.was_not_opened(seq, before);
        if self.get(seq) == Told {
            self.set(seq, Read);
        }
    }

    /// Surely nothing was opened, or nothing that can be written to.
    pub fn was_not_opened(&mut self, seq: u64, before: Account) {
        match (before, self.get(seq)) {
            (Written(_), _) => self.is_as_before(seq),
            (Clean | Closing(None) | Told | Read, Closing(Some(_))) => self.set(seq, before),
            // What was found meanwhile stays, whoever has found it.
            _ => {}
        }
    }

    // ---- A closing ----

    /// A rest or an eject is about to begin, or something uses the disk. Whether nothing else
    /// that began has still to end well.
    pub fn closes(&mut self, seq: u64) -> bool {
        let account = match self.get(seq) {
            Clean => Closing(None),
            Written(count) => Closing(Some(count)),
            Closing(_) | Lost | Told | Read => return false,
        };
        self.set(seq, account);
        true
    }

    /// Nothing has come of what began, and nothing was closed by it.
    pub fn is_as_before(&mut self, seq: u64) {
        match self.get(seq) {
            Closing(Some(count)) => self.set(seq, Written(count)),
            Closing(None) => self.set(seq, Clean),
            Clean | Written(_) | Lost | Told | Read => {}
        }
    }

    /// Nothing is open any more, nothing else uses the disk, and it has written out what it held
    /// without an error. `now`: what it has counted since then. Whether everything is on it.
    pub fn ends(&mut self, seq: u64, now: Count) -> bool {
        let is_all = match self.get(seq) {
            Clean | Closing(None) | Read => true,
            Written(count) | Closing(Some(count)) => count.is_same(now),
            Lost | Told => false,
        };
        if is_all {
            self.set(seq, Clean);
        }
        is_all
    }

    // ---- A loss ----

    /// With what its count is compared.
    pub fn count(&self, seq: u64) -> Option<Count> {
        self.get(seq).count()
    }

    /// What it has counted since then is no writing that was lost.
    pub fn counts_from(&mut self, seq: u64, now: Count) {
        match self.get(seq) {
            Written(_) => self.set(seq, Written(now)),
            Closing(Some(_)) => self.set(seq, Closing(Some(now))),
            Clean | Closing(None) | Lost | Told | Read => {}
        }
    }

    /// Something was lost on it, or may have been.
    pub fn is_lost(&mut self, seq: u64) {
        self.set(seq, Lost);
    }

    /// Somebody can read that an eject has failed. Nothing is open any more, and no other eject
    /// has begun.
    pub fn is_told(&mut self, seq: u64) {
        if self.get(seq) == Lost {
            self.set(seq, Told);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Account; 7] = [Clean, Written(Count::Errors(3, 1)), Closing(Some(Count::Errors(3, 1))), Closing(None), Lost, Told, Read];

    #[test]
    fn there_is_one_way_out_of_a_loss() {
        for now in [Count::Unread, Count::Nothing, Count::Errors(3, 1)] {
            for before in ALL {
                let mut records = Records::default();
                records.is_lost(1);
                assert_eq!(records.opens(1, true, now), Lost);
                records.is_open_to_write(1, before);
                records.is_open_to_read(1, Lost);
                records.was_not_opened(1, before);
                assert!(!records.closes(1) && !records.ends(1, now));
                records.is_as_before(1);
                records.counts_from(1, Count::Nothing);
                records = records.taken_over();
                assert_eq!(records.get(1), Lost);
                records.is_told(1);
                assert_eq!(records.get(1), Told);
                assert!(!records.ends(1, now), "nothing was opened since");
            }
        }
    }

    #[test]
    fn a_round_that_was_under_way_is_a_loss_for_the_next_process() {
        let mut records = Records::default();
        records.opens(1, true, Count::Nothing);
        records.is_open_to_write(1, Clean);
        records.writes(1, 1, true);
        records.writes(1, 2, true);
        records.writes(1, 2, false);
        assert_eq!(records.get(1), Written(Count::Nothing), "in this process nothing is lost by it");
        assert_eq!(records.clone().taken_over().get(1), Lost);
        records.writes(1, 1, false);
        assert_eq!(records.taken_over().get(1), Written(Count::Nothing), "between rounds nothing is");
    }

    #[test]
    fn a_count_ends_well_only_with_itself() {
        let count = |a, b| Count::Errors(a, b);
        for (before, now, is_well) in [
            (count(3, 1), count(3, 1), true),
            (count(3, 1), count(4, 1), false),
            (count(3, 1), count(2, 1), false),
            (count(3, 1), Count::Unread, false),
            (Count::Unread, Count::Unread, false),
            (Count::Nothing, Count::Nothing, true),
        ] {
            for is_closing in [false, true] {
                let mut records = Records::default();
                records.opens(1, true, before);
                records.is_open_to_write(1, Clean);
                assert!(!is_closing || records.closes(1));
                assert_eq!(records.ends(1, now), is_well, "{before:?} {now:?}");
            }
        }
    }

    #[test]
    fn what_is_kept_of_the_disks_has_an_end() {
        let mut records = Records::default();
        (1..=256).for_each(|seq| records.set(seq, Clean));
        assert_eq!((records.get(1), records.has(1), records.get(1000), records.has(1000)), (Clean, true, Clean, false));
        records.set(300, Written(Count::Errors(1, 0)));
        // The oldest went, and nobody takes it for one on which nothing was lost.
        assert_eq!((records.get(1), records.get(2), records.get(299)), (Lost, Clean, Clean));
        // What is found out from then on is kept, in the place of the next one.
        records.opens(1, true, Count::Nothing);
        assert_eq!((records.get(1), records.get(2)), (Lost, Lost));
        records.is_told(1);
        assert_eq!((records.get(1), records.get(2)), (Told, Lost));
        assert_eq!(Records::not_known().get(u64::MAX - 1), Lost);
    }
}
