//! After a pause, little memory is free: paused apps' memory is pushed into
//! zram, largest first, until `ENOUGH` is available, so that the dialog and
//! a password check have it. It stops where the swap the rule does not count
//! begins: past it systemd-oomd ends programs. On a thread of its own: one
//! write can take seconds.

use crate::cgroups::{Tree, Unit};
use crate::read::Sources;
use crate::rule::{Reading, MIB, SWAP_KEPT};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};

const ENOUGH: u64 = 1024 * MIB;
/// One write's most, so that "go on" is not waited with for long.
const STEP: u64 = 64 * MIB;
/// The most writes for one unit.
const STEPS: u32 = 128;

/// How much to ask for next; nothing once enough is available or the free
/// swap is down to what is kept.
fn want(r: &Reading) -> u64 {
    let spare = r.swap_free.saturating_sub((r.swap_total as f64 * SWAP_KEPT) as u64);
    ENOUGH.saturating_sub(r.available).min(STEP).min(spare)
}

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
                'batch: for u in units {
                    // A unit with nothing left to give says so (EAGAIN).
                    for _ in 0..STEPS {
                        let want = sources.reading().map_or(0, |r| want(&r));
                        if want == 0 || now.load(Ordering::Relaxed) != mine {
                            break 'batch;
                        }
                        if tree.reclaim(u.uid, &u.path, u.id, want).is_err() {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stops_at_enough_and_at_the_swap_that_is_kept() {
        let r = |available, swap_free| Reading { available: available * MIB, swap_total: 1000 * MIB, swap_free: swap_free * MIB, ..Reading::default() };
        assert_eq!(want(&r(100, 1000)), STEP);
        assert_eq!(want(&r(1000, 1000)), 24 * MIB);
        assert_eq!(want(&r(2000, 1000)), 0);
        assert_eq!(want(&r(100, 110)), 10 * MIB);
        assert_eq!(want(&r(100, 90)), 0);
    }
}
