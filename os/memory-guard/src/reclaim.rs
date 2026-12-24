//! After a pause, little memory is free: paused apps' memory is pushed into
//! zram, largest first, until `ENOUGH` is available, so that the dialog and
//! a password check have it. On a thread of its own: one write can take
//! seconds.

use crate::cgroups::{Tree, Unit};
use crate::read::Sources;
use crate::rule::MIB;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};

const ENOUGH: u64 = 1024 * MIB;
/// One write's most, so that "go on" is not waited with for long.
const STEP: u64 = 256 * MIB;

pub struct Reclaim {
    send: mpsc::Sender<(u64, Vec<Unit>)>,
    /// Raised to stop what is under way.
    round: Arc<AtomicU64>,
}

impl Reclaim {
    pub fn start() -> std::io::Result<Reclaim> {
        let (send, rx) = mpsc::channel::<(u64, Vec<Unit>)>();
        let round = Arc::new(AtomicU64::new(0));
        let now = round.clone();
        std::thread::Builder::new().name("reclaim".into()).stack_size(256 * 1024).spawn(move || {
            let (tree, sources) = (Tree::default(), Sources::default());
            for (mine, units) in rx {
                for u in units {
                    // A unit with nothing left to give says so (EAGAIN).
                    for _ in 0..32 {
                        let want = ENOUGH.saturating_sub(sources.available().unwrap_or(ENOUGH));
                        if want == 0 || now.load(Ordering::Relaxed) != mine || tree.reclaim(u.uid, &u.path, u.id, want.min(STEP)).is_err() {
                            break;
                        }
                    }
                }
            }
        })?;
        Ok(Reclaim { send, round })
    }

    /// Push out these, in this order.
    pub fn push(&self, units: Vec<Unit>) {
        let _ = self.send.send((self.round.load(Ordering::Relaxed), units));
    }

    pub fn stop(&self) {
        self.round.fetch_add(1, Ordering::Relaxed);
    }
}
