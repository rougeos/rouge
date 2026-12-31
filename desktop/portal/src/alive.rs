//! The sign of life that the service manager waits for (`WatchdogSec=` in a unit).
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixDatagram;
use std::time::Duration;

use rustix::time::{Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create, timerfd_settime};
use tokio::io::{Interest, unix::AsyncFd};

/// Tells the service manager that the thread this runs on still turns, twice in the time it allows.
/// It ends at once where nobody waits for that.
pub async fn alive() {
    let Some(manager) = std::env::var_os("NOTIFY_SOCKET") else { return };
    let allowed = std::env::var("WATCHDOG_USEC").ok().and_then(|usec| usec.parse::<u64>().ok());
    let Some(every) = allowed.map(|usec| Duration::from_micros(usec / 2)).filter(|every| !every.is_zero()) else { return };
    let Ok(sign) = UnixDatagram::unbound() else { return };
    // The manager may be slow to read: this thread never waits for it.
    if sign.set_nonblocking(true).is_err() {
        return;
    }
    let Some(timer) = timer(every) else { return };
    loop {
        // One that is lost is followed by the next.
        let _ = sign.send_to(b"WATCHDOG=1", &manager);
        let Ok(mut passed) = timer.readable().await else { return };
        // The count of the times that passed: read, so that the next one wakes.
        let _ = rustix::io::read(timer.get_ref(), &mut [0_u8; 8]);
        passed.clear_ready();
    }
}

/// A timer of the kernel's, and not `tokio::time::sleep`: on the way to the end of a long sleep
/// tokio wakes the thread up to three times (T2279).
// `with_interest` is deprecated for types whose descriptor may change under it; an `OwnedFd` keeps
// its own until it is dropped. Its successor is an unsafe function, which this crate forbids.
#[allow(deprecated)]
fn timer(every: Duration) -> Option<AsyncFd<OwnedFd>> {
    let timer = timerfd_create(TimerfdClockId::Monotonic, TimerfdFlags::NONBLOCK | TimerfdFlags::CLOEXEC).ok()?;
    let every = Timespec::try_from(every).ok()?;
    timerfd_settime(&timer, TimerfdTimerFlags::empty(), &Itimerspec { it_interval: every, it_value: every }).ok()?;
    AsyncFd::with_interest(timer, Interest::READABLE).ok()
}
