//! The window a dialog goes over where the app named none, `rouge_parent_v1`
//! (desktop/compositor/protocols/): a connection for each request, whose end withdraws the handle.
use std::collections::HashMap;
use std::fmt;
use std::io;
use std::os::fd::OwnedFd;
use std::time::Duration;

use rouge_bus::BUS;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use tokio::sync::Semaphore;
use zbus::Connection;
use zbus::zvariant::{OwnedValue, Value};

use crate::awake::compositor::{Wire, Word, text};

const MANAGER: &str = "rouge_parent_manager_v1";
/// Of the manager. `ask_caller` came with its version 2.
const ASK_CALLER: u16 = 2;
/// Of the answer.
const PARENT: u16 = 0;
/// How long a request waits for the compositor, its turn to ask included: counted from the request, by
/// the dialogs' task. Past it, the dialog is shown with no parent.
pub const ASK_WITHIN: Duration = Duration::from_millis(250);
/// How many are asked at the same time, each on a connection of its own.
pub const LOOKUPS: usize = 8;

/// A window's handle, good until this is dropped.
pub struct Parent {
    pub handle: String,
    _connection: Wire,
}

/// The handle is for Files alone, and in no log.
impl fmt::Debug for Parent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Parent")
    }
}

/// None: there is no such window, or the compositor does not say. It has no time limit of its own:
/// the caller stops it. `caller`: the bus name of the connection that asked the front end. The bus
/// says which process that is, and the compositor which windows are that process's, if it runs in no
/// sandbox: a program outside one has no id of its own to go by (T3005).
pub async fn ask(bus: &Connection, turns: &Semaphore, app: &str, caller: Option<&str>) -> Option<Parent> {
    let _turn = turns.acquire().await.ok()?;
    let caller = match caller {
        Some(caller) => Caller::ask(bus, caller).await,
        None => None,
    };
    let process = caller.as_ref().and_then(Caller::number).unwrap_or(0);
    if app.is_empty() && process == 0 {
        return None;
    }
    let parent = try_ask(bus, app, process).await.ok()?;
    stands(parent, process, caller.as_ref())
}

/// The compositor was told `process` and has answered. A number is the caller's only while the caller
/// runs, and may be another's after: an answer counts if the caller still runs now, and so ran all the
/// while the compositor judged it.
fn stands<T>(answer: Option<T>, process: u32, caller: Option<&Caller>) -> Option<T> {
    answer.filter(|_| process == 0 || caller.and_then(Caller::number) == Some(process))
}

/// Who asked, as the bus has it: the number of the process, and the process itself.
struct Caller {
    number: u32,
    process: OwnedFd,
}

impl Caller {
    async fn ask(bus: &Connection, name: &str) -> Option<Self> {
        let said = bus.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetConnectionCredentials", &name).await.ok()?;
        Self::read(&said.body().deserialize().ok()?)
    }

    /// None: the bus gives no descriptor of the process, so its number alone says nothing.
    fn read(credentials: &HashMap<String, OwnedValue>) -> Option<Self> {
        let Value::U32(number) = &**credentials.get("ProcessID")? else { return None };
        let Value::Fd(process) = &**credentials.get("ProcessFD")? else { return None };
        Some(Self { number: *number, process: rustix::io::fcntl_dupfd_cloexec(process, 0).ok()? })
    }

    /// Its number, while the process still runs. (Such a descriptor can be read once it has ended.)
    fn number(&self) -> Option<u32> {
        let mut ended = [PollFd::new(&self.process, PollFlags::IN)];
        matches!(poll(&mut ended, Some(&Timespec::default())), Ok(0)).then_some(self.number)
    }
}

async fn try_ask(bus: &Connection, app: &str, process: u32) -> io::Result<Option<Parent>> {
    let (mut wire, manager) = Wire::connect(bus, MANAGER, 2).await?;
    let object = wire.ids.take();
    wire.watched = Some(object);
    wire.write(manager, ASK_CALLER, &[Word::Number(object), Word::Text(app), Word::Number(process)]);
    wire.settle().await?;
    let Some((event, words)) = wire.heard.take() else { return Ok(None) };
    let mut words = words.as_slice();
    let handle = text(&mut words).filter(|_| event == PARENT).and_then(|handle| String::from_utf8(handle.to_vec()).ok()).filter(|handle| !handle.is_empty());
    Ok(handle.map(|handle| Parent { handle, _connection: wire }))
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use rustix::process::{Pid, PidfdFlags, pidfd_open};

    use super::*;

    #[test]
    fn a_process_that_has_ended_has_no_number_and_no_answer_for_it_stands() {
        let mut child = Command::new("sleep").arg("60").spawn().expect("a process");
        let process = pidfd_open(Pid::from_child(&child), PidfdFlags::empty()).expect("its descriptor");
        let number = child.id();
        let caller = Caller { number, process };
        assert_eq!(caller.number(), Some(number));
        assert_eq!(stands(Some("handle"), number, Some(&caller)), Some("handle"));
        child.kill().expect("killed");
        child.wait().expect("waited for");
        assert_eq!(caller.number(), None);
        assert_eq!(stands(Some("handle"), number, Some(&caller)), None, "the compositor judged the number alone");
        assert_eq!(stands(Some("handle"), 0, Some(&caller)), Some("handle"), "it was told no number");
    }

    #[test]
    fn a_number_with_no_descriptor_of_the_process_is_not_known() {
        let mine = std::process::id();
        let number = || OwnedValue::try_from(Value::from(mine)).expect("a value");
        let mut credentials = HashMap::from([("ProcessID".to_string(), number())]);
        assert!(Caller::read(&credentials).is_none());
        let process = pidfd_open(rustix::process::getpid(), PidfdFlags::empty()).expect("its descriptor");
        let descriptor = OwnedValue::try_from(Value::from(zbus::zvariant::Fd::from(process))).expect("a value");
        credentials.insert("ProcessFD".to_string(), descriptor);
        assert_eq!(Caller::read(&credentials).and_then(|caller| caller.number()), Some(mine));
    }
}
