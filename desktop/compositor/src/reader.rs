//! The keys of the screen reader (T2603): org.freedesktop.a11y.KeyboardMonitor on the session
//! bus, as libatspi 2.55 and later calls it for Orca. Written from the interface's description
//! and from those calls.
//!
//! - **Who may call** is settled in one place, [`is_the_reader`]: the process behind the caller's
//!   connection, by the pidfd the bus gives for it, is the main process of the unit
//!   `rouge-screen-reader.service` and stands in it, and that unit's files are the image's. No bus
//!   name says so. Everyone else gets one error, whatever the reason, and learns nothing of whether
//!   a reader is on. A registration ends as the caller goes, as the unit's main process changes,
//!   as the events for the reader are full, and with this service: its grabs and watches end at
//!   once, and a held key of its own stays only so that its release is swallowed.
//! - **Calls and the bus's signals are handled by one task**, in the order they came: one caller
//!   is checked at a time, a few wait, the rest are refused.
//! - **Nobody gets a key** while the screen is locked or a question for an administrator stands
//!   (`Comp::input_is_taken`); the grabs are in force again after it. At the sign-in screen and in
//!   setup nothing is served at all (main.rs). A release is told only where its press was, so
//!   that a key typed under the lock and let go after it says nothing.
//! - **Our own keys stay ours**: a key that the compositor acts on is never grabbed, only told to
//!   a reader that watches. With Command held, or where the key switches the typing language, the
//!   reader's modifiers and the lock keys are left alone; a lock key's grab counts only with no
//!   modifier held.
//! - **A grabbed key** goes to the reader and to no app. While a modifier of the reader's is held,
//!   every other key that is not a modifier is grabbed; Shift, Control and the rest go on, so that
//!   the reader is told that they are held.
//! - **A reader's modifier** is Caps Lock, Shift Lock, Insert or the keypad's, and nothing else: a
//!   reader that named Super would take every shortcut. Its press never reaches the seat, so that
//!   no lamp and no lock changes. Pressed and let go alone, and pressed again within the key repeat
//!   delay of that release, the second press goes on as any key (Caps Lock turns).
//! - **A key that is not grabbed** is looked up in a small list on the compositor's own thread and
//!   goes on in the same call; what the reader is told is put in a queue that a full bus cannot
//!   fill up, and nothing waits for the bus.
//! - A reader that hangs keeps its grabs until its events are full, which the bus's own buffer
//!   puts off: the person's way out is the shortcut that stops the reader's unit (to come).

use std::{
    collections::{HashMap, HashSet, VecDeque},
    future::{Future, poll_fn},
    os::fd::{AsFd, AsRawFd, BorrowedFd},
    pin::Pin,
    sync::Arc,
    task::Poll,
    thread,
    time::Duration,
};

use smithay::{
    input::keyboard::{Keysym, keysyms},
    reexports::calloop::{
        LoopHandle,
        channel::{Event, Sender, channel},
    },
};
use tokio::sync::mpsc;
use zbus::{
    Connection, MatchRule, MessageStream,
    export::futures_core::Stream,
    fdo::RequestNameFlags,
    message::{Message, Type},
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};

use crate::{state::Comp, test_hooks};

const NAME: &str = "org.freedesktop.a11y.Manager";
const PATH: &str = "/org/freedesktop/a11y/Manager";
const IFACE: &str = "org.freedesktop.a11y.KeyboardMonitor";
const UNIT: &str = "rouge-screen-reader.service";
/// The unit's object at the service manager (its name, escaped as the manager does it).
const UNIT_PATH: &str = "/org/freedesktop/systemd1/unit/rouge_2dscreen_2dreader_2eservice";
const BUS: &str = "org.freedesktop.DBus";
const SYSTEMD: &str = "org.freedesktop.systemd1";
const SERVICE: &str = "org.freedesktop.systemd1.Service";

/// How long the bus and the service manager have for an answer.
const LIMIT: Duration = Duration::from_secs(10);
/// So many events wait for the bus; past them they are dropped.
const WAITING: usize = 256;
/// So many connections are noted, and so many strokes and modifiers of each.
const CONNECTIONS: usize = 8;
const STROKES: usize = 512;
/// So many calls wait behind the one that is checked.
const CALLS: usize = 4;
const DOUBLE_US: u64 = crate::state::REPEAT_DELAY_MS as u64 * 1000;

const MODIFIERS: [u32; 4] = [keysyms::KEY_Caps_Lock, keysyms::KEY_Shift_Lock, keysyms::KEY_Insert, keysyms::KEY_KP_Insert];
const LOCKS: [u32; 4] = [keysyms::KEY_Caps_Lock, keysyms::KEY_Shift_Lock, keysyms::KEY_Num_Lock, keysyms::KEY_Scroll_Lock];
const GROUP_SWITCHES: [u32; 4] = [keysyms::KEY_ISO_Next_Group, keysyms::KEY_ISO_Prev_Group, keysyms::KEY_ISO_First_Group, keysyms::KEY_ISO_Last_Group];
/// Of the modifiers' bits: Caps Lock and Num Lock, and Command.
const LOCKED: u32 = 2 | 16;
const COMMAND: u32 = 64;

/// What one connection of the reader's asked for.
#[derive(Default)]
struct Client {
    grabs_all: bool,
    watches: bool,
    modifiers: Vec<u32>,
    /// A keysym and the modifiers it is grabbed with, exactly those.
    strokes: Vec<(u32, u32)>,
}

pub enum Change {
    GrabAll(bool),
    Watch(bool),
    Grabs(Vec<u32>, Vec<(u32, u32)>),
    Gone,
    /// The unit's main process is another, or the service ended: everyone is forgotten.
    AllGone,
}

/// A connection, by its name on the bus, and what it asks.
pub struct Told(String, Change);

struct Key {
    to: Vec<String>,
    body: (bool, u32, u32, u32, u16),
}

/// A key held that the seat was never shown.
struct Held {
    /// The reader's modifier that it is, while one who asked for it is there.
    modifier: Option<u32>,
    /// Another key was pressed while it was down, or it cannot be tapped.
    is_used: bool,
}

/// The compositor's side.
#[derive(Default)]
pub struct Reader {
    clients: HashMap<String, Client>,
    events: Option<mpsc::Sender<Key>>,
    held: HashMap<u32, Held>,
    /// The modifier that was last pressed and let go alone, and when it went up.
    tapped: Option<(u32, u64)>,
    /// The keys that are down, and who was told the press of each.
    told: HashMap<u32, Vec<String>>,
}

impl Reader {
    /// Nothing to do for any key.
    pub fn is_idle(&self) -> bool {
        self.clients.is_empty() && self.held.is_empty()
    }

    /// Nobody is told from here on of a key that was pressed before.
    pub fn hushes(&mut self) {
        self.told.clear();
    }

    /// The session pauses: no release of a key that is down will come.
    pub fn keys_up(&mut self) {
        self.held.clear();
        self.tapped = None;
        self.hushes();
    }

    fn grabs_all(&self) -> bool {
        self.clients.values().any(|c| c.grabs_all)
    }

    fn has_stroke(&self, syms: [u32; 2], modifiers: u32) -> bool {
        self.clients.values().flat_map(|c| &c.strokes).any(|(sym, with)| *with == modifiers && syms.contains(sym))
    }

    /// Whether a key that the compositor has no use for is the reader's.
    pub fn takes(&self, first: u32, sym: u32, modifiers: u32, is_modifier: bool) -> bool {
        self.grabs_all() || !is_modifier && (self.held.values().any(|h| h.modifier.is_some()) || self.has_stroke([first, sym], modifiers))
    }

    /// A key before the seat sees it: true where it is never to see it (a modifier of the reader's,
    /// or a lock's key that is grabbed). `first` is the key's first symbol, `sym` the one it says
    /// with `modifiers`. `may_take`: keys may go to the reader now.
    #[allow(clippy::too_many_arguments)]
    pub fn takes_first(&mut self, code: u32, first: u32, sym: u32, modifiers: u32, pressed: bool, time_us: u64, may_take: bool) -> bool {
        if !pressed {
            let Some(held) = self.held.remove(&code) else { return false };
            self.tapped = (!held.is_used).then_some((code, time_us));
            return true;
        }
        self.held.remove(&code);
        let tapped = self.tapped.take();
        self.held.values_mut().for_each(|h| h.is_used = true);
        // Command's keys and the switches of the layout are the compositor's.
        if !may_take || modifiers & COMMAND != 0 || GROUP_SWITCHES.contains(&sym) {
            return false;
        }
        let modifier = Some(first).filter(|m| MODIFIERS.contains(m) && self.clients.values().any(|c| c.modifiers.contains(m)));
        // (A grab of a lock's key is one with no modifiers; the locks that are on are none.)
        let is_lock = modifier.is_none()
            && LOCKS.contains(&first)
            && (self.grabs_all() || modifiers & !LOCKED == 0 && self.has_stroke([first, first], 0));
        if modifier.is_none() && !is_lock {
            return false;
        }
        let is_second = tapped.is_some_and(|(last, up)| last == code && time_us.saturating_sub(up) <= DOUBLE_US);
        if modifier.is_some() && is_second && !self.grabs_all() {
            return false;
        }
        self.held.insert(code, Held { modifier, is_used: is_lock });
        true
    }

    /// Tells a key: to who watches, and, of a grabbed one, to who grabs. A release goes to who was
    /// told the press.
    pub fn says(&mut self, code: u32, pressed: bool, sym: Keysym, modifiers: u32, is_taken: bool) {
        let to: Vec<String> = if pressed {
            let to: Vec<String> = self
                .clients
                .iter()
                .filter(|(_, c)| c.watches || is_taken && (c.grabs_all || !c.modifiers.is_empty() || !c.strokes.is_empty()))
                .map(|(name, _)| name.clone())
                .collect();
            self.told.insert(code, to.clone());
            to
        } else {
            self.told.remove(&code).unwrap_or_default()
        };
        if to.is_empty() {
            return;
        }
        let unichar = sym.key_char().map_or(0, u32::from);
        let Ok(keycode) = u16::try_from(code) else { return };
        let key = Key { to, body: (!pressed, modifiers, sym.raw(), unichar, keycode) };
        // Full: the reader does not take them. No key waits for it, and none is taken for it
        // until it asks again.
        if self.events.as_ref().is_some_and(|events| events.try_send(key).is_err()) {
            self.ends(None);
        }
    }

    /// The registration of `name` is over, or of everyone.
    fn ends(&mut self, name: Option<&str>) {
        match name {
            Some(name) => {
                self.clients.remove(name);
                self.told.values_mut().for_each(|to| to.retain(|t| t != name));
            }
            None => {
                self.clients.clear();
                self.told.clear();
            }
        }
        self.settles();
    }

    /// After what is asked for became less: a held key whose modifier nobody has any more stays
    /// only for its release, and no tap counts.
    fn settles(&mut self) {
        self.tapped = None;
        for held in self.held.values_mut() {
            if held.modifier.is_some_and(|m| !self.clients.values().any(|c| c.modifiers.contains(&m))) {
                *held = Held { modifier: None, is_used: true };
            }
        }
    }

    fn told_of(&mut self, Told(name, change): Told) {
        match change {
            Change::Gone => self.ends(Some(&name)),
            Change::AllGone => self.ends(None),
            Change::GrabAll(is_on) => self.clients.entry(name).or_default().grabs_all = is_on,
            Change::Watch(is_on) => self.clients.entry(name).or_default().watches = is_on,
            Change::Grabs(modifiers, strokes) => {
                // (libatspi also sends strokes with a modifier of the reader's own as a high bit. They
                // never match, and need not: those keys are grabbed by the modifier.)
                let client = self.clients.entry(name).or_default();
                (client.modifiers, client.strokes) = (modifiers, strokes);
                self.settles();
            }
        }
    }
}

/// Serve the interface from a thread of its own.
pub fn start(handle: &LoopHandle<'static, Comp>, reader: &mut Reader) -> Result<(), String> {
    let (tell, told) = channel();
    let heard = |event, _: &mut (), state: &mut Comp| {
        if let Event::Msg(told) = event {
            state.reader.told_of(told);
        }
    };
    handle.insert_source(told, heard).map_err(|e| e.to_string())?;
    let (events, keys) = mpsc::channel(WAITING);
    reader.events = Some(events);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    let serves = move || {
        // However the service ends, and also by a panic, the registrations end with it.
        let _last = Last(tell.clone());
        if let Err(e) = runtime.block_on(serve(tell, keys)) {
            tracing::warn!("no screen reader gets keys: {e}");
        }
    };
    thread::Builder::new().name("reader".into()).spawn(serves).map(drop).map_err(|e| e.to_string())
}

struct Last(Sender<Told>);

impl Drop for Last {
    fn drop(&mut self) {
        _ = self.0.send(Told(String::new(), Change::AllGone));
    }
}

/// Who was let in.
#[derive(Default)]
struct Noted {
    names: HashSet<String>,
    /// The unit's main process as they were let in.
    main: Option<u32>,
}

impl Noted {
    /// The unit's main process is `now`: true where that ends every registration.
    fn main_is(&mut self, now: u32) -> bool {
        let is_another = self.main.is_some_and(|was| was != now);
        if is_another {
            *self = Self::default();
        }
        is_another
    }

    /// Notes a caller of the main process `main`; false where there are enough.
    fn lets_in(&mut self, name: &str, main: u32) -> bool {
        if !self.names.contains(name) && self.names.len() >= CONNECTIONS {
            return false;
        }
        self.main = Some(main);
        self.names.insert(name.into());
        true
    }

    /// True where `name`, which left the bus, was let in.
    fn leaves(&mut self, name: &str) -> bool {
        self.names.remove(name)
    }
}

/// What a SetKeyGrabs asks, where it is within the bounds.
fn grabs_of(modifiers: Vec<u32>, strokes: Vec<(u32, u32)>) -> Option<Change> {
    if modifiers.len() > MODIFIERS.len() || strokes.len() > STROKES || strokes.iter().any(|(sym, _)| *sym == 0) {
        return None;
    }
    Some(Change::Grabs(modifiers.into_iter().filter(|m| MODIFIERS.contains(m)).collect(), strokes))
}

const DENIED: &str = "org.freedesktop.DBus.Error.AccessDenied";

/// What a method call asks, or the error it gets at once.
fn asked(call: &Message) -> Result<Change, &'static str> {
    let unknown = "org.freedesktop.DBus.Error.UnknownMethod";
    let header = call.header();
    if header.path().is_none_or(|p| p.as_str() != PATH) || header.interface().is_none_or(|i| i.as_str() != IFACE) {
        return Err(unknown);
    }
    match header.member().map(|m| m.as_str()) {
        Some("GrabKeyboard") => Ok(Change::GrabAll(true)),
        Some("UngrabKeyboard") => Ok(Change::GrabAll(false)),
        Some("WatchKeyboard") => Ok(Change::Watch(true)),
        Some("UnwatchKeyboard") => Ok(Change::Watch(false)),
        Some("SetKeyGrabs") => call.body().deserialize().ok().and_then(|(m, s)| grabs_of(m, s)).ok_or(DENIED),
        _ => Err(unknown),
    }
}

async fn answer(bus: &Connection, call: &Message, error: Option<&str>) {
    let header = call.header();
    let sent = match error {
        Some(error) => bus.reply_error(&header, error, &"not allowed").await,
        None => bus.reply(&header, &()).await,
    };
    if let Err(e) = sent {
        tracing::debug!("a caller gets no answer: {e}");
    }
}

/// The call whose caller is being checked, and what the bus said meanwhile.
struct Checking {
    call: Message,
    name: String,
    change: Change,
    main: Pin<Box<dyn Future<Output = Option<u32>>>>,
    mains: HashSet<u32>,
    is_gone: bool,
}

enum Heard {
    Unit(Message),
    Owner(Message),
    Call(Message),
    Checked(Option<u32>),
}

async fn serve(tell: Sender<Told>, mut keys: mpsc::Receiver<Key>) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    // All three before the name is taken, and so before anyone calls.
    let rule = MatchRule::builder().msg_type(Type::MethodCall).build();
    let mut calls = MessageStream::for_match_rule(rule, &bus, Some(64)).await?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
    let mut owners = MessageStream::for_match_rule(rule.arg(2, "")?.build(), &bus, Some(4096)).await?;
    // The unit's main process: the manager says when it changes, once it is asked to.
    let manager = Some("org.freedesktop.systemd1.Manager");
    within(bus.call_method(Some(SYSTEMD), "/org/freedesktop/systemd1", manager, "Subscribe", &()))
        .await
        .ok_or_else(|| zbus::Error::Failure("the service manager does not say what changes".into()))?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(SYSTEMD)?.interface("org.freedesktop.DBus.Properties")?.member("PropertiesChanged")?;
    let mut changes = MessageStream::for_match_rule(rule.path(UNIT_PATH)?.arg(0, SERVICE)?.build(), &bus, Some(4096)).await?;
    bus.request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into()).await?;
    let sends = bus.clone();
    tokio::spawn(async move {
        while let Some(key) = keys.recv().await {
            for to in &key.to {
                if let Err(e) = sends.emit_signal(Some(to.as_str()), PATH, IFACE, "KeyEvent", &key.body).await {
                    tracing::debug!("the reader is not told a key: {e}");
                }
            }
        }
    });
    let mut noted = Noted::default();
    let mut waiting: VecDeque<(Message, Change)> = VecDeque::new();
    let mut checking: Option<Checking> = None;
    loop {
        // Many signals at once must not hold back what the reader is told.
        tokio::task::yield_now().await;
        if checking.is_none()
            && let Some((call, change)) = waiting.pop_front()
        {
            // (No sender: no name to check, and it is refused.)
            let name = call.header().sender().map(ToString::to_string).unwrap_or_default();
            let (bus, caller) = (bus.clone(), name.clone());
            let main = Box::pin(async move { is_the_reader(&bus, &caller).await });
            checking = Some(Checking { call, name, change, main, mains: HashSet::new(), is_gone: false });
        }
        // The signals first: what the bus said before an answer of the check is heard before it.
        let next = poll_fn(|cx| {
            if let Poll::Ready(said) = Pin::new(&mut changes).poll_next(cx) {
                return Poll::Ready(said.map(|m| m.map(Heard::Unit)));
            }
            if let Poll::Ready(said) = Pin::new(&mut owners).poll_next(cx) {
                return Poll::Ready(said.map(|m| m.map(Heard::Owner)));
            }
            if let Poll::Ready(said) = Pin::new(&mut calls).poll_next(cx) {
                return Poll::Ready(said.map(|m| m.map(Heard::Call)));
            }
            match &mut checking {
                Some(checking) => checking.main.as_mut().poll(cx).map(|main| Some(Ok(Heard::Checked(main)))),
                None => Poll::Pending,
            }
        });
        let Some(heard) = next.await else { break };
        // (An error is the socket's, and its stream ends next.)
        let Ok(heard) = heard else { continue };
        match heard {
            Heard::Unit(message) => {
                // What cannot be read may have been a change.
                let now = match message.body().deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>() {
                    Ok((_, changed, unsaid)) => match changed.get("MainPID") {
                        Some(pid) => Some(u32::try_from(&**pid).unwrap_or(0)),
                        None => unsaid.iter().any(|p| p == "MainPID").then_some(0),
                    },
                    Err(_) => Some(0),
                };
                let Some(now) = now else { continue };
                if let Some(checking) = &mut checking {
                    checking.mains.insert(now);
                }
                if noted.main_is(now) {
                    _ = tell.send(Told(String::new(), Change::AllGone));
                }
            }
            Heard::Owner(message) => {
                let Ok((name, _, _)) = message.body().deserialize::<(String, String, String)>() else { continue };
                if let Some(checking) = &mut checking {
                    checking.is_gone |= checking.name == name;
                }
                if noted.leaves(&name) {
                    _ = tell.send(Told(name, Change::Gone));
                }
            }
            Heard::Call(call) => match asked(&call) {
                Ok(change) if waiting.len() < CALLS => waiting.push_back((call, change)),
                Ok(_) => answer(&bus, &call, Some(DENIED)).await,
                Err(error) => answer(&bus, &call, Some(error)).await,
            },
            Heard::Checked(main) => {
                let Some(Checking { call, name, change, mains, is_gone, .. }) = checking.take() else { continue };
                // Still there, and of the process that was checked.
                let main = main.filter(|main| !is_gone && mains.iter().all(|now| now == main));
                let is_in = main.is_some_and(|main| {
                    if noted.main_is(main) {
                        _ = tell.send(Told(String::new(), Change::AllGone));
                    }
                    noted.lets_in(&name, main) && tell.send(Told(name, change)).is_ok()
                });
                answer(&bus, &call, (!is_in).then_some(DENIED)).await;
            }
        }
    }
    // The bus is gone, and with it every caller.
    Err(zbus::Error::Failure("the session bus went".into()))
}

/// What came within `LIMIT`; None for an error too.
async fn within<T, E>(what: impl Future<Output = Result<T, E>>) -> Option<T> {
    tokio::time::timeout(LIMIT, what).await.ok()?.ok()
}

/// Whether the connection `name` is the screen reader's: then its unit's main process. This is
/// the one place that says so.
async fn is_the_reader(bus: &Connection, name: &str) -> Option<u32> {
    let answer = within(bus.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetConnectionCredentials", &name)).await?;
    let credentials = answer.body().deserialize::<HashMap<String, OwnedValue>>().ok()?;
    // No pidfd, no answer: a process's number may name another by the time it is read.
    let Value::Fd(process) = &**credentials.get("ProcessFD")? else { return None };
    if !is_in_the_unit(process.as_fd()) {
        return None;
    }
    let main = the_images_unit(bus).await?;
    // Read after `main` was: a process that the pidfd still gives a number has had it all along.
    (main != 0 && pid_of(process.as_fd()) == Some(main)).then_some(main)
}

fn is_in_the_unit(process: BorrowedFd<'_>) -> bool {
    // SAFETY: no arguments, no failure.
    let uid = unsafe { libc::getuid() };
    is_stand_in(process) || rouge_peer::is_in_user_unit(process, uid, UNIT)
}

/// The number of the process of a pidfd; None once it has ended.
fn pid_of(process: BorrowedFd<'_>) -> Option<u32> {
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", process.as_raw_fd())).ok()?;
    info.lines().find_map(|l| l.strip_prefix("Pid:"))?.trim().parse().ok()
}

/// The check's stand-in (a test build alone): a process whose number is in the named file counts
/// as one in the unit, as no check can make a unit where there is no service manager.
fn is_stand_in(process: BorrowedFd<'_>) -> bool {
    test_hooks::var_os(test_hooks::Hook::ReaderPid)
        .and_then(|file| std::fs::read_to_string(file).ok())
        .is_some_and(|wanted| pid_of(process).is_some_and(|pid| wanted.split_whitespace().any(|w| w.parse() == Ok(pid))))
}

/// The unit's main process, where every file the person's manager made the unit from is
/// under /usr: a unit or a drop-in in the person's own folders, or made at run time, is not the
/// system's reader.
async fn the_images_unit(bus: &Connection) -> Option<u32> {
    let manager = "org.freedesktop.systemd1.Manager";
    let unit = within(bus.call_method(Some(SYSTEMD), "/org/freedesktop/systemd1", Some(manager), "GetUnit", &UNIT)).await?;
    let unit: OwnedObjectPath = unit.body().deserialize().ok()?;
    let property = async |of: &str, property: &str| {
        let answer = within(bus.call_method(Some(SYSTEMD), &unit, Some("org.freedesktop.DBus.Properties"), "Get", &(of, property))).await?;
        answer.body().deserialize::<OwnedValue>().ok()
    };
    let fragment = String::try_from(property("org.freedesktop.systemd1.Unit", "FragmentPath").await?).ok()?;
    let drop_ins = Vec::<String>::try_from(property("org.freedesktop.systemd1.Unit", "DropInPaths").await?).ok()?;
    let is_the_images = |file: &String| file.starts_with("/usr/") && !file.split('/').any(|part| part == "..");
    if !(is_the_images(&fragment) && drop_ins.iter().all(is_the_images)) {
        return None;
    }
    u32::try_from(property(SERVICE, "MainPID").await?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSERT: u32 = keysyms::KEY_Insert;
    const CAPS: u32 = keysyms::KEY_Caps_Lock;
    const A: u32 = keysyms::KEY_a;

    fn reader(room: usize) -> (Reader, mpsc::Receiver<Key>) {
        let (events, keys) = mpsc::channel(room);
        let mut reader = Reader { events: Some(events), ..Reader::default() };
        reader.told_of(Told(":1".into(), Change::Grabs(vec![INSERT, CAPS], vec![])));
        (reader, keys)
    }

    fn down(reader: &mut Reader, code: u32, sym: u32, modifiers: u32) -> bool {
        reader.takes_first(code, sym, sym, modifiers, true, 0, true)
    }

    fn up(reader: &mut Reader, code: u32) -> bool {
        reader.takes_first(code, 0, 0, 0, false, 0, true)
    }

    #[test]
    fn a_registration_ends_at_once() {
        for end in [Change::Gone, Change::AllGone, Change::Grabs(vec![], vec![])] {
            let (mut r, _keys) = reader(8);
            assert!(down(&mut r, 1, INSERT, 0));
            r.told_of(Told(":1".into(), end));
            assert!(!down(&mut r, 2, A, 0) && !r.takes(A, A, 0, false), "a key is taken for nobody");
            // Its release alone is still swallowed (a keyboard that goes says it too).
            assert!(up(&mut r, 1) && r.held.is_empty());
        }
    }

    #[test]
    fn a_tap_ends_with_its_registration() {
        let (mut r, _keys) = reader(8);
        assert!(down(&mut r, 1, CAPS, 0) && up(&mut r, 1));
        r.told_of(Told(":1".into(), Change::Gone));
        r.told_of(Told(":2".into(), Change::Grabs(vec![CAPS], vec![])));
        assert!(down(&mut r, 1, CAPS, 0), "a tap of before counts");
    }

    #[test]
    fn a_release_goes_to_who_was_told_the_press() {
        let (mut r, mut keys) = reader(8);
        r.says(9, true, Keysym::new(A), 0, false);
        r.told_of(Told(":1".into(), Change::Watch(true)));
        r.says(9, false, Keysym::new(A), 0, false);
        assert!(keys.try_recv().is_err(), "a release is told whose press was not");
    }

    #[test]
    fn what_is_asked_is_bounded() {
        assert!(grabs_of(vec![CAPS; 5], vec![]).is_none());
        assert!(grabs_of(vec![], vec![(A, 0); STROKES + 1]).is_none());
        assert!(grabs_of(vec![], vec![(0, 0)]).is_none());
        assert!(matches!(grabs_of(vec![keysyms::KEY_Super_L, CAPS], vec![(A, 0); STROKES]), Some(Change::Grabs(m, _)) if m == [CAPS]));
        let mut noted = Noted::default();
        assert!((0..CONNECTIONS).all(|i| noted.lets_in(&i.to_string(), 7)));
        assert!(!noted.lets_in("more", 7) && noted.lets_in("0", 7), "connections are not bounded");
        assert!(!noted.leaves("more"), "one that was not let in is reported");
        assert!(noted.leaves("0"));
    }

    #[test]
    fn our_own_keys_are_left_alone() {
        let (mut r, _keys) = reader(8);
        r.told_of(Told(":1".into(), Change::Grabs(vec![INSERT], vec![(CAPS, 0)])));
        assert!(!down(&mut r, 1, INSERT, COMMAND), "Command's key is taken");
        assert!(!r.takes_first(1, INSERT, keysyms::KEY_ISO_Next_Group, 1, true, 0, true), "a switch of the layout is taken");
        assert!(!down(&mut r, 2, CAPS, 1), "a lock's key is taken with Shift");
        assert!(down(&mut r, 2, CAPS, LOCKED) && up(&mut r, 2));
        // Shift, Control and Alt held: the reader's modifier stays its own.
        assert!(down(&mut r, 1, INSERT, 1 | 4 | 8));
    }

    #[test]
    fn a_full_queue_ends_every_registration() {
        let (mut r, _keys) = reader(1);
        assert!(down(&mut r, 1, INSERT, 0));
        r.says(1, true, Keysym::new(INSERT), 0, true);
        r.says(9, true, Keysym::new(A), 0, true);
        assert!(r.clients.is_empty() && !r.takes(A, A, 0, false), "a reader that takes nothing keeps its grabs");
        assert!(up(&mut r, 1));
    }
}
