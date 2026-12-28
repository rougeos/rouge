//! `com.canonical.AppMenu.Registrar`: where Qt 5 and Electron say that a window has a menu, with the
//! path of its object on their connection. The number they give is their own count of windows and
//! names none here, so an entry is tied to a window by the process that made it (lib.rs).
//!
//! Everybody on the bus can call it, sandboxed apps too. So each caller has its own entries and
//! touches no other's, all have limits, and nobody is told of them: `GetMenus` and
//! `GetMenuForWindow` are refused, and the two signals are never sent.
use std::collections::BTreeMap;

use kit_artwork::process::Process;
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::Sender;
use tokio::time::timeout;
use zbus::fdo::Error;
use zbus::message::Header;
use zbus::zvariant::ObjectPath;

use crate::{ANSWER, Heard};

pub const NAME: &str = "com.canonical.AppMenu.Registrar";
pub const PATH: &str = "/com/canonical/AppMenu/Registrar";

/// What waits to be looked at, in the order it came, so that no caller keeps another out.
pub const WAITING: usize = 256;
/// The connections with an entry, in all and of one process, and the entries of one.
const NAMES: usize = 256;
const NAMES_A_PROCESS: usize = 4;
const ENTRIES: usize = 32;
/// The longest path that is taken.
const PATH_MAX: usize = 255;

/// A call that was taken: the caller's own name on the bus, and what it says.
#[derive(Debug, PartialEq)]
pub enum Call {
    Register(String, u32, String),
    Unregister(String, u32),
}

pub struct Registrar(pub Sender<Heard>);

impl Registrar {
    async fn hand_over(&self, call: Call) -> Result<(), Error> {
        match timeout(ANSWER, self.0.send(Heard::Call(call))).await {
            Ok(Ok(())) => Ok(()),
            _ => Err(Error::LimitsExceeded("too many at once".into())),
        }
    }
}

/// Whether it is short enough to keep. (The bus sees to its form.)
pub fn is_path(path: &str) -> bool {
    path.len() <= PATH_MAX
}

fn caller(header: &Header<'_>) -> Result<String, Error> {
    header.sender().map(ToString::to_string).ok_or_else(|| Error::AccessDenied("no sender".into()))
}

#[zbus::interface(name = "com.canonical.AppMenu.Registrar")]
impl Registrar {
    async fn register_window(&self, #[zbus(header)] header: Header<'_>, window: u32, menu: ObjectPath<'_>) -> Result<(), Error> {
        if !is_path(&menu) {
            return Err(Error::InvalidArgs("too long a path".into()));
        }
        self.hand_over(Call::Register(caller(&header)?, window, menu.to_string())).await
    }

    async fn unregister_window(&self, #[zbus(header)] header: Header<'_>, window: u32) -> Result<(), Error> {
        self.hand_over(Call::Unregister(caller(&header)?, window)).await
    }

    fn get_menu_for_window(&self, _window: u32) -> Result<(String, zbus::zvariant::OwnedObjectPath), Error> {
        Err(Error::AccessDenied("told to nobody".into()))
    }

    fn get_menus(&self) -> Result<Vec<(u32, String, zbus::zvariant::OwnedObjectPath)>, Error> {
        Err(Error::AccessDenied("told to nobody".into()))
    }
}

/// One connection's entries, and the process behind it.
struct Named {
    process: Process,
    menus: BTreeMap<u32, String>,
}

/// What is registered, by the connection's name.
#[derive(Default)]
pub struct Entries(BTreeMap<String, Named>);

impl Entries {
    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// Room for one more connection of this process.
    pub fn has_room(&self, process: &Process) -> bool {
        let number = process.number();
        number.is_some() && self.0.len() < NAMES && self.0.values().filter(|n| n.process.number() == number).count() < NAMES_A_PROCESS
    }

    pub fn add(&mut self, name: &str, process: Process) {
        self.0.entry(name.to_string()).or_insert(Named { process, menus: BTreeMap::new() });
    }

    /// Whether anything changed. (Of a connection that was added.)
    pub fn register(&mut self, name: &str, window: u32, path: &str) -> bool {
        let Some(named) = self.0.get_mut(name) else { return false };
        if named.menus.len() >= ENTRIES && !named.menus.contains_key(&window) {
            return false;
        }
        named.menus.insert(window, path.to_string()).as_deref() != Some(path)
    }

    pub fn unregister(&mut self, name: &str, window: u32) -> bool {
        let Some(named) = self.0.get_mut(name) else { return false };
        let was_there = named.menus.remove(&window).is_some();
        if named.menus.is_empty() {
            self.0.remove(name);
        }
        was_there
    }

    /// The connection has gone from the bus. A name of its kind is never given again.
    pub fn gone(&mut self, name: &str) -> bool {
        self.0.remove(name).is_some()
    }

    /// The menus of every connection whose process is the one looked for: each its name and path.
    pub fn of(&self, is_it: impl Fn(&Process) -> bool) -> Vec<(&str, &str)> {
        let its = self.0.iter().filter(|(_, named)| is_it(&named.process));
        its.flat_map(|(name, named)| named.menus.values().map(move |path| (name.as_str(), path.as_str()))).collect()
    }

    /// For the shell to keep, and to give back to a program started after this one: apps
    /// register once.
    pub fn told(&self) -> Json {
        let all = self.0.iter().flat_map(|(name, named)| named.menus.iter().map(move |(window, path)| json!({ "name": name, "window": window, "path": path })));
        all.collect()
    }
}
