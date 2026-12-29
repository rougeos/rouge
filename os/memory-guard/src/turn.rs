//! One turn of the service's loop while pausing is on: the orders that came
//! in, then the look at memory, without waiting for anything. What is pushed
//! out, when to look next and what the desktop is told are each decided once,
//! at the end, from what is so then.

use crate::cgroups::{Host, Kernel};
use crate::cgroups::Unit;
use crate::guard::{self, Guard};
use crate::journal::{self, Journal};
use crate::reclaim;
use crate::rule::{Event, Judge, Over, Reading, Watch, ASK_ROOM, END_FALL, END_LOOK, END_WITHIN};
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
    /// Set once, on a computer too small to pause on: nothing is paused,
    /// and the journal is told when it would be.
    pub only_watches: Option<Watch>,
    /// Set by the caller before a turn.
    pub walk: Walk,
    /// So is this: whose desktop watches.
    pub watching: Vec<u32>,
    /// And this, one entry for each watching connection: the units its
    /// desktop says have no window.
    pub windowless: Vec<(u32, Vec<String>)>,
    /// What was asked to end and is waited for before the pause.
    ending: Option<Ending>,
}

#[derive(Clone)]
struct Ending {
    since: Duration,
    /// Under this much room the wait is over.
    floor: u64,
    units: Vec<Unit>,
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
        Core { guard, judge: Judge::default(), journal: Journal::default(), swept: zero, figures: (u64::MAX, None), available: u64::MAX, no_swap: false, pushed: zero, pushing: Vec::new(), calm: zero, only_watches: None, walk: Walk::default(), watching: Vec::new(), windowless: Vec::new(), ending: None }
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
                (Who::Person { uid, .. }, Some(Call::Watch { more })) => {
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
                // Comes only on a watching connection, where nothing is
                // answered: the server keeps it.
                (Who::Person { .. }, Some(Call::Windowless(_))) => Some(server::error("InvalidCall")),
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
        let looked = !ordered && (self.ending.is_some() || self.judge.due(at, fired));
        if looked {
            let reading = read();
            self.available = reading.map_or(u64::MAX, |r| r.available);
            self.no_swap = reading.is_some_and(|r| reclaim::no_swap(&r));
            self.figures = self.judge.look(at, reading.as_ref()).unwrap_or((u64::MAX, None));
        }
        let (room, share) = self.figures;
        let mut began = false;
        if let Some(watch) = &mut self.only_watches {
            if let Some(event) = watch.step(at, Some(self.figures)).filter(|_| looked) {
                let kernel = &self.guard.kernel;
                let largest = || journal::largest(&kernel.people().into_iter().flat_map(|u| kernel.units(u)).collect::<Vec<_>>());
                if let Some(line) = self.journal.line(at, event, room, share, false, largest) {
                    note!("{line}");
                }
            }
        } else if self.guard.paused() {
            if at.saturating_sub(self.swept) >= SWEEP {
                self.swept = at;
                self.guard.sweep(at);
            }
        } else if looked && self.waits(at, room, share) {
            // What has no window goes first.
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
        if self.ending.is_some() {
            turn.wait = turn.wait.min(END_LOOK);
        }
        if let Some(due) = self.guard.deadline() {
            turn.wait = turn.wait.min(due.saturating_sub(at));
        }
        if paused {
            turn.wait = turn.wait.min(SWEEP);
        }
        turn
    }

    /// Whether the pause waits for an app without a window to end: one that
    /// was asked a moment ago, or is asked now.
    fn waits(&mut self, at: Duration, room: u64, share: Option<f64>) -> bool {
        if let Some(e) = &self.ending {
            let is_over = at.saturating_sub(e.since) >= END_WITHIN || room < e.floor;
            if is_over || !self.guard.still_there(&e.units) {
                if is_over && self.guard.still_there(&e.units) {
                    note!("an app without a window has not ended in time: the pause does not wait for it");
                }
                self.ending = None;
            }
        }
        if self.judge.why(at, room, share).is_none() {
            return false;
        }
        if self.ending.is_none() && room >= ASK_ROOM {
            let said = &self.windowless;
            let is_windowless = |uid: u32, name: &str| {
                let mut theirs = said.iter().filter(|s| s.0 == uid).peekable();
                theirs.peek().is_some() && theirs.all(|s| s.1.iter().any(|u| u == name))
            };
            let units = self.guard.ask_windowless_to_end(at, is_windowless);
            if !units.is_empty() {
                let ids: Vec<String> = units.iter().map(|u| crate::names::for_journal(u.name())).collect();
                note!("memory is short: asked to end what has no window: {}", ids.join(", "));
                let floor = ASK_ROOM.max(room.saturating_sub(END_FALL));
                self.ending = Some(Ending { since: at, floor, units });
            }
        }
        self.ending.is_some()
    }

    #[cfg(test)]
    pub fn fingerprint(&self, at: Duration) -> String {
        let ago = |t: Duration| at.saturating_sub(t).min(BELIEVED).as_millis();
        format!("{}|{}|{:?} {} {} {} {} {} {:?}", self.guard.fingerprint(at), self.judge.fingerprint(at), self.figures, self.available, self.no_swap, ago(self.swept), ago(self.pushed), ago(self.calm), self.pushing)
    }
}

#[cfg(test)]
mod explore;
#[cfg(test)]
mod tests;
