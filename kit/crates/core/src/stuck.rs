//! Reads that may never come back from the kernel, done for a launch while its caller waits
//! (T558, T584): the `stat`s that judge an open's paths (crate::opens), and the look under a
//! caller's own root for whether it is a sandbox's (the backend's bus). Such a read cannot be
//! stopped: a mount that never answers holds its thread for good. So each is run on a thread of
//! its own, waited for within a bound, and, past it, left to the kernel. All of an app's count is
//! one, whatever kind of read: each read holds a place in it from its beginning until its thread
//! ends, answered or not, and at [`MAX_STUCK`] no read is begun, every one refused at once. So
//! there are never more than [`MAX_STUCK`] such threads counted, in flight or stuck; a thread that
//! has given its place back, just before it sends its answer and ends, may for that instant be
//! one more, waiting on nothing (its channel is unbounded). One local client on a
//! mount of its own that never answers holds the thread that serves the app's launches for at
//! most [`MAX_STUCK`] bounds in all, and then not at all while they stay stuck.
//!
//! An app that asks for itself, on threads of its own, may begin many reads at one moment (the files
//! a person has selected), and none of them is stuck. Its count is made with [`Stuck::in_turn`]: a
//! read waits for a place within its own bound, and is refused at once only when every place is held
//! by a read already past its bound.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};

/// How many reads may be under way at once, in flight or past their bound and still waiting in
/// the kernel, all kinds together.
pub const MAX_STUCK: usize = 4;

/// The reads of one app whose threads have not ended: in flight, or past their bound.
#[derive(Clone, Default)]
pub struct Stuck {
    reads: Arc<Reads>,
    is_in_turn: bool,
}

#[derive(Default)]
struct Reads {
    under_way: Mutex<UnderWay>,
    /// A read ended, or went past its bound.
    changed: Condvar,
}

#[derive(Default)]
struct UnderWay {
    /// The next read's number.
    next: u64,
    /// Each read's number, and whether its caller has given it up at its bound.
    reads: Vec<(u64, bool)>,
}

impl Reads {
    fn lock(&self) -> MutexGuard<'_, UnderWay> {
        self.under_way.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Why a read gave no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Late {
    /// It was not begun: [`MAX_STUCK`] are under way already (and, in turn, no place came free in
    /// time or can be expected to), or no thread could be started. The
    /// caller cannot tell the two apart, and reports both as a stall (the bus's `Stalled`, whose
    /// message speaks of earlier reads that still wait; for a thread that would not start, that
    /// says more than is known).
    Full,
    /// It went past its bound: its thread is left to it, holding its place until it ends.
    Past,
    /// Its thread ended with no answer (a panic: a fault of ours, not a slow disk).
    Ended,
}

/// A read begun by [`Stuck::begin`] on its own thread, waited for with [`Running::wait`]. Its place
/// in the count is its thread's, given back when the thread ends, however its caller stops
/// waiting.
pub struct Running<T> {
    rx: mpsc::Receiver<T>,
    began: Instant,
    reads: Arc<Reads>,
    number: u64,
}

/// A place in the count, given back when it is dropped: by the read's thread as it ends, on every
/// way out of it, a panic included, or with the thread's work when no thread could be started.
struct Place {
    reads: Arc<Reads>,
    number: u64,
}

impl Drop for Place {
    fn drop(&mut self) {
        self.reads.lock().reads.retain(|r| r.0 != self.number);
        self.reads.changed.notify_all();
    }
}

impl Stuck {
    /// A count whose [`run`](Self::run) waits for a place: for a caller that may wait, never for a
    /// thread that serves others.
    pub fn in_turn() -> Stuck {
        Stuck { is_in_turn: true, ..Stuck::default() }
    }

    /// How many are under way now.
    pub fn count(&self) -> usize {
        self.reads.lock().reads.len()
    }

    /// `read` on a thread named `name`, waited for within `within`, its turn included. With nothing left
    /// of that it is not begun, and is [`Late::Past`]: nobody would wait for it, and it could stay for ever.
    pub fn run<T: Send + 'static>(&self, name: &str, within: Duration, read: impl FnOnce() -> T + Send + 'static) -> Result<T, Late> {
        let began = Instant::now();
        let place = self.place(if self.is_in_turn { within } else { Duration::ZERO })?;
        if began.elapsed() >= within {
            return Err(Late::Past);
        }
        start(place, began, name, read)?.wait(within)
    }

    /// `read` begun on a thread named `name`, not waited for yet; refused at once ([`Late::Full`])
    /// when [`MAX_STUCK`] are under way already or no thread could be started. Its place is taken
    /// before its thread is started, so the count never passes the cap, whoever begins reads.
    pub fn begin<T: Send + 'static>(&self, name: &str, read: impl FnOnce() -> T + Send + 'static) -> Result<Running<T>, Late> {
        start(self.place(Duration::ZERO)?, Instant::now(), name, read)
    }

    /// A place in the count, waited for within `wait` while a read that is not past its bound holds
    /// one.
    fn place(&self, wait: Duration) -> Result<Place, Late> {
        let began = Instant::now();
        let mut now = self.reads.lock();
        while now.reads.len() >= MAX_STUCK {
            let rest = wait.saturating_sub(began.elapsed());
            if rest.is_zero() || now.reads.iter().all(|r| r.1) {
                return Err(Late::Full);
            }
            now = self.reads.changed.wait_timeout(now, rest).unwrap_or_else(PoisonError::into_inner).0;
        }
        let number = now.next;
        now.next += 1;
        now.reads.push((number, false));
        Ok(Place { reads: Arc::clone(&self.reads), number })
    }
}

/// `read` on a thread of its own, which holds `place`.
fn start<T: Send + 'static>(place: Place, began: Instant, name: &str, read: impl FnOnce() -> T + Send + 'static) -> Result<Running<T>, Late> {
    let (reads, number) = (Arc::clone(&place.reads), place.number);
    let (tx, rx) = mpsc::channel();
    // Not started: the work is dropped with its place, which is given back.
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
        let place = place;
        let answer = read();
        // Given back before the answer is sent, so that a caller that has the answer finds
        // its place free.
        drop(place);
        let _ = tx.send(answer);
    });
    if spawned.is_err() {
        return Err(Late::Full);
    }
    Ok(Running { rx, began, reads, number })
}

impl<T> Running<T> {
    /// Its answer if it comes within `wait`, else the read, still running, back to be waited for
    /// again.
    pub fn answer_within(self, wait: Duration) -> Result<Result<T, Late>, Running<T>> {
        match self.rx.recv_timeout(wait) {
            Ok(answer) => Ok(Ok(answer)),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(self),
            Err(mpsc::RecvTimeoutError::Disconnected) => Ok(Err(Late::Ended)),
        }
    }

    /// Its answer within `within` of its beginning; past it, [`Late::Past`], and the read keeps
    /// its place until it ends.
    pub fn wait(self, within: Duration) -> Result<T, Late> {
        let rest = within.saturating_sub(self.began.elapsed());
        match self.rx.recv_timeout(rest) {
            Ok(answer) => Ok(answer),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(Late::Ended),
            // It may have answered between the wait and now.
            Err(mpsc::RecvTimeoutError::Timeout) => self.rx.try_recv().map_err(|e| match e {
                mpsc::TryRecvError::Empty => {
                    self.mark_past();
                    Late::Past
                }
                mpsc::TryRecvError::Disconnected => Late::Ended,
            }),
        }
    }

    /// Its place is not waited for any more, unless its thread has just given it back.
    fn mark_past(&self) {
        if let Some(read) = self.reads.lock().reads.iter_mut().find(|r| r.0 == self.number) {
            read.1 = true;
        }
        self.reads.changed.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;

    #[test]
    fn a_read_that_nobody_has_time_for_is_not_begun() {
        for stuck in [Stuck::default(), Stuck::in_turn()] {
            let begun = Arc::new(AtomicUsize::new(0));
            let b = Arc::clone(&begun);
            assert_eq!(stuck.run("t", Duration::ZERO, move || b.fetch_add(1, Ordering::AcqRel)), Err(Late::Past));
            std::thread::sleep(Duration::from_millis(50));
            assert_eq!((begun.load(Ordering::Acquire), stuck.count()), (0, 0));
        }
    }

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
    fn a_read_begun_and_dropped_unanswered_is_counted_until_it_ends_and_one_answered_inline_is_not() {
        let stuck = Stuck::default();
        // Answered within the first, short wait: nothing counted.
        let quick = stuck.begin("t", || 5).unwrap();
        assert!(matches!(quick.answer_within(Duration::from_millis(500)), Ok(Ok(5))));
        assert_eq!(stuck.count(), 0);
        // Not within it: given back, then waited for to its bound from its beginning.
        let slow = stuck.begin("t", || std::thread::sleep(Duration::from_millis(200))).unwrap();
        let Err(slow) = slow.answer_within(Duration::from_millis(20)) else { panic!("answered too soon") };
        let t = Instant::now();
        assert_eq!(slow.wait(Duration::from_millis(1000)), Ok(()));
        assert!(t.elapsed() < Duration::from_millis(500));
        assert_eq!(stuck.count(), 0);
        // Dropped while it runs: counted until it ends.
        let left = stuck.begin("t", || std::thread::sleep(Duration::from_millis(300))).unwrap();
        drop(left);
        assert_eq!(stuck.count(), 1);
        std::thread::sleep(Duration::from_millis(600));
        assert_eq!(stuck.count(), 0);
        // A read that panics is not counted once it has ended, waited for or not, and says so: it
        // is not a slow disk.
        let panics = stuck.begin("t", || -> u8 { panic!("a read that panics, in a test") }).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        assert!(matches!(panics.answer_within(Duration::from_millis(100)), Ok(Err(Late::Ended))));
        let panics = stuck.begin("t", || -> u8 { panic!("a read that panics, in a test") }).unwrap();
        assert_eq!(panics.wait(Duration::from_secs(1)), Err(Late::Ended));
        let panics = stuck.begin("t", || -> u8 { panic!("a read that panics, in a test") }).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        drop(panics);
        assert_eq!(stuck.count(), 0);
    }

    #[test]
    fn reads_in_flight_hold_their_place_so_the_count_never_passes_the_cap() {
        // Begun and not yet past their bound, they count: a fifth is refused at once, and the
        // count is never more than the cap, however the reads end.
        let stuck = Stuck::default();
        let running: Vec<_> = (0..MAX_STUCK).map(|_| stuck.begin("t", || std::thread::sleep(Duration::from_millis(400))).unwrap()).collect();
        assert_eq!(stuck.count(), MAX_STUCK);
        assert!(matches!(stuck.begin("t", || ()), Err(Late::Full)));
        for r in running {
            assert_eq!(r.wait(Duration::from_millis(20)), Err(Late::Past));
        }
        assert_eq!(stuck.count(), MAX_STUCK);
        std::thread::sleep(Duration::from_millis(800));
        assert_eq!(stuck.count(), 0);
    }

    #[test]
    fn in_turn_a_read_waits_for_healthy_ones_and_not_for_those_past_their_bound() {
        let stuck = Stuck::in_turn();
        // Many at one moment, each answered: never more than the cap under way.
        let most = Arc::new(AtomicUsize::new(0));
        let asked: Vec<_> = (0..MAX_STUCK * 5)
            .map(|i| {
                let (stuck, most) = (stuck.clone(), Arc::clone(&most));
                std::thread::spawn(move || {
                    let of = stuck.clone();
                    stuck.run("t", Duration::from_secs(20), move || {
                        most.fetch_max(of.count(), Ordering::AcqRel);
                        std::thread::sleep(Duration::from_millis(30));
                        i
                    })
                })
            })
            .collect();
        for (i, a) in asked.into_iter().enumerate() {
            assert_eq!(a.join().unwrap(), Ok(i));
        }
        assert_eq!((most.load(Ordering::Acquire), stuck.count()), (MAX_STUCK, 0));

        // Its turn is within its own bound, not beside it.
        let (hold, held) = mpsc::channel::<()>();
        let held = Arc::new(Mutex::new(held));
        let holders: Vec<_> = (0..MAX_STUCK)
            .map(|_| {
                let (stuck, held) = (stuck.clone(), Arc::clone(&held));
                std::thread::spawn(move || stuck.run("t", Duration::from_secs(2), move || held.lock().unwrap().recv().is_ok()))
            })
            .collect();
        while stuck.count() < MAX_STUCK {
            std::thread::sleep(Duration::from_millis(5));
        }
        let t = Instant::now();
        assert_eq!(stuck.run("t", Duration::from_millis(200), || ()), Err(Late::Full));
        assert!(t.elapsed() >= Duration::from_millis(200) && t.elapsed() < Duration::from_millis(1500), "{:?}", t.elapsed());

        // One that waits is told as soon as the last of them is past its bound, and later ones at once.
        assert_eq!(stuck.run("t", Duration::from_secs(60), || ()), Err(Late::Full));
        assert!(t.elapsed() < Duration::from_secs(30));
        for h in holders {
            assert_eq!(h.join().unwrap(), Err(Late::Past));
        }
        let t = Instant::now();
        assert_eq!(stuck.run("t", Duration::from_secs(60), || ()), Err(Late::Full));
        assert!(t.elapsed() < Duration::from_millis(500));

        // A place that comes back is taken again, though the others stay stuck.
        hold.send(()).unwrap();
        let t = Instant::now();
        while stuck.count() == MAX_STUCK && t.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(stuck.run("t", Duration::from_secs(20), || 9), Ok(9));
        drop(hold);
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
