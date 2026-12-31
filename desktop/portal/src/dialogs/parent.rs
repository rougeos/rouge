//! The window a dialog goes over where the app named none, `rouge_parent_v1`
//! (desktop/compositor/protocols/): a connection for each request, whose end withdraws the handle.
use std::fmt;
use std::io;
use std::time::Duration;

use tokio::sync::Semaphore;
use zbus::Connection;

use crate::awake::compositor::{Wire, Word, text};

const MANAGER: &str = "rouge_parent_manager_v1";
/// Of the manager.
const ASK: u16 = 1;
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

/// None: the app has no such window, or the compositor does not say. It has no time limit of its own:
/// the caller stops it.
pub async fn ask(bus: &Connection, turns: &Semaphore, app: &str) -> Option<Parent> {
    let _turn = turns.acquire().await.ok()?;
    try_ask(bus, app).await.ok()?
}

async fn try_ask(bus: &Connection, app: &str) -> io::Result<Option<Parent>> {
    let (mut wire, manager) = Wire::connect(bus, MANAGER, 1).await?;
    let object = wire.ids.take();
    wire.watched = Some(object);
    wire.write(manager, ASK, &[Word::Number(object), Word::Text(app)]);
    wire.settle().await?;
    let Some((event, words)) = wire.heard.take() else { return Ok(None) };
    let mut words = words.as_slice();
    let handle = text(&mut words).filter(|_| event == PARENT).and_then(|handle| String::from_utf8(handle.to_vec()).ok()).filter(|handle| !handle.is_empty());
    Ok(handle.map(|handle| Parent { handle, _connection: wire }))
}
