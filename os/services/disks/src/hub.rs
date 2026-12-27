// SPDX-License-Identifier: MIT
//! From the callers' threads to the one that works. What is taken goes on
//! without its caller: the file tells how it ends.

use std::sync::mpsc::{RecvTimeoutError, SyncSender, sync_channel};
use std::time::{Duration, Instant};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::messages::{Reply, Unavailable, Wish};

/// How often a caller that waits is looked after: has it left?
const TICK: Duration = Duration::from_millis(250);

pub struct Order {
    pub uid: u32,
    pub wish: Wish,
    /// Told once, after the file says it.
    pub tell: SyncSender<Reply>,
}

/// Each order has a thread that waits for it, so there are never more than
/// those: no other limit is needed.
pub struct Hub(UnboundedSender<Order>);

impl Hub {
    pub fn new() -> (Hub, UnboundedReceiver<Order>) {
        let (give, take) = unbounded_channel();
        (Hub(give), take)
    }

    /// Hands a wish over and waits for its end, for `limit` at the most. None:
    /// the caller has left.
    pub fn ask(&self, uid: u32, wish: Wish, limit: Option<Duration>, has_left: &dyn Fn() -> bool) -> Option<Reply> {
        let (tell, told) = sync_channel(1);
        if self.0.send(Order { uid, wish, tell }).is_err() {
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
        Wish::Open { volume: "a".into() }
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
        assert!(late.iter().all(|o| o.uid == 1000 && o.wish == wish() && o.tell.try_send(Reply::NotOpened).is_err()));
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
}
