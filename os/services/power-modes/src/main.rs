// SPDX-License-Identifier: MIT
//! `rouge-power-modes`: the power modes of the battery menu, for the whole
//! machine, under the bus name and interface that programs know them by
//! (os/docs/power-modes.md). Runs as root; what it can write is in its unit.

mod modes;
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
use tokio::sync::Semaphore;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::Value;
use zbus::{Connection, fdo, interface};

use modes::Mode;
use sys::Machine;

const NAME: &str = "org.freedesktop.UPower.PowerProfiles";
const PATH: &str = "/org/freedesktop/UPower/PowerProfiles";
const ACTION: &str = "org.freedesktop.UPower.PowerProfiles.switch-profile";
/// The level of the interface that programs may compare, not our version.
const VERSION: &str = "0.30";
/// Questions to polkit that may be waiting at once. A call that wants no
/// reply is not counted by the bus, and each one waiting takes memory.
const AT_ONCE: usize = 8;
static QUESTIONS: Semaphore = Semaphore::const_new(AT_ONCE);

struct State {
    machine: Machine,
    mode: Mode,
    /// The file the mode is kept in until the computer restarts.
    kept: PathBuf,
}

impl State {
    fn start(root: &Path, kept: PathBuf) -> Option<State> {
        let mut machine = Machine::find(root);
        let offered = machine.offered();
        if offered.is_empty() {
            return None;
        }
        let mode = sys::read(&kept)
            .ok()
            .and_then(|s| Mode::from_name(&s))
            .filter(|m| offered.contains(m))
            .unwrap_or(Mode::Balanced);
        machine.find_lean();
        Some(State { machine, mode, kept })
    }

    fn apply(&mut self) -> std::io::Result<()> {
        let battery = self.machine.on_battery();
        self.machine.apply(self.mode, battery)
    }

    fn keep(&self) {
        if let Err(e) = std::fs::write(&self.kept, self.mode.name()) {
            eprintln!("rouge-power-modes: the mode is not kept: {e}");
        }
    }

    /// Takes a new mode. If a file refuses it, the old mode is put back.
    fn set(&mut self, mode: Mode) -> std::io::Result<()> {
        let old = std::mem::replace(&mut self.mode, mode);
        if let Err(e) = self.apply() {
            self.mode = old;
            let _ = self.apply();
            return Err(e);
        }
        self.keep();
        Ok(())
    }

    /// The platform profile was changed by the firmware or a key: the mode
    /// and the processors follow it. True if the mode changed.
    fn follow(&mut self) -> bool {
        let Some(mode) = self.machine.changed_outside() else {
            return false;
        };
        if mode == self.mode || !self.machine.offered().contains(&mode) {
            return false;
        }
        self.mode = mode;
        let battery = self.machine.on_battery();
        if let Err(e) = self.machine.apply_cpu(mode, battery) {
            eprintln!("rouge-power-modes: {e}");
        }
        self.keep();
        true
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

/// The answer to `question`, or no, unasked, when all the slots are taken.
async fn bounded(slots: &Semaphore, question: impl Future<Output = bool>) -> bool {
    let Ok(_slot) = slots.try_acquire() else {
        return false;
    };
    question.await
}

/// Asks polkit about the sender of a call. Cannot tell means no.
async fn may_switch(connection: &Connection, header: Option<Header<'_>>) -> bool {
    let Some(sender) = header.as_ref().and_then(|h| h.sender()) else {
        return false;
    };
    let subject = (
        "system-bus-name",
        HashMap::from([("name", Value::from(sender.as_str()))]),
    );
    let details: HashMap<&str, &str> = HashMap::new();
    let body = (subject, ACTION, details, 0u32, "");
    let call = connection.call_method(
        Some("org.freedesktop.PolicyKit1"),
        "/org/freedesktop/PolicyKit1/Authority",
        Some("org.freedesktop.PolicyKit1.Authority"),
        "CheckAuthorization",
        &body,
    );
    let Ok(Ok(reply)) = tokio::time::timeout(Duration::from_secs(20), call).await else {
        return false;
    };
    reply
        .body()
        .deserialize::<(bool, bool, HashMap<String, String>)>()
        .is_ok_and(|(authorized, _, _)| authorized)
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
        if !bounded(&QUESTIONS, may_switch(connection, header)).await {
            return Err(fdo::Error::AccessDenied("Not Authorized".into()));
        }
        let mut state = self.state();
        let mode = Mode::from_name(&name)
            .filter(|m| state.machine.offered().contains(m))
            .ok_or_else(|| fdo::Error::Failed(format!("Invalid profile name '{name}'")))?;
        state.set(mode).map_err(|e| {
            eprintln!("rouge-power-modes: {e}");
            fdo::Error::Failed("The mode could not be set".into())
        })
    }

    #[zbus(property)]
    fn profiles(&self) -> Vec<HashMap<&'static str, Value<'static>>> {
        let state = self.state();
        let machine = &state.machine;
        let cpu = machine.has_cpu().then(|| machine.driver.name());
        let platform = machine.platform.as_ref().map(|_| "platform_profile");
        let driver = match (cpu, platform) {
            (Some(_), Some(_)) => "multiple",
            (one, other) => one.or(other).unwrap_or_default(),
        };
        machine
            .offered()
            .into_iter()
            .map(|mode| {
                let mut entry = HashMap::from([
                    ("Profile", Value::from(mode.name())),
                    ("Driver", Value::from(driver)),
                ]);
                if let Some(c) = cpu {
                    entry.insert("CpuDriver", Value::from(c));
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
    let Some(mut state) = State::start(Path::new("/sys"), kept) else {
        eprintln!("rouge-power-modes: nothing to drive");
        return Ok(ExitCode::FAILURE);
    };
    if let Err(e) = state.apply() {
        eprintln!("rouge-power-modes: {e}");
    }

    let mut watched = vec![state.machine.lap_file()];
    watched.extend(state.machine.platform.as_ref().map(|p| p.profile.clone()));
    let mut changes = watch::files(watched);

    let service = PowerProfiles(Arc::new(Mutex::new(state)));
    let connection = zbus::connection::Builder::system()?
        .serve_at(PATH, service.clone())?
        .name(NAME)?
        .build()
        .await?;
    let emitter = SignalEmitter::new(&connection, PATH)?;
    let mut degraded = service.state().machine.degraded();

    loop {
        let changed_mode = tokio::select! {
            _ = term.recv() => return Ok(ExitCode::SUCCESS),
            _ = hup.recv() => {
                // The charger came or went: the same mode, written again.
                // First what the firmware may have done at that moment.
                let mut state = service.state();
                let changed = state.follow();
                if let Err(e) = state.apply() {
                    eprintln!("rouge-power-modes: {e}");
                }
                changed
            }
            Some(()) = changes.recv() => service.state().follow(),
        };
        if changed_mode {
            service.active_profile_changed(&emitter).await?;
        }
        let now = service.state().machine.degraded();
        if now != degraded {
            degraded = now;
            service.performance_degraded_changed(&emitter).await?;
        }
    }
}

fn main() -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("rouge-power-modes: {e}");
            return ExitCode::from(2);
        }
    };
    runtime.block_on(async {
        match run().await {
            // 1 is "nothing to drive", which the unit does not try again.
            Ok(code) => code,
            Err(e) => {
                eprintln!("rouge-power-modes: {e}");
                ExitCode::from(2)
            }
        }
    })
}
