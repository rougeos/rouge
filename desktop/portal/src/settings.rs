//! `org.freedesktop.impl.portal.Settings`: what an app may read of the desktop's settings. The
//! portal's front end calls it, once as it starts and once for each read by an app, and waits for
//! the answer; so an answer is made from memory and waits for nothing.
//!
//! It answers everyone the same and holds nothing private. No method changes anything.
use std::collections::HashMap;
use std::fmt;

use serde::de::{Deserialize, Deserializer, Error as _, SeqAccess, Visitor};
use tokio::sync::watch;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{self, Signature};
use zbus::{Connection, interface};

use crate::appearance::{Appearance, NAMESPACES, Setting, Value};

/// An app's list of namespaces comes through the front end uncut. Past these it is refused.
const MAX_NAMES: usize = 64;
const MAX_NAME: usize = 255;

pub struct Settings {
    /// None until the file was read.
    pub values: watch::Receiver<Option<Appearance>>,
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.portal.Error")]
pub enum Error {
    #[zbus(error)]
    ZBus(zbus::Error),
    NotFound(String),
}

#[interface(name = "org.freedesktop.impl.portal.Settings")]
impl Settings {
    async fn read_all(&self, namespaces: Wanted) -> HashMap<&'static str, HashMap<&'static str, zvariant::Value<'static>>> {
        let mut all: HashMap<_, HashMap<_, _>> = HashMap::new();
        for setting in current(&self.values).settings().filter(|setting| namespaces.has(setting.namespace)) {
            all.entry(setting.namespace).or_default().insert(setting.key, setting.value.into());
        }
        all
    }

    async fn read(&self, namespace: &str, key: &str) -> Result<zvariant::Value<'static>, Error> {
        let found = current(&self.values).settings().find(|setting| setting.namespace == namespace && setting.key == key);
        // The caller's words are not sent back.
        found.map(|setting| setting.value.into()).ok_or_else(|| Error::NotFound("Requested setting not found".into()))
    }

    #[zbus(signal)]
    async fn setting_changed(emitter: &SignalEmitter<'_>, namespace: &str, key: &str, value: zvariant::Value<'_>) -> zbus::Result<()>;

    #[zbus(property, name = "version")]
    async fn version(&self) -> u32 {
        1
    }
}

/// Signals each value that changes, until the bus or the file's thread is gone. The first time,
/// every value: this program may have been started again, and missed a change meanwhile.
pub async fn announce(connection: Connection, path: &'static str, mut values: watch::Receiver<Option<Appearance>>) -> zbus::Result<()> {
    let emitter = SignalEmitter::new(&connection, path)?;
    let mut sent: Vec<Setting> = Vec::new();
    loop {
        let now: Vec<Setting> = values.borrow_and_update().unwrap_or_default().settings().collect();
        for setting in now.iter().filter(|setting| !sent.contains(setting)) {
            Settings::setting_changed(&emitter, setting.namespace, setting.key, setting.value.into()).await?;
        }
        sent = now;
        if values.changed().await.is_err() {
            return Ok(());
        }
    }
}

fn current(values: &watch::Receiver<Option<Appearance>>) -> Appearance {
    values.borrow().unwrap_or_default()
}

impl From<Value> for zvariant::Value<'static> {
    fn from(value: Value) -> Self {
        match value {
            Value::Number(number) => number.into(),
            Value::Fraction(fraction) => fraction.into(),
            Value::Switch(is_on) => is_on.into(),
            Value::Text(text) => text.into(),
            Value::Color(red, green, blue) => (red, green, blue).into(),
        }
    }
}

/// Which of our namespaces a list of names asks for. It is worked out while the list is read:
/// nothing the caller sent is kept, and the reading stops at the limits above.
#[derive(Debug, Default, PartialEq, Eq)]
struct Wanted {
    is_all: bool,
    /// One for each of `NAMESPACES`.
    is_named: [bool; NAMESPACES.len()],
}

impl Wanted {
    fn has(&self, namespace: &str) -> bool {
        self.is_all || NAMESPACES.iter().zip(self.is_named).any(|(known, is_named)| is_named && *known == namespace)
    }

    fn add(&mut self, name: &str) {
        self.is_all |= name.is_empty();
        for (known, is_named) in NAMESPACES.iter().zip(&mut self.is_named) {
            *is_named |= is_match(name, known);
        }
    }
}

/// The interface's own rule: a name is itself, and `org.example.*` is everything under it.
fn is_match(name: &str, namespace: &str) -> bool {
    match name.strip_suffix(".*") {
        Some(start) => namespace.strip_prefix(start).is_some_and(|rest| rest.starts_with('.')),
        None => name == namespace,
    }
}

impl zvariant::Type for Wanted {
    const SIGNATURE: &'static Signature = <Vec<String> as zvariant::Type>::SIGNATURE;
}

impl<'de> Deserialize<'de> for Wanted {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Names;
        impl<'de> Visitor<'de> for Names {
            type Value = Wanted;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a list of namespaces")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut names: A) -> Result<Wanted, A::Error> {
                let mut wanted = Wanted::default();
                for count in 0..=MAX_NAMES {
                    let Some(name) = names.next_element::<&str>()? else {
                        // No names at all is everything.
                        wanted.is_all |= count == 0;
                        return Ok(wanted);
                    };
                    if name.len() > MAX_NAME {
                        return Err(A::Error::custom("a namespace is too long"));
                    }
                    wanted.add(name);
                }
                Err(A::Error::custom("too many namespaces"))
            }
        }
        deserializer.deserialize_seq(Names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::{LE, serialized::Context, to_bytes};

    fn wanted(names: &[&str]) -> Result<Wanted, zvariant::Error> {
        let sent = to_bytes(Context::new_dbus(LE, 0), names).expect("a list of names");
        sent.deserialize().map(|(wanted, _)| wanted)
    }

    fn asked(names: &[&str]) -> [bool; 3] {
        let wanted = wanted(names).expect("a list within the limits");
        NAMESPACES.map(|namespace| wanted.has(namespace))
    }

    #[test]
    fn which_namespaces_a_list_asks_for() {
        // The last is GTK 4's own question.
        for all in [&[][..], &[""], &["org.other", ""], &["org.*"], &NAMESPACES, &["org.gnome.*", "org.freedesktop.appearance"]] {
            assert_eq!(asked(all), [true; 3], "{all:?}");
        }
        for first in [&["org.freedesktop.appearance"][..], &["org.freedesktop.*"], &["x", "org.freedesktop.appearance", "y"]] {
            assert_eq!(asked(first), [true, false, false], "{first:?}");
        }
        assert_eq!(asked(&["org.gnome.desktop.*"]), [false, true, true]);
        assert_eq!(asked(&["org.gnome.desktop.wm.*"]), [false, false, true]);
        for none in ["org.freedesktop", "org.freedesktop.appearanc", "org.freedesktop.appearance.", "org.freedesktop.app*", "org.freedesktop.appearance.*", "org.free.*", ".*", "*", " "] {
            assert_eq!(asked(&[none]), [false; 3], "{none}");
        }
    }

    #[test]
    fn a_list_is_refused_past_the_limits() {
        let long = "a".repeat(MAX_NAME);
        assert!(wanted(&vec![long.as_str(); MAX_NAMES]).is_ok());
        assert!(wanted(&vec!["a"; MAX_NAMES + 1]).is_err());
        assert!(wanted(&[&"a".repeat(MAX_NAME + 1)]).is_err());
    }
}
