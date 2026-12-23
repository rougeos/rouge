//! Reads that may never come back from the kernel, done for a launch while its caller waits
//! (T558, T584): the `stat`s that judge an open's paths (crate::opens), and the look under a
//! caller's own root for whether it is a sandbox's (the backend's bus). Such a read cannot be
//! stopped: a mount that never answers holds its thread for good. So each is run on a thread of
//! its own, waited for within a bound, and, past it, left to the kernel and counted until it comes
//! back. All of an app's count is one, whatever kind of read is stuck: at [`MAX_STUCK`], every
//! such read is refused at once, not begun. So one local client on a mount of its own that never
//! answers holds the thread that serves the app's launches for at most [`MAX_STUCK`] bounds in
//! all, and then not at all while they stay stuck.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

/// How many reads past their bound may still be waiting in the kernel, all kinds together.
pub const MAX_STUCK: usize = 4;

/// The reads of one app that went past their bound and have not come back.
#[derive(Clone, Default)]
pub struct Stuck(Arc<AtomicUsize>);

/// Why a read gave no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Late {
    /// It was not begun: [`MAX_STUCK`] are stuck already, or no thread could be started.
    Full,
    /// It went past its bound: its thread is left to it, and counted until it ends.
    Past,
}

/// Where one read is, between its thread and the caller that waits for it.
enum State {
    Running,
    Done,
    /// Its caller stopped waiting: it is counted among the stuck until it ends.
    Left,
}

impl Stuck {
    /// How many are stuck now.
    pub fn count(&self) -> usize {
        self.0.load(Ordering::Acquire)
    }

    /// `read` on a thread named `name`, waited for within `within`.
    pub fn run<T: Send + 'static>(&self, name: &str, within: Duration, read: impl FnOnce() -> T + Send + 'static) -> Result<T, Late> {
        if self.count() >= MAX_STUCK {
            return Err(Late::Full);
        }
        let stuck = Arc::clone(&self.0);
        let state = Arc::new(Mutex::new(State::Running));
        let its_state = Arc::clone(&state);
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
            let _ = tx.send(read());
            let mut state = its_state.lock().unwrap();
            if matches!(*state, State::Left) {
                stuck.fetch_sub(1, Ordering::AcqRel);
            }
            *state = State::Done;
        });
        if spawned.is_err() {
            return Err(Late::Full);
        }
        match rx.recv_timeout(within) {
            Ok(answer) => Ok(answer),
            Err(_) => {
                let mut state = state.lock().unwrap();
                // It may have ended between the wait and the lock: then its answer was sent.
                if matches!(*state, State::Done) {
                    return rx.try_recv().map_err(|_| Late::Past);
                }
                *state = State::Left;
                self.0.fetch_add(1, Ordering::AcqRel);
                Err(Late::Past)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn a_read_past_its_bound_is_counted_until_it_comes_back_and_at_the_cap_none_is_begun() {
        let stuck = Stuck::default();
        assert_eq!(stuck.run("t", Duration::from_secs(1), || 7), Ok(7));
        let t = Instant::now();
        for _ in 0..MAX_STUCK {
            assert_eq!(stuck.run("t", Duration::from_millis(50), || std::thread::sleep(Duration::from_millis(1500))), Err(Late::Past));
        }
        assert_eq!(stuck.count(), MAX_STUCK);
        // At the cap: refused at once, even a read that would answer, and its thread not started.
        let begun = Arc::new(AtomicUsize::new(0));
        let b = Arc::clone(&begun);
        let at = Instant::now();
        assert_eq!(stuck.run("t", Duration::from_secs(1), move || b.fetch_add(1, Ordering::AcqRel)), Err(Late::Full));
        assert!(at.elapsed() < Duration::from_millis(50));
        assert_eq!(begun.load(Ordering::Acquire), 0);
        assert!(t.elapsed() < Duration::from_millis(1000), "four bounds of 50 ms, not the reads");
        // Each that comes back frees its place.
        std::thread::sleep(Duration::from_millis(1800));
        assert_eq!(stuck.count(), 0);
        assert_eq!(stuck.run("t", Duration::from_secs(1), || 8), Ok(8));
    }

    #[test]
    fn clones_share_one_count() {
        let a = Stuck::default();
        let b = a.clone();
        assert_eq!(a.run("t", Duration::from_millis(20), || std::thread::sleep(Duration::from_millis(300))), Err(Late::Past));
        assert_eq!(b.count(), 1);
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(b.count(), 0);
    }
}
