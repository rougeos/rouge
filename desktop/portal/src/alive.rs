//! The sign of life that the service manager waits for (`WatchdogSec=` in a unit).
use std::os::unix::net::UnixDatagram;
use std::time::Duration;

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
    loop {
        // One that is lost is followed by the next.
        let _ = sign.send_to(b"WATCHDOG=1", &manager);
        tokio::time::sleep(every).await;
    }
}
