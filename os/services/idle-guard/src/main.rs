// SPDX-License-Identifier: MIT
//! `rouge-idle-guard`: the two things logind's own idle sleep needs from us
//! (spec 22 section 12, D166, D430). logind sleeps the computer when every
//! session says it is idle; the desktop's compositor says it for a graphical
//! session, after the wait this program writes for it.
//!
//! 1. An `idle` inhibitor, unless there is a graphical session and no other
//!    kind: a text console or a remote sign-in keeps the computer awake, and
//!    with no session at all logind would count idle from its own start.
//! 2. `/run/rouge/sleep/idle-after`: the compositor's wait, from the times and
//!    whether the computer is on battery. Written again at SIGHUP (a charger
//!    came or went, or the setting changed).
//!
//! Where it cannot tell, it keeps the computer awake.
//!
//! It also answers who reads and sets the two times (com.rougeos.Sleep,
//! varlink.rs), on threads of their own that do nothing for 1 and 2.

mod rule;
mod varlink;

use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use tokio::signal::unix::{SignalKind, signal};
use zbus::export::ordered_stream::OrderedStreamExt;
use zbus::message::{Message, Type};
use zbus::zvariant::{OwnedFd, OwnedObjectPath, OwnedValue};
use zbus::{Connection, MatchRule, MessageStream};

use rule::{Session, Times};
use varlink::Shared;

const LOGIN: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The setting, the image's own times, and the file for the compositor.
const SETTING: &str = "/var/lib/rouge/area/services/sleep/times";
const DEFAULTS: &str = "/usr/lib/rouge/idle-times.d";
const WAIT: &str = "/run/rouge/sleep/idle-after";

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

async fn call<B>(bus: &Connection, path: &str, interface: &str, method: &str, body: &B) -> zbus::Result<Message>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let call = bus.call_method(Some(LOGIN), path, Some(interface), method, body);
    tokio::time::timeout(Duration::from_secs(20), call)
        .await
        .map_err(|_| zbus::Error::Failure("logind does not answer".into()))?
}

/// Every session. One that cannot be read counts as one that keeps the
/// computer awake; where it has just gone, its removal brings us here again.
async fn sessions(bus: &Connection) -> Result<Vec<Session>> {
    type Listed = (String, u32, String, String, OwnedObjectPath);
    let listed: Vec<Listed> = call(bus, PATH, MANAGER, "ListSessions", &()).await?.body().deserialize()?;
    let mut sessions = Vec::new();
    for (.., path) in listed {
        let all = call(bus, path.as_str(), PROPERTIES, "GetAll", &"org.freedesktop.login1.Session").await;
        let session = all.ok().and_then(|reply| {
            let mut all: std::collections::HashMap<String, OwnedValue> = reply.body().deserialize().ok()?;
            let mut text = |name: &str| String::try_from(all.remove(name)?).ok();
            let (class, kind, state) = (text("Class")?, text("Type")?, text("State")?);
            let remote = bool::try_from(all.remove("Remote")?).ok()?;
            Some(Session { class, kind, state, remote })
        });
        sessions.push(session.unwrap_or_else(Session::unknown));
    }
    Ok(sessions)
}

/// logind's own wait after the last session said idle, in seconds.
async fn action_wait(bus: &Connection) -> Result<u64> {
    let reply = call(bus, PATH, PROPERTIES, "Get", &(MANAGER, "IdleActionUSec")).await?;
    let value: OwnedValue = reply.body().deserialize()?;
    Ok(u64::try_from(value)? / 1_000_000)
}

/// A new file renamed over the old one, only where it says something else: the
/// compositor starts its wait again at each change.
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

async fn run(listener: UnixListener) -> Result<()> {
    // First: a reload that comes before this handler would end the process.
    let mut hup = signal(SignalKind::hangup())?;
    let mut term = signal(SignalKind::terminate())?;

    // A setting taken by a caller is a reload, and a reload is told to whoever
    // watches.
    let (taken, mut set) = tokio::sync::mpsc::unbounded_channel();
    let shared = Arc::new(Shared::new(Path::new(SETTING), Path::new(DEFAULTS), taken));
    varlink::serve(listener, shared.clone())?;

    let bus = Connection::system().await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)?
        .path_namespace(PATH)?
        .build();
    // Before the first look: no session comes or goes unheard.
    let mut changes = MessageStream::for_match_rule(rule, &bus, Some(64)).await?;

    let mut held: Option<OwnedFd> = None;
    let mut told = false;
    loop {
        let awake = rule::keeps_awake(&sessions(&bus).await?);
        if !awake {
            held = None;
        } else if held.is_none() {
            let why = ("idle", "Rouge", "a text console or remote sign-in, or nobody signed in", "block");
            held = Some(call(&bus, PATH, MANAGER, "Inhibit", &why).await?.body().deserialize()?);
        }
        let times = Times::read(Path::new(SETTING), Path::new(DEFAULTS));
        let on_battery = rule::on_battery(Path::new("/sys/class/power_supply"));
        let line = times.wait(on_battery, action_wait(&bus).await?);
        publish(Path::new(WAIT), &line)?;
        shared.changed();
        if !told {
            ready();
            told = true;
        }
        tokio::select! {
            _ = term.recv() => return Ok(()),
            // Ends, to be started again on a bus that is there.
            () = bus.closed() => return Err("the bus is gone".into()),
            _ = hup.recv() => {}
            _ = set.recv() => {}
            change = changes.next() => {
                if change.is_none() {
                    return Err("the bus says nothing more".into());
                }
                // A sign-in is several signals: one look for all of them.
                while tokio::time::timeout(Duration::from_millis(100), changes.next()).await.is_ok_and(|c| c.is_some()) {}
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
