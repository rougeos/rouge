//! The computer's sleep, as a change between two people has to know of it
//! (between.rs; spec 26 section 18.4): a change ends before the computer sleeps,
//! and nobody is brought forward after the wake but by a new press.
//!
//! Two things say it. The login service announces a sleep, and waits for those
//! who hold a delay lock: `watch` holds one while a change runs. And the clock
//! that runs on in a sleep moves away from the one that stands still, which tells
//! of a sleep that nobody announced, or that did not wait.

use futures_util::StreamExt;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// How far the two clocks move apart before it counts as a sleep.
const SLEPT: Duration = Duration::from_secs(1);
/// A change that is given up has ended well within the login service's own 5 s.
const LAST: Duration = Duration::from_secs(4);

#[derive(Default)]
struct Seen {
    announced: u64,
    is_near: bool,
    /// The changes that a sleep waits for.
    holds: usize,
    /// A test's sleep that nobody announced.
    #[cfg(test)]
    slept: Duration,
}

#[derive(Default)]
pub struct Sleeps {
    seen: Mutex<Seen>,
    free: Condvar,
}

/// Where the sleeps stood when something began.
#[derive(Debug, Clone, Copy)]
pub struct Mark {
    announced: u64,
    slept: Duration,
}

/// A sleep that is announced waits until this is dropped.
pub struct Hold(Arc<Sleeps>);

impl Drop for Hold {
    fn drop(&mut self) {
        self.0.seen().holds -= 1;
        self.0.free.notify_all();
    }
}

fn clock(which: libc::clockid_t) -> Duration {
    // SAFETY: a zeroed timespec for the kernel to fill.
    let mut t: libc::timespec = unsafe { std::mem::zeroed() };
    // SAFETY: the clock and the place for its answer.
    unsafe { libc::clock_gettime(which, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

impl Sleeps {
    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The time that the computer has slept since its start.
    fn slept(&self) -> Duration {
        let slept = clock(libc::CLOCK_BOOTTIME).saturating_sub(clock(libc::CLOCK_MONOTONIC));
        #[cfg(test)]
        let slept = slept + self.seen().slept;
        slept
    }

    pub fn mark(&self) -> Mark {
        let slept = self.slept();
        Mark { announced: self.seen().announced, slept }
    }

    /// The computer has slept since `since`.
    pub fn has_slept(&self, since: Mark) -> bool {
        self.slept() > since.slept + SLEPT
    }

    /// A sleep is near, or has been announced or had since `since`.
    pub fn has_come(&self, since: Mark) -> bool {
        let is_announced = {
            let seen = self.seen();
            seen.is_near || seen.announced != since.announced
        };
        is_announced || self.has_slept(since)
    }

    pub fn is_near(&self) -> bool {
        self.seen().is_near
    }

    pub fn hold(self: &Arc<Self>) -> Hold {
        self.seen().holds += 1;
        Hold(self.clone())
    }

    /// The login service's word that the computer is about to sleep.
    pub fn comes(&self) {
        let mut seen = self.seen();
        seen.announced += 1;
        seen.is_near = true;
    }

    /// Its word that the sleep is over, or did not come.
    pub fn is_over(&self) {
        self.seen().is_near = false;
    }

    /// Until nothing holds the sleep up, `limit` at most.
    pub fn wait_free(&self, limit: Duration) {
        let seen = self.seen();
        drop(self.free.wait_timeout_while(seen, limit, |s| s.holds > 0));
    }

    #[cfg(test)]
    pub fn has_slept_unannounced(&self) {
        self.seen().slept += Duration::from_secs(60);
    }

    /// Follow the login service for as long as this service runs.
    pub fn watch(self: &Arc<Self>) {
        let sleeps = self.clone();
        let started = std::thread::Builder::new().name("sleep".into()).spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(r) => r,
                Err(e) => return rouge_peer::log!("between people: a sleep is not watched for: {e}"),
            };
            loop {
                if let Err(e) = runtime.block_on(follow(&sleeps)) {
                    rouge_peer::log!("between people: a sleep is not watched for: {e}");
                }
                // No word of its end can come any more.
                sleeps.is_over();
                std::thread::sleep(Duration::from_secs(5));
            }
        });
        if let Err(e) = started {
            rouge_peer::log!("between people: a sleep is not watched for: {e}");
        }
    }
}

const LOGIN: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";

/// A delay lock on sleep. None: the login service gave none, as when a sleep is
/// under way.
async fn delay(bus: &zbus::Connection) -> Option<zbus::zvariant::OwnedFd> {
    let what = ("sleep", "rouge-accounts", "A change between two people ends first", "delay");
    let reply = bus.call_method(Some(LOGIN), PATH, Some(MANAGER), "Inhibit", &what).await;
    reply
        .and_then(|r| r.body().deserialize())
        .map_err(|e| rouge_peer::log!("between people: no delay lock on sleep: {e}"))
        .ok()
}

async fn follow(sleeps: &Arc<Sleeps>) -> zbus::Result<()> {
    let bus = zbus::Connection::system().await?;
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(LOGIN)?
        .path(PATH)?
        .interface(MANAGER)?
        .member("PrepareForSleep")?
        .build();
    let mut signals = zbus::MessageStream::for_match_rule(rule, &bus, None).await?;
    // Held all the time, and given back at once where no change runs: one taken
    // as a change begins could come too late for a sleep that is on its way.
    let mut held = delay(&bus).await;
    while let Some(signal) = signals.next().await {
        if signal?.body().deserialize::<bool>()? {
            sleeps.comes();
            let theirs = sleeps.clone();
            let _ = tokio::task::spawn_blocking(move || theirs.wait_free(LAST)).await;
            held = None;
        } else {
            sleeps.is_over();
            held = delay(&bus).await;
        }
    }
    drop(held);
    Ok(())
}
