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
use crate::{awake, dialogs, links};

/// Where the messages go that a module waits for: what its gate admits, to its queue.
#[derive(Debug, Clone)]
pub struct Ways {
    pub dialogs: (dialogs::Gate, mpsc::Sender<dialogs::Event>),
    pub awake: (awake::Gate, mpsc::Sender<awake::Event>),
    pub links: (links::Gate, mpsc::Sender<links::Event>),
    /// Told when a front end comes: the settings are then signaled again.
    pub settings: Arc<Notify>,
}

#[async_trait]
impl Takes for Ways {
    async fn take(&mut self, message: &Message) -> bool {
        let Self { dialogs: (dialogs, to_dialogs), awake: (awake, to_awake), links: (links, to_links), settings } = self;
        // (The file dialogs follow that name, so the bus says it: see `Dialogs::new`.)
        if is_front_end_come(message) {
            settings.notify_one();
        }
        if is_front_end_change(message) {
            // Here and not where the event is taken: the new one's first request is read after this.
            links.clear();
            let _ = to_links.send(links::Event::FrontEnd).await;
        }
        // The chooser's calls, and a `Close` of one of its requests, are its own alone.
        if let Some(event) = links.admit(message, dialogs.front_end().as_deref()) {
            let _ = to_links.send(event).await;
            return true;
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
    front_end_owner(message).is_some_and(|owner| !owner.is_empty())
}

/// Whether the bus says that the front end's name has changed hands.
fn is_front_end_change(message: &Message) -> bool {
    front_end_owner(message).is_some()
}

/// The new owner of the front end's name, empty for none, if that is what the bus says.
fn front_end_owner(message: &Message) -> Option<String> {
    let is_change = is_from_bus(message) && message.header().member().is_some_and(|member| member.as_str() == "NameOwnerChanged");
    let body = is_change.then(|| message.body())?;
    let (name, _, owner) = body.deserialize::<(&str, &str, &str)>().ok()?;
    (name == FRONT_END).then(|| owner.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUS: (&str, &str) = ("org.freedesktop.DBus", "/org/freedesktop/DBus");

    fn owner(old: &str, new: &str) -> Message {
        let signal = Message::signal(BUS.1, BUS.0, "NameOwnerChanged").expect("a signal");
        signal.sender(BUS.0).expect("a sender").build(&(FRONT_END, old, new)).expect("built")
    }

    fn call(sender: Option<&str>, interface: &str, member: &str, path: &str) -> Message {
        let mut call = Message::method_call(path, member).expect("a call").interface(interface).expect("an interface");
        if let Some(sender) = sender {
            call = call.sender(sender).expect("a sender");
        }
        let handle = zbus::zvariant::ObjectPath::try_from("/request/new").expect("a path");
        call.build(&(handle,)).expect("built")
    }

    #[test]
    fn another_front_end_finds_the_gate_as_its_own_requests_leave_it() {
        tokio::runtime::Builder::new_current_thread().build().expect("a runtime").block_on(changes_hands());
    }

    async fn changes_hands() {
        const CHOOSER: &str = "org.freedesktop.impl.portal.AppChooser";
        let (to_dialogs, _dialogs) = mpsc::channel(16);
        let (to_awake, _awake) = mpsc::channel(16);
        let (to_links, _links) = mpsc::channel(16);
        let gate = links::Gate::default();
        let mut ways = Ways { dialogs: (Default::default(), to_dialogs), awake: (Default::default(), to_awake), links: (gate.clone(), to_links), settings: Arc::default() };
        let close = |sender: &str, path: &str| call(Some(sender), "org.freedesktop.impl.portal.Request", "Close", path);

        let unnamed = call(None, CHOOSER, "ChooseApplication", "/org/freedesktop/portal/desktop");
        assert!(gate.admit(&unnamed, None).is_none(), "with no front end nothing is taken");

        ways.take(&owner("", ":1.1")).await;
        assert!(ways.take(&call(Some(":1.1"), CHOOSER, "ChooseApplication", "/org/freedesktop/portal/desktop")).await);
        assert!(gate.admit(&close(":1.1", "/request/new"), Some(":1.1")).is_some(), "open");
        ways.take(&owner(":1.1", ":1.2")).await;
        assert!(gate.admit(&close(":1.2", "/request/new"), Some(":1.2")).is_none(), "the old one's request is gone at once");
        assert!(ways.take(&call(Some(":1.2"), CHOOSER, "ChooseApplication", "/org/freedesktop/portal/desktop")).await);
        assert!(gate.admit(&close(":1.2", "/request/new"), Some(":1.2")).is_some(), "the new one's is there");
    }
}
