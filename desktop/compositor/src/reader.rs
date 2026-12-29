//! The keys of the screen reader (T2603): org.freedesktop.a11y.KeyboardMonitor on the session
//! bus, as libatspi 2.55 and later calls it for Orca. Written from the interface's description
//! and from those calls.
//!
//! - **Who may call** is settled in one place, [`is_the_reader`]: the process behind the caller's
//!   connection, by the pidfd the bus gives for it, is the main process of the unit
//!   `rouge-screen-reader.service` and stands in it, and that unit's files are the image's. No bus
//!   name says so. Everyone else gets one error, whatever the reason, and learns nothing of whether
//!   a reader is on. What was asked is forgotten as the caller goes, and as the unit's main process
//!   changes.
//! - **Nobody gets a key** while the screen is locked or a question for an administrator stands
//!   (`Comp::input_is_taken`); the grabs are in force again after it. At the sign-in screen and in
//!   setup nothing is served at all (main.rs). A release is told only where its press was, so
//!   that a key typed under the lock and let go after it says nothing.
//! - **Our own keys stay ours**: a key that the compositor acts on is never grabbed, only told to
//!   a reader that watches.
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

use std::{
    collections::HashMap,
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
use tokio::sync::{Mutex, mpsc};
use zbus::{
    Connection, MatchRule, MessageStream,
    export::futures_core::Stream,
    fdo::{self, RequestNameFlags},
    message::{Header, Type},
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};

use crate::{state::Comp, test_hooks};

const NAME: &str = "org.freedesktop.a11y.Manager";
const PATH: &str = "/org/freedesktop/a11y/Manager";
const IFACE: &str = "org.freedesktop.a11y.KeyboardMonitor";
const UNIT: &str = "rouge-screen-reader.service";
const BUS: &str = "org.freedesktop.DBus";
const SYSTEMD: &str = "org.freedesktop.systemd1";
const SERVICE: &str = "org.freedesktop.systemd1.Service";

/// How long the bus and the service manager have for an answer.
const LIMIT: Duration = Duration::from_secs(10);
/// So many events wait for the bus; past them they are dropped.
const WAITING: usize = 256;
const DOUBLE_US: u64 = crate::state::REPEAT_DELAY_MS as u64 * 1000;

const MODIFIERS: [u32; 4] = [keysyms::KEY_Caps_Lock, keysyms::KEY_Shift_Lock, keysyms::KEY_Insert, keysyms::KEY_KP_Insert];
const LOCKS: [u32; 4] = [keysyms::KEY_Caps_Lock, keysyms::KEY_Shift_Lock, keysyms::KEY_Num_Lock, keysyms::KEY_Scroll_Lock];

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
    /// The unit's main process is another: everyone is forgotten.
    Restarted,
}

/// A connection, by its name on the bus, and what it asks.
pub struct Told(String, Change);

struct Key {
    to: Vec<String>,
    body: (bool, u32, u32, u32, u16),
}

/// A key held that the seat was never shown.
struct Held {
    is_modifier: bool,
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
    /// The keys whose press was told, and whether each was grabbed.
    told: HashMap<u32, bool>,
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
        self.grabs_all() || !is_modifier && (self.held.values().any(|h| h.is_modifier) || self.has_stroke([first, sym], modifiers))
    }

    /// A key before the seat sees it: true where it is never to see it (a modifier of the reader's,
    /// or a lock's key that is grabbed). `may_take`: keys may go to the reader now.
    pub fn takes_first(&mut self, code: u32, first: u32, pressed: bool, time_us: u64, may_take: bool) -> bool {
        if !pressed {
            let Some(held) = self.held.remove(&code) else { return false };
            self.tapped = (!held.is_used).then_some((code, time_us));
            return true;
        }
        self.held.remove(&code);
        let tapped = self.tapped.take();
        self.held.values_mut().for_each(|h| h.is_used = true);
        if !may_take {
            return false;
        }
        let is_modifier = MODIFIERS.contains(&first) && self.clients.values().any(|c| c.modifiers.contains(&first));
        // (Lock keys are asked with no modifiers: a grab of one with others is not heeded here.)
        let is_lock = !is_modifier && LOCKS.contains(&first) && (self.grabs_all() || self.has_stroke([first, first], 0));
        if !is_modifier && !is_lock {
            return false;
        }
        let is_second = tapped.is_some_and(|(last, up)| last == code && time_us.saturating_sub(up) <= DOUBLE_US);
        if is_modifier && is_second && !self.grabs_all() {
            return false;
        }
        self.held.insert(code, Held { is_modifier, is_used: is_lock });
        true
    }

    /// Tells a key: to who watches, and, of a grabbed one, to who grabs.
    pub fn says(&mut self, code: u32, pressed: bool, sym: Keysym, modifiers: u32, is_taken: bool) {
        let is_taken = if pressed {
            self.told.insert(code, is_taken);
            is_taken
        } else {
            let Some(was) = self.told.remove(&code) else { return };
            was
        };
        let to: Vec<String> = self
            .clients
            .iter()
            .filter(|(_, c)| c.watches || is_taken && (c.grabs_all || !c.modifiers.is_empty() || !c.strokes.is_empty()))
            .map(|(name, _)| name.clone())
            .collect();
        if to.is_empty() {
            return;
        }
        let unichar = sym.key_char().map_or(0, u32::from);
        let Ok(keycode) = u16::try_from(code) else { return };
        if let Some(events) = &self.events {
            // Full: the reader does not take them, and no key waits for it.
            _ = events.try_send(Key { to, body: (!pressed, modifiers, sym.raw(), unichar, keycode) });
        }
    }

    fn told_of(&mut self, Told(name, change): Told) {
        if matches!(change, Change::Restarted) {
            self.clients.clear();
        } else if matches!(change, Change::Gone) {
            self.clients.remove(&name);
        } else {
            let client = self.clients.entry(name).or_default();
            match change {
                Change::GrabAll(is_on) => client.grabs_all = is_on,
                Change::Watch(is_on) => client.watches = is_on,
                // (libatspi also sends strokes with a modifier of the reader's own as a high bit. They
                // never match, and need not: those keys are grabbed by the modifier.)
                Change::Grabs(modifiers, strokes) => (client.modifiers, client.strokes) = (modifiers, strokes),
                Change::Gone | Change::Restarted => {}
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
        if let Err(e) = runtime.block_on(serve(tell, keys)) {
            tracing::info!("no screen reader gets keys: {e}");
        }
    };
    thread::Builder::new().name("reader".into()).spawn(serves).map(drop).map_err(|e| e.to_string())
}

async fn serve(tell: Sender<Told>, mut keys: mpsc::Receiver<Key>) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    let turn = Turn::default();
    // Before anyone can be let in: who leaves.
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
    let mut owners = MessageStream::for_match_rule(rule.arg(2, "")?.build(), &bus, Some(4096)).await?;
    // The unit's main process: the manager says when it changes, once it is asked to.
    _ = within(bus.call_method(Some(SYSTEMD), "/org/freedesktop/systemd1", Some("org.freedesktop.systemd1.Manager"), "Subscribe", &())).await;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(SYSTEMD)?.interface("org.freedesktop.DBus.Properties")?.member("PropertiesChanged")?;
    let mut changes = MessageStream::for_match_rule(rule.arg(0, SERVICE)?.build(), &bus, Some(4096)).await?;
    bus.object_server().at(PATH, Monitor { tell: tell.clone(), turn: turn.clone() }).await?;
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
    loop {
        let next = poll_fn(|cx| {
            if let Poll::Ready(change) = Pin::new(&mut changes).poll_next(cx) {
                return Poll::Ready(change.map(|c| (true, c)));
            }
            Pin::new(&mut owners).poll_next(cx).map(|owner| owner.map(|o| (false, o)))
        });
        let Some((is_of_the_unit, message)) = next.await else { break };
        let message = message?;
        if is_of_the_unit {
            let (_, changed, _): (String, HashMap<String, OwnedValue>, Vec<String>) = message.body().deserialize()?;
            let Some(now) = changed.get("MainPID").and_then(|pid| u32::try_from(&**pid).ok()) else { continue };
            let mut main = turn.lock().await;
            if main.as_ref().is_some_and(|(unit, was)| *was != now && message.header().path().is_some_and(|path| path.as_str() == unit.as_str())) {
                *main = None;
                _ = tell.send(Told(String::new(), Change::Restarted));
            }
        } else {
            let (name, _, _): (String, String, String) = message.body().deserialize()?;
            if name.starts_with(':') {
                let _turn = turn.lock().await;
                _ = tell.send(Told(name, Change::Gone));
            }
        }
    }
    // The bus is gone, and with it every caller.
    Err(zbus::Error::Failure("the session bus went".into()))
}

/// The unit and its main process as the callers noted now were let in.
type Turn = Arc<Mutex<Option<(OwnedObjectPath, u32)>>>;

struct Monitor {
    tell: Sender<Told>,
    /// Held while a caller is noted or forgotten, so that one who left is not noted after.
    turn: Turn,
}

impl Monitor {
    async fn asked(&self, header: Header<'_>, bus: &Connection, change: Change) -> fdo::Result<()> {
        let refused = || fdo::Error::AccessDenied("not allowed".into());
        let name = header.sender().ok_or_else(refused)?.to_string();
        let unit = is_the_reader(bus, &name).await.ok_or_else(refused)?;
        let mut main = self.turn.lock().await;
        // Still there: one that left before this has had its word already.
        let is_there = within(bus.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "NameHasOwner", &name.as_str())).await;
        if is_there.and_then(|m| m.body().deserialize::<bool>().ok()) != Some(true) {
            return Err(refused());
        }
        if main.as_ref().is_some_and(|was| *was != unit) {
            _ = self.tell.send(Told(String::new(), Change::Restarted));
        }
        *main = Some(unit);
        self.tell.send(Told(name, change)).map_err(|_| refused())
    }
}

#[zbus::interface(name = "org.freedesktop.a11y.KeyboardMonitor")]
impl Monitor {
    async fn grab_keyboard(&self, #[zbus(header)] header: Header<'_>, #[zbus(connection)] bus: &Connection) -> fdo::Result<()> {
        self.asked(header, bus, Change::GrabAll(true)).await
    }

    async fn ungrab_keyboard(&self, #[zbus(header)] header: Header<'_>, #[zbus(connection)] bus: &Connection) -> fdo::Result<()> {
        self.asked(header, bus, Change::GrabAll(false)).await
    }

    async fn watch_keyboard(&self, #[zbus(header)] header: Header<'_>, #[zbus(connection)] bus: &Connection) -> fdo::Result<()> {
        self.asked(header, bus, Change::Watch(true)).await
    }

    async fn unwatch_keyboard(&self, #[zbus(header)] header: Header<'_>, #[zbus(connection)] bus: &Connection) -> fdo::Result<()> {
        self.asked(header, bus, Change::Watch(false)).await
    }

    async fn set_key_grabs(
        &self,
        modifiers: Vec<u32>,
        keystrokes: Vec<(u32, u32)>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> fdo::Result<()> {
        self.asked(header, bus, Change::Grabs(modifiers, keystrokes)).await
    }
}

/// What came within `LIMIT`; None for an error too.
async fn within<T, E>(what: impl Future<Output = Result<T, E>>) -> Option<T> {
    tokio::time::timeout(LIMIT, what).await.ok()?.ok()
}

/// Whether the connection `name` is the screen reader's: then its unit and the unit's main
/// process. This is the one place that says so.
async fn is_the_reader(bus: &Connection, name: &str) -> Option<(OwnedObjectPath, u32)> {
    let answer = within(bus.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetConnectionCredentials", &name)).await?;
    let credentials = answer.body().deserialize::<HashMap<String, OwnedValue>>().ok()?;
    // No pidfd, no answer: a process's number may name another by the time it is read.
    let Value::Fd(process) = &**credentials.get("ProcessFD")? else { return None };
    if !is_in_the_unit(process.as_fd()) {
        return None;
    }
    let (unit, main) = the_images_unit(bus).await?;
    // Read after `main` was: a process that the pidfd still gives a number has had it all along.
    (main != 0 && pid_of(process.as_fd()) == Some(main)).then_some((unit, main))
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

/// The unit and its main process, where every file the person's manager made the unit from is
/// under /usr: a unit or a drop-in in the person's own folders, or made at run time, is not the
/// system's reader.
async fn the_images_unit(bus: &Connection) -> Option<(OwnedObjectPath, u32)> {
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
    let main = u32::try_from(property(SERVICE, "MainPID").await?).ok()?;
    Some((unit, main))
}
