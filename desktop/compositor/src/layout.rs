//! The keyboard's layout, as the computer is set to it (T1774).
//!
//! The system's locale service (`org.freedesktop.locale1`) keeps it, and the
//! installer and the first-start setup write it there. We type with its layout and
//! variant, and follow a change. Until it has answered, and when it says nothing
//! that can be used, the keymap that the seat was made with holds (state.rs,
//! `XKB_DEFAULT_*`).
//!
//! - **On a thread of its own,** with a connection of its own, since the service
//!   may take its time and the start waits for nobody. It has nothing of the
//!   compositor's but a channel to it.
//! - **A signal is only a hint.** The service is started by the bus when it is
//!   asked and ends itself when idle, so its connection changes all the time.
//!   After any `PropertiesChanged` of its path, or a new owner of its name, both
//!   properties are asked by the name, and only that answer is believed.
//! - **One question at a time,** with a pause after it: a flood of signals makes
//!   no flood of calls. What comes meanwhile is taken out of the queues at once,
//!   since an answer behind a full queue never arrives.
//! - **The names are checked,** and the keymap is compiled from the system's own
//!   folder alone, not from the person's home or `XKB_CONFIG_*`. The model and the
//!   options stay what they were.
//! - **What does not work** leaves the keymap that was there, with one line in the
//!   log for each kind, and no value in it.

use std::{collections::HashMap, future::poll_fn, io, path::Path, pin::pin, task::Poll, thread, time::Duration};

use smithay::{
    input::keyboard::{SerializedMods, xkb},
    reexports::calloop::{
        LoopHandle,
        channel::{Event, Sender, channel},
    },
};
use zbus::{Connection, MatchRule, Message, MessageStream, export::futures_core::Stream, message::Type, zvariant::OwnedValue};

use crate::state::Comp;

/// How long the bus and the service have for an answer.
const LIMIT: Duration = Duration::from_secs(10);
/// How long after an answer the next question waits.
const PAUSE: Duration = Duration::from_millis(250);
/// The system's keyboard data.
const XKB: &str = "/usr/share/X11/xkb";
/// The longest name of a layout or variant that is taken.
const NAME: usize = 64;
/// The eight real modifiers, which have the same place in every keymap.
const REAL: u32 = 0xff;

const BUS: &str = "org.freedesktop.DBus";
const LOCALE: &str = "org.freedesktop.locale1";
const PATH: &str = "/org/freedesktop/locale1";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The lines of the log, each said once.
const NOT_THERE: &str = "the locale service is not there: the keyboard's layout stays";
const SILENT: &str = "the locale service does not answer: the keyboard's layout stays";
const REFUSED: &str = "the locale service gives no layout: the keyboard's layout stays";
const GONE: &str = "the locale service has gone: the keyboard's layout stays";
const EMPTY: &str = "the locale service says no layout: the keyboard's layout stays";
const UNUSABLE: &str = "the locale service's layout is not a name that is taken: the keyboard's layout stays";
const UNKNOWN: &str = "the computer's layout cannot be compiled: the keyboard's layout stays";

pub fn start(handle: &LoopHandle<'static, Comp>) -> Result<(), String> {
    let (tell, told) = channel();
    handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(keymap) = event {
                state.keymap_take(keymap);
            }
        })
        .map_err(|e| e.to_string())?;
    let follows = move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().thread_keep_alive(Duration::from_millis(1)).build();
        let followed = runtime.map_err(zbus::Error::from).and_then(|runtime| runtime.block_on(follow(&tell)));
        if let Err(e) = followed {
            tracing::warn!("the computer's keyboard layout is not followed: {e}");
        }
    };
    thread::Builder::new().name("layout".into()).spawn(follows).map(drop).map_err(|e| e.to_string())
}

/// What is heard of the service, out of the queues.
struct Heard {
    changes: MessageStream,
    owners: MessageStream,
    /// Something was said since the last question.
    is_news: bool,
    said: Vec<&'static str>,
}

impl Heard {
    fn once(&mut self, line: &'static str) {
        if !self.said.contains(&line) {
            self.said.push(line);
            tracing::warn!("{line}");
        }
    }

    /// What has come is taken; `cx` is woken when more does.
    fn take(&mut self, cx: &mut std::task::Context<'_>) -> zbus::Result<()> {
        // (Bounded, so that a flood does not keep the rest from its turn.)
        for n in 0.. {
            let mut is_any = false;
            if let Some(word) = next_of(&mut self.changes, cx)? {
                drop(word);
                (self.is_news, is_any) = (true, true);
            }
            if let Some(change) = next_of(&mut self.owners, cx)? {
                is_any = true;
                // (Others' words come through too: only one of this name counts.)
                match change.body().deserialize::<(String, String, String)>() {
                    Ok((name, _, new)) if name == LOCALE && new.is_empty() => self.once(GONE),
                    Ok((name, _, _)) if name == LOCALE => self.is_news = true,
                    _ => {}
                }
            }
            if !is_any {
                break;
            }
            if n == 64 {
                cx.waker().wake_by_ref();
                break;
            }
        }
        Ok(())
    }

    /// `work`'s result, with what is said meanwhile taken.
    async fn during<T>(&mut self, work: impl Future<Output = T>) -> zbus::Result<T> {
        let mut work = pin!(work);
        poll_fn(|cx| match self.take(cx) {
            Ok(()) => work.as_mut().poll(cx).map(Ok),
            Err(e) => Poll::Ready(Err(e)),
        })
        .await
    }

    /// Until something is said.
    async fn news(&mut self) -> zbus::Result<()> {
        poll_fn(|cx| match self.take(cx) {
            Ok(()) if std::mem::take(&mut self.is_news) => Poll::Ready(Ok(())),
            Ok(()) => Poll::Pending,
            Err(e) => Poll::Ready(Err(e)),
        })
        .await
    }
}

fn next_of(stream: &mut MessageStream, cx: &mut std::task::Context<'_>) -> zbus::Result<Option<Message>> {
    match std::pin::Pin::new(stream).poll_next(cx) {
        Poll::Ready(Some(word)) => word.map(Some),
        Poll::Ready(None) => Err(zbus::Error::Failure("the bus is gone".into())),
        Poll::Pending => Ok(None),
    }
}

/// What it does in time, or an error that says it did not.
async fn in_time<T>(work: impl Future<Output = T>) -> zbus::Result<T> {
    tokio::time::timeout(LIMIT, work).await.map_err(|e| io::Error::from(e).into())
}

async fn follow(tell: &Sender<String>) -> zbus::Result<()> {
    let (bus, mut heard) = in_time(async {
        let bus = Connection::system().await?;
        // Both heard before the first question, so that no change is missed.
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        let owners = MessageStream::for_match_rule(rule.arg(0, LOCALE)?.build(), &bus, None).await?;
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(LOCALE)?.path(PATH)?.interface(PROPERTIES)?;
        let changes = MessageStream::for_match_rule(rule.member("PropertiesChanged")?.build(), &bus, None).await?;
        zbus::Result::Ok((bus, Heard { changes, owners, is_news: false, said: Vec::new() }))
    })
    .await??;
    let mut had = None;
    loop {
        let asked = bus.call_method(Some(LOCALE), PATH, Some(PROPERTIES), "GetAll", &(LOCALE,));
        match heard.during(in_time(asked)).await? {
            Ok(answer) => match answer.and_then(|answer| names_of(&answer)) {
                Ok((layout, variant)) => match keymap_of(&layout, &variant) {
                    Ok(keymap) => {
                        if had.as_ref() != Some(&keymap) {
                            had = Some(keymap.clone());
                            if tell.send(keymap).is_err() {
                                return Ok(());
                            }
                        }
                    }
                    Err(line) => heard.once(line),
                },
                Err(zbus::Error::MethodError(name, ..)) if matches!(name.as_str(), "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner") => {
                    heard.once(NOT_THERE);
                }
                Err(_) => heard.once(REFUSED),
            },
            Err(_) => heard.once(SILENT),
        }
        heard.during(tokio::time::sleep(PAUSE)).await?;
        heard.news().await?;
    }
}

/// The layout and the variant of an answer of `GetAll`.
fn names_of(answer: &Message) -> zbus::Result<(String, String)> {
    let mut all: HashMap<String, OwnedValue> = answer.body().deserialize()?;
    let mut text = |name: &str| -> zbus::Result<String> {
        let value = all.remove(name).ok_or_else(|| zbus::Error::Failure("a property is missing".into()))?;
        Ok(String::try_from(value)?)
    };
    Ok((text("X11Layout")?, text("X11Variant")?))
}

/// The first of a list's names, if it is one that may go to the keymap compiler
/// ("" too, which a variant may be).
fn first_of(list: &str) -> Option<&str> {
    let first = list.split(',').next().unwrap_or_default();
    (first.len() <= NAME && first.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).then_some(first)
}

/// The keymap of those names, or the line that says why there is none.
fn keymap_of(layouts: &str, variants: &str) -> Result<String, &'static str> {
    let (Some(layout), Some(variant)) = (first_of(layouts), first_of(variants)) else { return Err(UNUSABLE) };
    if layout.is_empty() {
        return Err(EMPTY);
    }
    let mut context = xkb::Context::new(xkb::CONTEXT_NO_DEFAULT_INCLUDES);
    // (What it would say holds the names.)
    context.set_log_level(xkb::LogLevel::Critical);
    context.include_path_append(Path::new(XKB));
    // "": the model and the rules of the environment, or the library's; no options of ours.
    let keymap = xkb::Keymap::new_from_names(&context, "", "", layout, variant, None, xkb::KEYMAP_COMPILE_NO_FLAGS);
    keymap.map(|k| k.get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1)).ok_or(UNKNOWN)
}

impl Comp {
    /// The seat types with `keymap` from now on. Every client is sent it, and what
    /// is held is pressed in it, so that its release lets it go.
    fn keymap_take(&mut self, keymap: String) {
        let keyboard = self.seat.get_keyboard().unwrap();
        // The library makes a new state, and what was locked (Caps Lock, Num Lock) is not in it.
        let SerializedMods { locked, .. } = keyboard.modifier_state().serialized;
        if let Err(e) = keyboard.set_keymap_from_string(self, keymap) {
            tracing::warn!("the computer's keymap is not taken: {e}");
            return;
        }
        let now = keyboard.modifier_state().serialized;
        keyboard.with_xkb_state(self, |mut xkb| xkb.set_modifier_mask(now.depressed, now.latched, locked & REAL, 0));
        tracing::info!("the keyboard types with the computer's layout");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_first_of_a_list_and_only_a_name() {
        assert_eq!(first_of("us,de"), Some("us"));
        assert_eq!(first_of("de"), Some("de"));
        assert_eq!(first_of(""), Some(""));
        assert_eq!(first_of(",intl"), Some(""));
        assert_eq!(first_of("mac_intl-2"), Some("mac_intl-2"));
        for other in ["../de", "de(x)", "d e", "de\n", "dé", "a/b", &"a".repeat(NAME + 1)] {
            assert_eq!(first_of(other), None, "{other:?}");
        }
        assert!(first_of(&"a".repeat(NAME)).is_some());
        assert_eq!(keymap_of("", ""), Err(EMPTY));
        assert_eq!(keymap_of("../de", ""), Err(UNUSABLE));
        assert_eq!(keymap_of("de", "x y"), Err(UNUSABLE));
    }
}
