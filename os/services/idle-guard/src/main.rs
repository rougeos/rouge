// SPDX-License-Identifier: MIT
//! `rouge-idle-guard`: orders the idle sleep (spec 22 section 12, D166, D430).
//! logind's own idle action is off; where this program is not running, nobody
//! orders a sleep.
//!
//! 1. `/run/rouge/sleep/idle-after`: the desktop's wait, from the times and
//!    whether the computer is on battery. Written again at SIGHUP (a charger
//!    came or went) and when the times are set.
//! 2. `Suspend`, once for logind's `IdleActionSec` without a break the desktop
//!    has said that nobody is there, with somebody at a graphical session and
//!    nowhere else, and no inhibitor of idle or sleep held. With a time of
//!    never, only where nobody has been there since the last wake. The record's
//!    word for it, `idle` or `nobody`, is in `/run/rouge/sleep/why`.
//!
//! Whatever cannot be read: no sleep, and another look later.
//!
//! It also answers who reads and sets the two times (com.rougeos.Sleep,
//! varlink.rs), on threads of their own that do nothing for 1 and 2.

mod rule;
mod varlink;

use std::collections::HashMap;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::{Stream, StreamExt};
use tokio::signal::unix::{SignalKind, signal};
use tokio::time::Instant;
use zbus::message::{Message, Type};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
use zbus::{Connection, MatchRule, MessageStream};

use rule::{Session, Times};
use varlink::Shared;

const LOGIN: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The setting's folder, the image's own times, and the files in /run.
const SETTINGS: &str = "/var/lib/rouge/area/services/sleep";
const DEFAULTS: &str = "/usr/lib/rouge/idle-times.d";
const WAIT: &str = "/run/rouge/sleep/idle-after";
const WHY: &str = "/run/rouge/sleep/why";

/// Signals are gathered for this long from the first: a sign-in is several.
const GATHER: Duration = Duration::from_millis(250);
/// How long an ordered sleep may take to begin.
const BEGINS: Duration = Duration::from_secs(60);

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Microseconds of the monotonic clock, logind's own; it stands still in sleep.
fn monotonic() -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills one timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as u64 * 1_000_000 + t.tv_nsec as u64 / 1_000
}

async fn call<B>(bus: &Connection, path: &str, interface: &str, method: &str, body: &B) -> Result<Message>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let call = bus.call_method(Some(LOGIN), path, Some(interface), method, body);
    Ok(tokio::time::timeout(Duration::from_secs(20), call).await.map_err(|_| "logind does not answer")??)
}

struct Properties(HashMap<String, OwnedValue>);

impl Properties {
    async fn of(bus: &Connection, path: &str, interface: &str) -> Result<Properties> {
        Ok(Properties(call(bus, path, PROPERTIES, "GetAll", &interface).await?.body().deserialize()?))
    }

    fn take<T: TryFrom<OwnedValue>>(&mut self, name: &str) -> Result<T> {
        let value = self.0.remove(name).and_then(|v| T::try_from(v).ok());
        value.ok_or_else(|| format!("logind does not say {name}").into())
    }
}

async fn sessions(bus: &Connection) -> Result<Vec<Session>> {
    type Listed = (String, u32, String, String, OwnedObjectPath);
    let listed: Vec<Listed> = call(bus, PATH, MANAGER, "ListSessions", &()).await?.body().deserialize()?;
    let mut sessions = Vec::new();
    for (.., path) in listed {
        let mut all = Properties::of(bus, path.as_str(), SESSION).await?;
        sessions.push(Session { class: all.take("Class")?, kind: all.take("Type")?, state: all.take("State")?, remote: all.take("Remote")? });
    }
    Ok(sessions)
}

/// A new file renamed over the old one, only where it says something else: the
/// desktop starts its wait again at each change.
fn publish(path: &Path, line: &str) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if std::fs::read_to_string(path).is_ok_and(|now| now == line) {
        return Ok(());
    }
    let new = path.with_extension("new");
    std::fs::write(&new, line)?;
    std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o644))?;
    std::fs::rename(&new, path)
}

/// Says to systemd that we are ready.
fn ready() {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixDatagram};
    let Some(to) = std::env::var_os("NOTIFY_SOCKET") else {
        return;
    };
    let to = to.to_string_lossy().into_owned();
    let address = match to.strip_prefix('@') {
        Some(name) => SocketAddr::from_abstract_name(name),
        None => SocketAddr::from_pathname(&to),
    };
    let sent = address.and_then(|a| UnixDatagram::unbound()?.send_to_addr(b"READY=1", &a));
    if let Err(e) = sent {
        eprintln!("rouge-idle-guard: systemd is not told: {e}");
    }
}

/// What the guard remembers between two looks. Times are monotonic.
struct Guard {
    bus: Connection,
    shared: Arc<Shared>,
    /// Since when every look has found nothing against a sleep.
    quiet: Option<u64>,
    /// The last wake, for the record's word.
    wake: Option<u64>,
    line: String,
    times: Option<Times>,
    fault: Option<String>,
    /// No order before this: after one, and after a failure.
    not_before: u64,
    failures: u32,
    /// An order whose sleep has not begun.
    ordered: bool,
}

impl Guard {
    /// Reads everything and writes the desktop's file. The moment a sleep is
    /// due and its word, where one is.
    async fn look(&mut self) -> Result<Option<(u64, &'static str)>> {
        let (times, fault) = Times::read(Path::new(SETTINGS), Path::new(DEFAULTS));
        if fault != self.fault {
            if let Some(fault) = &fault {
                eprintln!("rouge-idle-guard: never, the saved times are not used: {fault}");
            }
            self.fault = fault;
        }
        if self.times != Some(times) {
            self.times = Some(times);
            self.shared.changed();
        }
        let mut manager = Properties::of(&self.bus, PATH, MANAGER).await?;
        let wait: u64 = manager.take("IdleActionUSec")?;
        let on_battery = rule::on_battery(Path::new("/sys/class/power_supply"));
        let line = times.wait(on_battery, wait);
        publish(Path::new(WAIT), &line)?;
        if line != self.line {
            self.line = line;
            self.quiet = None;
        }
        let hint: bool = manager.take("IdleHint")?;
        let since: u64 = manager.take("IdleSinceHintMonotonic")?;
        let blocked: String = manager.take("BlockInhibited")?;
        let why = rule::why(since, self.wake);
        // Never is never by itself; a wake that nobody follows is another thing.
        let never = self.line == "never\n" && why != "nobody";
        if !hint || wait == rule::NO_SLEEP || never || rule::blocked(&blocked) || rule::keeps_awake(&sessions(&self.bus).await?) {
            self.quiet = None;
            return Ok(None);
        }
        let quiet = *self.quiet.get_or_insert_with(monotonic);
        Ok(Some((rule::due(since, quiet, wait), why)))
    }

    fn failed(&mut self, what: &str) {
        // Twice as long each time, to five minutes.
        let seconds = (5u64 << self.failures.min(6)).min(300);
        if self.failures == 0 {
            eprintln!("rouge-idle-guard: no sleep: {what}");
        }
        self.failures += 1;
        self.not_before = monotonic() + seconds * 1_000_000;
    }

    async fn order(&mut self, why: &str) {
        if let Err(e) = publish(Path::new(WHY), why) {
            eprintln!("rouge-idle-guard: the record is not told why: {e}");
        }
        match call(&self.bus, PATH, MANAGER, "Suspend", &false).await {
            Ok(_) => {
                self.ordered = true;
                self.not_before = monotonic() + BEGINS.as_micros() as u64;
            }
            Err(e) => {
                let _ = std::fs::remove_file(WHY);
                self.failed(&e.to_string());
            }
        }
    }

    /// Reads everything, orders the sleep where it is due, and says when to
    /// look again without a signal.
    async fn turn(&mut self) -> Option<u64> {
        if self.ordered && monotonic() >= self.not_before {
            self.ordered = false;
            let _ = std::fs::remove_file(WHY);
            self.failed("the sleep did not begin");
        }
        match self.look().await {
            Err(e) => {
                // What cannot be read is against a sleep.
                self.quiet = None;
                if monotonic() >= self.not_before {
                    self.failed(&e.to_string());
                }
                Some(self.not_before)
            }
            Ok(None) => {
                if !self.ordered {
                    self.failures = 0;
                    self.not_before = 0;
                }
                self.ordered.then_some(self.not_before)
            }
            Ok(Some((at, why))) => {
                let at = at.max(self.not_before);
                if at > monotonic() {
                    return Some(at);
                }
                self.order(why).await;
                Some(self.not_before)
            }
        }
    }

    fn hear(&mut self, signal: &Message) {
        let header = signal.header();
        match header.member().map(|m| m.as_str()) {
            Some("PrepareForSleep") => match signal.body().deserialize::<bool>() {
                Ok(true) => self.ordered = false,
                Ok(false) => {
                    self.wake = Some(monotonic());
                    self.quiet = None;
                    self.ordered = false;
                    self.failures = 0;
                    self.not_before = 0;
                    let _ = std::fs::remove_file(WHY);
                }
                Err(_) => {}
            },
            // A new logind: the wait starts again.
            Some("NameOwnerChanged") => {
                if signal.body().deserialize::<(String, String, String)>().is_ok_and(|(.., new)| !new.is_empty()) {
                    self.quiet = None;
                }
            }
            _ => {}
        }
    }
}

type Signals = std::pin::Pin<Box<dyn Stream<Item = zbus::Result<Message>> + Send>>;

/// What is heard, on a connection of its own that is only listened on.
async fn listen(bus: &Connection) -> Result<Signals> {
    let manager = |member| -> Result<MatchRule<'static>> {
        Ok(MatchRule::builder().msg_type(Type::Signal).sender(LOGIN)?.path(PATH)?.interface(MANAGER)?.member(member)?.build())
    };
    let properties = |interface: &'static str, under: &'static str| -> Result<MatchRule<'static>> {
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(LOGIN)?.path_namespace(under)?;
        Ok(rule.interface(PROPERTIES)?.member("PropertiesChanged")?.arg(0, interface)?.build())
    };
    let owner = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.DBus")?
        .interface("org.freedesktop.DBus")?
        .member("NameOwnerChanged")?
        .arg(0, LOGIN)?
        .build();
    let rules = [
        manager("SessionNew")?,
        manager("SessionRemoved")?,
        manager("PrepareForSleep")?,
        properties(MANAGER, PATH)?,
        properties(SESSION, "/org/freedesktop/login1/session")?,
        owner,
    ];
    let mut signals: Option<Signals> = None;
    for rule in rules {
        let one: Signals = Box::pin(MessageStream::for_match_rule(rule, bus, Some(16)).await?);
        signals = Some(match signals {
            Some(others) => Box::pin(others.or(one)),
            None => one,
        });
    }
    Ok(signals.ok_or("no rules")?)
}

async fn run(listener: UnixListener) -> Result<()> {
    // First: a reload that comes before this handler would end the process.
    let mut hup = signal(SignalKind::hangup())?;
    let mut term = signal(SignalKind::terminate())?;

    let set = Arc::new(tokio::sync::Notify::new());
    let shared = Arc::new(Shared::new(Path::new(SETTINGS), Path::new(DEFAULTS), set.clone()));
    varlink::serve(listener, shared.clone())?;

    let bus = Connection::system().await?;
    let listening = Connection::system().await?;
    // Before the first look: nothing happens unheard.
    let mut signals = listen(&listening).await?;

    // Of a guard before this one.
    let _ = std::fs::remove_file(WHY);
    let mut guard = Guard {
        bus: bus.clone(),
        shared,
        quiet: None,
        wake: None,
        line: String::new(),
        times: None,
        fault: None,
        not_before: 0,
        failures: 0,
        ordered: false,
    };
    let mut told = false;
    loop {
        let next = guard.turn().await;
        if !told {
            ready();
            told = true;
        }
        let wait = next.map(|at| Duration::from_micros(at.saturating_sub(monotonic())).max(GATHER));
        tokio::select! {
            _ = term.recv() => return Ok(()),
            // Ends, to be started again on a bus that is there.
            () = bus.closed() => return Err("the bus is gone".into()),
            () = listening.closed() => return Err("the bus is gone".into()),
            _ = hup.recv() => {}
            () = set.notified() => {}
            () = tokio::time::sleep(wait.unwrap_or_default()), if wait.is_some() => {}
            first = signals.next() => {
                guard.hear(&first.ok_or("the bus says nothing more")??);
                let end = Instant::now() + GATHER;
                while let Ok(Some(more)) = tokio::time::timeout_at(end, signals.next()).await {
                    guard.hear(&more?);
                }
            }
        }
    }
}

fn main() -> ExitCode {
    // First, while there is one thread: it changes the environment.
    let listener = match rouge_peer::listen_activated() {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("rouge-idle-guard: {e}");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("rouge-idle-guard: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(listener)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rouge-idle-guard: {e}");
            ExitCode::FAILURE
        }
    }
}
