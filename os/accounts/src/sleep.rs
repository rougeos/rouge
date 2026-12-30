//! The computer's sleep, as a change between two people has to know of it
//! (between.rs; spec 26 section 18.4): a change ends before the computer sleeps,
//! and nobody is brought forward after the wake but by a new press.
//!
//! Two things say it. The login service announces a sleep and its end, and waits
//! for those who hold a delay lock: `watch` holds one. And the clock that runs
//! on in a sleep moves away from the one that stands still, which tells of a
//! sleep that nobody announced, or that did not wait.
//!
//! This is the one place that says whether something may still be brought
//! forward (`has_come`, `has_slept`) and by when what a change still does has
//! to be done (`ends`).

use futures_util::StreamExt;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How far the two clocks move apart before it counts as a sleep.
const SLEPT: Duration = Duration::from_secs(1);
/// How far apart the two reads around the other clock may be.
const BETWEEN: Duration = Duration::from_millis(50);
/// From the word of a sleep on, all that a change still does ends this soon.
pub const ENDS: Duration = Duration::from_secs(3);
/// How long a sleep is held up at most, within the login service's own 5 s.
const LAST: Duration = Duration::from_secs(4);
/// How often a delay lock is asked for while there is none.
const ANOTHER: Duration = Duration::from_secs(2);

#[derive(Default)]
struct Seen {
    announced: u64,
    /// The wakes that the login service has told of.
    woke: u64,
    /// While a sleep is near: by when a change is done.
    near: Option<Instant>,
    /// What a sleep waits for.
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
    woke: u64,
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

/// How long the computer has slept: the clock that runs on in a sleep, read
/// between two reads of the one that stands. Far apart, something came between,
/// and they are read again.
fn asleep(mut clock: impl FnMut(libc::clockid_t) -> Duration) -> Duration {
    let mut tries = 0;
    loop {
        let before = clock(libc::CLOCK_MONOTONIC);
        let all = clock(libc::CLOCK_BOOTTIME);
        let apart = clock(libc::CLOCK_MONOTONIC).saturating_sub(before);
        tries += 1;
        if apart <= BETWEEN || tries == 8 {
            return all.saturating_sub(before + apart / 2);
        }
    }
}

impl Sleeps {
    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The time that the computer has slept since its start.
    fn slept(&self) -> Duration {
        let slept = asleep(clock);
        #[cfg(test)]
        let slept = slept + self.seen().slept;
        slept
    }

    pub fn mark(&self) -> Mark {
        let slept = self.slept();
        let seen = self.seen();
        Mark { announced: seen.announced, woke: seen.woke, slept }
    }

    /// The computer has slept since `since`: nobody is brought forward any more.
    pub fn has_slept(&self, since: Mark) -> bool {
        self.seen().woke != since.woke || self.slept() > since.slept + SLEPT
    }

    /// A sleep is near, or has been announced or had since `since`.
    pub fn has_come(&self, since: Mark) -> bool {
        let is_announced = {
            let seen = self.seen();
            seen.near.is_some() || seen.announced != since.announced
        };
        is_announced || self.has_slept(since)
    }

    #[cfg(test)]
    pub fn is_near(&self) -> bool {
        self.seen().near.is_some()
    }

    /// `end`, or with a sleep near its own end where that comes first.
    pub fn ends(&self, end: Instant) -> Instant {
        self.seen().near.map_or(end, |near| end.min(near))
    }

    /// None: a sleep is near, and nothing more is to hold it up.
    pub fn hold(self: &Arc<Self>) -> Option<Hold> {
        let mut seen = self.seen();
        if seen.near.is_some() {
            return None;
        }
        seen.holds += 1;
        Some(Hold(self.clone()))
    }

    fn is_held(&self) -> bool {
        self.seen().holds > 0
    }

    /// The login service's word that the computer is about to sleep.
    pub fn comes(&self) {
        let mut seen = self.seen();
        seen.announced += 1;
        seen.near = Some(Instant::now() + ENDS);
    }

    /// Its word that the sleep is over, or did not come.
    pub fn is_over(&self) {
        let mut seen = self.seen();
        seen.woke += 1;
        seen.near = None;
    }

    /// The login service can no longer be heard, or is another. A sleep that
    /// was near stays near, and counts as announced to what has begun since.
    fn is_lost(&self) {
        let mut seen = self.seen();
        if seen.near.is_some() {
            seen.announced += 1;
        }
    }

    /// It has given a delay lock, which it does not while a sleep is under way.
    fn is_ready(&self) {
        self.seen().near = None;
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
            let mut watch = Watch::default();
            loop {
                if let Err(e) = runtime.block_on(follow(&sleeps, &mut watch)) {
                    rouge_peer::log!("between people: a sleep is not watched for: {e}");
                }
                watch.heard(&sleeps, Heard::Lost);
                std::thread::sleep(Duration::from_secs(5));
            }
        });
        if let Err(e) = started {
            rouge_peer::log!("between people: a sleep is not watched for: {e}");
        }
    }
}

/// What the watch of the login service comes to hear.
#[derive(Debug, Clone, Copy)]
enum Heard {
    /// The computer is about to sleep.
    Going,
    /// What held that sleep up is done, or out of time.
    Waited,
    /// The sleep is over, or did not come.
    Over,
    /// A connection to the login service that is new, or a service that is.
    Anew,
    /// The connection is gone.
    Lost,
    /// Some time has passed.
    Time,
}

/// The delay lock on sleep, and what the words above do with it.
struct Watch<L> {
    held: Option<L>,
    /// The lock that is held, if one is, may be of no use: another is asked for.
    is_stale: bool,
}

impl<L> Default for Watch<L> {
    fn default() -> Self {
        Watch { held: None, is_stale: false }
    }
}

impl<L> Watch<L> {
    /// True: a lock is to be asked for now, and given to `took`.
    fn heard(&mut self, sleeps: &Sleeps, what: Heard) -> bool {
        match what {
            Heard::Going => sleeps.comes(),
            Heard::Waited => self.held = None,
            Heard::Over => {
                sleeps.is_over();
                (self.held, self.is_stale) = (None, false);
                return true;
            }
            Heard::Anew | Heard::Lost => {
                sleeps.is_lost();
                self.is_stale = true;
                // One that something counts on is kept until there is another.
                if !sleeps.is_held() {
                    self.held = None;
                }
                return matches!(what, Heard::Anew);
            }
            Heard::Time => return self.wants(sleeps),
        }
        false
    }

    /// Whether there is reason to ask again, later.
    fn wants(&self, sleeps: &Sleeps) -> bool {
        self.is_stale || self.held.is_none() && sleeps.seen().near.is_none()
    }

    fn took(&mut self, sleeps: &Sleeps, lock: Option<L>) {
        let Some(lock) = lock else { return };
        self.held = Some(lock);
        if std::mem::take(&mut self.is_stale) {
            sleeps.is_ready();
        }
    }
}

const LOGIN: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const BUS: &str = "org.freedesktop.DBus";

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

async fn follow(sleeps: &Arc<Sleeps>, watch: &mut Watch<zbus::zvariant::OwnedFd>) -> zbus::Result<()> {
    let bus = zbus::Connection::system().await?;
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(LOGIN)?
        .path(PATH)?
        .interface(MANAGER)?
        .member("PrepareForSleep")?
        .build();
    let owner = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(BUS)?
        .interface(BUS)?
        .member("NameOwnerChanged")?
        .arg(0, LOGIN)?
        .build();
    let sleep = zbus::MessageStream::for_match_rule(rule, &bus, None).await?;
    let owner = zbus::MessageStream::for_match_rule(owner, &bus, None).await?;
    let mut signals = futures_util::stream::select(sleep, owner);
    // Held all the time, and given back at once where no change runs: one taken
    // as a change begins could come too late for a sleep that is on its way.
    let mut what = Heard::Anew;
    loop {
        if watch.heard(sleeps, what) {
            let lock = delay(&bus).await;
            watch.took(sleeps, lock);
        }
        let next = match watch.wants(sleeps) {
            true => tokio::time::timeout(ANOTHER, signals.next()).await,
            false => Ok(signals.next().await),
        };
        what = match next {
            Err(_) => Heard::Time,
            Ok(None) => return Ok(()),
            Ok(Some(signal)) => {
                let signal = signal?;
                match signal.header().member().map(|m| m.as_str()) {
                    Some("PrepareForSleep") if signal.body().deserialize::<bool>()? => {
                        watch.heard(sleeps, Heard::Going);
                        let theirs = sleeps.clone();
                        let _ = tokio::task::spawn_blocking(move || theirs.wait_free(LAST)).await;
                        Heard::Waited
                    }
                    Some("PrepareForSleep") => Heard::Over,
                    // Gone, or come: a new one knows nothing of our lock.
                    _ => Heard::Anew,
                }
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wake_that_is_told_counts_however_short_the_sleep() {
        let sleeps = Sleeps::default();
        let since = sleeps.mark();
        sleeps.comes();
        assert!(!sleeps.has_slept(since) && sleeps.has_come(since));
        sleeps.is_over();
        assert!(sleeps.has_slept(since));
        assert!(!sleeps.has_slept(sleeps.mark()));
    }

    #[test]
    fn the_clocks_are_read_again_where_something_came_between_the_reads() {
        let s = Duration::from_secs;
        // Ten seconds pass between the first read and the second.
        let mut reads = [s(100), s(160), s(110), s(110), s(160), s(110)].into_iter();
        assert_eq!(asleep(|_| reads.next().unwrap()), s(50));
    }

    #[test]
    fn what_begins_as_a_sleep_is_near_holds_nothing_up_and_has_its_end() {
        let sleeps = Arc::new(Sleeps::default());
        let far = Instant::now() + Duration::from_secs(60);
        assert!(sleeps.hold().is_some() && sleeps.ends(far) == far);
        sleeps.comes();
        assert!(sleeps.hold().is_none());
        assert!(sleeps.ends(far) <= Instant::now() + ENDS);
        let now = Instant::now();
        assert_eq!(sleeps.ends(now), now);
    }

    fn told(watch: &mut Watch<u32>, sleeps: &Sleeps, what: Heard, lock: Option<u32>) -> Option<u32> {
        if watch.heard(sleeps, what) {
            watch.took(sleeps, lock);
        }
        watch.held
    }

    #[test]
    fn a_delay_lock_is_asked_for_until_there_is_one_and_anew_of_a_new_service() {
        let sleeps = Sleeps::default();
        let mut watch = Watch::default();
        // The login service is not there yet.
        assert_eq!(told(&mut watch, &sleeps, Heard::Anew, None), None);
        assert!(watch.wants(&sleeps));
        assert_eq!(told(&mut watch, &sleeps, Heard::Time, Some(1)), Some(1));
        assert!(!watch.wants(&sleeps));
        // Another service: the old one's lock is nothing to it.
        assert_eq!(told(&mut watch, &sleeps, Heard::Anew, Some(2)), Some(2));
        // None is given after a wake: asked for again.
        told(&mut watch, &sleeps, Heard::Going, None);
        assert_eq!(told(&mut watch, &sleeps, Heard::Waited, None), None);
        assert!(!watch.wants(&sleeps), "not while the sleep is near");
        assert_eq!(told(&mut watch, &sleeps, Heard::Over, None), None);
        assert_eq!(told(&mut watch, &sleeps, Heard::Time, Some(3)), Some(3));
    }

    #[test]
    fn a_bus_that_is_lost_as_a_sleep_is_near_does_not_say_that_it_is_over() {
        let sleeps = Arc::new(Sleeps::default());
        let mut watch = Watch::default();
        told(&mut watch, &sleeps, Heard::Anew, Some(1));
        let change = sleeps.hold();
        let since = sleeps.mark();
        told(&mut watch, &sleeps, Heard::Going, None);
        // The change's hold keeps its lock.
        assert_eq!(told(&mut watch, &sleeps, Heard::Lost, None), Some(1));
        assert!(sleeps.is_near() && sleeps.has_come(since));
        assert_eq!(told(&mut watch, &sleeps, Heard::Anew, None), Some(1));
        assert!(sleeps.is_near());
        drop(change);
        // A lock is given: no sleep is under way.
        assert_eq!(told(&mut watch, &sleeps, Heard::Time, Some(2)), Some(2));
        assert!(!sleeps.is_near() && !watch.wants(&sleeps));
        // With nothing held up, a lost one is let go.
        assert_eq!(told(&mut watch, &sleeps, Heard::Lost, None), None);
    }
}
