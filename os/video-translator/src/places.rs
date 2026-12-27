//! Which picture lies in which of the decoder's places, and which places are still read.
//!
//! The decoder works behind the player's back: when a picture is asked for, those before it may
//! still be under way, and read their own references. So a place is given to another picture, and a
//! picture's memory is written to, only when no picture under way uses it. That holds too after the
//! player has given the surface back.
#![forbid(unsafe_code)]

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Decoding,
    Decoded,
    /// The decoder said that it is damaged.
    Damaged,
}

/// A picture in a place. The decoder finds a reference by its time, so a picture keeps its place for
/// as long as another may refer to it.
struct Held<P> {
    surface: u32,
    /// Kept so that the memory outlives the decoder's use of it.
    _memory: P,
    time: u64,
    state: State,
    /// The places that it reads, while it is decoded.
    reads: BTreeSet<usize>,
    /// The decoder could not read all of its data.
    has_fault: bool,
    /// The player gave the surface back, or a newer picture for it was refused. No other picture finds
    /// this one, and it goes as soon as nothing under way uses it.
    is_given_back: bool,
}

pub struct Places<P> {
    all: Vec<Option<Held<P>>>,
}

impl<P> Places<P> {
    pub fn new(count: usize) -> Self {
        Places {
            all: (0..count).map(|_| None).collect(),
        }
    }

    fn held(&self) -> impl Iterator<Item = (usize, &Held<P>)> {
        let all = self.all.iter().enumerate();
        all.filter_map(|(at, it)| Some((at, it.as_ref()?)))
    }

    /// The pictures that the player still has, except those that it gave back.
    fn known(&self) -> impl Iterator<Item = (usize, &Held<P>)> {
        self.held().filter(|(_, it)| !it.is_given_back)
    }

    fn under_way(&self) -> impl Iterator<Item = &Held<P>> {
        self.held()
            .map(|(_, it)| it)
            .filter(|it| it.state == State::Decoding)
    }

    fn is_read(&self, place: usize) -> bool {
        self.under_way().any(|it| it.reads.contains(&place))
    }

    /// The pictures that a new one may refer to: each surface and its time.
    pub fn references(&self) -> impl Iterator<Item = (u32, u64)> + '_ {
        self.known().map(|(_, it)| (it.surface, it.time))
    }

    /// How far the surface's picture is. One that was given back counts until it is done: until then
    /// the decoder writes to its memory.
    pub fn state(&self, surface: u32) -> Option<State> {
        let known = self.known().find(|(_, it)| it.surface == surface);
        let known = known.map(|(_, it)| it.state);
        known.or(self.written(surface).map(|_| State::Decoding))
    }

    /// The picture under way that is decoded into this surface.
    pub fn written(&self, surface: u32) -> Option<u64> {
        let mut all = self.under_way();
        all.find(|it| it.surface == surface).map(|it| it.time)
    }

    /// A picture under way that is decoded into this surface or reads it, also one that was given back.
    /// Until it is done, nothing else may be written there.
    pub fn used(&self, surface: u32) -> Option<u64> {
        let is_its = |place: &usize| self.all[*place].as_ref().is_some_and(|it| it.surface == surface);
        let read = || self.under_way().find(|it| it.reads.iter().any(is_its));
        self.written(surface).or_else(|| Some(read()?.time))
    }

    /// The surfaces whose picture is damaged, or not there yet.
    pub fn not_whole(&self) -> BTreeSet<u32> {
        let all = self.known().filter(|(_, it)| it.state != State::Decoded);
        all.map(|(_, it)| it.surface).collect()
    }

    pub fn is_under_way(&self, time: u64) -> bool {
        self.under_way().any(|it| it.time == time)
    }

    /// The picture that will be done first.
    pub fn oldest(&self) -> Option<u64> {
        self.under_way().map(|it| it.time).min()
    }

    /// The place for a new picture in `surface`, which nothing under way uses: the one it had, an
    /// empty one, or the one whose picture is the oldest that is neither in `needed` nor used by a
    /// picture under way. `None` while there is none.
    pub fn free(&self, surface: u32, needed: &BTreeSet<u32>) -> Option<usize> {
        let same = self.known().find(|(_, it)| it.surface == surface);
        let can_go = |(at, it): &(usize, &Held<P>)| {
            it.state != State::Decoding && !needed.contains(&it.surface) && !self.is_read(*at)
        };
        same.map(|(at, _)| at)
            .or_else(|| self.all.iter().position(Option::is_none))
            .or_else(|| {
                let oldest = self.held().filter(can_go).min_by_key(|(_, it)| it.time);
                oldest.map(|(at, _)| at)
            })
    }

    /// Puts a picture that the decoder has into a place that `free` gave. It reads the pictures in
    /// `needed`.
    pub fn put(&mut self, place: usize, surface: u32, memory: P, time: u64, needed: &BTreeSet<u32>) {
        let read = self.known().filter(|(_, it)| needed.contains(&it.surface));
        let reads = read.map(|(at, _)| at).collect();
        self.all[place] = Some(Held {
            surface,
            _memory: memory,
            time,
            state: State::Decoding,
            reads,
            has_fault: false,
            is_given_back: false,
        });
    }

    /// The decoder could not read all data of the picture of this time. It may say so only there, and
    /// before or after the picture itself comes back.
    pub fn fault(&mut self, time: u64) {
        if let Some(held) = self.all.iter_mut().flatten().find(|it| it.time == time) {
            held.has_fault = true;
            if held.state == State::Decoded {
                held.state = State::Damaged;
            }
        }
    }

    /// The decoder is done with the picture in this place. Gives its time.
    pub fn done(&mut self, place: usize, is_damaged: bool) -> Option<u64> {
        let held = self.all.get_mut(place)?.as_mut()?;
        held.state = if is_damaged || held.has_fault {
            State::Damaged
        } else {
            State::Decoded
        };
        held.reads.clear();
        let time = held.time;
        self.clear();
        Some(time)
    }

    /// The player gave a surface back: its memory goes, now or when nothing under way uses it.
    pub fn give_back(&mut self, surface: u32) {
        for held in self.all.iter_mut().flatten() {
            held.is_given_back |= held.surface == surface;
        }
        self.clear();
    }

    fn clear(&mut self) {
        for place in 0..self.all.len() {
            let is_over = self.all[place]
                .as_ref()
                .is_some_and(|it| it.is_given_back && it.state != State::Decoding);
            if is_over && !self.is_read(place) {
                self.all[place] = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::{Rc, Weak};

    fn set(surfaces: &[u32]) -> BTreeSet<u32> {
        surfaces.iter().copied().collect()
    }

    /// As the queue does it, with the surface's number for its time.
    fn send(places: &mut Places<Rc<u32>>, surface: u32, needed: &[u32]) -> (usize, Weak<u32>) {
        let place = places.free(surface, &set(needed)).expect("a place");
        let memory = Rc::new(surface);
        let left = Rc::downgrade(&memory);
        places.put(place, surface, memory, surface as u64, &set(needed));
        (place, left)
    }

    #[test]
    fn a_picture_that_is_still_read_keeps_its_place() {
        let mut places = Places::new(2);
        let (first, _) = send(&mut places, 1, &[]);
        places.done(first, false);
        let (second, _) = send(&mut places, 2, &[1]);
        // The next one needs neither. The first is done, but the second still reads it.
        assert_eq!(places.free(3, &set(&[])), None);
        assert_eq!(places.oldest(), Some(2));
        places.done(second, false);
        assert_eq!(places.free(3, &set(&[])), Some(first));
        assert_eq!(places.free(3, &set(&[1])), Some(second));
    }

    #[test]
    fn a_surface_that_is_given_back_stays_until_it_is_read() {
        let mut places = Places::new(3);
        let (first, memory) = send(&mut places, 1, &[]);
        places.done(first, false);
        let (second, other) = send(&mut places, 2, &[1]);
        places.give_back(1);
        places.give_back(2);
        assert!(memory.upgrade().is_some() && other.upgrade().is_some());
        // Nobody can ask for it any more, and its place is not empty.
        assert_eq!(places.references().count(), 0);
        assert_eq!(places.free(3, &set(&[])), Some(2));
        places.done(second, false);
        assert!(memory.upgrade().is_none() && other.upgrade().is_none());
        assert_eq!(places.free(3, &set(&[])), Some(first));
    }

    #[test]
    fn a_picture_that_is_given_up_is_waited_for_and_not_found() {
        let mut places = Places::new(3);
        let (first, _) = send(&mut places, 1, &[]);
        // The next picture for this surface was refused while the first was under way.
        places.give_back(1);
        assert_eq!(places.references().count(), 0);
        assert_eq!(
            (places.used(1), places.state(1)),
            (Some(1), Some(State::Decoding))
        );
        places.done(first, false);
        assert_eq!((places.used(1), places.state(1)), (None, None));
        // The same while another reads it.
        let (first, _) = send(&mut places, 1, &[]);
        places.done(first, false);
        let (second, _) = send(&mut places, 2, &[1]);
        places.give_back(1);
        assert_eq!((places.used(1), places.state(1)), (Some(2), None));
        assert_eq!(places.not_whole(), set(&[2]));
        places.done(second, false);
        assert_eq!((places.used(1), places.not_whole()), (None, set(&[])));
    }

    #[test]
    fn a_fault_in_the_data_counts_before_and_after_the_picture() {
        let mut places = Places::new(3);
        let (first, _) = send(&mut places, 1, &[]);
        places.fault(1);
        assert_eq!(places.state(1), Some(State::Decoding));
        places.done(first, false);
        let (second, _) = send(&mut places, 2, &[]);
        places.done(second, false);
        places.fault(2);
        let damaged = Some(State::Damaged);
        assert_eq!((places.state(1), places.state(2)), (damaged, damaged));
        assert_eq!(places.not_whole(), set(&[1, 2]));
    }

    #[test]
    fn a_surface_that_is_still_read_is_waited_for() {
        let mut places = Places::new(3);
        let (first, _) = send(&mut places, 1, &[]);
        assert_eq!((places.used(1), places.written(1)), (Some(1), Some(1)));
        places.done(first, false);
        assert_eq!(places.used(1), None);
        let (second, _) = send(&mut places, 2, &[1]);
        // It is done, so it can be shown, but not written to.
        assert_eq!((places.used(1), places.written(1)), (Some(2), None));
        assert_eq!(places.state(1), Some(State::Decoded));
        places.done(second, true);
        assert_eq!((places.used(1), places.state(2)), (None, Some(State::Damaged)));
        // Then it gets the place that it had.
        assert_eq!(places.free(1, &set(&[])), Some(first));
    }
}
