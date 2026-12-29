//! The three signals that are never held back, when somebody sends one: the translator holds them
//! back for the program in the kernel's place.
//!
//! One of each is kept for a thread, as the kernel keeps one of a standard signal. A kept one that the
//! program does not hold back has its bit in `Thread::waiting`, and is delivered as the program goes on.
use core::sync::atomic::Ordering;

use super::{bit, BUS, SEGV, SYS};
use crate::border::thread::Thread;
use crate::layouts::signals::SignalInfo64;

/// In `Thread::waiting`: a signal that the kernel holds back for the program lies in `waiting_signal`.
pub const SLOT: i32 = 1;

/// In the order in which the kernel would take them.
const THREE: [i32; 3] = [BUS, SEGV, SYS];

/// The bit in `Thread::waiting` of the one at this place.
fn waiting_bit(place: usize) -> i32 {
    2 << place
}

fn is_held(thread: &Thread, signal: i32) -> bool {
    thread.believed_held.get() & bit(signal) != 0
}

fn is_kept(thread: &Thread, place: usize) -> bool {
    thread.kept.load(Ordering::Relaxed) & 1 << place != 0
}

/// From a signal's entry. A second one of the same is one with the first.
pub(super) fn keep(thread: &Thread, info: &SignalInfo64) {
    if let Some(place) = THREE.iter().position(|&signal| signal == info.signal) {
        if !is_kept(thread, place) {
            thread.kept_info[place].set(*info);
            thread.kept.fetch_or(1 << place, Ordering::Relaxed);
        }
        update(thread);
    }
}

/// After what is kept, or what the program holds back, has changed.
pub(super) fn update(thread: &Thread) {
    for (place, &signal) in THREE.iter().enumerate() {
        if !is_kept(thread, place) {
            continue;
        }
        if is_held(thread, signal) {
            thread.waiting.fetch_and(!waiting_bit(place), Ordering::Relaxed);
        } else {
            thread.waiting.fetch_or(waiting_bit(place), Ordering::Relaxed);
        }
    }
}

fn remove(thread: &Thread, place: usize) -> SignalInfo64 {
    let info = thread.kept_info[place].get();
    thread.waiting.fetch_and(!waiting_bit(place), Ordering::Relaxed);
    thread.kept.fetch_and(!(1 << place), Ordering::Relaxed);
    info
}

/// The next that is to be delivered now.
pub(super) fn take(thread: &Thread) -> Option<SignalInfo64> {
    let waiting = thread.waiting.load(Ordering::Relaxed);
    (0..THREE.len()).find(|&place| waiting & waiting_bit(place) != 0).map(|place| remove(thread, place))
}

/// One of `set` that is kept, for a program that waits for it instead of having it delivered.
pub fn take_kept(thread: &Thread, set: u64) -> Option<SignalInfo64> {
    (0..THREE.len())
        .find(|&place| is_kept(thread, place) && set & bit(THREE[place]) != 0)
        .map(|place| remove(thread, place))
}

/// Those that are kept, as `sigpending` tells them.
pub fn kept_set(thread: &Thread) -> u64 {
    let kept = THREE.iter().enumerate().filter(|&(place, _)| is_kept(thread, place));
    kept.fold(0, |set, (_, &signal)| set | bit(signal))
}

/// In a child: what was sent to the parent is not the child's.
pub fn forget_kept(thread: &Thread) {
    thread.kept.store(0, Ordering::Relaxed);
    thread.waiting.fetch_and(SLOT, Ordering::Relaxed);
}
