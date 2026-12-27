//! **What a module waits for goes to it in one queue**, in the order the bus has it (the file dialogs,
//! and what keeps the screen on): the front end's calls, answers, and who holds which name. So a
//! `Close` right behind its request, or a name that changes hands before an answer, is never seen the
//! other way around. Nobody else's message is in it (each has its `Gate`), so nobody else can fill it:
//! then nothing more would be read.
use rouge_portal::bus::Takes;
use tokio::sync::mpsc;
use zbus::Message;
use zbus::export::async_trait::async_trait;

use crate::{awake, dialogs};

/// Where the messages go that a module waits for: what its gate admits, to its queue.
#[derive(Debug, Clone)]
pub struct Ways {
    pub dialogs: (dialogs::Gate, mpsc::Sender<dialogs::Event>),
    pub awake: (awake::Gate, mpsc::Sender<awake::Event>),
}

#[async_trait]
impl Takes for Ways {
    async fn take(&mut self, message: &Message) -> bool {
        let Self { dialogs: (dialogs, to_dialogs), awake: (awake, to_awake) } = self;
        // Both are asked: a request's path, its `Close`, and another front end are for both.
        let for_awake = awake.admit(message, dialogs.front_end().as_deref());
        let for_dialogs = dialogs.admit(message);
        let is_taken = for_awake.is_some() || for_dialogs.is_some();
        // When one of them is gone the program is ending.
        if let Some(event) = for_awake {
            let _ = to_awake.send(event).await;
        }
        if let Some(event) = for_dialogs {
            let _ = to_dialogs.send(event).await;
        }
        is_taken
    }
}
