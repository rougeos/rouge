//! **What a module waits for goes to it in one queue**, in the order the bus has it (the file dialogs,
//! and what keeps the screen on): the front end's calls, answers, and who holds which name. So a
//! `Close` right behind its request, or a name that changes hands before an answer, is never seen the
//! other way around. Nobody else's message is in it (each has its `Gate`), so nobody else can fill it:
//! then nothing more would be read.
use std::sync::Arc;

use rouge_portal::bus::{Takes, is_from_bus};
use tokio::sync::{Notify, mpsc};
use zbus::Message;
use zbus::export::async_trait::async_trait;

use crate::dialogs::FRONT_END;
use crate::{awake, dialogs};

/// Where the messages go that a module waits for: what its gate admits, to its queue.
#[derive(Debug, Clone)]
pub struct Ways {
    pub dialogs: (dialogs::Gate, mpsc::Sender<dialogs::Event>),
    pub awake: (awake::Gate, mpsc::Sender<awake::Event>),
    /// Told when a front end comes: the settings are then signaled again.
    pub settings: Arc<Notify>,
}

#[async_trait]
impl Takes for Ways {
    async fn take(&mut self, message: &Message) -> bool {
        let Self { dialogs: (dialogs, to_dialogs), awake: (awake, to_awake), settings } = self;
        // (The file dialogs follow that name, so the bus says it: see `Dialogs::new`.)
        if is_front_end_come(message) {
            settings.notify_one();
        }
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

/// Whether the bus says that a front end has taken its name.
fn is_front_end_come(message: &Message) -> bool {
    is_from_bus(message)
        && message.header().member().is_some_and(|member| member.as_str() == "NameOwnerChanged")
        && message.body().deserialize::<(&str, &str, &str)>().is_ok_and(|(name, _, owner)| name == FRONT_END && !owner.is_empty())
}
