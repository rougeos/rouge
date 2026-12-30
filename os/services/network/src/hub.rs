// SPDX-License-Identifier: GPL-3.0-only
//! What the callers' threads and the one thread that joins networks share: the
//! orders one way, the list of networks near by the other. The one thread
//! never waits for a caller, and no caller changes anything here but by an
//! order.

use std::collections::VecDeque;
use std::sync::mpsc::{RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::Notify;

use crate::messages::{End, Near, Reply, SHOWN_MAX, Seen, Unavailable, Wish};
use crate::screen::{self, AtScreen, Who};

/// Lists that one account may have open at once.
pub const LOOKS: usize = 4;
/// For the list as it is known already, before the first answer of a `Look`.
const KNOWN_TIME: Duration = Duration::from_secs(1);
/// How often a caller that waits is looked after: has it left?
const TICK: Duration = Duration::from_millis(250);

/// What somebody asks for. Until it is taken, it goes with its caller; from
/// then on it goes on without.
pub struct Order {
    pub who: Who,
    pub wish: Wish,
    pub asked: Instant,
    /// Told once, after the file says it.
    pub tell: SyncSender<Reply>,
    number: u64,
}

#[derive(Default)]
struct Inner {
    /// Those that nobody has taken yet: each has a thread that waits for it, so
    /// there are never more than those.
    orders: VecDeque<Order>,
    /// Counts them.
    number: u64,
    /// Why nothing can be joined now; None: it can.
    hindrance: Option<Unavailable>,
    /// Only while a list is open: it says where the computer is.
    seen: Option<Near>,
    /// The account of each open list.
    lookers: Vec<u32>,
    /// One was opened, and the one thread has not heard of it.
    is_opened: bool,
    /// Looks around, counted: the last that has begun, the last that is over.
    begun: u64,
    ended: u64,
}

pub struct Hub {
    inner: Mutex<Inner>,
    known: Condvar,
    /// For the one thread: an order, or a list that was opened or closed.
    wanted: Notify,
    at_screen: Box<dyn Fn() -> Option<AtScreen> + Send + Sync>,
    /// How often the one thread has looked.
    #[cfg(test)]
    pub turns: std::sync::atomic::AtomicUsize,
}

impl Hub {
    /// Nothing can be joined until the one thread says so.
    pub fn new(at_screen: impl Fn() -> Option<AtScreen> + Send + Sync + 'static) -> Hub {
        let inner = Inner { hindrance: Some(Unavailable::NotRunning), ..Inner::default() };
        Hub {
            inner: Mutex::new(inner),
            known: Condvar::new(),
            wanted: Notify::new(),
            at_screen: Box::new(at_screen),
            #[cfg(test)]
            turns: Default::default(),
        }
    }

    /// As it is now. Asked by the caller's thread, and by the one thread before
    /// it begins what that caller asked for.
    pub fn may(&self, who: Who) -> bool {
        screen::may(who, (self.at_screen)().as_ref())
    }

    /// Whose session is at the screen; None: nobody's, or it cannot be told.
    pub fn person(&self) -> Option<u32> {
        (self.at_screen)().and_then(|s| rouge_peer::person_at(s.uid, &s.class))
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    // ---- For the one thread ----

    /// Until somebody asks for something, or a list is opened or closed.
    pub async fn is_wanted(&self) {
        if !self.has_orders() {
            self.wanted.notified().await;
        }
    }

    pub fn has_orders(&self) -> bool {
        !self.inner().orders.is_empty()
    }

    /// The oldest order, which begins now.
    pub fn take(&self) -> Option<Order> {
        self.inner().orders.pop_front()
    }

    /// Whether a list was opened since this was asked last.
    pub fn is_opened(&self) -> bool {
        std::mem::take(&mut self.inner().is_opened)
    }

    /// Is a list open? Asked at each step of a look around.
    pub fn is_looked_at(&self) -> bool {
        !self.inner().lookers.is_empty()
    }

    pub fn hinder(&self, why: Option<Unavailable>) {
        self.inner().hindrance = why;
        self.known.notify_all();
    }

    /// The networks near by, strongest first. `is_over`: they are what the last
    /// look around has found. Also when that failed, so that nobody waits for
    /// its end for ever.
    pub fn show(&self, mut networks: Vec<Seen>, is_over: bool) {
        let mut inner = self.inner();
        if is_over {
            inner.ended = inner.begun;
        }
        if inner.lookers.is_empty() {
            return;
        }
        let is_complete = networks.len() <= SHOWN_MAX;
        networks.truncate(SHOWN_MAX);
        inner.seen = Some(Near { networks, is_looking: true, is_complete });
        self.known.notify_all();
    }

    pub fn look_begins(&self) {
        self.inner().begun += 1;
    }

    // ---- For a caller's thread ----

    /// Hands a wish over and waits for its end, for `limit` at the most. None:
    /// the caller has left. Then, and past `limit`, an order that has not begun
    /// never does; one that has goes on, and nobody knows how it ends.
    pub fn ask(&self, who: Who, wish: Wish, limit: Duration, has_left: &dyn Fn(Duration) -> bool) -> Option<Reply> {
        let (tell, told) = sync_channel(1);
        let asked = Instant::now();
        let number = {
            let mut inner = self.inner();
            inner.number += 1;
            let number = inner.number;
            inner.orders.push_back(Order { who, wish, asked, tell, number });
            number
        };
        self.wanted.notify_one();
        let end = asked + limit;
        loop {
            match told.recv_timeout(TICK.min(end.saturating_duration_since(Instant::now()))) {
                Ok(reply) => return Some(reply),
                Err(RecvTimeoutError::Timeout) if Instant::now() < end => {
                    if has_left(Duration::ZERO) {
                        self.withdraw(number);
                        return None;
                    }
                }
                Err(_) => {
                    let is_as_it_was = self.withdraw(number);
                    return Some(Reply::End(if is_as_it_was { End::Unavailable(Unavailable::Failed) } else { End::NotKnown }));
                }
            }
        }
    }

    /// Makes the orders that wait older than they are. How many there are.
    #[cfg(test)]
    pub fn age(&self, by: Duration) -> usize {
        let mut inner = self.inner();
        inner.orders.iter_mut().for_each(|o| o.asked -= by);
        inner.orders.len()
    }

    /// Whether this one had not begun. It never does.
    fn withdraw(&self, number: u64) -> bool {
        let mut inner = self.inner();
        let waited = inner.orders.len();
        inner.orders.retain(|o| o.number != number);
        inner.orders.len() < waited
    }

    /// A place for one open list, given back when it is dropped.
    pub fn look(&self, uid: u32) -> Result<Place<'_>, Unavailable> {
        let mut inner = self.inner();
        if let Some(why) = inner.hindrance {
            return Err(why);
        }
        if inner.lookers.iter().filter(|u| **u == uid).count() >= LOOKS {
            return Err(Unavailable::Busy);
        }
        inner.lookers.push(uid);
        inner.is_opened = true;
        let wanted = inner.begun + 1;
        self.wanted.notify_one();
        drop(self.known.wait_timeout_while(inner, KNOWN_TIME, |i| i.seen.is_none() && i.hindrance.is_none()));
        Ok(Place { hub: self, uid, wanted })
    }
}

pub struct Place<'a> {
    hub: &'a Hub,
    uid: u32,
    /// The look around that began after this list was opened.
    wanted: u64,
}

impl Place<'_> {
    /// The list as it is known now, or why there is none any more.
    pub fn now(&self) -> Result<Near, Unavailable> {
        let inner = self.hub.inner();
        if let Some(why) = inner.hindrance {
            return Err(why);
        }
        let known = inner.seen.clone().unwrap_or(Near { networks: Vec::new(), is_looking: true, is_complete: true });
        Ok(Near { is_looking: inner.ended < self.wanted, ..known })
    }
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        let mut inner = self.hub.inner();
        if let Some(i) = inner.lookers.iter().position(|u| *u == self.uid) {
            inner.lookers.swap_remove(i);
        }
        if inner.lookers.is_empty() {
            inner.seen = None;
            self.hub.wanted.notify_one();
        }
    }
}
