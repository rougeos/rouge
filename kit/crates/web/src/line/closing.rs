//! How what the other side sent is closed, when it is not known to be a picture's.
//!
//! Closing a file asks its file system, and a connection may wait for its other side. So **everything of that
//! kind goes through here**, and so does whatever such things may still wait in: to a thread that nobody waits
//! for. No thread that holds a lock of the line's or the engine's ever closes one.
//!
//! A line has few of them: for what strangers send to its door on macOS, which has an end too, for the first
//! message with something that is no picture, which ends it, and for its own end. One message may bring
//! thousands of things, and until they are closed they take room in the app. So there is no other engine while
//! [`MOST`] are held up.

use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::Builder;
use std::time::{Duration, Instant};

const MOST: usize = 4;
/// It takes far less than this, unless somebody holds it up.
const SLOW: Duration = Duration::from_secs(1);

/// When each began that is still under way, in the whole app.
static UNDER_WAY: Mutex<Vec<Weak<Instant>>> = Mutex::new(Vec::new());

fn under_way() -> MutexGuard<'static, Vec<Weak<Instant>>> {
    UNDER_WAY.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Closes it, whatever it is, on a thread of its own.
pub(crate) fn let_go<T: Send + 'static>(it: T) {
    let began = Arc::new(Instant::now());
    let mut all = under_way();
    clean(&mut all);
    all.push(Arc::downgrade(&began));
    drop(all);
    // Without a thread `it` stays, as this one still does not wait. Its mark goes: nobody will ever close it.
    let it = ManuallyDrop::new(it);
    let closes = move || {
        drop(ManuallyDrop::into_inner(it));
        drop(began);
    };
    Builder::new().name("kit-web-closes".into()).spawn(closes).ok();
}

/// Leaves out those that are done.
fn clean(all: &mut Vec<Weak<Instant>>) {
    all.retain(|began| began.strong_count() > 0);
}

/// Whether so much is held up that no other engine should be started.
pub(crate) fn is_held_up() -> bool {
    let mut all = under_way();
    clean(&mut all);
    all.iter().filter_map(Weak::upgrade).filter(|began| began.elapsed() >= SLOW).count() >= MOST
}

/// Something that what came may still wait in. Whoever drops it, it is let go.
pub(crate) struct Apart<T: Send + 'static> {
    it: ManuallyDrop<T>,
}

impl<T: Send + 'static> Apart<T> {
    pub(super) fn new(it: T) -> Self {
        Apart { it: ManuallyDrop::new(it) }
    }
}

impl<T: Send + 'static> Deref for Apart<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.it
    }
}

impl<T: Send + 'static> Drop for Apart<T> {
    fn drop(&mut self) {
        // SAFETY: taken once, as nobody has this one after.
        let_go(unsafe { ManuallyDrop::take(&mut self.it) });
    }
}

#[cfg(test)]
#[path = "closing_tests.rs"]
mod tests;
