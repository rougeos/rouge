//! A lock for what all threads of the program share. It is held for a few instructions, or for one
//! request to the kernel.
use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::{AtomicBool, Ordering};

use super::kernel;
use crate::numbers as n;

pub struct Lock<T> {
    taken: AtomicBool,
    inside: UnsafeCell<T>,
}

// SAFETY: whoever reaches the inside holds the lock.
unsafe impl<T: Send> Sync for Lock<T> {}

impl<T> Lock<T> {
    pub const fn new(inside: T) -> Lock<T> {
        Lock { taken: AtomicBool::new(false), inside: UnsafeCell::new(inside) }
    }

    /// Never called from a signal's entry while the same thread may hold it: whoever takes a lock that
    /// the entry takes too has shut out every signal first (`signals::with_actions`).
    pub fn take(&self) -> Held<'_, T> {
        while self.taken.swap(true, Ordering::Acquire) {
            let _ = kernel::own(n::SCHED_YIELD, &[]);
        }
        Held { lock: self }
    }
}

pub struct Held<'a, T> {
    lock: &'a Lock<T>,
}

impl<T> Deref for Held<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: the lock is held.
        unsafe { &*self.lock.inside.get() }
    }
}

impl<T> DerefMut for Held<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the lock is held, and by this value alone.
        unsafe { &mut *self.lock.inside.get() }
    }
}

impl<T> Drop for Held<'_, T> {
    fn drop(&mut self) {
        self.lock.taken.store(false, Ordering::Release);
    }
}

/// A value set once, before the program's first instruction, and only read after.
pub struct SetAtStart<T>(UnsafeCell<T>);

// SAFETY: written while there is one thread (`set`), read only afterwards.
unsafe impl<T: Sync> Sync for SetAtStart<T> {}

impl<T> SetAtStart<T> {
    pub const fn new(value: T) -> SetAtStart<T> {
        SetAtStart(UnsafeCell::new(value))
    }

    pub fn get(&self) -> &T {
        // SAFETY: nothing writes it any more.
        unsafe { &*self.0.get() }
    }

    /// # Safety
    /// Only at the start, while there is one thread and nobody holds what `get` gave.
    pub(in crate::border) unsafe fn set(&self, value: T) {
        unsafe { *self.0.get() = value };
    }
}
