//! The keys a virtual list's rows go by in the renderer (T1581). The renderer asks for every row's
//! key again each time it is told that keys changed, so a key must not change when the interface
//! only mounts rows or takes them away, which is what a scroll does.
//!
//! A row not mounted has its place's plain key. A row that is mounted takes the key its place had
//! and keeps it, wherever it goes. No two places have one key at any time.
//!
//! The renderer keeps each row's measured height by its key. When the list's row height changes,
//! every row not mounted takes a new key, so that no height measured before is used for it.

use std::collections::{HashMap, HashSet};

use crate::NodeId;

/// The place a key was made for, and a number that sets it apart from earlier keys of that place:
/// 0 for the plain one.
pub type RowKey = (usize, u64);

#[derive(Default)]
pub struct RowKeys {
    /// Each mounted row's key.
    rows: HashMap<NodeId, RowKey>,
    /// Which mounted row is at a place.
    at: HashMap<usize, NodeId>,
    /// The places whose plain key is used up, and the number of the one they have instead.
    places: HashMap<usize, u64>,
    /// The number of every other place: 0 until the row height first changes.
    plain: u64,
    /// The row height the app gave, as last seen.
    height: Option<Option<u32>>,
    /// The last number given out. One for the whole list, so that none comes twice.
    last: u64,
    version: u64,
}

impl RowKeys {
    /// The key of the row at place `i`.
    pub fn key(&self, i: usize) -> RowKey {
        self.at.get(&i).map_or_else(|| self.vacant(i), |c| self.rows[c])
    }

    /// Goes up when, and only when, some place's key has changed.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The child whose key is `key`, while it is mounted.
    pub fn child(&self, key: RowKey) -> Option<NodeId> {
        self.rows.iter().find(|&(_, &k)| k == key).map(|(&c, _)| c)
    }

    fn vacant(&self, i: usize) -> RowKey {
        (i, self.places.get(&i).copied().unwrap_or(self.plain))
    }

    fn use_up(&mut self, place: usize) {
        self.last += 1;
        self.places.insert(place, self.last);
    }

    /// The list's mounted rows are now `now`, as (place, child), in rows of the height `height`.
    /// `is_held` says of a child that has gone whether something is kept by its key that must not
    /// pass to what comes to its place later: its key is then given up with it.
    ///
    /// A batch of a scroll changes a few of some hundreds of rows, so only those are worked on.
    pub fn set(&mut self, now: &[(usize, NodeId)], height: Option<f32>, is_held: impl Fn(NodeId) -> bool) {
        let height = height.map(f32::to_bits);
        let is_new_height = self.height.replace(height).is_some_and(|was| was != height);
        if is_new_height {
            self.last += 1;
            self.plain = self.last;
            self.places.clear();
        }
        let now: HashMap<usize, NodeId> = now.iter().copied().collect();
        // Who is no longer where they were, and who is where they were not.
        let left: Vec<(usize, NodeId)> = self.at.iter().filter(|&(i, c)| now.get(i) != Some(c)).map(|(&i, &c)| (i, c)).collect();
        let came: Vec<(usize, NodeId)> = now.iter().filter(|&(i, c)| self.at.get(i) != Some(c)).map(|(&i, &c)| (i, c)).collect();
        let arrived: HashSet<NodeId> = came.iter().map(|&(_, c)| c).collect();
        // Every place whose key can differ afterwards, with its key as it is.
        let borns = left.iter().chain(&came).filter_map(|(_, c)| Some(self.rows.get(c)?.0));
        let before: Vec<(usize, RowKey)> = left.iter().chain(&came).map(|&(i, _)| i).chain(borns).map(|i| (i, self.key(i))).collect();

        let mut replaced = HashSet::new();
        for &(i, child) in left.iter().filter(|(_, c)| !arrived.contains(c)) {
            let Some(key) = self.rows.remove(&child) else { continue };
            if now.contains_key(&i) {
                replaced.insert(i);
            }
            if is_held(child) && self.vacant(key.0) == key {
                self.use_up(key.0);
            }
        }
        // The rows that moved first, so that no new row takes a key that one of them carries.
        for (i, child) in &came {
            let Some(&key) = self.rows.get(child) else { continue };
            if key.0 != *i && self.vacant(key.0) == key {
                self.use_up(key.0);
            }
        }
        for &(i, child) in &came {
            if self.rows.contains_key(&child) {
                continue;
            }
            // Another row in one step is another row: it gets a key of its own.
            if replaced.contains(&i) {
                self.use_up(i);
            }
            self.rows.insert(child, self.vacant(i));
        }
        self.at = now;
        // A new row height changes keys at places that no row has been at, too.
        if is_new_height || before.into_iter().any(|(i, key)| self.key(i) != key) {
            self.version += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list as the interface has it: its length and its mounted rows by place.
    #[derive(Default)]
    struct List {
        count: usize,
        rows: HashMap<usize, NodeId>,
        next: NodeId,
        height: u8,
    }

    impl List {
        fn child(&mut self) -> NodeId {
            self.next += 1;
            self.next
        }

        /// Places move by `by` from `from` on: rows put in or taken away above them.
        fn shift(&mut self, from: usize, by: isize) {
            self.rows = self
                .rows
                .drain()
                .filter(|(i, _)| by > 0 || *i < from || *i >= from + by.unsigned_abs())
                .map(|(i, c)| (if i < from { i } else { i.saturating_add_signed(by) }, c))
                .collect();
            self.count = self.count.saturating_add_signed(by);
        }

        fn step(&mut self, roll: &mut impl FnMut(usize) -> usize) {
            let at = roll(self.count.max(1));
            match roll(10) {
                0 if self.count < 60 => {
                    let by = 1 + roll(5);
                    self.shift(at.min(self.count), by as isize);
                }
                1 if self.count > 0 => {
                    let by = (1 + roll(5)).min(self.count - at.min(self.count - 1));
                    self.shift(at.min(self.count - 1), -(by as isize));
                }
                // Two swapped, mounted or not.
                2 if self.count > 1 => {
                    let other = roll(self.count);
                    let (a, b) = (self.rows.remove(&at), self.rows.remove(&other));
                    self.rows.extend(a.map(|c| (other, c)));
                    self.rows.extend(b.map(|c| (at, c)));
                }
                // One replaced at its place.
                3 if self.rows.contains_key(&at) => {
                    let child = self.child();
                    self.rows.insert(at, child);
                }
                // A band comes in, or goes.
                4 | 5 => {
                    for i in at..(at + 1 + roll(12)).min(self.count) {
                        if !self.rows.contains_key(&i) {
                            let child = self.child();
                            self.rows.insert(i, child);
                        }
                    }
                }
                6 => {
                    let end = at + 1 + roll(12);
                    self.rows.retain(|i, _| *i < at || *i >= end);
                }
                7 if roll(6) == 0 => self.rows.clear(),
                8 if roll(10) == 0 => {
                    self.rows.clear();
                    self.count = if roll(2) == 0 { 0 } else { roll(61) };
                }
                9 if roll(8) == 0 => self.height ^= 1,
                _ => {}
            }
        }
    }

    fn key_of(keys: &RowKeys, child: NodeId) -> RowKey {
        keys.rows[&child]
    }

    #[test]
    fn random_steps() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut roll = move |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n.max(1) as u64) as usize
        };
        let (mut list, mut keys) = (List { count: 30, ..Default::default() }, RowKeys::default());
        for step in 0..5000 {
            let before: Vec<RowKey> = (0..list.count).map(|i| keys.key(i)).collect();
            let (count, version, height_was) = (list.count, keys.version(), list.height);
            let was: HashSet<NodeId> = list.rows.values().copied().collect();
            list.step(&mut roll);
            let now: Vec<(usize, NodeId)> = list.rows.iter().map(|(&i, &c)| (i, c)).collect();
            let kept: Vec<(NodeId, RowKey)> = now.iter().filter(|(_, c)| was.contains(c)).map(|&(_, c)| (c, key_of(&keys, c))).collect();
            // Some rows that go hold something.
            let held = roll(3);
            let height = list.height;
            keys.set(&now, Some(f32::from(height)), |c| c % 3 == held as NodeId);
            let after: Vec<RowKey> = (0..list.count).map(|i| keys.key(i)).collect();
            assert_eq!(after.iter().collect::<HashSet<_>>().len(), after.len(), "two places with one key at step {step}");
            for (child, key) in kept {
                assert_eq!(key_of(&keys, child), key, "a row that stayed has another key at step {step}");
            }
            if list.height != height_was && step > 0 {
                for (i, key) in after.iter().enumerate() {
                    assert!(list.rows.contains_key(&i) || !before.contains(key), "place {i} keeps a key of the old height, step {step}");
                }
            }
            if keys.version() == version {
                for i in 0..count.min(list.count) {
                    assert_eq!(after[i], before[i], "place {i} has another key and the version did not say so, step {step}");
                }
            }
        }
    }

    #[test]
    fn mounting_and_taking_away_change_no_key() {
        let mut keys = RowKeys::default();
        keys.set(&[(0, 1), (1, 2)], None, |_| false);
        keys.set(&[(1, 2), (2, 3)], None, |_| false);
        keys.set(&[(40, 4)], None, |_| false);
        keys.set(&[], None, |_| false);
        assert_eq!(keys.version(), 0);
        assert_eq!(keys.key(2), (2, 0));
    }

    #[test]
    fn a_held_row_takes_its_key_with_it() {
        let mut keys = RowKeys::default();
        keys.set(&[(5, 1)], None, |_| false);
        keys.set(&[], None, |c| c == 1);
        assert_ne!(keys.key(5), (5, 0));
        assert_eq!(keys.version(), 1);
    }

    #[test]
    fn a_new_height_renames_the_rows_not_mounted() {
        let mut keys = RowKeys::default();
        keys.set(&[(5, 1)], Some(24.0), |_| false);
        keys.set(&[(5, 1)], Some(36.0), |_| false);
        assert_eq!((keys.key(5), keys.version()), ((5, 0), 1));
        assert_ne!(keys.key(6), (6, 0));
    }

    #[test]
    fn two_rows_put_above_twice() {
        let mut keys = RowKeys::default();
        keys.set(&[(50, 1)], None, |_| false);
        keys.set(&[(51, 2), (52, 1)], None, |_| false);
        keys.set(&[(50, 3), (52, 2), (54, 1)], None, |_| false);
        let all: HashSet<RowKey> = (48..58).map(|i| keys.key(i)).collect();
        assert_eq!(all.len(), 10);
    }
}
