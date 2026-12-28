//! The service's one loop.

use crate::cgroups::{Host, Tree};
use crate::guard::Guard;
use crate::journal::{self, Journal};
use crate::manager::Teller;
use crate::read::Sources;
use crate::reclaim::Reclaim;
use crate::rule::{Judge, Reading, Watch};
use crate::server::{self, Server};
use crate::session;
use crate::sys;
use crate::turn::{Core, Walk};
use std::os::fd::OwnedFd;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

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
    /// Answers to sign-outs that wait until the person's manager has heard:
    /// the connection, who, until when at the latest, and the answer.
    held: Vec<(u64, u32, Duration, serde_json::Value)>,
    wake: Arc<OwnedFd>,
}

fn pausing() -> std::io::Result<Pausing> {
    let mut sockets = rouge_peer::listen_activated_named(&["desktop", "accounts"])?.into_iter();
    let (Some(desktop), Some(accounts)) = (sockets.next(), sockets.next()) else { unreachable!("one for each name") };
    session::load();
    let teller = Teller::start()?;
    let wake = teller.wake.clone();
    let mut guard = Guard::new(host(), teller);
    // What a run that crashed left frozen goes on first. A list that cannot
    // be read ends the start: nothing is paused over it.
    guard.recover(sys::now())?;
    let reclaim = Reclaim::start(guard.round.clone(), wake.clone())?;
    Ok(Pausing { core: Core::new(guard), server: Server::new(desktop, accounts)?, reclaim, held: Vec::new(), wake })
}

fn host() -> Host {
    Host { tree: Tree::default(), list: LIST.into() }
}

/// Thaw what the list holds: what the unit runs after the service stops,
/// however it stopped. By file first, with or without anybody to tell.
pub fn thaw() -> std::io::Result<()> {
    if Path::new(LIST).exists() {
        let teller = Teller::start().map_err(|e| rouge_peer::log!("the managers cannot be told: {e}")).ok();
        let mut guard = Guard::new(host(), teller);
        guard.recover(sys::now())?;
        // The managers' answers are waited for, and what failed is tried
        // again, in this time and once at its end.
        let until = sys::now() + STOP_WAIT;
        while !guard.idle() && sys::now() < until {
            std::thread::sleep(Duration::from_millis(200));
            guard.tick(sys::now());
        }
        guard.settle(sys::now());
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
                rouge_peer::log!("{e}");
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
    let trigger = sys::pressure_trigger().map_err(|e| rouge_peer::log!("no pressure trigger: {e}")).ok();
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
            fds.push(sys::pollfd(&*p.wake, libc::POLLIN));
            p.server.poll_fds(at, &mut fds);
            for h in &p.held {
                wait = wait.min(h.2.saturating_sub(at));
            }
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
                let (room, share) = figures.unwrap_or((u64::MAX, None));
                if let Some(event) = watch.step(at, figures) {
                    let largest = || journal::largest(&tree.people().into_iter().flat_map(|u| tree.units(u)).collect::<Vec<_>>());
                    if let Some(line) = journal.line(at, event, room, share, false, largest) {
                        rouge_peer::log!("{line}");
                    }
                }
            }
            wait = judge.wait(at);
            continue;
        };

        sys::woken(&p.wake);
        let (from, calls): (Vec<u64>, Vec<_>) = p
            .server
            .serve(at, server::who)
            .into_iter()
            .map(|(i, call)| (p.server.connections[i].id, (p.server.connections[i].who.clone(), call)))
            .unzip();
        p.core.walk = Walk { busy: p.reclaim.busy(), found: p.reclaim.found() };
        let turn = p.core.turn(at, fired, &calls, || read(&sources, &mut unread));
        if turn.stop_reclaim {
            p.reclaim.stop();
        }
        if let Some(units) = turn.reclaim {
            p.reclaim.push(units);
        }
        let mut released = turn.released.into_iter().peekable();
        for (index, (id, reply)) in from.into_iter().zip(turn.replies).enumerate() {
            let Some(reply) = reply else { continue };
            match released.next_if(|r| r.0 == index) {
                Some((_, uid)) => {
                    p.server.close(uid);
                    p.held.push((id, uid, at + RELEASE_WAIT, reply));
                }
                None => p.server.answer(id, &reply),
            }
        }
        let (server, teller) = (&mut p.server, &p.core.guard.manager);
        p.held.retain(|(id, uid, until, reply)| {
            let now = *until <= sys::now() || teller.idle(*uid);
            if now {
                server.answer(*id, reply);
            }
            !now
        });
        p.server.publish(p.core.guard.paused(), &p.core.guard.units(), turn.enough);
        // Counted from the turn's look, not from after the wait above.
        wait = turn.wait.saturating_sub(sys::now().saturating_sub(at));
    }
}
