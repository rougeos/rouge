//! One turn of the service's loop while pausing is on: the orders that came
//! in, then the look at memory, without waiting for anything.

use crate::cgroups::Unit;
use crate::guard::{self, Guard, Manager};
use crate::journal::{self, Journal};
use crate::reclaim;
use crate::rule::{Event, Judge, Over, Reading};
use crate::server::{self, Call};
use crate::session::Who;
use serde_json::{json, Value};
use std::time::Duration;

/// While paused: how often new units are looked for.
const SWEEP: Duration = Duration::from_millis(500);
/// Between two walks that push memory out.
const AGAIN: Duration = Duration::from_secs(5);

pub struct Core<M> {
    pub guard: Guard<M>,
    judge: Judge,
    journal: Journal,
    swept: Duration,
    /// The last look's room and stall.
    figures: (u64, Option<f64>),
    /// What was available at the last look.
    available: u64,
    /// When memory was last pushed out.
    pushed: Duration,
    /// Set by the caller before a turn: a walk is under way, and what is
    /// paused now has been found to give nothing back.
    pub pushing: bool,
    pub useless: bool,
}

/// What a turn leaves for the caller to do, in this order.
pub struct Turn {
    /// An answer for each call that has one now, in the calls' order.
    pub replies: Vec<Option<Value>>,
    /// Who is signing out, each with the index of the call: that answer
    /// waits until their manager has heard.
    pub released: Vec<(usize, u32)>,
    pub stop_reclaim: bool,
    /// Units whose memory to push out.
    pub reclaim: Option<Vec<Unit>>,
    /// The longest to sleep.
    pub wait: Duration,
}

impl<M: Manager> Core<M> {
    pub fn new(guard: Guard<M>) -> Self {
        Core { guard, judge: Judge::default(), journal: Journal::default(), swept: Duration::ZERO, figures: (u64::MAX, None), available: u64::MAX, pushed: Duration::ZERO, pushing: false, useless: false }
    }

    /// Whether the pressure trigger is listened to.
    pub fn listens(&self, at: Duration) -> bool {
        self.judge.listens(at)
    }

    /// `fired`: the pressure trigger did. `read` is asked for a reading only
    /// when a look is due.
    pub fn turn(&mut self, at: Duration, fired: bool, calls: &[(Who, Option<Call>)], read: impl FnOnce() -> Option<Reading>) -> Turn {
        let mut turn = Turn { replies: Vec::new(), released: Vec::new(), stop_reclaim: false, reclaim: None, wait: Duration::ZERO };
        let was = self.guard.paused();
        self.guard.tick(at);
        if fired {
            self.judge.fired(at);
        }
        let (mut ordered, mut over) = (false, Over::Room);
        for (index, (who, call)) in calls.iter().enumerate() {
            let was = self.guard.paused();
            let reply = match (who, call) {
                (Who::Person { uid, .. }, Some(Call::Watch { more })) => {
                    // A watcher is told by publish().
                    (!more).then(|| json!({"parameters": server::state(self.guard.paused(), &self.guard.units(), *uid, !self.useless)}))
                }
                (Who::Person { uid, .. }, Some(Call::End(id))) => Some(match self.guard.end(*uid, *id, at) {
                    Ok(()) => {
                        ordered = true;
                        // What is being pushed out may be the ended one:
                        // stopped, and begun again with what is left.
                        turn.stop_reclaim = true;
                        if self.guard.paused() {
                            turn.reclaim = Some(self.guard.frozen());
                        } else {
                            self.judge.ended(at);
                            (over, turn.reclaim) = (Over::Ended, None);
                        }
                        json!({"parameters": {}})
                    }
                    Err(guard::Refusal::Unknown) => server::error("NotFound"),
                    Err(guard::Refusal::NotYours) => server::error("NotAllowed"),
                }),
                (Who::Person { .. }, Some(Call::Resume)) => {
                    if was {
                        self.guard.resume(at);
                        self.judge.went_on(at);
                        (ordered, over) = (true, Over::WentOn);
                        (turn.stop_reclaim, turn.reclaim) = (true, None);
                    }
                    Some(json!({"parameters": {}}))
                }
                (Who::Accounts, Some(Call::Release(uid))) => {
                    // One line a sign-out: what a test and a reader of the
                    // journal have to see that it arrived.
                    eprintln!("uid {uid} is signing out: theirs is thawed and left alone");
                    self.guard.release(*uid, at);
                    turn.released.push((index, *uid));
                    ordered = true;
                    if was {
                        // What is being pushed out may be theirs: stopped,
                        // and begun again with what is still paused.
                        turn.stop_reclaim = true;
                        if self.guard.paused() {
                            turn.reclaim = Some(self.guard.frozen());
                        } else {
                            (over, turn.reclaim) = (Over::SignedOut, None);
                        }
                    }
                    Some(json!({"parameters": {}}))
                }
                (_, None) => Some(server::error("InvalidCall")),
                _ => Some(server::error("NotAllowed")),
            };
            turn.replies.push(reply);
        }

        if ordered {
            self.judge.ordered(at);
        }
        // Nothing is judged in the turn of an order: the figures are from
        // before it.
        let looked = !ordered && self.judge.due(at, fired);
        if looked {
            let reading = read();
            self.available = reading.map_or(u64::MAX, |r| r.available);
            self.figures = self.judge.look(at, reading.as_ref()).unwrap_or((u64::MAX, None));
        }
        let (room, share) = self.figures;
        if self.guard.paused() {
            if at.saturating_sub(self.swept) >= SWEEP {
                self.swept = at;
                self.guard.sweep(at);
            }
        } else if let Some(why) = self.judge.why(at, room, share).filter(|_| looked) {
            // A pause that found nothing leaves the journal's state alone.
            if self.guard.pause(at) {
                self.swept = at;
                let units = self.guard.units();
                if let Some(line) = self.journal.line(at, Event::Short(why), room, share, true, || journal::largest(&units)) {
                    eprintln!("{line}");
                }
                turn.reclaim = Some(self.guard.frozen());
            }
        }
        // Still short, or short again, with units still paused: pushed out
        // once more, unless they are known to give nothing back.
        if self.guard.paused() && looked && self.available < reclaim::ENOUGH && !self.pushing && !self.useless && at.saturating_sub(self.pushed) >= AGAIN {
            turn.reclaim.get_or_insert_with(|| self.guard.frozen());
        }
        if turn.reclaim.is_some() {
            self.pushed = at;
        }
        if was && !self.guard.paused() {
            turn.stop_reclaim = true;
            turn.reclaim = None;
            if let Some(line) = self.journal.line(at, Event::Over(over), room, share, true, String::new) {
                eprintln!("{line}");
            }
        }
        turn.wait = self.judge.wait(at);
        if let Some(due) = self.guard.deadline() {
            turn.wait = turn.wait.min(due.saturating_sub(at));
        }
        if self.guard.paused() {
            turn.wait = turn.wait.min(SWEEP);
        }
        turn
    }
}

#[cfg(test)]
mod tests;
