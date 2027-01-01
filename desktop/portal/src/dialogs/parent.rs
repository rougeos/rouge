//! The window a dialog goes over where the app named none, `rouge_parent_v1`
//! (desktop/compositor/protocols/): a connection for each request, whose end withdraws the handle.
use std::fmt;
use std::io;
use std::time::Duration;

use rouge_bus::BUS;
use tokio::sync::Semaphore;
use zbus::Connection;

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
    let process = match caller {
        Some(caller) => process_of(bus, caller).await.unwrap_or(0),
        None => 0,
    };
    if app.is_empty() && process == 0 {
        return None;
    }
    try_ask(bus, app, process).await.ok()?
}

async fn process_of(bus: &Connection, name: &str) -> Option<u32> {
    let said = bus.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetConnectionUnixProcessID", &name).await.ok()?;
    said.body().deserialize().ok()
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
