//! One turn of the service's loop while pausing is on: the orders that came
//! in, then the look at memory, without waiting for anything. What is pushed
//! out, when to look next and what the desktop is told are each decided once,
//! at the end, from what is so then.

use crate::cgroups::{Host, Kernel};
use crate::cgroups::Unit;
use crate::guard::{self, Guard};
use crate::journal::{self, Journal};
use crate::reclaim;
use crate::rule::{Event, Judge, Over, Reading, ASK_FALL, ASK_LOOK, ASK_ROOM, ASK_WITHIN, OVER_AFTER};
use crate::server::{self, Call};
use crate::session::Who;
use serde_json::{json, Value};
use std::time::Duration;

/// While paused: how often new units are looked for.
const SWEEP: Duration = Duration::from_millis(500);
/// Between two walks that push memory out.
const AGAIN: Duration = Duration::from_secs(5);
/// How long a walk that gave nothing is believed.
const BELIEVED: Duration = Duration::from_secs(30);

/// What is pushing memory out says of itself.
#[derive(Clone, Default)]
pub struct Walk {
    /// One is under way.
    pub busy: bool,
    /// The units of the last walk that gave nothing back, in the order of
    /// their IDs, and when it ended.
    pub found: Option<(Vec<u64>, Duration)>,
}

#[derive(Clone)]
pub struct Core<K = Host> {
    pub guard: Guard<K>,
    judge: Judge,
    journal: Journal,
    swept: Duration,
    /// The last look's room and stall.
    figures: (u64, Option<f64>),
    /// What was available at the last look, and whether swap was spare.
    available: u64,
    no_swap: bool,
    /// When memory was last pushed out, and whose: by ID, in their order.
    pushed: Duration,
    pushing: Vec<u64>,
    /// When nothing was last paused: what a walk found before that says
    /// nothing of this pause.
    calm: Duration,
    /// Set by the caller before a turn.
    pub walk: Walk,
    /// So is this: whose desktop watches.
    pub watching: Vec<u32>,
    /// And these: the watching connections whose desktop takes part in
    /// asking apps to end, and those of them that have said `Asked`.
    pub taking_part: Vec<u64>,
    /// Those of them that can hear now that memory is short.
    pub hearing: Vec<u64>,
    pub asked: Vec<u64>,
    stretch: Stretch,
    /// When memory was last looked at.
    looked: Duration,
}

/// One stretch of shortage: the desktops that take part are told once, and
/// waited for once.
#[derive(Clone, Default)]
enum Stretch {
    #[default]
    Ready,
    Waiting {
        /// One moment for all.
        until: Duration,
        floor: u64,
        /// Who is still asking its apps.
        pending: Vec<u64>,
        told: Vec<u64>,
    },
    /// Nothing more is asked until memory has not been short for a while, or
    /// a pause has ended.
    Done { told: Vec<u64>, calm: Option<Duration> },
}

/// What a turn leaves for the caller to do, in this order.
pub struct Turn {
    /// An answer for each call that has one now, in the calls' order.
    pub replies: Vec<Option<Value>>,
    /// Who is signing out: their connections are closed.
    pub signed_out: Vec<u32>,
    pub stop_reclaim: bool,
    /// Units whose memory to push out.
    pub reclaim: Option<Vec<Unit>>,
    /// False: pausing does not free enough, only ending helps.
    pub enough: bool,
    /// The longest to sleep.
    pub wait: Duration,
}

impl<K: Kernel> Core<K> {
    pub fn new(guard: Guard<K>) -> Self {
        let zero = Duration::ZERO;
        Core { guard, judge: Judge::default(), journal: Journal::default(), swept: zero, figures: (u64::MAX, None), available: u64::MAX, no_swap: false, pushed: zero, pushing: Vec::new(), calm: zero, walk: Walk::default(), watching: Vec::new(), taking_part: Vec::new(), hearing: Vec::new(), asked: Vec::new(), stretch: Stretch::Ready, looked: zero }
    }

    /// Who has been told that memory is short.
    pub fn told(&self) -> &[u64] {
        match &self.stretch {
            Stretch::Ready => &[],
            Stretch::Waiting { told, .. } | Stretch::Done { told, .. } => told,
        }
    }

    /// Whether the pause waits for the desktops' apps to end. Asked at a look
    /// while nothing is paused.
    fn waits(&mut self, at: Duration, room: u64, share: Option<f64>) -> bool {
        let is_short = self.judge.why(at, room, share).is_some();
        match &mut self.stretch {
            Stretch::Ready if is_short => {
                let told = self.hearing.clone();
                // With hardly any room they are told, and not waited for.
                if told.is_empty() || room < ASK_ROOM {
                    self.stretch = Stretch::Done { told, calm: None };
                    return false;
                }
                let floor = ASK_ROOM.max(room.saturating_sub(ASK_FALL));
                self.stretch = Stretch::Waiting { until: at + ASK_WITHIN, floor, pending: told.clone(), told };
                return true;
            }
            Stretch::Waiting { until, floor, pending, told } => {
                // A look that read nothing decides nothing: the wait stands
                // until one has.
                if room == u64::MAX || (!pending.is_empty() && at < *until && room >= *floor) {
                    return true;
                }
                let told = std::mem::take(told);
                self.stretch = Stretch::Done { told, calm: None };
            }
            _ => {}
        }
        if let Stretch::Done { calm, .. } = &mut self.stretch {
            // A look that read nothing does not say that memory is not short.
            if is_short || room == u64::MAX {
                *calm = None;
            } else if at.saturating_sub(*calm.get_or_insert(at)) >= OVER_AFTER {
                self.stretch = Stretch::Ready;
            }
        }
        false
    }

    /// Whether the pressure trigger is listened to.
    pub fn listens(&self, at: Duration) -> bool {
        self.judge.listens(at)
    }

    /// `fired`: the pressure trigger did. `read` is asked for a reading only
    /// when a look is due.
    pub fn turn(&mut self, at: Duration, fired: bool, calls: &[(Who, Option<Call>)], read: impl FnOnce() -> Option<Reading>) -> Turn {
        let mut turn = Turn { replies: Vec::new(), signed_out: Vec::new(), stop_reclaim: false, reclaim: None, enough: true, wait: Duration::ZERO };
        let was = self.guard.paused();
        self.guard.tick(at);
        self.guard.watched(&self.watching, at);
        // A pause that ends here had nobody left to ask.
        let unasked = was && !self.guard.paused();
        if fired {
            self.judge.fired(at);
        }
        // How a pause that ends in this turn ended: by itself, unless an
        // order did it.
        let (mut ordered, mut over) = (false, if unasked { Over::Unasked } else { Over::Empty });
        let mut watching = Vec::new();
        for (index, (who, call)) in calls.iter().enumerate() {
            let before = self.guard.paused();
            let mut done = |by: Over, paused: bool| {
                ordered = true;
                if before && !paused {
                    over = by;
                }
            };
            let reply = match (who, call) {
                (Who::Person { uid, .. }, Some(Call::Watch { more, .. })) => {
                    // A watcher that stays is told by publish().
                    if !more {
                        watching.push((index, *uid));
                    }
                    None
                }
                (Who::Person { uid, .. }, Some(Call::End(id))) => Some(match self.guard.end(*uid, *id, at) {
                    Ok(()) => {
                        done(Over::Ended, self.guard.paused());
                        json!({"parameters": {}})
                    }
                    Err(guard::Refusal::Unknown) => server::error("NotFound"),
                    Err(guard::Refusal::NotYours) => server::error("NotAllowed"),
                    Err(guard::Refusal::Failed) => server::error("Failed"),
                }),
                // Comes on a watching connection, where nothing is answered:
                // the server keeps it.
                (Who::Person { .. }, Some(Call::Asked)) => Some(server::error("InvalidCall")),
                (Who::Person { .. }, Some(Call::Resume)) => {
                    // Also with nothing paused: what waits to be ended is
                    // ended at once.
                    self.guard.resume(at);
                    if before {
                        self.judge.went_on(at);
                        done(Over::WentOn, false);
                    }
                    Some(json!({"parameters": {}}))
                }
                (Who::Accounts, Some(Call::Release(uid))) => {
                    // One line a sign-out: what a test and a reader of the
                    // journal have to see that it arrived.
                    note!("uid {uid} is signing out: theirs is thawed and left alone");
                    self.guard.release(*uid, at);
                    turn.signed_out.push(*uid);
                    done(Over::SignedOut, self.guard.paused());
                    Some(if self.guard.holds_on_to(*uid) { server::error("Failed") } else { json!({"parameters": {}}) })
                }
                (_, None) => Some(server::error("InvalidCall")),
                _ => Some(server::error("NotAllowed")),
            };
            turn.replies.push(reply);
        }
        if ordered {
            if over == Over::Ended {
                self.judge.ended(at);
            }
            self.judge.ordered(at);
        }

        // Nothing is judged in the turn of an order: the figures are from
        // before it.
        // While apps are asked to end: also what an answer changed, and often
        // enough for the fall of room and the end of the wait.
        let is_due_waiting = match &mut self.stretch {
            Stretch::Waiting { until, pending, .. } => {
                // Kept at every turn: an answer comes once.
                pending.retain(|id| self.taking_part.contains(id) && !self.asked.contains(id));
                // After a look that read nothing, the next is a moment later.
                let is_over = at >= *until || pending.is_empty();
                is_over && self.figures.0 != u64::MAX || at.saturating_sub(self.looked) >= ASK_LOOK
            }
            _ => false,
        };
        let looked = !ordered && (is_due_waiting || self.judge.due(at, fired));
        if looked {
            self.looked = at;
        }
        if looked {
            let reading = read();
            self.available = reading.map_or(u64::MAX, |r| r.available);
            self.no_swap = reading.is_some_and(|r| reclaim::no_swap(&r));
            self.figures = self.judge.look(at, reading.as_ref()).unwrap_or((u64::MAX, None));
        }
        let (room, share) = self.figures;
        let mut began = false;
        if self.guard.paused() {
            if at.saturating_sub(self.swept) >= SWEEP {
                self.swept = at;
                self.guard.sweep(at);
            }
        } else if looked && !was && self.waits(at, room, share) {
            // The desktops' apps go first.
        } else if let Some(why) = self.judge.why(at, room, share).filter(|_| looked && !was) {
            // A pause that found nothing leaves the journal's state alone.
            began = self.guard.pause(at);
            if began {
                self.swept = at;
                let units = self.guard.units();
                if let Some(line) = self.journal.line(at, Event::Short(why), room, share, true, || journal::largest(&units)) {
                    note!("{line}");
                }
            }
        }

        let paused = self.guard.paused();
        if was && !paused {
            self.stretch = Stretch::Ready;
            if let Some(line) = self.journal.line(at, Event::Over(over), room, share, true, String::new) {
                note!("{line}");
            }
        }
        // The push: stopped where one of its units is no longer there to be
        // pushed, and begun with what is, also while short, unless a walk
        // found just now that they give nothing.
        let units = self.guard.frozen();
        let mut ids: Vec<u64> = units.iter().map(|u| u.id).collect();
        ids.sort_unstable();
        // With fewer units than the walk found nothing new can be given.
        if !paused {
            self.calm = at;
        }
        let useless = self.walk.found.as_ref().is_some_and(|(of, when)| *when >= self.calm && at.saturating_sub(*when) < BELIEVED && !ids.is_empty() && ids.iter().all(|id| of.contains(id)));
        let short = paused && self.available < reclaim::ENOUGH;
        turn.stop_reclaim = self.pushing.iter().any(|id| !ids.contains(id));
        let again = looked && short && !self.walk.busy && !useless && !self.no_swap && at.saturating_sub(self.pushed) >= AGAIN;
        if ids.is_empty() {
            self.pushing.clear();
        } else if began || turn.stop_reclaim || again {
            (self.pushed, self.pushing) = (at, ids);
            turn.reclaim = Some(units);
        }
        turn.enough = !(short && (self.no_swap || useless));
        for (index, uid) in watching {
            turn.replies[index] = Some(json!({"parameters": server::state(paused, &self.guard.units(), uid, turn.enough)}));
        }
        turn.wait = self.judge.wait(at);
        if let Stretch::Waiting { until, .. } = &self.stretch {
            turn.wait = turn.wait.min(ASK_LOOK);
            if at < *until || self.figures.0 != u64::MAX {
                turn.wait = turn.wait.min(until.saturating_sub(at));
            }
        }
        if let Some(due) = self.guard.deadline() {
            turn.wait = turn.wait.min(due.saturating_sub(at));
        }
        if paused {
            turn.wait = turn.wait.min(SWEEP);
        }
        turn
    }

    #[cfg(test)]
    pub fn fingerprint(&self, at: Duration) -> String {
        let ago = |t: Duration| at.saturating_sub(t).min(BELIEVED).as_millis();
        let stretch = match &self.stretch {
            Stretch::Ready => "ready".to_string(),
            Stretch::Waiting { until, floor, pending, told } => format!("waiting {} {floor} {pending:?} {told:?} {}", until.saturating_sub(at).as_millis(), ago(self.looked)),
            Stretch::Done { told, calm } => format!("done {told:?} {:?}", calm.map(ago)),
        };
        format!("{stretch}|{}|{}|{:?} {} {} {} {} {} {:?}", self.guard.fingerprint(at), self.judge.fingerprint(at), self.figures, self.available, self.no_swap, ago(self.swept), ago(self.pushed), ago(self.calm), self.pushing)
    }
}

#[cfg(test)]
mod explore;
#[cfg(test)]
mod tests;
