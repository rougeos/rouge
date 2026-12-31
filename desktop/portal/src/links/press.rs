//! The question to the compositor, `rouge_press_v1` (desktop/compositor/protocols/): did the person
//! just press something in this app. A connection for each question, so that none waits for another;
//! what is written and read is that of `awake/compositor.rs`.
use std::io;

use zbus::Connection;

use crate::awake::compositor::{Wire, Word, text};

const MANAGER: &str = "rouge_press_manager_v1";
/// Of the manager.
const ASK: u16 = 1;
/// Of the answer.
const PRESSED: u16 = 0;

/// An activation token made for the person's press in `app`, or none.
pub async fn ask(bus: &Connection, app: &str) -> io::Result<Option<String>> {
    let (mut wire, manager) = Wire::connect(bus, MANAGER).await?;
    let object = wire.ids.take();
    wire.watched = Some(object);
    wire.write(manager, ASK, &[Word::Number(object), Word::Text(app)]);
    wire.settle().await?;
    let Some((event, words)) = wire.heard.take() else { return Err(io::Error::other("no answer")) };
    let mut words = words.as_slice();
    Ok(text(&mut words).filter(|token| event == PRESSED && !token.is_empty()).and_then(|token| String::from_utf8(token.to_vec()).ok()))
}
