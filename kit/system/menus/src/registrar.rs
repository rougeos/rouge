//! `com.canonical.AppMenu.Registrar`: where Qt 5 and Electron say that a window has a menu, with the
//! path of its object on their connection. The number they give is their own count of windows and
//! names none here, so an entry is tied to a window by the process that made it (lib.rs).
//!
//! Everybody on the bus can call it, sandboxed apps too. So each caller has its own entries and
//! touches no other's, all have limits, and nobody is told of them: `GetMenus` and
//! `GetMenuForWindow` are refused, and the two signals are never sent.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use kit_artwork::process::Process;
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::UnboundedSender;
use zbus::fdo::Error;
use zbus::message::Header;
use zbus::zvariant::ObjectPath;

use crate::Heard;

pub const NAME: &str = "com.canonical.AppMenu.Registrar";
pub const PATH: &str = "/com/canonical/AppMenu/Registrar";

/// The connections with an entry, in all and of one process, and the entries of one.
const NAMES: usize = 256;
const NAMES_A_PROCESS: usize = 4;
const ENTRIES: usize = 32;
/// The longest path that is taken.
const PATH_MAX: usize = 255;

/// What one connection said of its windows and nobody has looked at yet: of each the last word, a
/// path, or `None` for one that has no menu any more.
pub type Said = BTreeMap<u32, Option<String>>;

/// The same of every connection, by its name.
///
/// The bus library makes one call to us at a time, and reads nothing more from the bus while such
/// calls wait. So a call only leaves its word here and never waits: else a program that calls
/// without end would hold up the bus's answers to us too. It writes over its own words, and keeps
/// nobody else's out.
#[derive(Clone, Default)]
pub struct Waiting(Arc<Mutex<BTreeMap<String, Said>>>);

impl Waiting {
    /// Whether it is the first since the last look; an error where there is no room.
    fn add(&self, name: String, window: u32, path: Option<String>) -> Result<bool, Error> {
        let full = || Error::LimitsExceeded("too many at once".into());
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let is_first = waiting.is_empty();
        if waiting.len() >= NAMES && !waiting.contains_key(&name) {
            return Err(full());
        }
        let said = waiting.entry(name).or_default();
        if said.len() >= ENTRIES && !said.contains_key(&window) {
            return Err(full());
        }
        said.insert(window, path);
        Ok(is_first)
    }

    pub fn take(&self) -> BTreeMap<String, Said> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

pub struct Registrar {
    pub waiting: Waiting,
    pub tx: UnboundedSender<Heard>,
}

impl Registrar {
    fn hand_over(&self, header: &Header<'_>, window: u32, path: Option<String>) -> Result<(), Error> {
        let name = header.sender().ok_or_else(|| Error::AccessDenied("no sender".into()))?.to_string();
        if self.waiting.add(name, window, path)? {
            let _ = self.tx.send(Heard::Called);
        }
        Ok(())
    }
}

/// Whether it is short enough to keep. (The bus sees to its form.)
pub fn is_path(path: &str) -> bool {
    path.len() <= PATH_MAX
}

#[zbus::interface(name = "com.canonical.AppMenu.Registrar")]
impl Registrar {
    fn register_window(&self, #[zbus(header)] header: Header<'_>, window: u32, menu: ObjectPath<'_>) -> Result<(), Error> {
        if !is_path(&menu) {
            return Err(Error::InvalidArgs("too long a path".into()));
        }
        self.hand_over(&header, window, Some(menu.to_string()))
    }

    fn unregister_window(&self, #[zbus(header)] header: Header<'_>, window: u32) -> Result<(), Error> {
        self.hand_over(&header, window, None)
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

    /// Whether anything changed. (Of a connection that was added.) What goes first makes room.
    pub fn said(&mut self, name: &str, said: Said) -> bool {
        let mut is_changed = false;
        for (window, _) in said.iter().filter(|(_, path)| path.is_none()) {
            is_changed |= self.unregister(name, *window);
        }
        for (window, path) in said.iter().filter_map(|(window, path)| Some((window, path.as_ref()?))) {
            is_changed |= self.register(name, *window, path);
        }
        // (Not `unregister`'s to do: the connection may have registered another at once.)
        if self.0.get(name).is_some_and(|named| named.menus.is_empty()) {
            self.0.remove(name);
        }
        is_changed
    }

    fn register(&mut self, name: &str, window: u32, path: &str) -> bool {
        let Some(named) = self.0.get_mut(name) else { return false };
        if named.menus.len() >= ENTRIES && !named.menus.contains_key(&window) {
            return false;
        }
        named.menus.insert(window, path.to_string()).as_deref() != Some(path)
    }

    fn unregister(&mut self, name: &str, window: u32) -> bool {
        self.0.get_mut(name).is_some_and(|named| named.menus.remove(&window).is_some())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_caller_writes_over_its_own_words_and_keeps_nobody_out() {
        let waiting = Waiting::default();
        let add = |name: &str, window, path: Option<&str>| waiting.add(name.into(), window, path.map(str::to_string)).ok();
        assert_eq!(add(":1.1", 1, Some("/a")), Some(true));
        for i in 0..5000 {
            assert_eq!(add(":1.1", 1, Some(if i % 2 == 0 { "/b" } else { "/c" })), Some(false));
        }
        assert_eq!(add(":1.2", 1, None), Some(false));
        let windows = (2..100).filter(|window| add(":1.1", *window, Some("/d")).is_some()).count();
        assert_eq!(windows, ENTRIES - 1);
        assert_eq!(add(":1.2", 7, Some("/e")), Some(false));
        let took = waiting.take();
        assert_eq!(took[":1.1"][&1].as_deref(), Some("/c"));
        assert_eq!(took[":1.2"], Said::from([(1, None), (7, Some("/e".into()))]));
        assert_eq!(add(":1.3", 1, Some("/f")), Some(true));
        let names = (0..1000).filter(|n| add(&format!(":2.{n}"), 1, Some("/g")).is_some()).count();
        assert_eq!(names, NAMES - 1);
    }
}
