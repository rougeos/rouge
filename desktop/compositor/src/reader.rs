//! The keys of the screen reader (T2603): org.freedesktop.a11y.KeyboardMonitor on the session
//! bus, as libatspi 2.55 and later calls it for Orca. Written from the interface's description
//! and from those calls.
//!
//! - **Who may call** is settled in one place, [`is_the_reader`]: the process behind the caller's
//!   connection, by the pidfd the bus gives for it, is the main process of the unit
//!   `rouge-screen-reader.service` and stands in it, and that unit's files are the image's. On the
//!   installer's stick, which has no service manager of a person's, it is the system manager's unit of
//!   that name, in its own slice: only root can put a process there or write such a unit. No bus name says
//!   so. Everyone else gets one error, whatever the reason, and learns nothing of whether a reader is on. A registration ends as the caller goes, as the unit's main process changes,
//!   as the events for the reader are full or the bus takes none, and with this service: its grabs
//!   and watches end at once, and a held key of its own stays only so that its release is swallowed.
//! - **Calls and the bus's signals are handled by one task**: one caller is checked at a time, a
//!   few wait (one of each connection), the rest are refused. Only the names that are checked or let
//!   in are watched for leaving. Nothing is waited for there: answers go out from a task of their own.
//! - **Nobody gets a key** while the screen is locked or a question for an administrator stands
//!   (`Comp::input_is_taken`); the grabs are in force again after it. At the sign-in screen
//!   nothing is served at all (main.rs); in the two setups it is, as in a person's session. A release is told only where its press was, so
//!   that a key typed under the lock and let go after it says nothing.
//! - **Our own keys stay ours**: a key that the compositor acts on is never grabbed, only told to
//!   a reader that watches. With Command held, or where the key switches the typing language, the
//!   reader's modifiers and the lock keys are left alone; a lock key's grab counts only with no
//!   modifier held.
//! - **A grabbed key** goes to the reader and to no app, and is taken only once there is room to
//!   tell it. While a modifier of the reader's is held, every other key is grabbed.
//! - **Modifiers always go on to the seat**, also under GrabKeyboard, so that no app's idea of them
//!   goes stale; the reader is told of them. The two exceptions are asked for by name: a reader's
//!   modifier, and a lock's key among the grabbed strokes.
//! - **A reader's modifier** is Caps Lock, Shift Lock, Insert or the keypad's, and nothing else: a
//!   reader that named Super would take every shortcut. Its press never reaches the seat, so that
//!   no lamp and no lock changes. Pressed and let go alone, and pressed again within the key repeat
//!   delay of that release, the second press goes on as any key (Caps Lock turns).
//! - **A key that is not grabbed** is looked up in a small list on the compositor's own thread and
//!   goes on in the same call; what the reader is told is put in a queue that a full bus cannot
//!   fill up, and nothing waits for the bus.
//! - **What this check is not against:** another program that already runs outside a sandbox as the same
//!   person, which can write units of theirs, set their manager's environment or trace the reader.
//! - A reader that hangs keeps its grabs until its events are full, which the bus's own buffer
//!   puts off: the person's way out is the shortcut that stops the reader's unit (reader_switch.rs).

use std::{
    collections::{HashMap, HashSet, VecDeque},
    future::{Future, poll_fn},
    os::fd::{AsFd, AsRawFd, BorrowedFd},
    pin::Pin,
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
/// The pause before a manager is asked again to tell of changes.
const RESUBSCRIBE: Duration = Duration::from_secs(1);
/// So many events wait for the bus; past them they are dropped.
const WAITING: usize = 256;
/// So many connections are noted, and so many strokes and modifiers of each.
const CONNECTIONS: usize = 8;
/// (Orca 50.3 asks for 464: libatspi sends each of its keys four times.)
const STROKES: usize = 4096;
/// So many calls wait behind the one that is checked.
const CALLS: usize = 4;
/// So many answers wait to be sent; the last half of the room is not for refusals.
const ANSWERS: usize = 8;
/// The bytes of a SetKeyGrabs at its bounds: two lengths, the modifiers, the strokes.
const BODY: usize = 4 + 4 * MODIFIERS.len() + 4 + 8 * STROKES;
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
    /// The number of the last call that was let in (`Noted`).
    of: u64,
    grabs_all: bool,
    watches: bool,
    modifiers: Vec<u32>,
    /// A keysym and the modifiers it is grabbed with, exactly those.
    strokes: Vec<(u32, u32)>,
}

/// What one call of the reader's asks.
pub enum Ask {
    GrabAll(bool),
    Watch(bool),
    Grabs(Vec<u32>, Vec<(u32, u32)>),
}

pub enum Change {
    /// A call that was let in, with its number: the one change that makes a registration.
    Let(u64, Ask),
    /// The bus took no event for the registration of this number.
    Failed(u64),
    Gone,
    /// The unit's main process is another, or the service ended: everyone is forgotten.
    AllGone,
}

/// A connection, by its name on the bus, and what it asks.
pub struct Told(String, Change);

struct Key {
    /// Each with its registration's number.
    to: Vec<(String, u64)>,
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
    /// Room taken for what the press at hand says.
    room: Option<mpsc::OwnedPermit<Key>>,
    /// Told of each registration that ends, so that the service forgets it too.
    ended: Option<mpsc::UnboundedSender<(String, u64)>>,
    held: HashMap<u32, Held>,
    /// The modifier that was last pressed and let go alone, and when it went up.
    tapped: Option<(u32, u64)>,
    /// The keys that are down, and who was told the press of each.
    told: HashMap<u32, Vec<String>>,
    /// The reader is off, or stopped behind the lock: its unit may still run for a moment.
    is_shut: bool,
}

impl Reader {
    /// A reader has asked for something of the keys: it is there.
    pub fn is_up(&self) -> bool {
        !self.clients.is_empty()
    }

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
    pub fn takes(&mut self, first: u32, sym: u32, modifiers: u32, is_modifier: bool) -> bool {
        !is_modifier
            && (self.grabs_all() || self.held.values().any(|h| h.modifier.is_some()) || self.has_stroke([first, sym], modifiers))
            && self.has_room()
    }

    /// Room for a press, before it is taken. Where there is none every registration ends, and
    /// the press goes on as any key.
    fn has_room(&mut self) -> bool {
        self.room = self.events.clone().and_then(|events| events.try_reserve_owned().ok());
        if self.room.is_none() {
            self.ends(None);
        }
        self.room.is_some()
    }

    /// A key before the seat sees it: true where it is never to see it (a modifier of the reader's,
    /// or a lock's key that is grabbed). `first` is the key's first symbol, `sym` the one it says
    /// with `modifiers`. `may_take`: keys may go to the reader now.
    #[allow(clippy::too_many_arguments)]
    pub fn takes_first(&mut self, code: u32, first: u32, sym: u32, modifiers: u32, pressed: bool, time_us: u64, may_take: bool) -> bool {
        if !pressed {
            let Some(held) = self.held.remove(&code) else { return false };
            self.tapped = (may_take && !held.is_used).then_some((code, time_us));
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
        let is_lock = modifier.is_none() && LOCKS.contains(&first) && modifiers & !LOCKED == 0 && self.has_stroke([first, first], 0);
        if modifier.is_none() && !is_lock {
            return false;
        }
        let is_second = tapped.is_some_and(|(last, up)| last == code && time_us.saturating_sub(up) <= DOUBLE_US);
        if modifier.is_some() && is_second && !self.grabs_all() {
            return false;
        }
        if !self.has_room() {
            return false;
        }
        // With another modifier held it is no lone tap.
        let is_used = is_lock || modifiers & !LOCKED != 0 || self.held.values().any(|h| h.modifier.is_some());
        self.held.insert(code, Held { modifier, is_used });
        true
    }

    /// Tells a key: to who watches, and, of a grabbed one, to who grabs. A release goes to who was
    /// told the press.
    pub fn says(&mut self, code: u32, pressed: bool, sym: Keysym, modifiers: u32, is_taken: bool) {
        let room = self.room.take();
        let to: Vec<String> = if pressed {
            let to: Vec<String> = self
                .clients
                .iter()
                // (Who grabs the keyboard is told of the modifiers, which it does not get.)
                .filter(|(_, c)| c.watches || c.grabs_all && sym.is_modifier_key() || is_taken && (c.grabs_all || !c.modifiers.is_empty() || !c.strokes.is_empty()))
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
        let to = to.into_iter().filter_map(|name| self.clients.get(&name).map(|c| (name, c.of))).collect();
        let key = Key { to, body: (!pressed, modifiers, sym.raw(), unichar, keycode) };
        // Full: the reader does not take them. No key waits for it, and none is taken for it
        // until it asks again.
        if let Some(room) = room {
            room.send(key);
        } else if self.events.as_ref().is_some_and(|events| events.try_send(key).is_err()) {
            self.ends(None);
        }
    }

    /// The registration of `name` is over, or of everyone.
    fn ends(&mut self, name: Option<&str>) {
        let ended = self.ended.clone();
        self.clients.retain(|n, c| {
            let stays = name.is_some_and(|name| name != n.as_str());
            if !stays && let Some(ended) = &ended {
                _ = ended.send((n.clone(), c.of));
            }
            stays
        });
        match name {
            Some(name) => self.told.values_mut().for_each(|to| to.retain(|t| t != name)),
            None => self.told.clear(),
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

    /// The switch (reader_switch.rs). Shut, every registration ends and none is taken.
    pub fn shuts(&mut self, is_shut: bool) {
        self.is_shut = is_shut;
        if is_shut {
            self.ends(None);
        }
    }

    fn told_of(&mut self, Told(name, change): Told) {
        match change {
            // (The service has let it in by now, and forgets it by this.)
            Change::Let(of, _) if self.is_shut => _ = self.ended.as_ref().map(|ended| ended.send((name, of))),
            Change::Gone => self.ends(Some(&name)),
            Change::AllGone => self.ends(None),
            // A late word of a registration that is over ends no newer one.
            Change::Failed(of) if self.clients.get(&name).is_some_and(|c| c.of == of) => self.ends(Some(&name)),
            Change::Failed(_) => {}
            Change::Let(of, ask) => {
                let client = self.clients.entry(name).or_default();
                client.of = of;
                match ask {
                    Ask::GrabAll(is_on) => client.grabs_all = is_on,
                    Ask::Watch(is_on) => client.watches = is_on,
                    // (libatspi also sends strokes with a modifier of the reader's own as a high bit. They
                    // never match, and need not: those keys are grabbed by the modifier.)
                    Ask::Grabs(modifiers, strokes) => {
                        (client.modifiers, client.strokes) = (modifiers, strokes);
                        self.settles();
                    }
                }
            }
        }
    }
}

/// Serve the interface from a thread of its own. `is_stick`: on the installer's stick.
pub fn start(handle: &LoopHandle<'static, Comp>, reader: &mut Reader, is_stick: bool) -> Result<(), String> {
    let (tell, told) = channel();
    let heard = |event, _: &mut (), state: &mut Comp| {
        if let Event::Msg(told) = event {
            state.reader.told_of(told);
        }
    };
    handle.insert_source(told, heard).map_err(|e| e.to_string())?;
    let (events, keys) = mpsc::channel(WAITING);
    reader.events = Some(events);
    let (ended, ends) = mpsc::unbounded_channel();
    reader.ended = Some(ended);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    let serves = move || {
        // However the service ends, and also by a panic, the registrations end with it.
        let _last = Last(tell.clone());
        if let Err(e) = runtime.block_on(serve(tell, keys, ends, is_stick)) {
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
    /// Each with the number of its last call that was let in.
    names: HashMap<String, u64>,
    calls: u64,
    /// The unit's main process as they were let in.
    main: Option<u32>,
}

impl Noted {
    /// The unit's main process is `now`: true where that ends every registration.
    fn main_is(&mut self, now: u32) -> bool {
        let is_another = self.main.is_some_and(|was| was != now);
        if is_another {
            (self.names, self.main) = Default::default();
        }
        is_another
    }

    /// Notes a call of the main process `main`: its number; None where there are enough names.
    fn lets_in(&mut self, name: &str, main: u32) -> Option<u64> {
        if !self.names.contains_key(name) && self.names.len() >= CONNECTIONS {
            return None;
        }
        self.main = Some(main);
        self.calls += 1;
        self.names.insert(name.into(), self.calls);
        Some(self.calls)
    }

    /// The compositor ended the registration of this number: forgotten here too, unless a later
    /// call was let in meanwhile.
    fn ended(&mut self, name: &str, of: u64) {
        if self.names.get(name) == Some(&of) {
            self.names.remove(name);
        }
    }

    /// True where `name`, which left the bus, was let in.
    fn leaves(&mut self, name: &str) -> bool {
        self.names.remove(name).is_some()
    }
}

/// What a SetKeyGrabs asks, where it is within the bounds.
fn grabs_of(modifiers: Vec<u32>, strokes: Vec<(u32, u32)>) -> Option<Ask> {
    if modifiers.len() > MODIFIERS.len() || strokes.len() > STROKES || strokes.iter().any(|(sym, _)| *sym == 0) {
        return None;
    }
    Some(Ask::Grabs(modifiers.into_iter().filter(|m| MODIFIERS.contains(m)).collect(), strokes))
}

const DENIED: &str = "org.freedesktop.DBus.Error.AccessDenied";

/// What a method call asks, or the error it gets at once.
fn asked(call: &Message) -> Result<Ask, &'static str> {
    let unknown = "org.freedesktop.DBus.Error.UnknownMethod";
    let header = call.header();
    if header.path().is_none_or(|p| p.as_str() != PATH) || header.interface().is_none_or(|i| i.as_str() != IFACE) {
        return Err(unknown);
    }
    let body = call.body();
    let ask = match header.member().map(|m| m.as_str()) {
        Some("GrabKeyboard") => Ask::GrabAll(true),
        Some("UngrabKeyboard") => Ask::GrabAll(false),
        Some("WatchKeyboard") => Ask::Watch(true),
        Some("UnwatchKeyboard") => Ask::Watch(false),
        // (Its size first: the lists are read only where they can be within the bounds.)
        Some("SetKeyGrabs") => {
            let lists = (body.len() <= BODY).then(|| body.deserialize().ok()).flatten();
            return lists.and_then(|(m, s)| grabs_of(m, s)).ok_or(DENIED);
        }
        _ => return Err(unknown),
    };
    if body.is_empty() { Ok(ask) } else { Err(DENIED) }
}

type Answer = (Message, Option<&'static str>);

/// A refusal is dropped where answers pile up; it is never waited for.
fn refuses(answers: &mpsc::Sender<Answer>, call: Message, error: &'static str) {
    if answers.capacity() > ANSWERS / 2 {
        _ = answers.try_send((call, Some(error)));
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

/// What a check found: the watch for the caller's leaving, and the unit's main process.
type Checked = (Option<Box<MessageStream>>, Option<u32>);

/// The call whose caller is being checked, and what the bus said meanwhile.
struct Checking {
    call: Message,
    name: String,
    ask: Ask,
    check: Pin<Box<dyn Future<Output = Checked>>>,
    mains: HashSet<u32>,
}

enum Heard {
    Unit(Message),
    /// The unit's main process, read once a manager that came takes our asking again.
    Main(u32),
    /// The service manager came or went.
    Manager,
    Gone(String),
    Ended(String, u64),
    Call(Message),
    Checked(Checked),
}

/// What says that `name` left the bus.
async fn leaving(bus: &Connection, name: &str) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
    MessageStream::for_match_rule(rule.arg(0, name)?.arg(2, "")?.build(), bus, Some(4)).await
}

async fn serve(tell: Sender<Told>, mut keys: mpsc::Receiver<Key>, mut ends: mpsc::UnboundedReceiver<(String, u64)>, is_stick: bool) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    // Whose unit the reader is: the person's manager, or on the stick, which has none, the system's.
    let units = if is_stick { Connection::system().await? } else { bus.clone() };
    // The unit's main process: the manager says when it changes, once it is asked to.
    let manager = Some("org.freedesktop.systemd1.Manager");
    within(units.call_method(Some(SYSTEMD), "/org/freedesktop/systemd1", manager, "Subscribe", &()))
        .await
        .ok_or_else(|| zbus::Error::Failure("the service manager does not say what changes".into()))?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(SYSTEMD)?.interface("org.freedesktop.DBus.Properties")?.member("PropertiesChanged")?;
    let mut changes = MessageStream::for_match_rule(rule.path(UNIT_PATH)?.arg(0, SERVICE)?.build(), &units, Some(4096)).await?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
    let mut managers = MessageStream::for_match_rule(rule.arg(0, SYSTEMD)?.build(), &units, Some(8)).await?;
    // The calls, before the name is taken and so before anyone calls; and last, as the bus's
    // socket is not read while this short queue is full. The loop below only takes from it.
    let rule = MatchRule::builder().msg_type(Type::MethodCall).build();
    let mut calls = MessageStream::for_match_rule(rule, &bus, Some(8)).await?;
    bus.request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into()).await?;
    let (sends, failed) = (bus.clone(), tell.clone());
    tokio::spawn(async move {
        while let Some(key) = keys.recv().await {
            for (to, of) in key.to {
                if let Err(e) = sends.emit_signal(Some(to.as_str()), PATH, IFACE, "KeyEvent", &key.body).await {
                    tracing::debug!("the reader is not told a key: {e}");
                    _ = failed.send(Told(to, Change::Failed(of)));
                }
            }
        }
    });
    let (answers, mut answering) = mpsc::channel::<Answer>(ANSWERS);
    let replies = bus.clone();
    tokio::spawn(async move {
        while let Some((call, error)) = answering.recv().await {
            answer(&replies, &call, error).await;
        }
    });
    let (mains_read, mut read_again) = mpsc::unbounded_channel::<u32>();
    let mut subscribing: Option<tokio::task::JoinHandle<()>> = None;
    let mut noted = Noted::default();
    let mut waiting: VecDeque<(Message, Ask)> = VecDeque::new();
    let mut checking: Option<Checking> = None;
    // The names that were let in, each with what says that it left.
    let mut watched: HashMap<String, MessageStream> = HashMap::new();
    loop {
        watched.retain(|name, _| noted.names.contains_key(name));
        // Many signals at once must not hold back what the reader is told.
        tokio::task::yield_now().await;
        if checking.is_none()
            && let Some((call, ask)) = waiting.pop_front()
        {
            // (No sender: no name to check, and it is refused.)
            let name = call.header().sender().map(ToString::to_string).unwrap_or_default();
            let (bus, units, caller) = (bus.clone(), units.clone(), name.clone());
            let check = Box::pin(async move {
                // Watched before it is checked: one that leaves from here on is heard of.
                let left = within(leaving(&bus, &caller)).await.map(Box::new);
                let main = if left.is_some() { is_the_reader(&bus, &units, &caller, is_stick).await } else { None };
                (left, main)
            });
            checking = Some(Checking { call, name, ask, check, mains: HashSet::new() });
        }
        // The signals first: what the bus said before an answer of the check is heard before it.
        let next = poll_fn(|cx| {
            if let Poll::Ready(said) = Pin::new(&mut changes).poll_next(cx) {
                return Poll::Ready(said.map(|m| m.map(Heard::Unit)));
            }
            if let Poll::Ready(Some(main)) = read_again.poll_recv(cx) {
                return Poll::Ready(Some(Ok(Heard::Main(main))));
            }
            if let Poll::Ready(said) = Pin::new(&mut managers).poll_next(cx) {
                return Poll::Ready(said.map(|m| m.map(|_| Heard::Manager)));
            }
            for (name, left) in &mut watched {
                if let Poll::Ready(said) = Pin::new(left).poll_next(cx) {
                    return Poll::Ready(said.map(|m| m.map(|_| Heard::Gone(name.clone()))));
                }
            }
            if let Poll::Ready(Some((name, of))) = ends.poll_recv(cx) {
                return Poll::Ready(Some(Ok(Heard::Ended(name, of))));
            }
            // The check's answer before new calls, however many of those there are.
            if let Some(checking) = &mut checking
                && let Poll::Ready(answered) = checking.check.as_mut().poll(cx)
            {
                return Poll::Ready(Some(Ok(Heard::Checked(answered))));
            }
            Pin::new(&mut calls).poll_next(cx).map(|said| said.map(|m| m.map(Heard::Call)))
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
                moved(now, &mut checking, &mut noted, &tell);
            }
            Heard::Main(now) => moved(now, &mut checking, &mut noted, &tell),
            // A manager that starts again tells of changes only once it is asked again. Who is let in stays:
            // their leaving is the bus's to tell.
            Heard::Manager => {
                if let Some(checking) = &mut checking {
                    checking.mains.insert(0);
                }
                if let Some(before) = subscribing.take() {
                    before.abort();
                }
                subscribing = Some(tokio::spawn(subscribes_again(units.clone(), mains_read.clone())));
            }
            Heard::Gone(name) => {
                watched.remove(&name);
                if noted.leaves(&name) {
                    _ = tell.send(Told(name, Change::Gone));
                }
            }
            Heard::Ended(name, of) => noted.ended(&name, of),
            Heard::Call(call) => match asked(&call) {
                Ok(ask) if waiting.len() < CALLS && !waiting.iter().any(|(c, _)| c.header().sender() == call.header().sender()) => {
                    waiting.push_back((call, ask));
                }
                Ok(_) => refuses(&answers, call, DENIED),
                Err(error) => refuses(&answers, call, error),
            },
            Heard::Checked((left, main)) => {
                let Some(Checking { call, name, ask, mains, .. }) = checking.take() else { continue };
                // Of the process that was checked.
                let main = main.filter(|main| mains.iter().all(|now| now == main));
                let of = main.and_then(|main| {
                    if noted.main_is(main) {
                        _ = tell.send(Told(String::new(), Change::AllGone));
                    }
                    noted.lets_in(&name, main)
                });
                let is_in = of.is_some_and(|of| tell.send(Told(name.clone(), Change::Let(of, ask))).is_ok());
                match left.filter(|_| is_in) {
                    Some(left) => {
                        watched.insert(name, *left);
                        _ = answers.try_send((call, None));
                    }
                    None => refuses(&answers, call, DENIED),
                }
            }
        }
    }
    // The bus is gone, and with it every caller.
    Err(zbus::Error::Failure("the session bus went".into()))
}

/// The unit's main process is, or may be, `now`.
fn moved(now: u32, checking: &mut Option<Checking>, noted: &mut Noted, tell: &Sender<Told>) {
    if let Some(checking) = checking {
        checking.mains.insert(now);
    }
    if noted.main_is(now) {
        _ = tell.send(Told(String::new(), Change::AllGone));
    }
}

/// Asks a manager that came to tell of changes until it takes that, then reads the unit's main process once:
/// what changed in between was not told. 0: none, or it cannot be read.
async fn subscribes_again(units: Connection, read: mpsc::UnboundedSender<u32>) {
    let manager = Some("org.freedesktop.systemd1.Manager");
    while within(units.call_method(Some(SYSTEMD), "/org/freedesktop/systemd1", manager, "Subscribe", &())).await.is_none() {
        tokio::time::sleep(RESUBSCRIBE).await;
    }
    _ = read.send(the_images_unit(&units).await.unwrap_or(0));
}

/// What came within `LIMIT`; None for an error too.
async fn within<T, E>(what: impl Future<Output = Result<T, E>>) -> Option<T> {
    tokio::time::timeout(LIMIT, what).await.ok()?.ok()
}

/// Whether the connection `name` is the screen reader's: then its unit's main process. `units` is the bus of
/// the service manager whose unit it is. This is the one place that says so.
async fn is_the_reader(bus: &Connection, units: &Connection, name: &str, is_stick: bool) -> Option<u32> {
    let answer = within(bus.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetConnectionCredentials", &name)).await?;
    let credentials = answer.body().deserialize::<HashMap<String, OwnedValue>>().ok()?;
    // No pidfd, no answer: a process's number may name another by the time it is read.
    let Value::Fd(process) = &**credentials.get("ProcessFD")? else { return None };
    let is_in = if is_stick { is_stand_in(process.as_fd()) || is_in_the_systems_unit(process.as_fd()) } else { is_in_the_unit(process.as_fd()) };
    if !is_in {
        return None;
    }
    let main = the_images_unit(units).await?;
    // Read after `main` was: a process that the pidfd still gives a number has had it all along.
    (main != 0 && pid_of(process.as_fd()) == Some(main)).then_some(main)
}

/// Whether the process is in the system's unit of the reader's name. A number's control group is read,
/// and counted only if the pidfd still gives that number after it.
fn is_in_the_systems_unit(process: BorrowedFd<'_>) -> bool {
    let Some(pid) = pid_of(process) else { return false };
    let Ok(groups) = std::fs::read_to_string(format!("/proc/{pid}/cgroup")) else { return false };
    is_the_systems(&groups) && pid_of(process) == Some(pid)
}

/// What `/proc/PID/cgroup` says of such a process: this one line, the unit in its own slice.
fn is_the_systems(groups: &str) -> bool {
    groups.strip_prefix("0::/rouge.slice/rouge-reader.slice/").and_then(|line| line.strip_suffix('\n')) == Some(UNIT)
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
    // The path whose changes are listened to.
    if unit.as_str() != UNIT_PATH {
        return None;
    }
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

    fn lets(name: &str, of: u64, ask: Ask) -> Told {
        Told(name.into(), Change::Let(of, ask))
    }

    fn reader(room: usize) -> (Reader, mpsc::Receiver<Key>) {
        let (events, keys) = mpsc::channel(room);
        let mut reader = Reader { events: Some(events), ..Reader::default() };
        reader.told_of(lets(":1", 0, Ask::Grabs(vec![INSERT, CAPS], vec![])));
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
        for end in [Change::Gone, Change::AllGone, Change::Let(0, Ask::Grabs(vec![], vec![]))] {
            let (mut r, _keys) = reader(8);
            assert!(down(&mut r, 1, INSERT, 0));
            r.told_of(Told(":1".into(), end));
            assert!(!down(&mut r, 2, A, 0) && !r.takes(A, A, 0, false), "a key is taken for nobody");
            // Its release alone is still swallowed (a keyboard that goes says it too).
            assert!(up(&mut r, 1) && r.held.is_empty());
        }
    }

    #[test]
    fn shut_it_takes_nobody_in() {
        let (mut r, _keys) = reader(8);
        let (ended, mut ends) = mpsc::unbounded_channel();
        r.shuts(true);
        r.ended = Some(ended);
        for ask in [Ask::GrabAll(true), Ask::Watch(true), Ask::Grabs(vec![CAPS], vec![(A, 0)])] {
            r.told_of(lets(":1", 3, ask));
        }
        assert!(r.clients.is_empty(), "a reader on its way out has the keys again");
        assert_eq!(ends.try_recv().unwrap(), (":1".into(), 3));
        r.shuts(false);
        r.told_of(lets(":2", 0, Ask::Grabs(vec![CAPS], vec![])));
        assert!(down(&mut r, 1, CAPS, 0));
    }

    #[test]
    fn what_is_asked_after_all_ended_comes_with_its_number() {
        let (mut r, _keys) = reader(8);
        r.ends(None);
        r.told_of(lets(":1", 5, Ask::Grabs(vec![CAPS], vec![])));
        assert_eq!(r.clients.get(":1").map(|c| c.of), Some(5));
    }

    #[test]
    fn a_tap_ends_with_its_registration() {
        let (mut r, _keys) = reader(8);
        assert!(down(&mut r, 1, CAPS, 0) && up(&mut r, 1));
        r.told_of(Told(":1".into(), Change::Gone));
        r.told_of(lets(":2", 0, Ask::Grabs(vec![CAPS], vec![])));
        assert!(down(&mut r, 1, CAPS, 0), "a tap of before counts");
    }

    #[test]
    fn a_release_goes_to_who_was_told_the_press() {
        let (mut r, mut keys) = reader(8);
        r.says(9, true, Keysym::new(A), 0, false);
        r.told_of(lets(":1", 0, Ask::Watch(true)));
        r.says(9, false, Keysym::new(A), 0, false);
        assert!(keys.try_recv().is_err(), "a release is told whose press was not");
    }

    #[test]
    fn the_systems_unit_and_no_other_group() {
        assert!(is_the_systems("0::/rouge.slice/rouge-reader.slice/rouge-screen-reader.service\n"));
        for other in [
            "0::/system.slice/rouge-screen-reader.service\n",
            "0::/rouge.slice/rouge-screen-reader.service\n",
            "0::/rouge.slice/rouge-reader.slice/rouge-reader@0.service\n",
            "0::/rouge.slice/rouge-reader.slice/other.service/rouge-screen-reader.service\n",
            "0::/rouge.slice/rouge-reader.slice/rouge-screen-reader.service/below\n",
            "0::/user.slice/user-855.slice/user@855.service/rouge.slice/rouge-reader.slice/rouge-screen-reader.service\n",
            "0::/rouge.slice/rouge-reader.slice/rouge-screen-reader.service\n1:name=x:/\n",
            "0::/rouge-screen-reader.service\n",
            "",
        ] {
            assert!(!is_the_systems(other), "{other:?}");
        }
    }

    #[test]
    fn what_is_asked_is_bounded() {
        assert!(grabs_of(vec![CAPS; 5], vec![]).is_none());
        assert!(grabs_of(vec![], vec![(A, 0); STROKES + 1]).is_none());
        assert!(grabs_of(vec![], vec![(0, 0)]).is_none());
        assert!(matches!(grabs_of(vec![keysyms::KEY_Super_L, CAPS], vec![(A, 0); STROKES]), Some(Ask::Grabs(m, _)) if m == [CAPS]));
        let mut noted = Noted::default();
        assert!((0..CONNECTIONS).all(|i| noted.lets_in(&i.to_string(), 7).is_some()));
        assert!(noted.lets_in("more", 7).is_none() && noted.lets_in("0", 7).is_some(), "connections are not bounded");
        assert!(!noted.leaves("more"), "one that was not let in is reported");
        assert!(noted.leaves("0"));
    }

    #[test]
    fn our_own_keys_are_left_alone() {
        let (mut r, _keys) = reader(8);
        r.told_of(lets(":1", 0, Ask::Grabs(vec![INSERT], vec![(CAPS, 0)])));
        assert!(!down(&mut r, 1, INSERT, COMMAND), "Command's key is taken");
        assert!(!r.takes_first(1, INSERT, keysyms::KEY_ISO_Next_Group, 1, true, 0, true), "a switch of the layout is taken");
        assert!(!down(&mut r, 2, CAPS, 1), "a lock's key is taken with Shift");
        assert!(down(&mut r, 2, CAPS, LOCKED) && up(&mut r, 2));
        // Shift, Control and Alt held: the reader's modifier stays its own.
        assert!(down(&mut r, 1, INSERT, 1 | 4 | 8));
    }

    #[test]
    fn a_press_without_room_goes_on() {
        for grabbed in [false, true] {
            let (mut r, _keys) = reader(1);
            r.told_of(lets(":1", 0, Ask::GrabAll(true)));
            r.says(9, true, Keysym::new(A), 0, true);
            let is_taken = if grabbed { r.takes(A, A, 0, false) } else { down(&mut r, 1, INSERT, 0) };
            assert!(!is_taken && r.clients.is_empty(), "a key is taken that cannot be told");
        }
    }

    #[test]
    fn a_late_failure_ends_no_newer_registration() {
        let (mut r, _keys) = reader(8);
        r.told_of(lets(":1", 2, Ask::Watch(true)));
        r.told_of(Told(":1".into(), Change::Failed(1)));
        assert!(!r.clients.is_empty(), "an old failure ends a new registration");
        r.told_of(Told(":1".into(), Change::Failed(2)));
        assert!(r.clients.is_empty(), "a reader that gets nothing keeps its grabs");
    }

    #[test]
    fn what_the_compositor_ends_the_service_forgets() {
        let (mut r, _keys) = reader(1);
        let (ended, mut ends) = mpsc::unbounded_channel();
        r.ended = Some(ended);
        let mut noted = Noted::default();
        let of = noted.lets_in(":1", 7).unwrap();
        r.told_of(lets(":1", of, Ask::GrabAll(true)));
        r.says(1, true, Keysym::new(A), 0, true);
        r.says(9, true, Keysym::new(A), 0, true);
        let (name, ended) = ends.try_recv().expect("the service is not told");
        let later = noted.lets_in(":1", 7).unwrap();
        noted.ended(&name, ended);
        assert!(noted.leaves(":1"), "a later call is forgotten with the former");
        noted.lets_in(":1", 7).filter(|n| *n > later).expect("no newer number");
        noted.ended(":1", noted.calls);
        assert!(!noted.leaves(":1"), "what the compositor ended is still noted");
    }

    #[test]
    fn modifiers_go_on_under_a_grab_of_all() {
        let (mut r, mut keys) = reader(8);
        r.told_of(lets(":1", 0, Ask::GrabAll(true)));
        for sym in [keysyms::KEY_Shift_L, keysyms::KEY_Control_L, keysyms::KEY_Num_Lock, CAPS] {
            r.told_of(lets(":1", 0, Ask::Grabs(vec![], vec![])));
            assert!(!down(&mut r, 1, sym, 0) && !r.takes(sym, sym, 0, true), "a modifier is taken: {sym:#x}");
        }
        r.says(2, true, Keysym::new(keysyms::KEY_Shift_L), 0, false);
        assert!(keys.try_recv().is_ok(), "who grabs all is not told of a modifier");
    }

    #[test]
    fn no_tap_is_noted_where_it_may_not_count() {
        let (mut r, _keys) = reader(8);
        // Let go while keys may not be taken.
        assert!(down(&mut r, 1, INSERT, 0) && r.takes_first(1, 0, 0, 0, false, 0, false));
        assert!(down(&mut r, 1, INSERT, 0), "a tap of then counts");
        // Pressed with Shift held, and with the reader's other modifier held.
        assert!(up(&mut r, 1) && down(&mut r, 2, CAPS, 1) && up(&mut r, 2));
        assert!(down(&mut r, 2, CAPS, 0), "a tap with Shift counts");
        assert!(down(&mut r, 1, INSERT, 0) && up(&mut r, 1));
        assert!(down(&mut r, 1, INSERT, 0), "a tap beside another of the reader's counts");
        assert!(!r.takes_first(3, INSERT, INSERT, 0, true, 0, false), "a key is taken that may not be");
    }

    type Lists = (Vec<u32>, Vec<(u32, u32)>);

    fn call(member: &str, body: Option<Lists>) -> Message {
        let call = Message::method_call(PATH, member).unwrap().interface(IFACE).unwrap();
        match body {
            Some(body) => call.build(&body),
            None => call.build(&()),
        }
        .unwrap()
    }

    #[test]
    fn a_body_past_its_bounds_is_not_read() {
        assert!(asked(&call("SetKeyGrabs", Some((MODIFIERS.to_vec(), vec![(A, 0); STROKES])))).is_ok());
        assert_eq!(call("SetKeyGrabs", Some((MODIFIERS.to_vec(), vec![(A, 0); STROKES]))).body().len(), BODY);
        assert!(asked(&call("GrabKeyboard", None)).is_ok());
        assert!(asked(&call("GrabKeyboard", Some((vec![], vec![])))).is_err(), "a body where none belongs");
    }

    #[test]
    fn refusals_leave_room_and_are_never_waited_for() {
        let (answers, _unread) = mpsc::channel(ANSWERS);
        for _ in 0..ANSWERS * 3 {
            refuses(&answers, call("GrabKeyboard", None), DENIED);
        }
        assert_eq!(answers.capacity(), ANSWERS / 2);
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
