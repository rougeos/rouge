// SPDX-License-Identifier: GPL-3.0-only
//! The one thread that drives BlueZ: what is under way, what is told, and what
//! happens in the middle of it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::SyncSender;
use std::time::Duration;

use rouge_peer::log;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::Instant;
use zbus::message::Message;

use crate::bus::{Ask, Bus, Fault as Lost, Heard, Screen};
use crate::file::{self, StateFile};
use crate::folder::Folders;
use crate::hub::{Hub, Order};
use crate::inputs;
use crate::messages::{
    Added, Call, End, Ended, Fault, Name, PairedBy, Pairing, Power, Question, QuestionKind, Refused, State, Stopped, Unavailable,
    Watched,
};
use crate::people::{Account, People};
use crate::model::{self, Besides, For, Kind, Names, Picture, Rows};
use crate::screen::{self, Sees, Who};

const SEARCH: Duration = Duration::from_secs(120);
const IDLE: Duration = Duration::from_secs(600);
/// A question not answered; a number typed on the device, anew with each digit
/// and at the most.
const ANSWER: Duration = Duration::from_secs(30);
const TYPE: Duration = Duration::from_secs(55);
const TYPE_ALL: Duration = Duration::from_secs(120);
const CONNECT: Duration = Duration::from_secs(30);
/// How often things are looked at without anything heard, while a Watch or an
/// Add is open: the kernel's side (another keyboard, a pointer) says nothing on
/// the bus. With nobody watching, only what the bus says is heard.
const LOOK: Duration = Duration::from_millis(if cfg!(test) { 100 } else { 2000 });
/// Until the agent is asked for again, where BlueZ did not take it.
const RETRY: Duration = Duration::from_secs(30);
/// How long after the start a keyboard may still be on its way to the kernel's
/// list, before Bluetooth is switched on for want of one.
const SETTLE: Duration = Duration::from_millis(if cfg!(test) { 600 } else { 5000 });
/// An adapter that comes on again this soon after it was switched off again
/// is left on: nobody is fought with.
const AGAIN: Duration = Duration::from_secs(10);
/// Until the account of the person at the screen is asked for again, where it
/// could not be told: the question holds up everything else.
const ACCOUNT_RETRY: Duration = Duration::from_millis(if cfg!(test) { 300 } else { 10_000 });
const ERROR_REJECTED: &str = "org.bluez.Error.Rejected";
const ERROR_CANCELED: &str = "org.bluez.Error.Canceled";
/// The one bit that the service keeps: the person switched Bluetooth off.
const OFF: &str = "off";

enum Done {
    /// A call that changes something is over.
    Call { tell: SyncSender<Result<(), Fault>>, then: Then, end: Result<(), Fault> },
    Paired { turn: u64, path: String, end: Result<(), Lost> },
}

/// What the end of a call changes here.
enum Then {
    Nothing,
    /// A Connect to this device is over.
    Connected(String),
    /// This device was to be forgotten.
    Forgot(String),
}

struct Asked {
    /// BlueZ's call, while it waits for an answer.
    message: Option<Message>,
    question: Question,
    until: Instant,
    /// The end of typing on the device.
    last: Instant,
}

struct Under {
    path: String,
    /// The row as it was chosen: BlueZ's list may have lost or changed it by
    /// the time the pairing ends.
    name: Option<Name>,
    kind: Kind,
    turn: u64,
    asked: Option<Asked>,
    is_refused_here: bool,
    is_timed_out: bool,
}

struct Adding {
    session: String,
    who: Who,
    from: u64,
    /// The adapter that it searches with.
    adapter: String,
    rows: Rows,
    search_until: Instant,
    is_searching: bool,
    last_call: Instant,
    pairing: Option<Under>,
    ended: Option<Ended>,
}

pub struct Core {
    bus: Bus,
    hub: Arc<Hub>,
    state_dir: PathBuf,
    sys: PathBuf,
    file: StateFile,
    done: UnboundedSender<Done>,
    picture: Option<Picture>,
    besides: Besides,
    screen: Option<Screen>,
    names: Names,
    connecting: Vec<String>,
    failed: Vec<String>,
    add: Option<Adding>,
    /// BlueZ has our pairing agent.
    is_registered: bool,
    /// How many Watch are open.
    watching: u32,
    /// A look that is owed whether or not somebody watches.
    later: Option<Instant>,
    settled: Instant,
    /// The adapter as it was last seen, and whether it was on.
    seen: Option<(String, bool)>,
    switched_off_again: Option<Instant>,
    /// The adapter from which BlueZ's starting "pairable" has been taken.
    unpairable: Option<String>,
    people: People,
    /// The account of the person at the screen.
    person: Option<Account>,
    /// Whose account could not be told, and when it is asked for again.
    person_not_told: Option<(u32, Instant)>,
    /// Each pairing that BlueZ was asked for, until its end is here: its turn,
    /// what it is kept under, and who began it.
    begun: Vec<(u64, String, Option<Account>)>,
    /// The devices that were paired at the last look.
    paired_paths: BTreeSet<String>,
    /// Switched off by the person, and kept.
    is_off_kept: bool,
    /// An adapter that has come is still to be set as the person left it.
    is_to_be_set: bool,
    was_on_for_keyboard: bool,
    said: Option<Watched>,
    changed: u64,
    counted: u64,
}

pub async fn run(bus: Bus, hub: Arc<Hub>, folder: &Path, state_dir: PathBuf, folders: Folders, mut heard: UnboundedReceiver<Heard>, mut orders: UnboundedReceiver<Order>) -> Result<(), String> {
    let file = StateFile::new(folder).map_err(|e| format!("the state file: {e}"))?;
    let is_off_kept = was_off(rouge_peer::state::load(&state_dir, OFF, 4));
    let sys = folders.sys.clone();
    let people = People::new(state_dir.clone(), folders);
    let (done, mut done_rx) = unbounded_channel();
    let mut core = Core {
        bus,
        hub,
        state_dir,
        sys,
        file,
        done,
        picture: None,
        besides: Besides::default(),
        screen: None,
        names: Names::with_salt(salt()),
        connecting: Vec::new(),
        failed: Vec::new(),
        add: None,
        is_registered: false,
        watching: 0,
        later: None,
        settled: Instant::now() + SETTLE,
        seen: None,
        switched_off_again: None,
        unpairable: None,
        people,
        person: None,
        person_not_told: None,
        begun: Vec::new(),
        paired_paths: BTreeSet::new(),
        is_off_kept,
        is_to_be_set: true,
        was_on_for_keyboard: false,
        said: None,
        changed: file::since_start(),
        counted: 0,
    };
    core.register().await;
    core.look().await;
    // A tick that was missed while a call was waited for is not made up.
    let mut tick = tokio::time::interval(LOOK);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    core.publish()?;
    loop {
        let next = core.deadline();
        tokio::select! {
            h = heard.recv() => {
                let Some(h) = h else { return Err("nothing is heard any more".into()) };
                // What came with it is taken too, so that BlueZ is read once
                // for all of it, however much it says.
                let mut is_stale = core.hear(h).await;
                for _ in 0..heard.len() {
                    let Ok(h) = heard.try_recv() else { break };
                    is_stale |= core.hear(h).await;
                }
                if is_stale {
                    core.look().await;
                }
            }
            o = orders.recv() => {
                let Some(o) = o else { return Err("no orders any more".into()) };
                core.order(o).await;
            }
            d = done_rx.recv() => {
                let Some(d) = d else { return Err("no ends any more".into()) };
                core.finish(d).await;
            }
            _ = tokio::time::sleep_until(next.unwrap_or_else(|| Instant::now() + IDLE)), if next.is_some() => core.expire().await,
            _ = tick.tick(), if core.watching > 0 || core.add.is_some() => core.look().await,
            _ = tokio::time::sleep_until(core.later.unwrap_or_else(Instant::now)), if core.later.is_some() => {
                core.later = None;
                core.look().await;
            }
        }
        core.publish()?;
    }
}

/// What was kept. A file that cannot be read, or that says neither word, is
/// taken for "switched off": a radio does not come on because a file was
/// damaged.
fn was_off(kept: std::io::Result<Option<Vec<u8>>>) -> bool {
    match kept {
        Ok(None) => false,
        Ok(Some(word)) if word == b"no" => false,
        Ok(Some(word)) if word == b"yes" => true,
        _ => {
            log!("rouge-bluetooth: what was kept cannot be read: Bluetooth stays off");
            true
        }
    }
}

fn salt() -> u32 {
    let mut s = [0u8; 4];
    // SAFETY: fills four bytes of ours. A failure leaves them zero: the names
    // only must differ from those of an earlier process.
    unsafe { libc::getrandom(s.as_mut_ptr().cast(), s.len(), 0) };
    u32::from_ne_bytes(s)
}

impl Core {
    fn adapter(&self) -> Option<&str> {
        self.picture.as_ref()?.adapter.as_ref().map(|a| a.path.as_str())
    }

    fn look_at(&mut self, when: Instant) {
        self.later = Some(self.later.map_or(when, |l| l.min(when)));
    }

    async fn register(&mut self) {
        let end = self.bus.register_agent().await;
        self.is_registered = end.is_ok();
        if let Err(e) = end {
            self.look_at(Instant::now() + RETRY);
            log!("rouge-bluetooth: the agent is not registered: {}", e.name());
        }
    }

    /// Reads BlueZ, the screen and the kernel's side anew, and does what
    /// follows from them.
    async fn look(&mut self) {
        self.screen = match self.bus.screen().await {
            Ok(screen) => screen,
            Err(e) => {
                log!("rouge-bluetooth: who is at the screen is not known: {}", e.name());
                None
            }
        };
        self.besides = inputs::besides(&self.sys);
        let before = self.adapter().map(str::to_owned);
        // With no adapter bluetoothd does not run: that is known, and is not
        // "not known".
        let has_none = || match std::fs::read_dir(self.sys.join("class/bluetooth")) {
            Ok(mut d) => d.next().is_none(),
            // The folder is there once the kernel has Bluetooth at all.
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        };
        self.picture = match self.bus.read().await {
            Ok(picture) => Some(picture),
            Err(_) => has_none().then(Picture::default),
        };
        if self.adapter() != before.as_deref() {
            self.is_to_be_set = true;
        }
        // Again, where BlueZ did not take it.
        if !self.is_registered && self.adapter().is_some() && self.later.is_none() {
            self.register().await;
        }
        self.set_power_as_left().await;
        self.check_add().await;
        // BlueZ starts an adapter pairable, and a service that was killed or
        // a computer that slept may have left one so. Taken back once for each
        // such start: what root sets later is root's.
        if self.add.is_none()
            && let Some(a) = self.picture.as_ref().and_then(|p| p.adapter.as_ref()).filter(|a| a.is_powered)
            && self.unpairable.as_ref() != Some(&a.path)
        {
            match if a.is_pairable { self.bus.set_pairable(&a.path, false).await } else { Ok(()) } {
                Ok(()) => self.unpairable = Some(a.path.clone()),
                Err(e) => log!("rouge-bluetooth: the adapter stays pairable: {}", e.name()),
            }
        }
        self.who_paired();
        if let Some(p) = &self.picture {
            let there = |path: &str| p.devices.iter().any(|d| d.path == path);
            let kept = self.add.as_ref().map(|a| a.rows.paths().map(str::to_owned).collect::<Vec<_>>()).unwrap_or_default();
            self.names.keep(|path| there(path) || kept.iter().any(|k| k == path));
            // A failure is told until something happens to the device.
            self.failed.retain(|path| p.devices.iter().any(|d| d.path == *path && !d.is_connected));
        }
    }

    /// What a pairing is kept under: the adapter's address and the device's
    /// part of its path (`dev_` and the address).
    fn pairing_of(&self, device: &str) -> Option<String> {
        let adapter = self.picture.as_ref()?.adapter.as_ref()?;
        Some(format!("{}/{}", adapter.address, device.rsplit('/').next()?))
    }

    /// Who paired each device, told from the person at the screen. A device of
    /// the adapter that is neither paired nor being paired is nobody's, listed
    /// or not; one that is not paired is another thing than it was.
    fn who_paired(&mut self) {
        match self.screen.as_ref().and_then(|s| rouge_peer::person_at(s.uid, &s.class)) {
            None => self.person = None,
            Some(uid) if self.person.as_ref().is_some_and(|a| a.number() == uid) => {}
            Some(uid) if self.person_not_told.is_some_and(|(of, until)| of == uid && Instant::now() < until) => self.person = None,
            // Not told while their folder cannot be: asked again later.
            Some(uid) => {
                self.person = self.people.account(uid).ok();
                self.person_not_told = self.person.is_none().then(|| (uid, Instant::now() + ACCOUNT_RETRY));
                if let Some(account) = &self.person {
                    self.people.came(account);
                }
            }
        }
        let Some(picture) = &self.picture else { return };
        let devices: Vec<(String, bool, Option<String>)> =
            picture.devices.iter().map(|d| (d.path.clone(), d.is_paired, self.pairing_of(&d.path))).collect();
        let mut by = Vec::new();
        for (path, is_paired, key) in devices {
            let Some(key) = key else { continue };
            if !is_paired {
                if self.paired_paths.remove(&path) {
                    self.names.forget(&path);
                }
                continue;
            }
            by.push((path.clone(), match self.people.by(&key) {
                None => PairedBy::Unknown,
                Some(a) if self.person.as_ref() == Some(a) => PairedBy::Me,
                Some(_) => PairedBy::Another,
            }));
            self.paired_paths.insert(path);
        }
        if let Some(adapter) = &picture.adapter {
            let prefix = format!("{}/", adapter.address);
            let paired: BTreeSet<String> = picture.devices.iter().filter(|d| d.is_paired).filter_map(|d| self.pairing_of(&d.path)).collect();
            let begun = &self.begun;
            self.people.retain(|key| !key.starts_with(&prefix) || paired.contains(key) || begun.iter().any(|(_, k, _)| k == key));
        }
        if let Some(picture) = &mut self.picture {
            for device in &mut picture.devices {
                device.paired_by = by.iter().find(|(p, _)| *p == device.path).map_or(PairedBy::Unknown, |(_, by)| *by);
            }
        }
    }

    /// An adapter that has come is switched on by bluetoothd. One that the
    /// person had switched off is switched off again; but with no other
    /// keyboard than a paired one of Bluetooth's it stays on, and is said so.
    async fn set_power_as_left(&mut self) {
        let Some(picture) = &self.picture else { return };
        let Some(adapter) = &picture.adapter else { return };
        let needs_keyboard = !self.besides.has_keyboard
            && picture.devices.iter().any(|d| d.is_paired && model::kind_of(&d.icon) == Kind::Keyboard);
        let (path, is_powered) = (adapter.path.clone(), adapter.is_powered);
        let came_on = is_powered && self.seen.as_ref().is_some_and(|(p, was_on)| *p == path && !was_on);
        self.seen = Some((path.clone(), is_powered));
        if !self.is_to_be_set {
            // Somebody else's switching on: an aeroplane key that was pressed
            // twice has BlueZ do it. What the person chose holds.
            if came_on && self.is_off_kept {
                if needs_keyboard {
                    self.was_on_for_keyboard = true;
                } else {
                    self.switch_off_again(&path).await;
                }
            }
            return;
        }
        self.was_on_for_keyboard = self.is_off_kept && needs_keyboard;
        let wanted = !self.is_off_kept || needs_keyboard;
        if wanted && !is_powered && self.besides.is_held_off {
            return;
        }
        // At the start of the computer a keyboard on a cable may not be in the
        // kernel's list yet.
        if self.is_off_kept && needs_keyboard && Instant::now() < self.settled {
            self.look_at(self.settled);
            return;
        }
        if is_powered == wanted {
            // Off and to be off may still be bluetoothd's own switching on to
            // come: it is waited for.
            self.is_to_be_set = !wanted;
            return;
        }
        if let Err(e) = self.bus.set_powered(&path, wanted).await {
            log!("rouge-bluetooth: the adapter is not set as it was left: {}", e.name());
            return;
        }
        self.is_to_be_set = false;
        self.seen = Some((path, wanted));
        self.picture = self.bus.read().await.ok();
    }

    async fn switch_off_again(&mut self, path: &str) {
        if self.switched_off_again.is_some_and(|at| at.elapsed() < AGAIN) {
            log!("rouge-bluetooth: the adapter came on again at once: it is left on");
            return;
        }
        log!("rouge-bluetooth: the adapter came on while Bluetooth is switched off: it is switched off again");
        self.switched_off_again = Some(Instant::now());
        if let Err(e) = self.bus.set_powered(path, false).await {
            log!("rouge-bluetooth: a call did not succeed: {}", e.name());
            return;
        }
        self.seen = Some((path.to_owned(), false));
        self.picture = self.bus.read().await.ok();
    }

    /// True: something may be different, and is to be read.
    async fn hear(&mut self, heard: Heard) -> bool {
        match heard {
            Heard::Bluez | Heard::Login => return true,
            Heard::BluezOwner => {
                self.stop_add(Stopped::NotRunning).await;
                self.is_to_be_set = true;
                self.is_registered = false;
                self.unpairable = None;
                self.picture = None;
                self.register().await;
                return true;
            }
            Heard::Sleep(true) => self.stop_add(Stopped::Sleep).await,
            Heard::Sleep(false) => {
                self.unpairable = None;
                return true;
            }
            Heard::Asked(message, device, ask) => self.asked(message, device, ask).await,
            Heard::AskGone => {
                if let Some(p) = self.add.as_mut().and_then(|a| a.pairing.as_mut()) {
                    p.asked = None;
                }
            }
        }
        false
    }

    /// Whether what is under way may go on.
    async fn check_add(&mut self) {
        let Some(add) = &self.add else { return };
        let why = match &self.picture {
            None => Some(Stopped::NotRunning),
            Some(p) => match &p.adapter {
                None => Some(Stopped::NoAdapter),
                Some(a) if a.path != add.adapter => Some(Stopped::NoAdapter),
                Some(a) if !a.is_powered => Some(Stopped::Off),
                _ if !screen::may(add.who, self.screen.as_ref()) => Some(Stopped::Behind),
                _ if add.who != Who::Root && self.screen.as_ref().is_some_and(|s| s.is_locked) => Some(Stopped::Locked),
                _ => None,
            },
        };
        if let Some(why) = why {
            self.stop_add(why).await;
            return;
        }
        let who = add.who.sees();
        let picture = self.picture.as_ref().expect("checked above");
        if let Some(add) = &mut self.add {
            add.rows.update(picture, who);
        }
    }

    /// Ends the Add and all that is under way; its caller hears why.
    async fn stop_add(&mut self, why: Stopped) {
        if let Some(session) = self.close_add().await {
            self.hub.tell(|t| t.add = Some((session, Err(Fault::Stopped(why)))));
        }
    }

    async fn close_add(&mut self) -> Option<String> {
        let mut add = self.add.take()?;
        if let Some(mut under) = add.pairing.take() {
            self.give_up(&mut under).await;
        }
        if let Some(adapter) = self.adapter().map(str::to_owned) {
            // Not heard of when the adapter is gone or off: nothing to undo.
            let _ = self.bus.stop_search(&adapter).await;
            let _ = self.bus.set_pairable(&adapter, false).await;
        }
        Some(add.session)
    }

    /// Ends a pairing: its question is answered as cancelled, BlueZ is told.
    async fn give_up(&mut self, under: &mut Under) {
        if let Some(message) = under.asked.take().and_then(|a| a.message) {
            self.bus.refuse(&message, ERROR_CANCELED).await;
        }
        let _ = self.bus.cancel_pairing(&under.path).await;
    }

    async fn order(&mut self, order: Order) {
        match order {
            Order::Watching { tell } => {
                self.watching += 1;
                self.look().await;
                let _ = self.publish();
                let _ = tell.send(());
            }
            Order::Unwatched => self.watching = self.watching.saturating_sub(1),
            Order::Closed { session } => {
                if self.add.as_ref().is_some_and(|a| a.session == session) {
                    self.close_add().await;
                    self.hub.tell(|t| t.add = None);
                }
            }
            Order::Add { who, from, tell } => {
                let end = self.begin_add(who, from).await;
                if end.is_ok() {
                    // Before the caller hears its session: its list is there.
                    let _ = self.publish();
                }
                let is_begun = end.is_ok();
                // Nobody would say that the connection is closed.
                if tell.send(end).is_err() && is_begun {
                    self.close_add().await;
                    self.hub.tell(|t| t.add = None);
                }
            }
            Order::Call { who, from, call, by_administrator, tell } => {
                self.look().await;
                if let Err(e) = screen::may_change(who, self.screen.as_ref()) {
                    let _ = tell.send(Err(e));
                    return;
                }
                self.call(who, from, call, by_administrator, tell).await;
            }
        }
    }

    fn ready(&self) -> Result<&str, Fault> {
        let picture = self.picture.as_ref().ok_or(Fault::Unavailable(Unavailable::NotRunning))?;
        let adapter = picture.adapter.as_ref().ok_or(Fault::Unavailable(Unavailable::NoAdapter))?;
        if !adapter.is_powered {
            return Err(Fault::Unavailable(if self.besides.is_held_off { Unavailable::HeldOff } else { Unavailable::Off }));
        }
        Ok(&adapter.path)
    }

    async fn begin_add(&mut self, who: Who, from: u64) -> Result<String, Fault> {
        self.look().await;
        screen::may_change(who, self.screen.as_ref())?;
        if self.add.is_some() {
            return Err(Fault::Unavailable(Unavailable::Busy));
        }
        let adapter = self.ready()?.to_owned();
        let failed = |e: Lost| {
            log!("rouge-bluetooth: a search does not begin: {}", e.name());
            Fault::Unavailable(Unavailable::Failed)
        };
        self.bus.set_pairable(&adapter, true).await.map_err(failed)?;
        if let Err(e) = self.bus.search(&adapter).await {
            let _ = self.bus.set_pairable(&adapter, false).await;
            return Err(failed(e));
        }
        self.counted += 1;
        let session = format!("{:08x}{:x}", salt(), self.counted);
        let now = Instant::now();
        self.add = Some(Adding {
            session: session.clone(),
            who,
            from,
            adapter,
            rows: Rows::default(),
            search_until: now + SEARCH,
            is_searching: true,
            last_call: now,
            pairing: None,
            ended: None,
        });
        self.look().await;
        Ok(session)
    }

    /// The path of a paired device that this caller knows.
    fn paired(&self, id: &str) -> Result<(String, bool), Fault> {
        let picture = self.picture.as_ref().ok_or(Fault::Unavailable(Unavailable::NotRunning))?;
        let path = self.names.path_of(id);
        let dev = path.and_then(|p| picture.devices.iter().find(|d| d.path == p && d.is_paired));
        dev.map(|d| (d.path.clone(), d.is_connected)).ok_or(Fault::Refused(Refused::Changed))
    }

    async fn call(&mut self, who: Who, from: u64, call: Call, by_administrator: bool, tell: SyncSender<Result<(), Fault>>) {
        // The setup of a new computer does nothing with a paired device.
        if who.sees() == For::Setup && matches!(call, Call::Connect { .. } | Call::Disconnect { .. } | Call::Forget { .. }) {
            let _ = tell.send(Err(Fault::Refused(Refused::NotAllowed)));
            return;
        }
        let end = match call {
            Call::SetPower { on } => return self.set_power(on, tell).await,
            Call::Connect { device } => match self.ready().map(|_| ()).and_then(|()| self.paired(&device)) {
                Ok((_, true)) => Ok(()),
                Ok((path, false)) => {
                    self.failed.retain(|p| *p != path);
                    self.connecting.push(path.clone());
                    self.spawn(tell, Then::Connected(path.clone()), move |bus| async move { bus.connect(&path, CONNECT).await });
                    return;
                }
                Err(e) => Err(e),
            },
            Call::Disconnect { device } => match self.ready().map(|_| ()).and_then(|()| self.paired(&device)) {
                Ok((_, false)) => Ok(()),
                Ok((path, true)) => {
                    self.spawn(tell, Then::Nothing, move |bus| async move { bus.disconnect(&path).await });
                    return;
                }
                Err(e) => Err(e),
            },
            Call::Forget { device } => match self.ready().map(str::to_owned).and_then(|a| Ok((a, self.paired(&device)?.0))) {
                Ok((adapter, path)) => {
                    let is_theirs = self.picture.as_ref().is_some_and(|p| p.devices.iter().any(|d| d.path == path && d.paired_by == PairedBy::Me));
                    if is_theirs || by_administrator {
                        self.spawn(tell, Then::Forgot(path.clone()), move |bus| async move { bus.remove(&adapter, &path).await });
                        return;
                    }
                    Err(Fault::Refused(Refused::NotAdministrator))
                }
                Err(e) => Err(e),
            },
            Call::Pair { session, found } => self.pair(from, &session, &found).await,
            Call::Answer { session, question, is_yes, code } => self.answer(from, &session, question, is_yes, code).await,
            Call::Cancel { session } => self.cancel(from, &session).await,
            Call::Search { session } => self.search_again(from, &session).await,
            Call::Watch | Call::Add => Err(Fault::BadRequest),
        };
        // The list has what a call changed before its reply.
        let _ = self.publish();
        let _ = tell.send(end);
    }

    fn spawn<F>(&self, tell: SyncSender<Result<(), Fault>>, then: Then, what: impl FnOnce(Bus) -> F + 'static)
    where
        F: Future<Output = Result<(), Lost>> + 'static,
    {
        let (bus, done) = (self.bus.clone(), self.done.clone());
        tokio::task::spawn_local(async move {
            let end = what(bus).await.map_err(|e| {
                log!("rouge-bluetooth: a call did not succeed: {}", e.name());
                if e == Lost::Lost { Fault::NotKnown } else { Fault::Unavailable(Unavailable::Failed) }
            });
            let _ = done.send(Done::Call { tell, then, end });
        });
    }

    async fn set_power(&mut self, on: bool, tell: SyncSender<Result<(), Fault>>) {
        let adapter = self.picture.as_ref().and_then(|p| p.adapter.clone());
        let end = match adapter {
            None if self.picture.is_none() => Err(Fault::Unavailable(Unavailable::NotRunning)),
            None => Err(Fault::Unavailable(Unavailable::NoAdapter)),
            Some(_) if on && self.besides.is_held_off => Err(Fault::Unavailable(Unavailable::HeldOff)),
            Some(adapter) => self.switch(&adapter.path, adapter.is_powered, on).await,
        };
        let _ = self.publish();
        let _ = tell.send(end);
    }

    /// Keeps what the person wants and makes it so, one call at a time: the
    /// thread waits, so that what is kept and what is cannot cross. A refusal
    /// keeps what was kept before.
    async fn switch(&mut self, adapter: &str, is_powered: bool, on: bool) -> Result<(), Fault> {
        let was_off_kept = self.is_off_kept;
        // Kept first: a restart in between leaves what was asked for.
        self.keep_off(!on);
        // While the adapter still takes what ends a search and a pairing.
        if !on {
            self.stop_add(Stopped::Off).await;
        }
        if is_powered != on
            && let Err(e) = self.bus.set_powered(adapter, on).await
        {
            log!("rouge-bluetooth: a call did not succeed: {}", e.name());
            if e == Lost::Lost {
                return Err(Fault::NotKnown);
            }
            self.keep_off(was_off_kept);
            return Err(Fault::Unavailable(Unavailable::Failed));
        }
        self.is_to_be_set = false;
        self.was_on_for_keyboard = false;
        self.look().await;
        Ok(())
    }

    /// With a machine area that cannot be written the bit lasts as long as the
    /// service.
    fn keep_off(&mut self, is_off: bool) {
        let word: &[u8] = if is_off { b"yes" } else { b"no" };
        if let Err(e) = rouge_peer::state::save(&self.state_dir, OFF, word, 4) {
            log!("rouge-bluetooth: what was asked for is not kept: {e}");
        }
        self.is_off_kept = is_off;
    }

    /// The Add that this caller holds.
    fn add_of(&mut self, from: u64, session: &str) -> Result<&mut Adding, Fault> {
        let add = self.add.as_mut().filter(|a| a.session == session && a.from == from).ok_or(Fault::Refused(Refused::Changed))?;
        add.last_call = Instant::now();
        Ok(add)
    }

    async fn pair(&mut self, from: u64, session: &str, found: &str) -> Result<(), Fault> {
        let path = self.names.path_of(found).map(str::to_owned);
        let add = self.add_of(from, session)?;
        if add.pairing.is_some() {
            return Err(Fault::Unavailable(Unavailable::Busy));
        }
        let row = path.and_then(|p| add.rows.get(&p).cloned()).ok_or(Fault::Refused(Refused::Changed))?;
        if !add.who.sees().sees(row.kind) {
            return Err(Fault::Refused(Refused::NotAllowed));
        }
        let path = row.path;
        // Whose it will be. From the setup, or by root: nobody's. A person
        // whose account is not known could never forget it: not begun.
        let uid = match add.who {
            Who::Program(uid) if add.who.sees() == For::Person => Some(uid),
            _ => None,
        };
        let by = match uid {
            Some(uid) => Some(self.person.clone().filter(|a| a.number() == uid).ok_or(Fault::Unavailable(Unavailable::Failed))?),
            None => None,
        };
        self.counted += 1;
        let turn = self.counted;
        let adapter = self.ready()?.to_owned();
        // Written before BlueZ is asked: there is no moment at which it is
        // paired and not noted.
        if let Some(key) = self.pairing_of(&path) {
            self.people.set(&key, by.clone());
            self.begun.push((turn, key, by));
        }
        if let Some(add) = &mut self.add {
            // From here on the row stays, whatever BlueZ's list loses, until
            // the device is paired.
            add.rows.keep(&path);
            add.pairing = Some(Under { path: path.clone(), name: row.name, kind: row.kind, turn, asked: None, is_refused_here: false, is_timed_out: false });
        }
        // The search rests while a pairing is under way.
        let _ = self.bus.stop_search(&adapter).await;
        let (bus, done) = (self.bus.clone(), self.done.clone());
        tokio::task::spawn_local(async move {
            let end = bus.pair(&path).await;
            let _ = done.send(Done::Paired { turn, path, end });
        });
        Ok(())
    }

    async fn answer(&mut self, from: u64, session: &str, question: u64, is_yes: bool, code: Option<String>) -> Result<(), Fault> {
        let add = self.add_of(from, session)?;
        let under = add.pairing.as_mut().ok_or(Fault::Refused(Refused::Changed))?;
        let asked = under.asked.as_ref().filter(|a| a.question.question == question && a.message.is_some()).ok_or(Fault::Refused(Refused::Changed))?;
        let kind = asked.question.kind;
        let takes_code = is_yes && matches!(kind, QuestionKind::TypeNumberHere | QuestionKind::TypeCodeHere);
        let number = match (&code, takes_code) {
            (None, false) => None,
            (Some(code), true) if kind == QuestionKind::TypeNumberHere => {
                let is_number = code.len() == 6 && code.bytes().all(|c| c.is_ascii_digit());
                Some(code.parse::<u32>().ok().filter(|_| is_number).ok_or(Fault::Refused(Refused::Value("code")))?)
            }
            (Some(code), true) if (1..=16).contains(&code.len()) && !code.chars().any(char::is_control) => None,
            _ => return Err(Fault::Refused(Refused::Value("code"))),
        };
        if !is_yes {
            under.is_refused_here = true;
        }
        let Some(message) = under.asked.take().and_then(|a| a.message) else { return Err(Fault::Refused(Refused::Changed)) };
        if !is_yes {
            self.bus.refuse(&message, ERROR_REJECTED).await;
        } else {
            match (kind, number, code) {
                (QuestionKind::TypeNumberHere, Some(n), _) => self.bus.answer(&message, &n).await,
                (QuestionKind::TypeCodeHere, _, Some(code)) => self.bus.answer(&message, &code).await,
                _ => self.bus.answer(&message, &()).await,
            }
        }
        Ok(())
    }

    async fn cancel(&mut self, from: u64, session: &str) -> Result<(), Fault> {
        let add = self.add_of(from, session)?;
        let Some(under) = add.pairing.as_mut() else { return Ok(()) };
        under.is_refused_here = true;
        let (message, path) = (under.asked.take().and_then(|a| a.message), under.path.clone());
        if let Some(message) = message {
            self.bus.refuse(&message, ERROR_CANCELED).await;
        }
        let _ = self.bus.cancel_pairing(&path).await;
        Ok(())
    }

    async fn search_again(&mut self, from: u64, session: &str) -> Result<(), Fault> {
        let adapter = self.ready().map(str::to_owned);
        let add = self.add_of(from, session)?;
        let is_resting = add.pairing.is_some();
        if !is_resting {
            self.bus.search(&adapter?).await.map_err(|_| Fault::Unavailable(Unavailable::Failed))?;
        }
        if let Some(add) = &mut self.add {
            add.search_until = Instant::now() + SEARCH;
            add.is_searching = true;
        }
        Ok(())
    }

    /// A question of BlueZ's. One that nobody asked for is refused, with
    /// nothing shown and nothing queued; a paired device reconnects its
    /// services without a question.
    async fn asked(&mut self, message: Message, device: String, ask: Ask) {
        let is_paired = self.picture.as_ref().is_some_and(|p| p.devices.iter().any(|d| d.path == device && d.is_paired));
        let under = self.add.as_mut().and_then(|a| a.pairing.as_mut()).filter(|p| p.path == device);
        let Some(under) = under else {
            if ask == Ask::Service && is_paired {
                self.bus.answer(&message, &()).await;
            } else {
                self.bus.refuse(&message, ERROR_REJECTED).await;
            }
            return;
        };
        // After a no or a time that ran out, nothing more is said yes to. And
        // who is at the screen is asked again: a yes may follow here by itself.
        let is_over = under.is_refused_here || under.is_timed_out;
        self.screen = self.bus.screen().await.ok().flatten();
        let may = self.add.as_ref().is_some_and(|a| screen::may_change(a.who, self.screen.as_ref()).is_ok());
        if is_over || !may {
            self.bus.refuse(&message, ERROR_CANCELED).await;
            if !may {
                self.check_add().await;
            }
            return;
        }
        let Some(under) = self.add.as_mut().and_then(|a| a.pairing.as_mut()) else { return };
        let now = Instant::now();
        let (kind, number, typed, is_waiting) = match ask {
            // The pairing was the yes.
            Ask::Authorize | Ask::Service => return self.bus.answer(&message, &()).await,
            Ask::Confirm(key) => (QuestionKind::Compare, Some(format!("{key:06}")), None, true),
            Ask::Passkey => (QuestionKind::TypeNumberHere, None, None, true),
            Ask::PinCode => (QuestionKind::TypeCodeHere, None, None, true),
            Ask::ShowPinCode(code) => (QuestionKind::TypeOnDevice, Some(code), None, false),
            Ask::ShowPasskey(key, typed) => (QuestionKind::TypeOnDevice, Some(format!("{key:06}")), Some(typed), false),
        };
        let shown = under.asked.as_ref().filter(|a| a.question.kind == kind && a.question.number == number);
        let (question, last) = match shown {
            Some(a) if kind == QuestionKind::TypeOnDevice => (a.question.question, a.last),
            _ => {
                self.counted += 1;
                (self.counted, now + TYPE_ALL)
            }
        };
        let until = if kind == QuestionKind::TypeOnDevice { (now + TYPE).min(last) } else { now + ANSWER };
        // A number to show has its answer at once.
        if !is_waiting {
            self.bus.answer(&message, &()).await;
        }
        if let Some(under) = self.add.as_mut().and_then(|a| a.pairing.as_mut()) {
            if let Some(old) = under.asked.take().and_then(|a| a.message) {
                self.bus.refuse(&old, ERROR_CANCELED).await;
            }
            under.asked = Some(Asked { message: is_waiting.then_some(message), question: Question { question, kind, number, typed }, until, last });
        }
    }

    async fn finish(&mut self, done: Done) {
        match done {
            Done::Call { tell, then, end } => {
                match then {
                    Then::Nothing => {}
                    Then::Connected(path) => {
                        // One of them: another call may still be under way.
                        if let Some(at) = self.connecting.iter().position(|p| *p == path) {
                            self.connecting.remove(at);
                        }
                        if end.is_err() {
                            self.failed.push(path);
                        }
                    }
                    Then::Forgot(path) => {
                        if end.is_ok() {
                            if let Some(key) = self.pairing_of(&path) {
                                self.people.set(&key, None);
                            }
                            self.names.forget(&path);
                            self.paired_paths.remove(&path);
                        }
                    }
                }
                self.look().await;
                let _ = self.publish();
                let _ = tell.send(end);
            }
            Done::Paired { turn, path, end } => {
                // What had ended stays paired when its Add is gone, and is to
                // reconnect like any other.
                let is_its = self.add.as_ref().and_then(|a| a.pairing.as_ref()).is_some_and(|p| p.turn == turn);
                if !is_its && end.is_ok() && let Err(e) = self.bus.set_trusted(&path).await {
                    log!("rouge-bluetooth: a paired device is not trusted: {}", e.name());
                }
                // The one that succeeded says whose it is, whatever was
                // noted since. After any other end the next look drops the
                // note, unless the device is paired or being paired.
                if let Some(at) = self.begun.iter().position(|(t, ..)| *t == turn) {
                    let (_, key, by) = self.begun.remove(at);
                    if end.is_ok() {
                        self.people.set(&key, by);
                    }
                }
                self.paired_end(turn, end).await
            }
        }
    }

    async fn paired_end(&mut self, turn: u64, end: Result<(), Lost>) {
        self.look().await;
        let Some(add) = &mut self.add else { return };
        let Some(mut under) = add.pairing.take_if(|p| p.turn == turn) else { return };
        if let Some(message) = under.asked.take().and_then(|a| a.message) {
            self.bus.refuse(&message, ERROR_CANCELED).await;
        }
        let path = under.path.clone();
        let end = match end {
            Ok(()) => End::Paired,
            Err(_) if under.is_refused_here => End::RefusedHere,
            Err(_) if under.is_timed_out => End::TimedOut,
            Err(e) => match e.name() {
                "AlreadyExists" => End::Paired,
                "AuthenticationFailed" | "AuthenticationRejected" => End::RefusedByDevice,
                // Not by anybody here: the system gave the pairing up.
                "AuthenticationCanceled" | "AuthenticationTimeout" => End::TimedOut,
                "ConnectionAttemptFailed" => End::OutOfReach,
                _ => End::NotKnown,
            },
        };
        let name = under.name.clone();
        let (found, _) = self.names.of(&path, name.as_ref(), under.kind);
        let mut end = end;
        if end == End::Paired {
            // `paired` says trusted too: without that it is not so.
            if let Err(e) = self.bus.set_trusted(&path).await {
                log!("rouge-bluetooth: a paired device is not trusted: {}", e.name());
                end = End::NotKnown;
            }
            let (bus, path) = (self.bus.clone(), path.clone());
            // Pairing connects nothing by itself; how this ends the list says.
            tokio::task::spawn_local(async move {
                let _ = bus.connect(&path, CONNECT).await;
            });
        }
        let number = self.add.as_ref().and_then(|a| a.ended.as_ref()).map_or(0, |e| e.number) + 1;
        let device = (end == End::Paired).then(|| found.clone());
        if let Some(add) = &mut self.add {
            add.ended = Some(Ended { number, found, name, end, device });
            add.last_call = Instant::now();
        }
        // The search goes on if its two minutes are not over.
        let resume = self.add.as_ref().is_some_and(|a| a.search_until > Instant::now());
        if let (true, Some(adapter)) = (resume, self.adapter().map(str::to_owned)) {
            let _ = self.bus.search(&adapter).await;
        }
        self.look().await;
    }

    /// The next time at which something has to be done by itself.
    fn deadline(&self) -> Option<Instant> {
        let add = self.add.as_ref()?;
        let search = add.is_searching.then_some(add.search_until);
        let question = add.pairing.as_ref().and_then(|p| p.asked.as_ref()).map(|a| a.until);
        let idle = add.pairing.is_none().then(|| add.last_call + IDLE);
        [search, question, idle].into_iter().flatten().min()
    }

    async fn expire(&mut self) {
        let now = Instant::now();
        let adapter = self.adapter().map(str::to_owned);
        let Some(add) = &mut self.add else { return };
        if add.pairing.is_none() && now >= add.last_call + IDLE {
            return self.stop_add(Stopped::TooLong).await;
        }
        if add.is_searching && now >= add.search_until {
            add.is_searching = false;
            if let Some(adapter) = &adapter {
                let _ = self.bus.stop_search(adapter).await;
            }
        }
        let Some(add) = &mut self.add else { return };
        if let Some(under) = add.pairing.as_mut()
            && under.asked.as_ref().is_some_and(|a| now >= a.until)
        {
            under.is_timed_out = true;
            let (message, path) = (under.asked.take().and_then(|a| a.message), under.path.clone());
            if let Some(message) = message {
                self.bus.refuse(&message, ERROR_CANCELED).await;
            }
            let _ = self.bus.cancel_pairing(&path).await;
        }
    }

    /// Puts what there is to tell where the callers' threads read it, and the
    /// state file.
    fn publish(&mut self) -> Result<(), String> {
        let (person, setup) = match &self.picture {
            None => (None, None),
            Some(p) => {
                let mut of = |who| model::watched(p, &mut self.names, &self.connecting, &self.failed, self.besides, who, self.was_on_for_keyboard);
                (Some(of(For::Person)), Some(of(For::Setup)))
            }
        };
        if person != self.said {
            self.changed += 1;
            self.said = person.clone();
        }
        let state = person.as_ref().map(|w| State {
            version: 1,
            has_adapter: w.power != Power::NoAdapter,
            on: w.power.is_on(),
            changed: self.changed,
        });
        self.file.say(state).map_err(|e| format!("the state file: {e}"))?;
        let add = self.add.as_ref().map(|a| {
            let pairing = a.pairing.as_ref().map(|p| (p.path.clone(), p.asked.as_ref().map(|q| q.question.clone())));
            (a.session.clone(), a.is_searching, a.rows.shown(&mut self.names), pairing, a.ended.clone())
        });
        let add = add.map(|(session, is_searching, found, pairing, ended)| {
            let pairing = pairing.map(|(path, question)| {
                let found_id = self.names.of_path(&path);
                Pairing { found: found_id, question }
            });
            (session.clone(), Ok(Added { session, is_searching, found, pairing, ended }))
        });
        let screen = self.screen.clone();
        let is_new = {
            let told = self.hub.told();
            told.person != person || told.setup != setup || told.screen != screen || add.as_ref().is_some_and(|a| told.add.as_ref() != Some(a))
        };
        if is_new || self.hub.told().turn == 0 {
            self.hub.tell(|t| {
                (t.person, t.setup, t.screen) = (person, setup, screen);
                if add.is_some() {
                    t.add = add;
                }
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
