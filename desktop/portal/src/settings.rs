//! `org.freedesktop.impl.portal.Settings`: what an app may read of the desktop's settings. The
//! portal's front end calls it, once as it starts and once for each read by an app, and waits for
//! the answer; so an answer is made from memory and waits for nothing.
//!
//! It answers everyone the same and holds nothing private. No method changes anything.
use std::collections::HashMap;
use std::fmt;
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::Arc;
use std::task::Poll;

use serde::de::{Deserialize, Deserializer, Error as _, SeqAccess, Visitor};
use tokio::sync::{Notify, watch};
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{self, Signature};
use zbus::interface;

use crate::appearance::{Appearance, NAMESPACES, Setting, Value};

/// The values of one state. KDE's only while our file holds the same look: an app that had them and
/// no file would write its light words on our dark grounds (T2534).
pub fn values((appearance, is_kde_written): Said) -> Arc<[Setting]> {
    appearance.settings().filter(|setting| is_kde_written || !setting.namespace.starts_with(KDE)).collect()
}

/// An app's list of namespaces comes through the front end uncut. Past these it is refused.
const MAX_NAMES: usize = 64;
const MAX_NAME: usize = 255;

/// What KDE's names begin with (kde.rs).
const KDE: &str = "org.kde.";

/// What the file's thread says: the look, and whether KDE's file of ours holds it (store.rs).
pub type Said = (Appearance, bool);

/// Why the program ends when the file's thread is gone.
pub const UNREAD: &str = "the file is no longer read";

pub struct Settings {
    /// What apps are told: the values of the state `announce` has begun to signal, never a newer one of
    /// the file. Made once for each state, and answered from.
    pub shown: watch::Receiver<Arc<[Setting]>>,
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
        for setting in self.current().iter().filter(|setting| namespaces.has(setting.namespace)) {
            all.entry(setting.namespace).or_default().insert(setting.key, sent(setting.value));
        }
        all
    }

    async fn read(&self, namespace: &str, key: &str) -> Result<zvariant::Value<'static>, Error> {
        let found = self.current().iter().find(|setting| setting.namespace == namespace && setting.key == key).copied();
        // The caller's words are not sent back.
        found.map(|setting| sent(setting.value)).ok_or_else(|| Error::NotFound("Requested setting not found".into()))
    }

    #[zbus(signal)]
    async fn setting_changed(emitter: &SignalEmitter<'_>, namespace: &str, key: &str, value: zvariant::Value<'_>) -> zbus::Result<()>;

    #[zbus(property, name = "version")]
    async fn version(&self) -> u32 {
        1
    }
}

impl Settings {
    fn current(&self) -> Arc<[Setting]> {
        self.shown.borrow().clone()
    }
}

/// Signals each value that changes. The first time, every value: this program may have been started
/// again, and missed a change meanwhile. And every value at each `again`: a front end that has just
/// come heard nothing of what changed while there was none, and the apps hear through it.
///
/// KDE's values are not there while our file holds another look, and so all of them are signaled once
/// it has been written: its apps read the file when they are told. Values that go are not signaled.
/// It returns only when no change would be told any more, and says why.
pub async fn announce(emitter: &SignalEmitter<'_>, file: watch::Receiver<Option<Said>>, show: watch::Sender<Arc<[Setting]>>, again: &Notify) -> String {
    let signal = async |setting: Setting| Settings::setting_changed(emitter, setting.namespace, setting.key, sent(setting.value)).await;
    announce_by(signal, file, show, again).await
}

/// A state is shown to readers as its signals begin, and the next one waits for them. So an app that
/// reads is told of every later change to what it read, even when the file changes there and back
/// while the signals are held up.
async fn announce_by(signal: impl AsyncFn(Setting) -> zbus::Result<()>, mut file: watch::Receiver<Option<Said>>, show: watch::Sender<Arc<[Setting]>>, again: &Notify) -> String {
    let mut sent: Vec<Setting> = Vec::new();
    loop {
        let now = values(file.borrow_and_update().unwrap_or_default());
        show.send_replace(now.clone());
        for setting in now.iter().filter(|setting| !sent.contains(setting)) {
            if let Err(error) = signal(*setting).await {
                return format!("changes can no longer be signaled: {error}");
            }
        }
        sent = now.to_vec();
        let (mut changed, mut came) = (pin!(file.changed()), pin!(again.notified()));
        let next = poll_fn(|context| {
            if let Poll::Ready(changed) = changed.as_mut().poll(context) {
                Poll::Ready(changed.map(|()| Wake::Changed).ok())
            } else {
                came.as_mut().poll(context).map(|()| Some(Wake::Came))
            }
        });
        match next.await {
            None => return UNREAD.into(),
            Some(Wake::Came) => sent.clear(),
            Some(Wake::Changed) => {}
        }
    }
}

/// What ends `announce_by`'s wait.
enum Wake {
    Changed,
    Came,
}

/// A value as the bus carries it.
fn sent(value: Value) -> zvariant::Value<'static> {
    match value {
        Value::Number(number) => number.into(),
        Value::Fraction(fraction) => fraction.into(),
        Value::Switch(is_on) => is_on.into(),
        Value::Text(text) => text.into(),
        Value::Color(red, green, blue) => (red, green, blue).into(),
        Value::Rgb(_) | Value::Scheme { .. } => value.text().unwrap_or_default().into(),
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

/// A name is itself, and `org.example.*` is everything under it. The interface's text says no more;
/// a star after anything else, or alone, is taken as another desktop's backend answers it.
fn is_match(name: &str, namespace: &str) -> bool {
    match name.strip_suffix('*') {
        Some(start) => namespace.starts_with(start),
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
    use crate::appearance::Scheme;
    use std::cell::RefCell;
    use zbus::zvariant::{LE, serialized::Context, to_bytes};

    fn run<T>(future: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().build().expect("a runtime").block_on(future)
    }

    #[test]
    fn a_reader_sees_only_what_is_told() {
        let [dark, light] = [Scheme::Dark, Scheme::Light].map(|scheme| Appearance { scheme, ..Appearance::default() });
        let (write, file) = watch::channel(Some((dark, true)));
        let (show, shown) = watch::channel(values(Said::default()));
        let (write, told) = (RefCell::new(Some(write)), RefCell::new(Vec::new()));
        // While dark is being told, the file turns light and dark again. Then its thread is gone.
        let ended = run(announce_by(
            async |setting| {
                told.borrow_mut().push(setting.key);
                let count = told.borrow().len();
                match count {
                    1 => write.borrow().as_ref().expect("the file's side").send(Some((light, true))).expect("a listener"),
                    2 => write.borrow().as_ref().expect("the file's side").send(Some((dark, true))).expect("a listener"),
                    _ => drop(write.take()),
                }
                assert_eq!(*shown.borrow(), values((dark, true)), "signal {count}");
                Ok(())
            },
            file,
            show,
            &Notify::new(),
        ));
        assert_eq!(*told.borrow(), dark.settings().map(|setting| setting.key).collect::<Vec<_>>());
        assert_eq!(ended, UNREAD);
    }

    #[test]
    fn a_change_is_shown_and_told_once() {
        let light = Appearance { scheme: Scheme::Light, ..Appearance::default() };
        let (write, file) = watch::channel(None);
        let (show, shown) = watch::channel(values(Said::default()));
        let (write, told) = (RefCell::new(Some(write)), RefCell::new(Vec::new()));
        let all = values(Said::default()).len();
        run(announce_by(
            async |setting| {
                told.borrow_mut().push((setting.key, shown.borrow().iter().find(|s| s.key == "color-scheme").map(|s| s.value)));
                if told.borrow().len() == all {
                    write.take().expect("the file's side").send(Some((light, false))).expect("a listener");
                }
                Ok(())
            },
            file,
            show,
            &Notify::new(),
        ));
        assert_eq!(told.borrow().len(), all + 1);
        assert_eq!(told.borrow().last(), Some(&("color-scheme", Some(Value::Number(2)))));
    }

    #[test]
    fn a_front_end_that_comes_is_told_every_value() {
        let (write, file) = watch::channel(Some(Said::default()));
        let (show, _shown) = watch::channel(values(Said::default()));
        let (write, told, again) = (RefCell::new(Some(write)), RefCell::new(Vec::new()), Notify::new());
        let all = values(Said::default()).len();
        run(announce_by(
            async |setting| {
                told.borrow_mut().push(setting.key);
                match told.borrow().len() {
                    count if count == all => again.notify_one(),
                    count if count == 2 * all => drop(write.take()),
                    _ => {}
                }
                Ok(())
            },
            file,
            show,
            &again,
        ));
        assert_eq!(told.borrow().len(), 2 * all);
    }

    #[test]
    fn kde_s_names_are_there_only_while_our_file_holds_the_look() {
        let [dark, light] = [Scheme::Dark, Scheme::Light].map(|scheme| Appearance { scheme, ..Appearance::default() });
        let is_kde = |setting: &&Setting| setting.namespace.starts_with(KDE);
        // For GTK, the file there or not, what there always was.
        let others: Vec<Setting> = light.settings().filter(|setting| !is_kde(&setting)).collect();
        assert_eq!((others.len(), values((light, false)).to_vec()), (16, others));
        assert_eq!(values((light, true)).to_vec(), light.settings().collect::<Vec<_>>());

        // The file is written; the look changes, then the file; the file is deleted, and the look
        // changes with it gone. With each, how many are told: of GTK's, then of KDE's.
        let steps = [((light, false), 16, 0), ((light, true), 0, 93), ((dark, false), 1, 0), ((dark, true), 0, 93), ((light, false), 1, 0), ((light, true), 0, 93)];
        let (write, file) = watch::channel(Some(steps[0].0));
        let (show, shown) = watch::channel(values(Said::default()));
        let (write, told) = (RefCell::new(Some(write)), RefCell::new(Vec::new()));
        // The step after which `told` has this many.
        let (mut ends, mut count) = (Vec::new(), 0);
        for (at, (_, gtk, kde)) in steps.iter().enumerate() {
            count += gtk + kde;
            ends.push((count, at));
        }
        run(announce_by(
            async |setting| {
                told.borrow_mut().push(setting);
                let count = told.borrow().len();
                let Some(&(_, at)) = ends.iter().rfind(|(end, _)| *end == count) else { return Ok(()) };
                assert_eq!(*shown.borrow(), values(steps[at].0), "step {at}");
                match steps.get(at + 1) {
                    Some(&(next, ..)) => drop(write.borrow().as_ref().expect("the file's side").send(Some(next))),
                    None => drop(write.take()),
                }
                Ok(())
            },
            file,
            show,
            &Notify::new(),
        ));
        let mut told = told.into_inner().into_iter();
        for (at, (state, gtk, kde)) in steps.into_iter().enumerate() {
            let now: Vec<Setting> = told.by_ref().take(gtk + kde).collect();
            assert_eq!((now.len(), now.iter().filter(is_kde).count()), (gtk + kde, kde), "step {at}");
            assert!(now.iter().all(|setting| values(state).contains(setting)), "step {at}: told what is not so");
        }
        assert_eq!(told.count(), 0);
    }

    #[test]
    fn it_ends_when_a_signal_cannot_be_sent() {
        // The file's side is gone too, so that a failure passed over ends the test, with other words.
        let (write, file) = watch::channel(None);
        drop(write);
        let (show, _shown) = watch::channel(values(Said::default()));
        let ended = run(announce_by(async |_| Err(zbus::Error::Failure("no bus".into())), file, show, &Notify::new()));
        assert_eq!(ended, "changes can no longer be signaled: no bus");
    }

    fn wanted(names: &[&str]) -> Result<Wanted, zvariant::Error> {
        let sent = to_bytes(Context::new_dbus(LE, 0), names).expect("a list of names");
        sent.deserialize().map(|(wanted, _)| wanted)
    }

    /// Which of the first four, the namespaces that are not KDE's.
    fn asked(names: &[&str]) -> [bool; 4] {
        let wanted = wanted(names).expect("a list within the limits");
        std::array::from_fn(|at| NAMESPACES.get(at).is_some_and(|namespace| wanted.has(namespace)))
    }

    #[test]
    fn which_namespaces_a_list_asks_for() {
        // The last is GTK 4's own question.
        for all in [&[][..], &[""], &["org.other", ""], &["*"], &["org.*", "com.*"], &NAMESPACES] {
            assert_eq!(asked(all), [true; 4], "{all:?}");
        }
        for first in [&["org.freedesktop.appearance"][..], &["org.freedesktop.*"], &["org.freedesktop.app*"], &["x", "org.freedesktop.appearance", "y"]] {
            assert_eq!(asked(first), [true, false, false, false], "{first:?}");
        }
        // Ours is not under anyone's `org.`.
        assert_eq!(asked(&["org.gnome.*", "org.freedesktop.appearance"]), [true, true, true, false]);
        for ours in [&["com.rougeos.desktop.keyboard"][..], &["com.rougeos.*"]] {
            assert_eq!(asked(ours), [false, false, false, true], "{ours:?}");
        }
        assert_eq!(asked(&["org.gnome.desktop.*"]), [false, true, true, false]);
        assert_eq!(asked(&["org.gnome.desktop.wm.*"]), [false, false, true, false]);
        for none in ["org.freedesktop", "org.freedesktop.appearanc", "org.freedesktop.appearance.", "org.freedesktop.appearance.*", "org.free.*", "*.appearance", ".*", " "] {
            assert_eq!(asked(&[none]), [false; 4], "{none}");
        }
    }

    #[test]
    fn kde_s_namespaces_are_asked_for_under_their_star() {
        let has = |names: &[&str]| NAMESPACES.iter().filter(|namespace| wanted(names).expect("a list").has(namespace)).count();
        assert_eq!((has(&["org.kde.kdeglobals.*"]), has(&["org.kde.kdeglobals.General"]), has(&["*"])), (10, 1, NAMESPACES.len()));
    }

    #[test]
    fn a_list_is_refused_past_the_limits() {
        let long = "a".repeat(MAX_NAME);
        assert!(wanted(&vec![long.as_str(); MAX_NAMES]).is_ok());
        assert!(wanted(&vec!["a"; MAX_NAMES + 1]).is_err());
        assert!(wanted(&[&"a".repeat(MAX_NAME + 1)]).is_err());
    }
}
