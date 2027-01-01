//! The service's one loop.

use crate::cgroups::{Host, Kernel, Tree};
use crate::disk::{Files, GROWABLE, SYSTEMD};
use crate::guard::Guard;
use crate::journal::{self, Journal};
use crate::read::Sources;
use crate::reclaim::Reclaim;
use crate::read::mib;
use crate::rule::{may_pause, Judge, Reading, Watch, PAUSE_MEMORY};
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
struct Pausing {
    core: Core,
    server: Server,
    reclaim: Reclaim,
    wake: Arc<OwnedFd>,
}

fn pausing() -> std::io::Result<Pausing> {
    let mut sockets = rouge_peer::listen_activated_named(&["desktop", "accounts"])?.into_iter();
    let (Some(desktop), Some(accounts)) = (sockets.next(), sockets.next()) else { unreachable!("one for each name") };
    session::load();
    let wake = Arc::new(sys::event()?);
    let mut guard = Guard::new(host());
    // What a run that crashed left frozen goes on first. A list that cannot
    // be read ends the start: nothing is paused over it.
    guard.recover(sys::now())?;
    let reclaim = Reclaim::start(guard.round.clone(), wake.clone())?;
    Ok(Pausing { core: Core::new(guard), server: Server::new(desktop, accounts)?, reclaim, wake })
}

fn host() -> Host {
    Host { tree: Tree::default(), list: LIST.into() }
}

/// Thaw what the list holds: what the unit runs after the service stops,
/// however it stopped.
pub fn thaw() -> std::io::Result<()> {
    thaw_all(&mut Guard::new(host()), Duration::from_secs(1))
}

/// An error where something may still be frozen: the unit then has failed,
/// and the list stays for the next start.
pub(crate) fn thaw_all<K: Kernel>(guard: &mut Guard<K>, again: Duration) -> std::io::Result<()> {
    guard.recover(sys::now())?;
    // What failed is tried once more.
    if !guard.idle() {
        std::thread::sleep(again);
        guard.settle(sys::now());
    }
    if guard.idle() {
        Ok(())
    } else {
        Err(std::io::Error::other("not all that was paused could be thawed; its list is kept"))
    }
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
    // Asked once: a computer's memory does not change while it runs.
    if let Some(p) = &mut p {
        let total = sources.total_memory();
        if !may_pause(total) {
            rouge_peer::log!(
                "only watching, no app is paused: this computer has {} MiB of memory, and the limits for pausing are for {} MiB or more",
                mib(total.unwrap_or_default()),
                mib(PAUSE_MEMORY)
            );
            p.core.only_watches = Some(Watch::default());
        }
    }
    let tree = Tree::default();
    let trigger = sys::pressure_trigger().map_err(|e| rouge_peer::log!("no pressure trigger: {e}")).ok();
    let (mut judge, mut watch, mut journal) = (Judge::default(), Watch::default(), Journal::default());
    let mut files = Files::default();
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
                let reading = read(&sources, &mut unread);
                let figures = judge.look(at, reading.as_ref());
                let (mut room, share) = figures.unwrap_or((u64::MAX, None));
                // Where swap is in files, the room is the disk's (disk.rs).
                let mut by = String::new();
                let event = match reading.and_then(|_| sources.disk(Path::new(GROWABLE), &SYSTEMD.map(Into::into))) {
                    Some(d) => {
                        let (event, left) = files.step(at, &d);
                        room = left;
                        by = files.figures();
                        event
                    }
                    None => watch.step(at, figures),
                };
                if let Some(event) = event {
                    let largest = || journal::largest(&tree.people().into_iter().flat_map(|u| tree.units(u)).collect::<Vec<_>>());
                    if let Some(line) = journal.line(at, event, room, share, false, largest) {
                        rouge_peer::log!("{line}{by}");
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
        p.core.watching = p.server.watchers();
        let turn = p.core.turn(at, fired, &calls, || read(&sources, &mut unread));
        if turn.stop_reclaim {
            p.reclaim.stop();
        }
        if let Some(units) = turn.reclaim {
            p.reclaim.push(units);
        }
        for uid in turn.signed_out {
            p.server.close(uid);
        }
        for (id, reply) in from.into_iter().zip(turn.replies) {
            if let Some(reply) = reply {
                p.server.answer(id, &reply);
            }
        }
        p.server.publish(p.core.guard.paused(), &p.core.guard.units(), turn.enough);
        // Counted from the turn's look, not from after the wait above.
        wait = turn.wait.saturating_sub(sys::now().saturating_sub(at));
    }
}
