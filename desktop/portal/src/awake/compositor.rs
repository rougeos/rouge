//! What the compositor is told: which apps ask to keep the screen on (`rouge_awake_v1`,
//! desktop/compositor/protocols/). It has the rule and the list, and nothing comes back.
//!
//! - **The few messages of Wayland that this takes are written here.** There is no surface, no file
//!   and no input in them, and a library for the rest would be ten more crates in this program.
//! - **It says what is, not what happened.** The list is compared with what was said last, some of it
//!   at a time, and the next part waits until the compositor has read this one. So an app that asks and
//!   ends without rest fills no queue, and a compositor that hangs holds up nothing but this.
//! - **When the connection ends** the compositor has dropped all of it. A new one is made, and the
//!   list is said again (docs/screen-on.md, section 2). One that hangs loses its connection too: what
//!   it was told may be over, and another one may have its place.
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::future::poll_fn;
use std::io;
use std::path::PathBuf;
use std::pin::pin;
use std::task::Poll;
use std::time::Duration;

use tokio::net::UnixStream;
use tokio::sync::watch;
use zbus::Connection;
use zbus::zvariant::Value;

use crate::say;

const MANAGER: &str = "rouge_awake_manager_v1";
/// Between two tries to connect.
const AGAIN_IN: Duration = Duration::from_secs(2);
/// How long the person's service manager may take to say what the compositor's socket is called.
const MANAGERS_ANSWER: Duration = Duration::from_secs(5);
/// How long the compositor may take to read what it was told.
const STILL: Duration = Duration::from_secs(5);
/// How much is said before the compositor is waited for: some 10 KB, which a socket holds.
const AT_ONCE: usize = 32;

/// Objects of the protocol's own, and the numbers of their requests and events.
const DISPLAY: u32 = 1;
const SYNC: u16 = 0;
const GET_REGISTRY: u16 = 1;
const ERROR: u16 = 0;
const DELETE_ID: u16 = 1;
const REGISTRY: u32 = 2;
const BIND: u16 = 0;
const GLOBAL: u16 = 0;
/// Of the manager, and of what it makes.
const ASK: u16 = 1;
const DESTROY: u16 = 0;

/// Keeps the compositor told of `apps`, for as long as anyone may change them. It connects when the
/// first of them asks. Says why it ended.
pub async fn tell(bus: Connection, mut apps: watch::Receiver<BTreeSet<String>>) -> String {
    let mut last = String::new();
    while apps.wait_for(|apps| !apps.is_empty()).await.is_ok() {
        let ended = match Compositor::connect(&bus).await {
            Ok(mut compositor) => {
                let ended = compositor.follow(&mut apps).await;
                if compositor.has_heard {
                    last.clear();
                }
                ended
            }
            Err(error) => Err(error),
        };
        let Err(why) = ended.map_err(|error| error.to_string()) else { break };
        // The same trouble again is not said again, until a compositor has heard all of it.
        if why != last {
            say(format_args!("no app can keep the screen on through the portal: {why}"));
            last = why;
        }
        tokio::time::sleep(AGAIN_IN).await;
    }
    "nobody says any more which apps keep the screen on".into()
}

/// The compositor's socket. The person's service manager knows its name. This program may have been
/// started before the session was there, and its own environment is from then; so that is asked only
/// where there is no such manager.
async fn socket(bus: &Connection) -> Option<PathBuf> {
    let question = ("org.freedesktop.systemd1.Manager", "Environment");
    let answer = bus.call_method(Some("org.freedesktop.systemd1"), "/org/freedesktop/systemd1", Some("org.freedesktop.DBus.Properties"), "Get", &question);
    let name: PathBuf = match tokio::time::timeout(MANAGERS_ANSWER, answer).await {
        Ok(Ok(answer)) => display(answer.body().deserialize::<Value<'_>>().ok()?.try_into().ok()?)?.into(),
        _ => std::env::var_os("WAYLAND_DISPLAY").filter(|name| !name.is_empty())?.into(),
    };
    place(name, std::env::var_os("XDG_RUNTIME_DIR"))
}

/// A name that is a whole path is the place already.
fn place(name: PathBuf, folder: Option<OsString>) -> Option<PathBuf> {
    if name.is_absolute() { Some(name) } else { Some(PathBuf::from(folder?).join(name)) }
}

/// The display's name in an environment.
fn display(environment: Vec<String>) -> Option<String> {
    environment.iter().find_map(|line| line.strip_prefix("WAYLAND_DISPLAY=")).filter(|name| !name.is_empty()).map(Into::into)
}

struct Compositor {
    wire: Wire,
    manager: u32,
    /// What it was told, by app.
    said: BTreeMap<String, u32>,
    /// It has read all there was to say, once.
    has_heard: bool,
}

impl Compositor {
    async fn connect(bus: &Connection) -> io::Result<Self> {
        let (wire, manager) = Wire::connect(bus, MANAGER, 1).await?;
        Ok(Self { wire, manager, said: BTreeMap::new(), has_heard: false })
    }

    /// Returns without an error when nobody can change the apps any more.
    async fn follow(&mut self, apps: &mut watch::Receiver<BTreeSet<String>>) -> io::Result<()> {
        loop {
            let (over, new) = differences(&self.said, &apps.borrow_and_update());
            if over.is_empty() && new.is_empty() {
                self.has_heard = true;
                let is_watched = {
                    let (mut changed, mut heard) = (pin!(apps.changed()), pin!(self.wire.hear()));
                    poll_fn(|context| match (changed.as_mut().poll(context), heard.as_mut().poll(context)) {
                        (_, Poll::Ready(Err(error))) => Poll::Ready(Err(error)),
                        (Poll::Ready(changed), _) => Poll::Ready(Ok(changed.is_ok())),
                        (_, Poll::Ready(Ok(()))) => Poll::Ready(Ok(true)),
                        _ => Poll::Pending,
                    })
                    .await?
                };
                if !is_watched {
                    return Ok(());
                }
                self.wire.events()?;
                continue;
            }
            for app in over {
                if let Some(object) = self.said.remove(&app) {
                    self.wire.write(object, DESTROY, &[]);
                }
            }
            for app in new {
                let object = self.wire.ids.take();
                self.wire.write(self.manager, ASK, &[Word::Number(object), Word::Text(&app)]);
                self.said.insert(app, object);
            }
            self.wire.settle().await?;
        }
    }
}

/// Some of what is said and holds no longer, and some of what is still to be said.
fn differences(said: &BTreeMap<String, u32>, apps: &BTreeSet<String>) -> (Vec<String>, Vec<String>) {
    let over = said.keys().filter(|app| !apps.contains(*app)).take(AT_ONCE).cloned().collect();
    (over, apps.iter().filter(|app| !said.contains_key(*app)).take(AT_ONCE).cloned().collect())
}

/// The numbers of objects. One is used again only once the compositor has said that it is free.
pub(crate) struct Ids {
    next: u32,
    free: Vec<u32>,
}

impl Ids {
    pub(crate) fn take(&mut self) -> u32 {
        self.free.pop().unwrap_or_else(|| {
            let id = self.next;
            self.next = id.saturating_add(1);
            id
        })
    }
}

pub(crate) enum Word<'a> {
    Number(u32),
    Text(&'a str),
}

/// The socket, with what was read of it and not yet understood, and what is still to be written.
pub(crate) struct Wire {
    stream: UnixStream,
    read: Vec<u8>,
    written: Vec<u8>,
    pub(crate) ids: Ids,
    /// The global that is looked for, and its name in the registry.
    wanted: &'static str,
    manager: Option<u32>,
    /// An object whose events are kept: the last one, with its number and its words.
    pub(crate) watched: Option<u32>,
    pub(crate) heard: Option<(u16, Vec<u8>)>,
}

impl Wire {
    fn new(stream: UnixStream, wanted: &'static str) -> Self {
        Self { stream, read: Vec::new(), written: Vec::new(), ids: Ids { next: 3, free: Vec::new() }, wanted, manager: None, watched: None, heard: None }
    }

    /// Connects to the compositor and binds its global of the name `wanted`, whose object is returned too.
    pub(crate) async fn connect(bus: &Connection, wanted: &'static str, version: u32) -> io::Result<(Self, u32)> {
        let socket = socket(bus).await.ok_or_else(|| io::Error::other("the session has no compositor"))?;
        let mut wire = Self::new(UnixStream::connect(socket).await?, wanted);
        wire.write(DISPLAY, GET_REGISTRY, &[Word::Number(REGISTRY)]);
        wire.settle().await?;
        let name = wire.manager.ok_or_else(|| io::Error::other(format!("the compositor does not offer {wanted}")))?;
        let manager = wire.ids.take();
        wire.write(REGISTRY, BIND, &[Word::Number(name), Word::Text(wanted), Word::Number(version), Word::Number(manager)]);
        wire.settle().await?;
        Ok((wire, manager))
    }

    pub(crate) fn write(&mut self, object: u32, request: u16, words: &[Word<'_>]) {
        let mut body = Vec::new();
        for word in words {
            match word {
                Word::Number(number) => body.extend(number.to_ne_bytes()),
                // Its length counts the zero at its end, and it is filled up to a multiple of 4.
                Word::Text(text) => {
                    let size = text.len().saturating_add(1);
                    body.extend(u32::try_from(size).unwrap_or(u32::MAX).to_ne_bytes());
                    body.extend(text.as_bytes());
                    body.push(0);
                    body.resize(body.len().next_multiple_of(4), 0);
                }
            }
        }
        // (No text here is over 255 bytes.)
        let size = u16::try_from(body.len().saturating_add(8)).unwrap_or(u16::MAX);
        self.written.extend(object.to_ne_bytes());
        self.written.extend((u32::from(size) << 16 | u32::from(request)).to_ne_bytes());
        self.written.extend(body);
    }

    /// Everything is written, and the compositor has done it. One that stands still is given up.
    pub(crate) async fn settle(&mut self) -> io::Result<()> {
        tokio::time::timeout(STILL, self.exchange()).await.unwrap_or_else(|_| Err(io::Error::new(io::ErrorKind::TimedOut, "the compositor does not answer")))
    }

    async fn exchange(&mut self) -> io::Result<()> {
        let callback = self.ids.take();
        self.write(DISPLAY, SYNC, &[Word::Number(callback)]);
        while !self.written.is_empty() {
            self.stream.writable().await?;
            match self.stream.try_write(&self.written) {
                Ok(size) => drop(self.written.drain(..size)),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => return Err(error),
            }
        }
        // The number of a callback is free once it was called.
        while !self.events()?.contains(&callback) {
            self.hear().await?;
        }
        Ok(())
    }

    /// Some more of what the compositor says. Given up half way, it has lost nothing.
    async fn hear(&mut self) -> io::Result<()> {
        loop {
            self.stream.readable().await?;
            let mut buffer = [0; 4096];
            match self.stream.try_read(&mut buffer) {
                Ok(0) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the compositor ended the connection")),
                Ok(size) => {
                    self.read.extend(buffer.iter().take(size));
                    return Ok(());
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => return Err(error),
            }
        }
    }

    /// The events that are here whole. Returns the numbers that became free.
    fn events(&mut self) -> io::Result<Vec<u32>> {
        let mut freed = Vec::new();
        loop {
            let mut rest = self.read.as_slice();
            let (Some(object), Some(second)) = (number(&mut rest), number(&mut rest)) else { break };
            let [event, size] = [second & 0xffff, second >> 16];
            let size = usize::try_from(size).unwrap_or_default();
            if size < 8 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "the compositor's words are not Wayland's"));
            }
            let Some(mut body) = self.read.get(8..size) else { break };
            match (object, u16::try_from(event).unwrap_or(u16::MAX)) {
                (DISPLAY, ERROR) => {
                    let (object, code) = (number(&mut body), number(&mut body));
                    return Err(io::Error::other(format!("the compositor refuses object {}: error {}", object.unwrap_or_default(), code.unwrap_or_default())));
                }
                (DISPLAY, DELETE_ID) => freed.extend(number(&mut body)),
                (REGISTRY, GLOBAL) => {
                    let name = number(&mut body);
                    if text(&mut body).is_some_and(|interface| interface == self.wanted.as_bytes()) {
                        self.manager = name;
                    }
                }
                (object, event) if self.watched == Some(object) => self.heard = Some((event, body.to_vec())),
                _ => {}
            }
            self.read.drain(..size);
        }
        self.ids.free.extend(&freed);
        Ok(freed)
    }
}

fn number(bytes: &mut &[u8]) -> Option<u32> {
    let (first, rest) = bytes.split_first_chunk::<4>()?;
    *bytes = rest;
    Some(u32::from_ne_bytes(*first))
}

/// Without the zero at its end.
pub(crate) fn text<'a>(bytes: &mut &'a [u8]) -> Option<&'a [u8]> {
    let size = usize::try_from(number(bytes)?).ok()?;
    bytes.get(..size.checked_sub(1)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wire() -> (Wire, std::os::unix::net::UnixStream) {
        let (ours, theirs) = std::os::unix::net::UnixStream::pair().expect("a pair");
        ours.set_nonblocking(true).expect("a socket");
        (Wire::new(UnixStream::from_std(ours).expect("a socket"), MANAGER), theirs)
    }

    fn within<T>(test: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime").block_on(test)
    }

    #[test]
    fn a_message_has_its_size_and_a_text_is_filled_up() {
        within(async {
            let (mut wire, _theirs) = wire();
            for (app, size) in [("a.b", 20), ("a.bc", 24), ("a.bcdef", 24)] {
                wire.written.clear();
                wire.write(4, ASK, &[Word::Number(5), Word::Text(app)]);
                assert_eq!(wire.written.len(), size, "{app}");
                let mut bytes = wire.written.as_slice();
                let head: Vec<_> = (0..4).filter_map(|_| number(&mut bytes)).collect();
                assert_eq!(head, [4, (size as u32) << 16 | 1, 5, app.len() as u32 + 1]);
                assert!(bytes.starts_with(app.as_bytes()) && bytes[app.len()..].iter().all(|byte| *byte == 0));
            }
        });
    }

    #[test]
    fn events_are_read_whole_however_they_come() {
        within(async {
            let mut said = Vec::new();
            for (object, event, words) in [
                (REGISTRY, GLOBAL, vec![Word::Number(7), Word::Text("wl_compositor"), Word::Number(6)]),
                (REGISTRY, GLOBAL, vec![Word::Number(9), Word::Text(MANAGER), Word::Number(1)]),
                (77, 3, vec![]),
                (DISPLAY, DELETE_ID, vec![Word::Number(3)]),
            ] {
                let (mut other, _theirs) = wire();
                other.write(object, event, &words);
                said.extend(other.written);
            }
            for part in 1..said.len() {
                let (mut wire, _theirs) = wire();
                let mut freed = Vec::new();
                for bytes in said.chunks(part) {
                    wire.read.extend(bytes);
                    freed.extend(wire.events().expect("events"));
                }
                assert_eq!((wire.manager, freed, wire.read.len()), (Some(9), vec![3], 0), "{part} bytes at a time");
                assert_eq!([wire.ids.take(), wire.ids.take()], [3, 3], "the free one, and then the next");
            }
        });
    }

    #[test]
    fn what_is_no_event_ends_it() {
        within(async {
            for bytes in [[0_u32, 0].map(u32::to_ne_bytes).concat(), [1_u32, 7 << 16].map(u32::to_ne_bytes).concat(), [DISPLAY, 20 << 16, 4, 1, 0].map(u32::to_ne_bytes).concat()] {
                let (mut wire, _theirs) = wire();
                wire.read = bytes;
                assert!(wire.events().is_err());
            }
            // A size that is still to come is waited for; a text longer than its message is none.
            let (mut wire, _theirs) = wire();
            wire.read = [REGISTRY, 16 << 16].map(u32::to_ne_bytes).concat();
            assert!(wire.events().is_ok_and(|freed| freed.is_empty()) && wire.read.len() == 8);
            wire.read.extend([5_u32, 4000].map(u32::to_ne_bytes).concat());
            assert!(wire.events().is_ok() && wire.manager.is_none() && wire.read.is_empty());
        });
    }

    #[test]
    fn the_display_is_named_in_the_managers_environment() {
        let named = |lines: &[&str]| display(lines.iter().map(ToString::to_string).collect());
        assert_eq!(named(&["LANG=C", "WAYLAND_DISPLAY=wayland-1", "X=WAYLAND_DISPLAY=a"]).as_deref(), Some("wayland-1"));
        assert_eq!([named(&[]), named(&["WAYLAND_DISPLAY="]), named(&["OLD_WAYLAND_DISPLAY=wayland-1"])], [None, None, None]);
    }

    #[test]
    fn a_whole_path_needs_no_folder() {
        let at = |name: &str, folder: Option<&str>| place(name.into(), folder.map(Into::into));
        assert_eq!(at("wayland-1", Some("/run/user/1000")), Some("/run/user/1000/wayland-1".into()));
        assert_eq!(at("/run/wl", Some("/run/user/1000")), Some("/run/wl".into()));
        assert_eq!([at("/run/wl", None), at("wayland-1", None)], [Some("/run/wl".into()), None]);
    }

    #[test]
    fn only_what_differs_is_said_and_not_all_at_once() {
        let said: BTreeMap<String, u32> = ["a.a", "b.b"].into_iter().zip(5..).map(|(app, id)| (app.into(), id)).collect();
        let apps: BTreeSet<String> = ["b.b", "c.c"].map(String::from).into();
        assert_eq!(differences(&said, &apps), (vec!["a.a".into()], vec!["c.c".into()]));
        let many: BTreeSet<String> = (0..1000).map(|n| format!("a.a{n}")).collect();
        assert_eq!(differences(&BTreeMap::new(), &many).1.len(), AT_ONCE);
    }
}
