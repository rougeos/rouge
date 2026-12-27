//! One turn of the service's loop while pausing is on: the orders that came
//! in, then the look at memory, without waiting for anything.

use crate::cgroups::Unit;
use crate::guard::{self, Guard, Manager};
use crate::journal::{self, Journal};
use crate::rule::{Event, Judge, Reading};
use crate::server::{self, Call};
use crate::session::Who;
use serde_json::{json, Value};
use std::time::Duration;

/// While paused: how often new units are looked for.
const SWEEP: Duration = Duration::from_millis(500);

pub struct Core<M> {
    pub guard: Guard<M>,
    judge: Judge,
    journal: Journal,
    swept: Duration,
    /// The last look's room and stall.
    figures: (u64, f64),
}

/// What a turn leaves for the caller to do, in this order.
pub struct Turn {
    /// An answer for each call that has one now, in the calls' order.
    pub replies: Vec<Option<Value>>,
    /// Who is signing out: their managers are waited for before the answer.
    pub released: Vec<u32>,
    pub stop_reclaim: bool,
    /// Units whose memory to push out.
    pub reclaim: Option<Vec<Unit>>,
    /// The longest to sleep.
    pub wait: Duration,
}

impl<M: Manager> Core<M> {
    pub fn new(guard: Guard<M>) -> Self {
        Core { guard, judge: Judge::default(), journal: Journal::default(), swept: Duration::ZERO, figures: (u64::MAX, 0.0) }
    }

    /// Whether the pressure trigger is listened to.
    pub fn listens(&self, at: Duration) -> bool {
        self.judge.listens(at)
    }

    /// `fired`: the pressure trigger did. `read` is asked for a reading only
    /// when a look is due.
    pub fn turn(&mut self, at: Duration, fired: bool, calls: &[(Who, Option<Call>)], read: impl FnOnce() -> Option<Reading>) -> Turn {
        let mut turn = Turn { replies: Vec::new(), released: Vec::new(), stop_reclaim: false, reclaim: None, wait: Duration::ZERO };
        self.guard.tick(at);
        if fired {
            self.judge.fired(at);
        }
        let (mut ordered, mut over) = (false, false);
        for (who, call) in calls {
            let was = self.guard.paused();
            let reply = match (who, call) {
                (Who::Person { uid, .. }, Some(Call::Watch { more })) => {
                    // A watcher is told by publish().
                    (!more).then(|| json!({"parameters": server::state(self.guard.paused(), &self.guard.units(), *uid)}))
                }
                (Who::Person { uid, .. }, Some(Call::End(id))) => Some(match self.guard.end(*uid, *id) {
                    Ok(()) => {
                        ordered = true;
                        if !self.guard.paused() {
                            self.judge.went_on(at);
                            over = true;
                        }
                        json!({"parameters": {}})
                    }
                    Err(guard::Refusal::Unknown) => server::error("NotFound"),
                    Err(guard::Refusal::NotYours) => server::error("NotAllowed"),
                    Err(guard::Refusal::Failed) => server::error("Failed"),
                }),
                (Who::Person { .. }, Some(Call::Resume)) => {
                    if was {
                        self.guard.resume();
                        self.judge.went_on(at);
                        (ordered, over) = (true, true);
                    }
                    Some(json!({"parameters": {}}))
                }
                (Who::Accounts, Some(Call::Release(uid))) => {
                    // One line a sign-out: what a test and a reader of the
                    // journal have to see that it arrived.
                    rouge_peer::log!("uid {uid} is signing out: theirs is thawed and left alone");
                    self.guard.release(*uid, at);
                    turn.released.push(*uid);
                    ordered = true;
                    if was {
                        // What is being pushed out may be theirs: stopped,
                        // and begun again with what is still paused.
                        turn.stop_reclaim = true;
                        if self.guard.paused() {
                            turn.reclaim = Some(self.guard.units());
                        } else {
                            over = true;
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
            self.figures = self.judge.look(at, read().as_ref());
        }
        let (room, share) = self.figures;
        if self.guard.paused() {
            if at.saturating_sub(self.swept) >= SWEEP {
                self.swept = at;
                self.guard.sweep(at);
                over |= !self.guard.paused();
            }
        } else if let Some(why) = self.judge.why(at, room, share).filter(|_| looked) {
            // A pause that found nothing leaves the journal's state alone.
            if self.guard.pause(at) {
                self.swept = at;
                let units = self.guard.units();
                if let Some(line) = self.journal.line(at, Event::Short(why), room, share, true, || journal::largest(&units)) {
                    rouge_peer::log!("{line}");
                }
                turn.reclaim = Some(units);
            }
        }
        if over {
            turn.stop_reclaim = true;
            turn.reclaim = None;
            if let Some(line) = self.journal.line(at, Event::Over, room, share, true, String::new) {
                rouge_peer::log!("{line}");
            }
        }
        turn.wait = self.judge.wait(at);
        if self.guard.paused() {
            turn.wait = turn.wait.min(SWEEP);
        }
        turn
    }
}

#[cfg(test)]
mod tests;
