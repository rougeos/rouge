//! The service's one loop.

use crate::cgroups::Tree;
use crate::guard::{self, Guard, Manager};
use crate::journal::{self, Journal};
use crate::manager::Teller;
use crate::read::Sources;
use crate::reclaim::Reclaim;
use crate::rule::{Judge, Reading, Watch};
use crate::server::{self, Server};
use crate::session;
use crate::sys;
use crate::turn::Core;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// The list of what is paused (the unit's RuntimeDirectory=, kept across
/// restarts).
const LIST: &str = "/run/rouge-memory/frozen";
/// How long a sign-out waits for that person's manager to have heard of the
/// thaw (the account service waits a second for the answer).
const RELEASE_WAIT: Duration = Duration::from_millis(600);
/// How long a stop waits for the managers: a little over a batch's limit.
const STOP_WAIT: Duration = Duration::from_secs(21);

struct Pausing {
    core: Core<Teller>,
    server: Server,
    reclaim: Reclaim,
}

fn pausing() -> std::io::Result<Pausing> {
    let mut sockets = rouge_peer::listen_activated_named(&["desktop", "accounts"])?.into_iter();
    let (Some(desktop), Some(accounts)) = (sockets.next(), sockets.next()) else { unreachable!("one for each name") };
    session::load();
    let mut teller = Teller::start();
    // What a run that crashed left frozen goes on first.
    // A list that cannot be read ends the start: nothing is paused over it.
    let left = guard::recover(&Tree::default(), &mut teller, &PathBuf::from(LIST))?;
    let mut guard = Guard::new(Tree::default(), teller, LIST.into());
    guard.owe(left, sys::now());
    let reclaim = Reclaim::start(guard.round.clone())?;
    Ok(Pausing { core: Core::new(guard), server: Server::new(desktop, accounts)?, reclaim })
}

/// Thaw what the list holds: what the unit runs after the service stops,
/// however it stopped.
pub fn thaw() -> std::io::Result<()> {
    let list = PathBuf::from(LIST);
    if list.exists() {
        let mut teller = Teller::start();
        let tree = Tree::default();
        let units = guard::recover(&tree, &mut teller, &list)?;
        teller.wait(None, STOP_WAIT);
        guard::keep(&list, &guard::unanswered(&tree, units, &teller.heard()))?;
    }
    Ok(())
}

/// A reading, or None with the reason said once until a look works again.
fn read(sources: &Sources, unread: &mut bool) -> Option<Reading> {
    match sources.reading() {
        Ok(r) => {
            *unread = false;
            Some(r)
        }
        Err(e) => {
            if !std::mem::replace(unread, true) {
                eprintln!("{e}");
            }
            None
        }
    }
}

/// Watch memory. `pause`: pause apps when it is short; otherwise only write
/// down when that would be, and touch nothing.
pub fn run(pause: bool) -> std::io::Result<()> {
    let mut p = if pause { Some(pausing()?) } else { None };
    if p.is_some() {
        sys::lock_memory();
    }
    let sources = Sources::default();
    let tree = Tree::default();
    let trigger = sys::pressure_trigger().map_err(|e| eprintln!("no pressure trigger: {e}")).ok();
    let (mut judge, mut watch, mut journal) = (Judge::default(), Watch::default(), Journal::default());
    let mut unread = false;
    let mut wait = Duration::ZERO;
    loop {
        let mut fds = Vec::new();
        let listens = match &p {
            Some(p) => p.core.listens(sys::now()),
            None => judge.listens(sys::now()),
        };
        if let Some(t) = trigger.as_ref().filter(|_| listens) {
            fds.push(sys::pollfd(t, libc::POLLPRI));
        }
        let triggers = fds.len();
        if let Some(p) = &p {
            let at = sys::now();
            p.server.poll_fds(at, &mut fds);
            wait = p.server.shut_for(at).map_or(wait, |d| wait.min(d));
        }
        sys::poll(&mut fds, wait);
        let at = sys::now();
        let fired = fds[..triggers].iter().any(|f| f.revents != 0);
        let Some(p) = &mut p else {
            if fired {
                judge.fired(at);
            }
            if judge.due(at, fired) {
                let figures = judge.look(at, read(&sources, &mut unread).as_ref());
                let (room, share) = figures.unwrap_or((u64::MAX, 0.0));
                if let Some(event) = watch.step(at, figures) {
                    let largest = || journal::largest(&tree.people().into_iter().flat_map(|u| tree.units(u)).collect::<Vec<_>>());
                    if let Some(line) = journal.line(at, event, room, share, false, largest) {
                        eprintln!("{line}");
                    }
                }
            }
            wait = judge.wait(at);
            continue;
        };

        let (from, calls): (Vec<usize>, Vec<_>) = p
            .server
            .serve(at, server::who)
            .into_iter()
            .map(|(i, call)| (i, (p.server.connections[i].who.clone(), call)))
            .unzip();
        p.core.pushing = p.reclaim.busy();
        p.core.useless = p.reclaim.useless(&p.core.guard.units());
        let turn = p.core.turn(at, fired, &calls, || read(&sources, &mut unread));
        if turn.stop_reclaim {
            p.reclaim.stop();
        }
        if let Some(units) = turn.reclaim {
            p.reclaim.push(units);
        }
        // The answer to a sign-out waits until their manager has heard: one
        // wait for all of this turn's, since each caller's time runs.
        let until = Instant::now() + RELEASE_WAIT;
        for uid in turn.released {
            p.core.guard.manager.wait(Some(uid), until.saturating_duration_since(Instant::now()));
        }
        for (i, reply) in from.into_iter().zip(turn.replies) {
            if let Some(reply) = reply {
                p.server.connections[i].send(&reply);
            }
        }
        p.server.publish(p.core.guard.paused(), &p.core.guard.units(), !p.core.useless);
        // Counted from the turn's look, not from after the wait above.
        wait = turn.wait.saturating_sub(sys::now().saturating_sub(at));
    }
}
