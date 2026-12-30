// SPDX-License-Identifier: GPL-3.0-only
//! What the callers' threads and the one thread that drives BlueZ share: the
//! orders one way, what there is to tell the other. Only the one thread
//! changes anything.

use std::sync::{Condvar, Mutex, MutexGuard, mpsc::SyncSender};
use std::time::Duration;

use tokio::sync::mpsc::UnboundedSender;

use crate::bus::Screen;
use crate::messages::{Added, Call, Fault, Watched};
use crate::screen::Who;

/// What somebody asks for. `from` is the caller's process, `tell` hears how it
/// ended: once.
pub enum Order {
    Call { who: Who, from: u64, call: Call, by_administrator: bool, tell: SyncSender<Result<(), Fault>> },
    /// Answered with the session's name.
    Add { who: Who, from: u64, tell: SyncSender<Result<String, Fault>> },
    /// A Watch has begun: answered once everything has been read anew.
    Watching { tell: SyncSender<()> },
    /// A Watch is over.
    Unwatched,
    /// The connection of an Add is closed.
    Closed { session: String },
}

#[derive(Default)]
pub struct Told {
    pub screen: Option<Screen>,
    /// None: not known.
    pub person: Option<Watched>,
    pub setup: Option<Watched>,
    /// The one Add, by its session; or why it has ended.
    pub add: Option<(String, Result<Added, Fault>)>,
    /// Counts what was put here.
    pub turn: u64,
}

pub struct Hub {
    told: Mutex<Told>,
    changed: Condvar,
    pub orders: UnboundedSender<Order>,
}

impl Hub {
    pub fn new(orders: UnboundedSender<Order>) -> Hub {
        Hub { told: Mutex::default(), changed: Condvar::new(), orders }
    }

    pub fn told(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn tell(&self, change: impl FnOnce(&mut Told)) {
        let mut told = self.told();
        change(&mut told);
        told.turn += 1;
        self.changed.notify_all();
    }

    /// Until something is told after `turn`, or for `time`.
    pub fn wait(&self, turn: u64, time: Duration) {
        let told = self.told();
        drop(self.changed.wait_timeout_while(told, time, |t| t.turn == turn));
    }
}
