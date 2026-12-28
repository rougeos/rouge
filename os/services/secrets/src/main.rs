//! `rouge-secrets`: the backend of the Secret portal (README.md). One method, on the person's
//! session bus: 64 bytes of an app's own, written to the descriptor the app gave.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing, clippy::unwrap_used))]

mod sink;
mod store;

use std::collections::HashMap;
use std::fmt::Display;
use std::io::Write;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rustix::time::{Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create, timerfd_settime};
use tokio::io::{Interest, unix::AsyncFd};
use zbus::Connection;
use zbus::fdo::RequestNameFlags;
use zbus::message::Header;
use zbus::zvariant::{OwnedFd, OwnedObjectPath, Value};

const NAME: &str = "org.freedesktop.impl.portal.desktop.rouge-secrets";
const PATH: &str = "/org/freedesktop/portal/desktop";
/// The portal's front end, the only caller that is answered.
const FRONT_END: &str = "org.freedesktop.portal.Desktop";
/// The portal's answers.
const DONE: u32 = 0;
const FAILED: u32 = 2;

struct Secret {
    /// `~/apps`, which holds each app's folder.
    apps: PathBuf,
    refused: AtomicU64,
    /// Counted apart, so that other refusals cannot hide its line.
    damaged: AtomicU64,
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Secret")]
impl Secret {
    #[zbus(out_args("response", "results"))]
    async fn retrieve_secret(
        &self,
        _handle: OwnedObjectPath,
        app_id: String,
        fd: OwnedFd,
        // Borrowed from the message: an app chooses how long the token in it is.
        _options: HashMap<&str, Value<'_>>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> (u32, HashMap<String, Value<'static>>) {
        let fd = std::os::fd::OwnedFd::from(fd);
        let answered = if from_front_end(connection, &header).await {
            self.give(&app_id, fd)
        } else {
            sink::close_at_once(&fd);
            Err("the caller is not the portal's front end")
        };
        let response = match answered {
            Ok(()) => DONE,
            Err(why) => {
                self.refuse(&app_id, why);
                FAILED
            }
        };
        (response, HashMap::new())
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        1
    }
}

impl Secret {
    /// Writes APP's secret to FD, which is closed when this returns.
    fn give(&self, app: &str, fd: std::os::fd::OwnedFd) -> Result<(), &'static str> {
        // The descriptor first: nothing is made for a call that cannot be answered.
        let sink = sink::Sink::new(fd)?;
        sink.write(&store::secret(&self.apps, app)?)
    }

    /// A line for the journal: the first ten refusals, then one in a hundred, so that an app that
    /// asks in a loop cannot fill it. Never the bytes of a secret.
    fn refuse(&self, app: &str, why: &str) {
        let count = if why == store::DAMAGED { &self.damaged } else { &self.refused };
        let n = count.fetch_add(1, Ordering::Relaxed);
        if n < 10 || n.is_multiple_of(100) {
            let app = if store::is_app_id(app) { app } else { "(no app id)" };
            say(format_args!("refused {app}: {why} (refusal {})", n.saturating_add(1)));
        }
    }
}

/// Whether the message was sent by whoever holds the front end's name now.
async fn from_front_end(connection: &Connection, header: &Header<'_>) -> bool {
    let bus = Some("org.freedesktop.DBus");
    let reply = connection
        .call_method(bus, "/org/freedesktop/DBus", bus, "GetNameOwner", &(FRONT_END,))
        .await;
    let owner = reply.ok().and_then(|reply| reply.body().deserialize::<String>().ok());
    match (owner, header.sender()) {
        (Some(owner), Some(sender)) => owner == sender.as_str(),
        _ => false,
    }
}

/// A line for the journal. When it cannot be written there is nobody to tell (`eprintln!` would
/// panic).
fn say(line: impl Display) {
    let _ = std::io::stderr().write_all(format!("rouge-secrets: {line}\n").as_bytes());
}

/// Tells the service manager that the one thread still turns (the unit's WatchdogSec=), twice in the
/// time it allows. It does nothing outside the manager.
async fn alive() {
    let Some(socket) = std::env::var_os("NOTIFY_SOCKET") else { return };
    let allowed = std::env::var("WATCHDOG_USEC").ok().and_then(|usec| usec.parse().ok());
    let Some(every) = allowed.map(|usec: u64| Duration::from_micros(usec / 2)).filter(|d| !d.is_zero()) else {
        return;
    };
    let Ok(ping) = UnixDatagram::unbound() else { return };
    let Some(timer) = timer(every) else { return };
    loop {
        // A ping that is lost is followed by the next.
        let _ = ping.send_to(b"WATCHDOG=1", &socket);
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
fn timer(every: Duration) -> Option<AsyncFd<std::os::fd::OwnedFd>> {
    let timer = timerfd_create(TimerfdClockId::Monotonic, TimerfdFlags::NONBLOCK | TimerfdFlags::CLOEXEC).ok()?;
    let every = Timespec::try_from(every).ok()?;
    timerfd_settime(&timer, TimerfdTimerFlags::empty(), &Itimerspec { it_interval: every, it_value: every }).ok()?;
    AsyncFd::with_interest(timer, Interest::READABLE).ok()
}

/// Returns when the bus is gone, which is no fault (a sign-out), or with why it could not start.
async fn serve(apps: PathBuf) -> zbus::Result<()> {
    let secret = Secret { apps, refused: AtomicU64::new(0), damaged: AtomicU64::new(0) };
    tokio::spawn(alive());
    let connection = zbus::connection::Builder::session()?.serve_at(PATH, secret)?.build().await?;
    connection.request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into()).await?;
    connection.closed().await;
    Ok(())
}

fn main() -> ExitCode {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from).filter(|home| home.is_absolute()) else {
        say("HOME is not set to a folder's whole path");
        return ExitCode::FAILURE;
    };
    let ended = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())
        .and_then(|runtime| runtime.block_on(serve(home.join("apps"))).map_err(|error| error.to_string()));
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            say(error);
            ExitCode::FAILURE
        }
    }
}
