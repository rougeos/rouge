// SPDX-License-Identifier: GPL-3.0-only
//! `rouge-power-modes`: the power modes of the battery menu, for the whole
//! machine, under the bus name and interface that programs know them by
//! (os/docs/power-modes.md). Runs as root; what it can write is in its unit.

/// `eprintln!` that drops a line it cannot write: whoever reads our log can be gone before us, and
/// `eprintln!` panics then, which ends the program where it stands (task T1988).
macro_rules! log {
    ($($line:tt)*) => {{
        use ::std::io::Write as _;
        let _ = ::std::writeln!(::std::io::stderr(), $($line)*);
    }};
}

mod modes;
mod questions;
mod sys;
#[cfg(test)]
mod tests;
mod watch;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::signal::unix::{SignalKind, signal};
use zbus::export::ordered_stream::OrderedStreamExt;
use zbus::message::{Header, Message, Type};
use zbus::object_server::SignalEmitter;
use zbus::zvariant::Value;
use zbus::{Connection, MatchRule, MessageStream, fdo, interface};

use modes::Mode;
use questions::Questions;
use sys::Machine;
use watch::Watched;

const NAME: &str = "org.freedesktop.UPower.PowerProfiles";
const PATH: &str = "/org/freedesktop/UPower/PowerProfiles";
const ACTION: &str = "org.freedesktop.UPower.PowerProfiles.switch-profile";
/// The level of the interface that programs may compare, not our version.
const VERSION: &str = "0.30";
const LOGIN: &str = "org.freedesktop.login1";
static QUESTIONS: Questions = Questions::new();

/// What can make the files need writing, a person's choice aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    /// udev: a charger came or went, or a processor came online.
    Reload,
    /// The kernel: a watched file changed.
    Notice,
    /// login1: the computer is about to sleep.
    Sleep,
    /// login1: it is awake again.
    Wake,
}

struct State {
    machine: Machine,
    mode: Mode,
    /// The file the mode is kept in until the computer restarts.
    kept: PathBuf,
    /// Between `Sleep` and `Wake`: what the firmware does is not followed.
    asleep: bool,
    /// The last writing failed: the next event writes everything again.
    unsettled: bool,
}

impl State {
    fn start(root: &Path, kept: PathBuf) -> Option<State> {
        let mut machine = Machine::find(root);
        let offered = machine.offered();
        if offered.is_empty() {
            return None;
        }
        let chosen = sys::read(&kept)
            .ok()
            .and_then(|s| Mode::from_name(&s))
            .filter(|m| offered.contains(m));
        machine.find_lean();
        if let Some(mode) = chosen {
            machine.adopt(mode);
        }
        let mode = chosen.unwrap_or(Mode::Balanced);
        let mut state = State { machine, mode, kept, asleep: false, unsettled: false };
        state.write(true);
        Some(state)
    }

    /// Writes the mode; where not `all`, only what reads differently.
    fn write(&mut self, all: bool) {
        let battery = self.machine.on_battery();
        let written = self.machine.apply(self.mode, battery, all);
        if let Err(e) = &written {
            log!("rouge-power-modes: {e}");
        }
        self.unsettled = written.is_err();
    }

    /// A new file renamed over the old one, so that it is never half there.
    fn keep(&self) {
        let new = self.kept.with_extension("new");
        if let Err(e) = std::fs::write(&new, self.mode.name())
            .and_then(|()| std::fs::rename(&new, &self.kept))
        {
            log!("rouge-power-modes: the mode is not kept: {e}");
        }
    }

    /// Takes a new mode. If a file refuses it, the old mode is put back.
    fn set(&mut self, mode: Mode) -> std::io::Result<()> {
        let old = std::mem::replace(&mut self.mode, mode);
        let battery = self.machine.on_battery();
        if let Err(e) = self.machine.apply(mode, battery, true) {
            self.mode = old;
            self.write(true);
            return Err(e);
        }
        self.unsettled = false;
        self.keep();
        Ok(())
    }

    /// The platform profile was changed by the firmware or a key: the mode
    /// follows it. True if the mode changed.
    fn follow(&mut self) -> bool {
        match self.machine.changed_outside() {
            Some(mode) if mode != self.mode => {
                self.mode = mode;
                self.keep();
                true
            }
            _ => false,
        }
    }

    /// True if the mode changed.
    fn on(&mut self, event: Event) -> bool {
        if event == Event::Sleep {
            self.asleep = true;
            return false;
        }
        // After a sleep the chosen mode wins over what the firmware did in it.
        let woke = event == Event::Wake;
        self.asleep &= !woke;
        let changed = !woke && !self.asleep && self.follow();
        let all = woke || changed || self.unsettled;
        if all || event == Event::Reload {
            self.write(all);
        }
        changed
    }
}

#[derive(Clone)]
struct PowerProfiles(Arc<Mutex<State>>);

impl PowerProfiles {
    fn state(&self) -> MutexGuard<'_, State> {
        // A panic ends the process (panic = "abort").
        self.0.lock().expect("the state")
    }
}

/// A call of the bus's or of one of its services, with an end to the wait.
async fn ask<B>(connection: &Connection, to: (&str, &str, &str), method: &str, body: &B) -> Option<Message>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let (destination, path, interface) = to;
    let call = connection.call_method(Some(destination), path, Some(interface), method, body);
    tokio::time::timeout(Duration::from_secs(20), call).await.ok()?.ok()
}

const BUS: (&str, &str, &str) = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus");
const POLKIT: (&str, &str, &str) = (
    "org.freedesktop.PolicyKit1",
    "/org/freedesktop/PolicyKit1/Authority",
    "org.freedesktop.PolicyKit1.Authority",
);

/// Asks polkit about the sender of a call. Cannot tell means no.
async fn may_switch(connection: &Connection, header: Option<Header<'_>>) -> bool {
    let Some(sender) = header.as_ref().and_then(|h| h.sender()) else {
        return false;
    };
    let account = async {
        let reply = ask(connection, BUS, "GetConnectionUnixUser", &sender.as_str()).await?;
        reply.body().deserialize::<u32>().ok()
    };
    let question = async {
        let subject = (
            "system-bus-name",
            HashMap::from([("name", Value::from(sender.as_str()))]),
        );
        let details: HashMap<&str, &str> = HashMap::new();
        let body = (subject, ACTION, details, 0u32, "");
        let Some(reply) = ask(connection, POLKIT, "CheckAuthorization", &body).await else {
            return false;
        };
        reply
            .body()
            .deserialize::<(bool, bool, HashMap<String, String>)>()
            .is_ok_and(|(authorized, _, _)| authorized)
    };
    QUESTIONS.ask(account, question).await
}

/// What login1's signal says. None where somebody else sent it: the bus
/// delivers a signal addressed to us from anybody.
async fn sleep_event(connection: &Connection, signal: Message) -> Option<Event> {
    let owner = ask(connection, BUS, "GetNameOwner", &LOGIN).await?;
    let owner: String = owner.body().deserialize().ok()?;
    if signal.header().sender().map(|s| s.as_str()) != Some(&owner) {
        return None;
    }
    let before: bool = signal.body().deserialize().ok()?;
    Some(if before { Event::Sleep } else { Event::Wake })
}

#[interface(name = "org.freedesktop.UPower.PowerProfiles")]
impl PowerProfiles {
    #[zbus(property)]
    fn active_profile(&self) -> String {
        self.state().mode.name().into()
    }

    #[zbus(property)]
    async fn set_active_profile(
        &self,
        name: String,
        #[zbus(header)] header: Option<Header<'_>>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<()> {
        if !may_switch(connection, header).await {
            return Err(fdo::Error::AccessDenied("Not Authorized".into()));
        }
        let mut state = self.state();
        let mode = Mode::from_name(&name)
            .filter(|m| state.machine.offered().contains(m))
            .ok_or_else(|| fdo::Error::Failed("Invalid profile name".into()))?;
        state.set(mode).map_err(|e| {
            log!("rouge-power-modes: {e}");
            fdo::Error::Failed("The mode could not be set".into())
        })
    }

    #[zbus(property)]
    fn profiles(&self) -> Vec<HashMap<&'static str, Value<'static>>> {
        let state = self.state();
        let machine = &state.machine;
        let cpu = machine.has_cpu().then(|| machine.driver_name());
        let platform = machine.platform.as_ref().map(|_| "platform_profile");
        let driver = match (&cpu, platform) {
            (Some(_), Some(_)) => "multiple",
            (one, other) => one.as_deref().or(other).unwrap_or_default(),
        };
        machine
            .offered()
            .into_iter()
            .map(|mode| {
                let mut entry = HashMap::from([
                    ("Profile", Value::from(mode.name())),
                    ("Driver", Value::from(driver.to_string())),
                ]);
                if let Some(c) = &cpu {
                    entry.insert("CpuDriver", Value::from(c.clone()));
                }
                if let Some(p) = platform {
                    entry.insert("PlatformDriver", Value::from(p));
                }
                entry
            })
            .collect()
    }

    #[zbus(property)]
    fn performance_degraded(&self) -> String {
        self.state().machine.degraded().into()
    }

    // The rest of the interface, answered with what we have: nothing is
    // inhibited, held or done beside the modes.
    #[zbus(property)]
    fn performance_inhibited(&self) -> String {
        String::new()
    }

    #[zbus(property)]
    fn active_profile_holds(&self) -> Vec<HashMap<String, Value<'static>>> {
        Vec::new()
    }

    #[zbus(property)]
    fn actions(&self) -> Vec<String> {
        Vec::new()
    }

    #[zbus(property)]
    fn actions_info(&self) -> Vec<HashMap<String, Value<'static>>> {
        Vec::new()
    }

    #[zbus(property)]
    fn version(&self) -> String {
        VERSION.into()
    }

    /// The modes follow the battery, and that is not to be switched off.
    #[zbus(property)]
    fn battery_aware(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn set_battery_aware(&self, _aware: bool) -> fdo::Result<()> {
        Err(fdo::Error::AccessDenied("Not Authorized".into()))
    }
}

async fn run() -> Result<ExitCode, Box<dyn std::error::Error>> {
    // First: a reload that comes before this handler would end the process.
    let mut hup = signal(SignalKind::hangup())?;
    // The unit's own PID namespace makes this process number 1, which the
    // kernel does not end by a signal it has no handler for.
    let mut term = signal(SignalKind::terminate())?;

    let runtime = std::env::var_os("RUNTIME_DIRECTORY").ok_or("no RUNTIME_DIRECTORY")?;
    let kept = PathBuf::from(runtime).join("mode");
    let Some(state) = State::start(Path::new("/sys"), kept) else {
        log!("rouge-power-modes: nothing to drive");
        return Ok(ExitCode::FAILURE);
    };
    let mut lap = Watched::new(state.machine.lap_file());
    let profile = state.machine.platform.as_ref().map(|p| p.profile.clone());
    let mut profile = Watched::new(profile.unwrap_or_default());

    let service = PowerProfiles(Arc::new(Mutex::new(state)));
    let connection = zbus::connection::Builder::system()?
        .serve_at(PATH, service.clone())?
        .build()
        .await?;
    let emitter = SignalEmitter::new(&connection, PATH)?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)?
        .path("/org/freedesktop/login1")?
        .interface("org.freedesktop.login1.Manager")?
        .member("PrepareForSleep")?
        .build();
    // On a connection of its own, on which nothing is asked: the library reads
    // no more of one whose queue is full, answers and calls included.
    let listening = Connection::system().await?;
    // Before the name is taken: whoever sees it can count on this.
    let mut sleep = MessageStream::for_match_rule(rule, &listening, Some(8)).await?;
    connection.request_name(NAME).await?;

    let mut degraded = service.state().machine.degraded();
    let mut event = Event::Notice;
    loop {
        // Armed first, then looked at: no change falls between.
        lap.arm();
        profile.arm();
        if service.state().on(event) {
            service.active_profile_changed(&emitter).await?;
        }
        let now = service.state().machine.degraded();
        if now != degraded {
            degraded = now;
            service.performance_degraded_changed(&emitter).await?;
        }
        event = loop {
            // In order: that the computer sleeps is heard before what its
            // firmware did.
            tokio::select! {
                biased;
                _ = term.recv() => return Ok(ExitCode::SUCCESS),
                // Ends, to be started again on a bus that is there.
                () = connection.closed() => return Err("the bus is gone".into()),
                () = listening.closed() => return Err("the bus is gone".into()),
                Some(signal) = sleep.next() => {
                    if let Ok(signal) = signal
                        && let Some(event) = sleep_event(&connection, signal).await
                    {
                        break event;
                    }
                }
                _ = hup.recv() => break Event::Reload,
                () = lap.changed() => break Event::Notice,
                () = profile.changed() => break Event::Notice,
            }
        };
    }
}

fn main() -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            log!("rouge-power-modes: {e}");
            return ExitCode::from(2);
        }
    };
    runtime.block_on(async {
        match run().await {
            // 1 is "nothing to drive", which the unit does not try again.
            Ok(code) => code,
            Err(e) => {
                log!("rouge-power-modes: {e}");
                ExitCode::from(2)
            }
        }
    })
}
