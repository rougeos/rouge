// SPDX-License-Identifier: GPL-3.0-only
//! From the callers' threads to the one that works. What has begun goes on
//! without its caller: the file tells how it ends. What has not is dropped.

use std::collections::HashMap;
use std::sync::mpsc::{RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::messages::{Reply, Unavailable, Wish};

/// How often a caller that waits is looked after: has it left?
const TICK: Duration = Duration::from_millis(250);
/// The orders of one person that are under way, until they end: a caller that
/// leaves makes no room for another one.
const ORDERS_MAX: usize = 8;

pub struct Order {
    pub uid: u32,
    pub wish: Wish,
    /// Told once, after the file says it.
    pub tell: SyncSender<Reply>,
    /// Gone when nobody waits for the answer any more.
    pub caller: Weak<()>,
    /// One of the person's, for as long as this is here.
    pub _place: Arc<()>,
}

pub struct Hub {
    give: UnboundedSender<Order>,
    /// One for each person: every order of theirs has it too.
    places: Mutex<HashMap<u32, Arc<()>>>,
}

impl Hub {
    pub fn new() -> (Hub, UnboundedReceiver<Order>) {
        let (give, take) = unbounded_channel();
        (Hub { give, places: Mutex::default() }, take)
    }

    /// None: they have as many as they may.
    fn place(&self, uid: u32) -> Option<Arc<()>> {
        let mut places = self.places.lock().unwrap_or_else(PoisonError::into_inner);
        let place = places.entry(uid).or_default();
        (Arc::strong_count(place) <= ORDERS_MAX).then(|| place.clone())
    }

    /// Hands a wish over and waits for its end, for `limit` at the most. None:
    /// the caller has left.
    pub fn ask(&self, uid: u32, wish: Wish, limit: Option<Duration>, has_left: &dyn Fn() -> bool) -> Option<Reply> {
        let Some(place) = self.place(uid) else { return Some(Reply::Unavailable(Unavailable::Busy)) };
        let (tell, told) = sync_channel(1);
        let caller = Arc::new(());
        if self.give.send(Order { uid, wish, tell, caller: Arc::downgrade(&caller), _place: place }).is_err() {
            return Some(Reply::Unavailable(Unavailable::NotRunning));
        }
        let end = limit.map(|limit| Instant::now() + limit);
        loop {
            let left = end.map_or(TICK, |end| end.saturating_duration_since(Instant::now()));
            match told.recv_timeout(TICK.min(left)) {
                Ok(reply) => return Some(reply),
                Err(RecvTimeoutError::Timeout) if end.is_none_or(|end| Instant::now() < end) => {
                    if has_left() {
                        return None;
                    }
                }
                Err(_) => return Some(Reply::NotKnown),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish() -> Wish {
        Wish::Open { volume: "a".into(), rests: false }
    }

    #[test]
    fn how_a_call_ends_for_its_caller() {
        let (hub, mut orders) = Hub::new();
        let short = Some(Duration::from_millis(20));
        // Past its time, whoever may still answer.
        assert_eq!(hub.ask(1000, wish(), short, &|| false), Some(Reply::NotKnown));
        // Nobody is left to hear it: the order goes on.
        assert_eq!(hub.ask(1000, wish(), None, &|| true), None);
        let late = [orders.try_recv().unwrap(), orders.try_recv().unwrap()];
        assert!(late.iter().all(|o| o.uid == 1000 && o.wish == wish() && o.caller.strong_count() == 0 && o.tell.try_send(Reply::NotOpened).is_err()));
        // Answered; dropped without an answer; and with nobody at work.
        let work = std::thread::spawn(move || {
            orders.blocking_recv().unwrap().tell.send(Reply::NotOpened).unwrap();
            drop(orders.blocking_recv().unwrap());
        });
        assert_eq!(hub.ask(1000, wish(), None, &|| false), Some(Reply::NotOpened));
        assert_eq!(hub.ask(1000, wish(), None, &|| false), Some(Reply::NotKnown));
        work.join().unwrap();
        assert_eq!(hub.ask(1000, wish(), None, &|| false), Some(Reply::Unavailable(Unavailable::NotRunning)));
    }

    #[test]
    fn no_more_than_these_are_under_way() {
        let (hub, mut orders) = Hub::new();
        let now = Some(Duration::ZERO);
        for _ in 0..ORDERS_MAX {
            assert_eq!(hub.ask(1000, wish(), now, &|| false), Some(Reply::NotKnown));
        }
        // Their callers have left, and that makes no room.
        assert_eq!(hub.ask(1000, wish(), now, &|| false), Some(Reply::Unavailable(Unavailable::Busy)));
        assert_eq!(hub.ask(1001, wish(), now, &|| false), Some(Reply::NotKnown), "nor does it take any from others");
        // An end does.
        drop(orders.try_recv().unwrap());
        assert_eq!(hub.ask(1000, wish(), now, &|| false), Some(Reply::NotKnown));
        assert_eq!(hub.ask(1000, wish(), now, &|| false), Some(Reply::Unavailable(Unavailable::Busy)));
    }
}
