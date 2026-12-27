//! One password check at a time, on every computer (task T1178): each
//! derivation takes 512 MiB for about a second (luks.rs `PASSWORD`). The
//! others wait for their turn, first come first.
//!
//! A turn is for one derivation, not for a whole request, so that a sign-in
//! never waits for more than one check of each account ahead of it.
//!
//! A request waits with its account's lock held, so the turn is the last
//! lock: whoever holds it only derives, and takes no other lock of the
//! service. A sign-out or a wipe of the same account, which wants that lock,
//! first moves the account's checks to the front (`hurry`); and a request
//! with a password that gets the lock meanwhile gives it back until that one
//! is over (`behind_hurry`), so it waits for one request of the account at
//! most. Each check the account still has to do then waits for at most one
//! check of another account: up to three for a password change. Several accounts signed out
//! at once go in their own order. A wipe or a change of administrators also
//! waits for a creation under way, since both hold the administrators' lock.
//!
//! A request is given up only before its first turn (its caller gone, or
//! `LONGEST_WAIT`). That is an ordinary failure of the request, undone by the
//! same recovery as any other: a creation or a repair has written its intent
//! by then. An account in need of repair stays so, and its recovery key works.

use crate::slow;
use std::cell::Cell;
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The longest a request waits for its first turn: some twenty checks ahead.
const LONGEST_WAIT: Duration = Duration::from_secs(30);
/// How often a waiting request looks whether its caller is still there.
const LOOK: Duration = Duration::from_millis(100);

pub(crate) const BUSY: &str = "Busy: too many passwords are being checked; try again";
const GONE: &str = "Busy: the caller went away while its password check waited";
/// A check for the lock screen with too little memory for its derivation.
pub(crate) const NO_MEMORY: &str = "NoMemory: too little memory is free to check a password";

#[derive(Default)]
struct State {
    taken: bool,
    /// (ticket, account), one for an account at most.
    waiting: Vec<(u64, String)>,
    next: u64,
    /// Accounts someone waits to sign out; once for each who waits.
    hurried: Vec<String>,
}

impl State {
    /// The ticket whose turn is next.
    fn head(&self) -> Option<u64> {
        self.waiting.iter().min_by_key(|(t, a)| (!self.hurried.contains(a), *t)).map(|(t, _)| *t)
    }
}

pub struct Queue {
    state: Mutex<State>,
    moved: Condvar,
}

/// The turn, until it is dropped (also by a panic).
pub struct Turn<'a>(&'a Queue);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.state().taken = false;
        self.0.moved.notify_all();
    }
}

pub struct Hurry<'a>(&'a Queue, String);

impl Drop for Hurry<'_> {
    fn drop(&mut self) {
        let mut s = self.0.state();
        if let Some(i) = s.hurried.iter().position(|a| *a == self.1) {
            s.hurried.remove(i);
        }
        drop(s);
        // Who is next may have changed, and a waiter may sleep until told.
        self.0.moved.notify_all();
    }
}

impl Queue {
    pub const fn new() -> Queue {
        Queue { state: Mutex::new(State { taken: false, waiting: Vec::new(), next: 0, hurried: Vec::new() }), moved: Condvar::new() }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Until something in the queue moves; with `look`, for `LOOK` at most,
    /// for a waiter that may be given up.
    fn sleep<'a>(&self, s: MutexGuard<'a, State>, look: bool) -> MutexGuard<'a, State> {
        if look {
            self.moved.wait_timeout(s, LOOK).unwrap_or_else(|e| e.into_inner()).0
        } else {
            self.moved.wait(s).unwrap_or_else(|e| e.into_inner())
        }
    }

    /// Wait for the turn. `give_up`: the longest to wait, and whether the
    /// caller has gone; None for a request that is not to be given up.
    pub fn wait(&self, account: &str, give_up: Option<(Duration, &dyn Fn() -> bool)>) -> Result<Turn<'_>, String> {
        let start = Instant::now();
        let over = || match give_up {
            Some((_, gone)) if gone() => Some(GONE),
            Some((most, _)) if start.elapsed() >= most => Some(BUSY),
            _ => None,
        };
        let mut s = self.state();
        // One place for an account: its next check joins when this one left.
        while s.waiting.iter().any(|(_, a)| a == account) {
            if let Some(why) = over() {
                return Err(why.into());
            }
            s = self.sleep(s, give_up.is_some());
        }
        let ticket = s.next;
        s.next += 1;
        s.waiting.push((ticket, account.to_string()));
        let r = loop {
            // A caller that has gone gets no turn, not even a free one.
            if let Some(why) = over() {
                break Err(why.into());
            }
            if !s.taken && s.head() == Some(ticket) {
                s.taken = true;
                break Ok(Turn(self));
            }
            s = self.sleep(s, give_up.is_some());
        };
        s.waiting.retain(|(t, _)| *t != ticket);
        drop(s);
        self.moved.notify_all();
        r
    }

    /// The account's lock as `take` gets it, but not ahead of a sign-out or a
    /// wipe of the account that waits for it (`hurry`): got then, it is given
    /// back, and taken again once that one is over. Nothing is held in the
    /// wait, and only requests with a password come this way, so two of those
    /// that hurry never wait for each other. None where `take` gets none, or
    /// `give_up` says so.
    pub fn behind_hurry<G>(&self, account: &str, give_up: &dyn Fn() -> bool, mut take: impl FnMut() -> Option<G>) -> Option<G> {
        loop {
            let lock = take()?;
            let mut s = self.state();
            if !s.hurried.iter().any(|a| a == account) {
                return Some(lock);
            }
            drop(lock);
            while s.hurried.iter().any(|a| a == account) {
                if give_up() {
                    return None;
                }
                s = self.sleep(s, true);
            }
        }
    }

    /// Put `account`'s checks first, as long as the result lives.
    pub fn hurry(&self, account: &str) -> Hurry<'_> {
        self.state().hurried.push(account.to_string());
        self.moved.notify_all();
        Hurry(self, account.to_string())
    }
}

static QUEUE: Queue = Queue::new();

pub fn hurry(account: &str) -> Hurry<'static> {
    QUEUE.hurry(account)
}

pub fn behind_hurry<G>(account: &str, give_up: &dyn Fn() -> bool, take: impl FnMut() -> Option<G>) -> Option<G> {
    QUEUE.behind_hurry(account, give_up, take)
}

thread_local! {
    /// The connection of the request this thread serves.
    static CALLER: Cell<Option<RawFd>> = const { Cell::new(None) };
    /// Whether this request has had a turn: from then on it is not given up.
    static BEGUN: Cell<bool> = const { Cell::new(false) };
    /// Set for a password check (check.rs): until when it waits, and that its
    /// derivation takes place only where the memory for it is free.
    static CHECK: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// This thread serves the request that came on `caller`.
pub fn serving(caller: &UnixStream) {
    CALLER.set(Some(caller.as_raw_fd()));
    BEGUN.set(false);
    CHECK.set(None);
}

/// What this request derives next is one password check, which waits until `end`
/// at most.
pub fn checking(end: Instant) {
    CHECK.set(Some(end));
}

/// What a derivation takes, and 64 MiB beside it, so that no program is ended
/// to make room for it.
const DERIVATION_KIB: u64 = crate::luks::PASSWORD_KIB as u64 + 64 * 1024;

/// Whether the other end of `fd` is closed.
pub(crate) fn hung_up(fd: RawFd) -> bool {
    let mut p = libc::pollfd { fd, events: 0, revents: 0 };
    // SAFETY: one pollfd; no wait.
    unsafe { libc::poll(&mut p, 1, 0) == 1 && p.revents & (libc::POLLHUP | libc::POLLERR) != 0 }
}

/// The turn for one derivation of `account`'s, waited for.
pub fn take(account: &str) -> Result<Turn<'static>, String> {
    let gone = || CALLER.get().is_some_and(hung_up);
    let check = CHECK.get();
    let longest = check.map_or(LONGEST_WAIT, |end| end.saturating_duration_since(Instant::now()));
    let give_up = (!BEGUN.get()).then_some((longest, &gone as &dyn Fn() -> bool));
    // A step of its own in the request's log, apart from the derivation.
    let turn = slow::timed("waiting for a turn", || QUEUE.wait(account, give_up))?;
    // Looked at with the turn in hand: no other derivation takes memory now.
    begin(check.is_some(), || crate::room::enough(std::path::Path::new("/"), DERIVATION_KIB))?;
    Ok(turn)
}

/// The request begins its first derivation, and is not given up from here
/// on; a check only where there is `room` for it.
fn begin(check: bool, room: impl FnOnce() -> bool) -> Result<(), String> {
    if check && !room() {
        return Err(NO_MEMORY.into());
    }
    BEGUN.set(true);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::sync::Arc;

    /// Until `n` requests are in the queue.
    fn queued(q: &Queue, n: usize) {
        let t = Instant::now();
        while q.state().waiting.len() != n {
            assert!(t.elapsed() < Duration::from_secs(5), "{:?}", q.state().waiting);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// A thread that waits for `account`'s turn, says so in `got`, and gives
    /// it back.
    fn waiter(q: &Arc<Queue>, account: &str, got: &mpsc::Sender<String>) -> std::thread::JoinHandle<()> {
        let (q, a, got) = (q.clone(), account.to_string(), got.clone());
        std::thread::spawn(move || {
            let _t = q.wait(&a, None).unwrap();
            got.send(a).unwrap();
        })
    }

    #[test]
    fn one_at_a_time_and_first_come_first() {
        let q = Arc::new(Queue::new());
        let (got, order) = mpsc::channel();
        let held = q.wait("a", None).unwrap();
        let hs: Vec<_> = ["b", "c", "d"].iter().enumerate().map(|(i, a)| {
            let h = waiter(&q, a, &got);
            queued(&q, i + 1);
            h
        }).collect();
        assert!(order.recv_timeout(Duration::from_millis(300)).is_err(), "a second turn was given");
        drop(held);
        hs.into_iter().for_each(|h| h.join().unwrap());
        assert_eq!(order.try_iter().collect::<Vec<_>>(), ["b", "c", "d"]);
    }

    #[test]
    fn an_account_holds_one_place() {
        let q = Arc::new(Queue::new());
        let (got, order) = mpsc::channel();
        let held = q.wait("x", None).unwrap();
        let mut hs = vec![waiter(&q, "again", &got)];
        queued(&q, 1);
        // Two more of the same account: no place for them yet.
        hs.push(waiter(&q, "again", &got));
        hs.push(waiter(&q, "again", &got));
        std::thread::sleep(Duration::from_millis(250));
        assert_eq!(q.state().waiting.len(), 1);
        hs.push(waiter(&q, "other", &got));
        queued(&q, 2);
        drop(held);
        hs.into_iter().for_each(|h| h.join().unwrap());
        let order: Vec<_> = order.try_iter().collect();
        assert_eq!(order[..2], ["again", "other"], "{order:?}");
    }

    #[test]
    fn a_hurried_account_goes_first() {
        let q = Arc::new(Queue::new());
        let (got, order) = mpsc::channel();
        let held = q.wait("x", None).unwrap();
        let mut hs = vec![waiter(&q, "b", &got)];
        queued(&q, 1);
        hs.push(waiter(&q, "c", &got));
        queued(&q, 2);
        let h = q.hurry("c");
        drop(held);
        hs.into_iter().for_each(|h| h.join().unwrap());
        assert_eq!(order.try_iter().collect::<Vec<_>>(), ["c", "b"]);
        drop(h);
        assert!(q.state().hurried.is_empty());
    }

    // HC7: two checks of an account waited for its lock when its sign-out
    // came, and both went ahead of it.
    #[test]
    fn a_sign_out_goes_before_the_checks_that_wait_for_the_lock() {
        let q = Arc::new(Queue::new());
        let account = Arc::new(Mutex::new(()));
        let (got, order) = mpsc::channel();
        // How often a check has had the lock.
        let had = Arc::new(AtomicUsize::new(0));
        // The check under way.
        let held = account.lock().unwrap();
        let checks: Vec<_> = ["check", "check"].into_iter().map(|what| {
            let (q, account, got, had) = (q.clone(), account.clone(), got.clone(), had.clone());
            std::thread::spawn(move || {
                let take = || {
                    let l = account.lock().unwrap();
                    had.fetch_add(1, Ordering::SeqCst);
                    Some(l)
                };
                let _l = q.behind_hurry("a", &|| false, take).unwrap();
                got.send(what).unwrap();
            })
        }).collect();
        let hurry = q.hurry("a");
        drop(held);
        // The sign-out takes the lock after both checks have had it.
        // Each has had it once: the second has let it go when it is got here.
        let t = Instant::now();
        while had.load(Ordering::SeqCst) < 2 {
            assert!(t.elapsed() < Duration::from_secs(5), "the checks did not take the lock");
            std::thread::yield_now();
        }
        {
            let _l = account.lock().unwrap();
            got.send("sign-out").unwrap();
        }
        assert_eq!(order.try_iter().collect::<Vec<_>>(), ["sign-out"]);
        // Another account's request is not held back, and a wait can be
        // given up, the lock left free.
        assert!(q.behind_hurry("b", &|| false, || Some(())).is_some());
        assert!(q.behind_hurry("a", &|| true, || account.try_lock().ok()).is_none());
        assert!(account.try_lock().is_ok());
        drop(hurry);
        checks.into_iter().for_each(|h| h.join().unwrap());
        assert_eq!(order.try_iter().collect::<Vec<_>>(), ["check", "check"]);
    }

    #[test]
    fn a_caller_that_went_away_leaves_the_queue() {
        let q = Arc::new(Queue::new());
        let (mine, theirs) = UnixStream::pair().unwrap();
        let held = q.wait("x", None).unwrap();
        assert!(!hung_up(mine.as_raw_fd()));
        let (q2, fd) = (q.clone(), mine.as_raw_fd());
        let h = std::thread::spawn(move || q2.wait("a", Some((Duration::from_secs(60), &|| hung_up(fd)))).map(drop));
        queued(&q, 1);
        drop(theirs);
        assert_eq!(h.join().unwrap(), Err(GONE.to_string()));
        assert!(q.state().waiting.is_empty());
        // Nor does it get a turn that is free.
        drop(held);
        assert_eq!(q.wait("a", Some((Duration::from_secs(60), &|| true))).map(drop), Err(GONE.to_string()));
    }

    #[test]
    fn a_wait_ends_and_the_next_one_moves_up() {
        let q = Arc::new(Queue::new());
        let (got, order) = mpsc::channel();
        let held = q.wait("x", None).unwrap();
        let q2 = q.clone();
        let a = std::thread::spawn(move || q2.wait("a", Some((Duration::from_millis(300), &|| false))).map(drop));
        queued(&q, 1);
        let b = waiter(&q, "b", &got);
        queued(&q, 2);
        assert_eq!(a.join().unwrap(), Err(BUSY.to_string()));
        drop(held);
        b.join().unwrap();
        assert_eq!(order.try_iter().collect::<Vec<_>>(), ["b"]);
    }

    #[test]
    fn an_error_or_a_panic_gives_the_turn_back() {
        let q = Arc::new(Queue::new());
        let check = |q: &Queue| -> Result<(), String> {
            let _t = q.wait("a", None)?;
            Err("BadPassword".into())
        };
        assert!(check(&q).is_err());
        let q2 = q.clone();
        assert!(std::thread::spawn(move || {
            let _t = q2.wait("a", None).unwrap();
            panic!("in a check");
        }).join().is_err());
        drop(q.wait("b", Some((Duration::from_secs(1), &|| false))).unwrap());
    }

    #[test]
    fn a_derivation_is_counted_with_a_little_more() {
        assert_eq!(DERIVATION_KIB, 576 * 1024);
    }

    #[test]
    fn a_check_without_room_has_not_begun() {
        BEGUN.set(false);
        assert_eq!(begin(true, || false), Err(NO_MEMORY.to_string()));
        assert!(!BEGUN.get());
        assert_eq!(begin(true, || true), Ok(()));
        assert!(BEGUN.get());
        // Any other request does not ask.
        assert_eq!(begin(false, || unreachable!()), Ok(()));
    }

    #[test]
    fn a_check_waits_no_longer_than_its_own_end() {
        let held = take("held").unwrap();
        let h = std::thread::spawn(|| {
            checking(Instant::now() + Duration::from_millis(200));
            let t = Instant::now();
            (take("check").map(drop), t.elapsed())
        });
        let (got, took) = h.join().unwrap();
        assert_eq!(got, Err(BUSY.to_string()));
        assert!(took >= Duration::from_millis(200) && took < Duration::from_secs(5), "{took:?}");
        drop(held);
    }

    #[test]
    fn the_wait_for_a_turn_is_a_step_of_the_request() {
        let held = take("first").unwrap();
        let h = std::thread::spawn(|| {
            drop(take("second").unwrap());
            slow::taken()
        });
        std::thread::sleep(Duration::from_millis(50));
        drop(held);
        assert_eq!(h.join().unwrap().first().map(|(s, _)| *s), Some("waiting for a turn"));
    }

    #[test]
    fn a_request_that_has_begun_is_not_given_up() {
        let (mine, theirs) = UnixStream::pair().unwrap();
        serving(&mine);
        drop(take("begun").unwrap());
        drop(theirs);
        // Its caller has gone, and its further checks still get their turn.
        checking(Instant::now());
        drop(take("begun").unwrap());
        // The next one's starts with nothing of this one.
        serving(&mine);
        assert_eq!((take("begun").map(drop), CHECK.get()), (Err(GONE.to_string()), None));
    }
}
