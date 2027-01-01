// SPDX-License-Identifier: GPL-3.0-only
//! NetworkManager on the system bus: how things are, read whole; what is
//! heard; and the few changes that are asked of it. Its words end in this
//! file, so that something else can take its place one day (D411).
//!
//! It is written from NetworkManager's published interface, not its source.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::mpsc;
use zbus::message::{Message, Type};
use zbus::zvariant::{Array, DynamicType, ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MessageStream};

use crate::messages::{Cable, Security};

const BUS: &str = "org.freedesktop.DBus";
/// The login service, for one signal alone.
const LOGIN: &str = "org.freedesktop.login1";
const SLEEP: &str = "PrepareForSleep";
const OBJECTS: &str = "org.freedesktop.DBus.ObjectManager";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const NAME: &str = "org.freedesktop.NetworkManager";
const PATH: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const WIRED: &str = "org.freedesktop.NetworkManager.Device.Wired";
const WIRELESS: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const POINT: &str = "org.freedesktop.NetworkManager.AccessPoint";
const POINTS: &str = "/org/freedesktop/NetworkManager/AccessPoint";
/// The slash: everything below it.
const ACTIVES: &str = "/org/freedesktop/NetworkManager/ActiveConnection/";
const ACTIVE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const IP4: &str = "org.freedesktop.NetworkManager.IP4Config";
const IP6: &str = "org.freedesktop.NetworkManager.IP6Config";
/// The most addresses that are said of a port.
const ADDRESSES_MAX: usize = 8;
const SETTINGS: &str = "org.freedesktop.NetworkManager.Settings";
const PROFILE: &str = "org.freedesktop.NetworkManager.Settings.Connection";

/// For one answer. A change goes past two of them at the most.
const TIME: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 5 });
/// What is heard and not looked at yet. What is past that is dropped, and
/// everything is read again: see `has_missed`.
const HEARD: usize = 1024;

/// The words of the settings that a Wi-Fi network has here.
const WIFI: &str = "802-11-wireless";
const LOCK: &str = "802-11-wireless-security";
/// And one of ours, in the part that NetworkManager keeps for others and reads
/// nothing from: how often the network has had a new password from here. Of two
/// profiles of one network, the higher is the newer; no clock says that, which
/// may be wrong until the computer is on a network.
const TURN: &str = "rouge.turn";
/// The hardware address that a network sees, or a word of NetworkManager's for
/// how to make one.
const ADDRESS: &str = "assigned-mac-address";
/// Whether it is joined by itself. Not there: it is.
const BY_ITSELF: &str = "autoconnect";

/// Why a call brought nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// It said no: nothing has changed. The error's name; never its text,
    /// which can have a network's name in it.
    Refused(String),
    /// No answer, or one that cannot be read.
    Unknown(String),
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Fault::Refused(why) => write!(f, "refused: {why}"),
            Fault::Unknown(why) => write!(f, "no answer: {why}"),
        }
    }
}

/// How things are, all read in one answer.
#[derive(Clone, Debug, Default)]
pub struct Picture {
    pub is_on: bool,
    /// A switch or a key of the computer's own holds the radio off.
    pub is_held_off: bool,
    pub metered: Option<bool>,
    pub cable: Option<Cable>,
    /// Of each cable that is joined: another one after each time.
    pub cable_joins: Vec<String>,
    pub radio: Option<Radio>,
    /// Every Wi-Fi network that is saved, or is being tried.
    pub profiles: Vec<Profile>,
    pub points: Vec<Point>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Radio {
    pub path: String,
    /// When it last looked around, on a clock of the kernel's.
    pub looked: i64,
    /// What it is on now.
    pub joined: Option<Joined>,
    /// That, and what waits until the one before has ended.
    pub joins: Vec<Joined>,
    /// Of the base station it is joined to.
    pub point: Option<String>,
    /// Of this port now, as the interface says them: see `addresses`.
    pub addresses: Vec<String>,
}

/// What the radio is on, or tries to be on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joined {
    pub path: String,
    pub profile: String,
    pub step: Step,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Joining,
    /// Has an address.
    Joined,
    Ending,
}

impl Picture {
    /// The Wi-Fi network that the computer is on.
    pub fn on(&self) -> Option<(&Joined, &Profile)> {
        let is_on = self.is_on && !self.is_held_off;
        let on = self.radio.as_ref()?.joined.as_ref().filter(|j| is_on && j.step == Step::Joined)?;
        Some((on, self.profiles.iter().find(|p| p.path == on.profile)?))
    }

    /// What the computer is joined to, by cable and by Wi-Fi; nothing: it is
    /// offline. Another one after each join.
    pub fn joins(&self) -> Vec<String> {
        self.cable_joins.iter().cloned().chain(self.on().map(|(on, _)| on.path.clone())).collect()
    }

    /// The saved profile of one network, by `is_it`. There can be two, left by a
    /// kill: then the one that is joined, or else the one with the newer
    /// password.
    pub fn saved(&self, is_it: impl Fn(&Profile) -> bool) -> Option<&Profile> {
        let joined = self.radio.as_ref().and_then(|r| r.joined.as_ref()).filter(|j| j.step == Step::Joined);
        let of_it = self.profiles.iter().filter(|p| p.is_saved && is_it(p));
        // Of equals the first, always the same.
        of_it.rev().max_by_key(|p| (joined.is_some_and(|j| j.profile == p.path), p.turn))
    }

    /// Whether nothing that a call can change is different: the switch, what is
    /// joined, which networks are saved, and which are joined by themselves.
    pub fn is_like(&self, before: &Picture) -> bool {
        let of = |p: &Picture| (p.is_on, p.is_held_off, p.radio.as_ref().map(|r| (r.path.clone(), r.joins.clone())));
        let profiles = |p: &Picture| p.profiles.iter().map(|p| (p.uuid.clone(), p.is_saved, p.joins_by_itself)).collect::<Vec<_>>();
        of(self) == of(before) && profiles(self) == profiles(before)
    }
}

impl Radio {
    /// How far this one is. None: it is over.
    pub fn step(&self, joined: &str) -> Option<Step> {
        self.joins.iter().find(|j| j.path == joined).map(|j| j.step).filter(|s| *s != Step::Ending)
    }
}

impl Step {
    fn of(state: u32) -> Step {
        match state {
            1 => Step::Joining,
            2 => Step::Joined,
            _ => Step::Ending,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub path: String,
    /// Of this profile alone, also after NetworkManager was started again.
    pub uuid: String,
    /// See `TURN`.
    pub turn: u32,
    /// As the interface knows it: ours, or made from what root's tools gave.
    pub network: String,
    pub is_ours: bool,
    pub name: Vec<u8>,
    pub security: Security,
    /// Only WPA3: never joined with less.
    pub is_strong_only: bool,
    pub joins_by_itself: bool,
    /// The hardware address that this network sees. One that root gave a word
    /// instead has that. None: neither yet.
    pub address: Option<String>,
    /// Kept for the next start, not only tried.
    pub is_saved: bool,
}

/// One base station.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    pub path: String,
    pub name: Vec<u8>,
    pub security: Security,
    pub strength: u8,
    /// When it was last heard, in seconds since the computer's start.
    pub seen: i64,
    /// Takes a password as WPA2 does.
    pub is_weak_too: bool,
    /// Open, and encrypts the radio link.
    pub is_encrypted: bool,
}

/// What is heard between two looks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Something is not as it was.
    Changed,
    /// The list of base stations, or the end of a look around.
    Near,
    Strength { point: String, strength: u8 },
    /// The radio went from one state to another, with a reason (or a cable did).
    Device { path: String, from: u32, to: u32, reason: u32 },
    /// An attempt to join has begun. Said before anything else of it, and all
    /// that is ever seen of one that is over at once: with WPA3 a wrong
    /// password takes 20 ms.
    Begun { path: String, profile: String, device: String },
    /// It is over. Its device has said why just before.
    Ended(String),
    /// The settings of one were written.
    Profile(String),
    /// The computer goes to sleep (true), or has woken: the login service's word.
    Sleeps(bool),
}

/// What is tried.
pub struct New<'a> {
    pub network: &'a str,
    pub name: &'a [u8],
    pub is_hidden: bool,
    pub lock: Lock<'a>,
    /// Another profile's settings, for a new password: everything but that
    /// stays as it was.
    pub like: Option<&'a Profile>,
    pub address: &'a str,
    /// See `TURN`; 0 for the first password.
    pub turn: u32,
}

#[derive(Clone, Copy)]
pub enum Lock<'a> {
    Open { is_encrypted: bool },
    Password { text: &'a str, is_strong_only: bool },
}

type Properties = HashMap<String, OwnedValue>;
type Settings = HashMap<String, Properties>;
/// To send: some of them ours.
type Written<'a> = HashMap<String, HashMap<String, Value<'a>>>;

pub struct Manager {
    bus: Connection,
    /// The connection on the bus that has NetworkManager's name now, "" when
    /// none has. Only its signals count: any program can send one that looks
    /// the same.
    owner: Arc<Mutex<Option<String>>>,
    /// The one that was read last.
    read_from: Option<String>,
    /// Asked for once, and again when it changed. None: not a Wi-Fi network.
    known: HashMap<String, Option<Profile>>,
    /// The number of each profile's state at the last `read`: another one after
    /// each change.
    versions: HashMap<String, u64>,
    /// The base stations that are listened to: all, one, or none.
    ears: Option<String>,
    has_missed: Arc<AtomicBool>,
}

fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    // SAFETY: fills an array of ours. Up to 256 bytes come whole.
    let n = unsafe { libc::getrandom(bytes.as_mut_ptr().cast(), N, 0) };
    assert_eq!(n, N as isize, "the kernel gives no random bytes");
    bytes
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A name for a network that is new here: never the Wi-Fi's, since the file
/// that NetworkManager keeps is called by it.
pub fn new_network() -> String {
    hex(&random::<8>())
}

/// A hardware address for one network: made up, for one device, and marked as
/// none that a maker gave out, so it is never the card's own.
pub fn new_address() -> String {
    let mut bytes = random::<6>();
    bytes[0] = bytes[0] & 0xfc | 2;
    bytes.map(|b| format!("{b:02x}")).join(":")
}

/// One of `new_network`, or one that root made, by its uuid, once it has a new
/// password from here.
fn is_ours(id: &str) -> bool {
    matches!(id.len(), 16 | 32) && id.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
}

fn uuid() -> String {
    let mut b = random::<16>();
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let h = hex(&b);
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

fn text(all: &Properties, name: &str) -> Option<String> {
    all.get(name)?.downcast_ref::<&str>().ok().map(String::from)
}

fn path(all: &Properties, name: &str) -> Option<String> {
    let path = all.get(name)?.downcast_ref::<&ObjectPath>().ok()?.to_string();
    (path != "/").then_some(path)
}

fn number(all: &Properties, name: &str) -> u32 {
    all.get(name).and_then(|v| v.downcast_ref::<u32>().ok()).unwrap_or(0)
}

fn is(all: &Properties, name: &str) -> Option<bool> {
    all.get(name)?.downcast_ref::<bool>().ok()
}

fn bytes(all: &Properties, name: &str) -> Vec<u8> {
    let array = all.get(name).and_then(|v| v.downcast_ref::<&Array>().ok());
    array.map(|a| a.iter().filter_map(|b| b.downcast_ref::<u8>().ok()).collect()).unwrap_or_default()
}

/// The objects of a list.
fn paths(all: &Properties, name: &str) -> impl Iterator<Item = String> {
    let list = all.get(name).and_then(|d| d.downcast_ref::<&Array>().ok());
    list.into_iter().flat_map(|d| d.iter()).filter_map(|d| Some(d.downcast_ref::<&ObjectPath>().ok()?.to_string()))
}

/// The devices that something active is on.
fn devices(active: &Properties) -> impl Iterator<Item = String> {
    paths(active, "Devices")
}

/// What others keep in a profile, we among them.
fn kept(settings: &Settings) -> HashMap<String, String> {
    settings.get("user").and_then(|u| u.get("data")?.try_clone().ok()?.try_into().ok()).unwrap_or_default()
}

fn turn(settings: &Settings) -> u32 {
    kept(settings).get(TURN).and_then(|t| t.parse().ok()).unwrap_or(0)
}

/// A profile's settings to send again, but for the address in its older form,
/// which is in there twice.
fn written<'a>(settings: Settings) -> Written<'a> {
    let part = |of: Properties| of.into_iter().map(|(name, value)| (name, value.into())).collect();
    let mut all: Written = settings.into_iter().map(|(name, of)| (name, part(of))).collect();
    all.entry(WIFI.into()).or_default().remove("cloned-mac-address");
    all
}

/// The addresses in one port's settings of each kind, IPv4's first: as plain
/// text, without those that work on the link alone or in the computer alone.
/// NetworkManager lists deprecated ones and ones still being checked too, and
/// does not say which; the kernel's flags for them are out of this service's
/// reach (`PrivateNetwork`).
fn addresses<'a>(configs: impl Iterator<Item = &'a Properties>) -> Vec<String> {
    let reaches = |address: &IpAddr| match address {
        IpAddr::V4(a) => !(a.is_link_local() || a.is_loopback() || a.is_unspecified() || a.is_multicast()),
        IpAddr::V6(a) => !(a.is_unicast_link_local() || a.is_loopback() || a.is_unspecified() || a.is_multicast()),
    };
    let mut all: Vec<String> = Vec::new();
    for config in configs {
        let entries = config.get("AddressData").and_then(|v| v.try_clone().ok()).and_then(|v| Vec::<Properties>::try_from(v).ok());
        for entry in entries.unwrap_or_default() {
            // Written again from the number: nothing else can be in it.
            let Some(address) = text(&entry, "address").and_then(|a| a.parse::<IpAddr>().ok()).filter(reaches) else { continue };
            let address = address.to_string();
            if !all.contains(&address) {
                all.push(address);
            }
        }
    }
    all.truncate(ADDRESSES_MAX);
    all
}

/// Whether the interface can say this name.
fn is_name(name: &[u8]) -> bool {
    (1..=32).contains(&name.len())
}

fn point(path: &str, all: &Properties) -> Option<Point> {
    const PASSWORD: u32 = 0x100;
    const COMPANY: u32 = 0x200 | 0x2000;
    const STRONG: u32 = 0x400;
    const ENCRYPTED: u32 = 0x800 | 0x1000;
    let (first, now) = (number(all, "WpaFlags"), number(all, "RsnFlags"));
    let is_closed = number(all, "Flags") & 1 != 0;
    let security = if now & (PASSWORD | STRONG) != 0 {
        Security::Password
    } else if now & COMPANY != 0 {
        Security::Enterprise
    } else if now & ENCRYPTED != 0 || (now == 0 && first == 0 && !is_closed) {
        Security::Open
    } else {
        // WEP, and WPA from before WPA2.
        Security::Other
    };
    let name = bytes(all, "Ssid");
    // One that hides its name is no network to show.
    (is_name(&name) && name.iter().any(|b| *b != 0)).then(|| Point {
        path: path.into(),
        name,
        security,
        strength: all.get("Strength").and_then(|v| v.downcast_ref::<u8>().ok()).unwrap_or(0),
        seen: all.get("LastSeen").and_then(|v| v.downcast_ref::<i32>().ok()).unwrap_or(-1).into(),
        is_weak_too: now & PASSWORD != 0,
        is_encrypted: now & ENCRYPTED != 0,
    })
}

fn profile(path: &str, settings: &Settings) -> Option<Profile> {
    let (own, wifi) = (settings.get("connection")?, settings.get(WIFI)?);
    if text(own, "type")? != WIFI {
        return None;
    }
    let key = settings.get(LOCK).map(|l| text(l, "key-mgmt").unwrap_or_default());
    let security = match key.as_deref() {
        None | Some("owe") => Security::Open,
        Some("wpa-psk" | "sae") => Security::Password,
        Some("wpa-eap" | "wpa-eap-suite-b-192" | "ieee8021x") => Security::Enterprise,
        Some(_) => Security::Other,
    };
    let (id, uuid) = (text(own, "id")?, text(own, "uuid")?);
    let is_ours = is_ours(&id);
    Some(Profile {
        path: path.into(),
        network: if is_ours { id } else { uuid.replace('-', "") },
        uuid,
        turn: turn(settings),
        is_ours,
        name: Some(bytes(wifi, "ssid")).filter(|n| is_name(n))?,
        security,
        is_strong_only: key.as_deref() == Some("sae"),
        joins_by_itself: is(own, BY_ITSELF) != Some(false),
        address: text(wifi, ADDRESS).map(|a| a.to_ascii_lowercase()),
        is_saved: false,
    })
}

/// The furthest of the computer's cables.
fn cable(states: impl Iterator<Item = (u32, bool)>) -> Option<Cable> {
    let of = |(state, is_plugged): (u32, bool)| match state {
        100 => (3, Cable::Joined),
        40..100 => (2, Cable::Joining),
        // Plugged in, and about to be joined.
        30 if is_plugged => (2, Cable::Joining),
        _ => (1, Cable::Unplugged),
    };
    states.map(of).max_by_key(|(far, _)| *far).map(|(_, cable)| cable)
}

/// What a signal means here. None: nothing.
fn heard(message: &Message) -> Option<Heard> {
    let header = message.header();
    let path = header.path()?.to_string();
    let body = message.body();
    match (header.interface()?.as_str(), header.member()?.as_str()) {
        (DEVICE, "StateChanged") => {
            let (to, from, reason) = body.deserialize().ok()?;
            Some(Heard::Device { path, from, to, reason })
        }
        (ACTIVE, "StateChanged") => {
            let (state, _): (u32, u32) = body.deserialize().ok()?;
            Some(if state == 4 { Heard::Ended(path) } else { Heard::Changed })
        }
        (OBJECTS, "InterfacesAdded") => {
            let (joined, of): (OwnedObjectPath, HashMap<String, Properties>) = body.deserialize().ok()?;
            let of = of.get(ACTIVE)?;
            let device = devices(of).next()?;
            Some(Heard::Begun { path: joined.to_string(), profile: self::path(of, "Connection")?, device })
        }
        (PROFILE, "Updated") => Some(Heard::Profile(path)),
        (PROPERTIES, "PropertiesChanged") => {
            let (of, changed, _): (String, Properties, Vec<String>) = body.deserialize().ok()?;
            let only = |names: &[&str]| changed.keys().all(|k| names.contains(&k.as_str()));
            match of.as_str() {
                POINT if only(&["Strength", "LastSeen"]) => {
                    let strength = changed.get("Strength")?.downcast_ref::<u8>().ok()?;
                    Some(Heard::Strength { point: path, strength })
                }
                POINT => Some(Heard::Near),
                // Every few seconds, on some radios.
                WIRELESS if only(&["Bitrate"]) => None,
                WIRELESS if only(&["AccessPoints", "LastScan", "Bitrate"]) => Some(Heard::Near),
                _ => Some(Heard::Changed),
            }
        }
        _ => Some(Heard::Changed),
    }
}

impl Manager {
    /// Listens from here on. `bus` is used by nobody else.
    pub async fn new(bus: Connection) -> Result<(Manager, mpsc::Receiver<Heard>), Fault> {
        let (owner, login) = (Arc::new(Mutex::new(None)), Arc::new(Mutex::new(None)));
        let (tell, told) = mpsc::channel(HEARD);
        // On a task of its own: the library stops reading, answers too, when a
        // stream that nobody empties is full.
        let (mut stream, whose, logins) = (MessageStream::from(&bus), owner.clone(), login.clone());
        let has_missed = Arc::new(AtomicBool::new(false));
        let missed = has_missed.clone();
        tokio::spawn(async move {
            use futures_lite::StreamExt;
            while let Some(message) = stream.next().await {
                let Ok(message) = message else { continue };
                if message.message_type() != Type::Signal {
                    continue;
                }
                let header = message.header();
                let sender = header.sender().map(|s| s.as_str());
                let what = if sender == Some(BUS) {
                    match message.body().deserialize::<(String, String, String)>() {
                        Ok((name, _, now)) if name == NAME => {
                            *whose.lock().unwrap_or_else(PoisonError::into_inner) = Some(now);
                            Some(Heard::Changed)
                        }
                        Ok((name, _, now)) if name == LOGIN => {
                            *logins.lock().unwrap_or_else(PoisonError::into_inner) = Some(now);
                            None
                        }
                        _ => None,
                    }
                } else if sender.is_some() && sender == whose.lock().unwrap_or_else(PoisonError::into_inner).as_deref() {
                    heard(&message)
                } else if sender.is_some() && sender == logins.lock().unwrap_or_else(PoisonError::into_inner).as_deref() {
                    let is_sleep = header.member().is_some_and(|m| m == SLEEP);
                    is_sleep.then(|| message.body().deserialize().ok()).flatten().map(Heard::Sleeps)
                } else {
                    None
                };
                if let Some(what) = what
                    && tell.try_send(what).is_err()
                {
                    missed.store(true, Ordering::Relaxed);
                }
            }
            // The stream ends with the bus; so does `told`, and the service.
        });
        let me = Manager { bus, owner, read_from: None, known: HashMap::new(), versions: HashMap::new(), ears: None, has_missed };
        let from = format!("type='signal',sender='{NAME}'");
        me.listen(&format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{NAME}'"), true).await?;
        for rule in [
            format!("interface='{NAME}'"),
            format!("interface='{SETTINGS}'"),
            format!("interface='{PROFILE}',member='Updated'"),
            format!("interface='{DEVICE}',member='StateChanged'"),
            format!("interface='{ACTIVE}',member='StateChanged'"),
            format!("interface='{OBJECTS}',member='InterfacesAdded',arg0path='{ACTIVES}'"),
            format!("interface='{PROPERTIES}',member='PropertiesChanged',arg0='{NAME}'"),
            format!("interface='{PROPERTIES}',member='PropertiesChanged',arg0='{WIRED}'"),
            format!("interface='{PROPERTIES}',member='PropertiesChanged',arg0='{WIRELESS}'"),
            // A port's addresses, and which object has them.
            format!("interface='{PROPERTIES}',member='PropertiesChanged',arg0='{DEVICE}'"),
            format!("interface='{PROPERTIES}',member='PropertiesChanged',arg0='{IP4}'"),
            format!("interface='{PROPERTIES}',member='PropertiesChanged',arg0='{IP6}'"),
        ] {
            me.listen(&format!("{from},{rule}"), true).await?;
        }
        me.listen(&format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{LOGIN}'"), true).await?;
        me.listen(&format!("type='signal',sender='{LOGIN}',interface='{LOGIN}.Manager',member='{SLEEP}'"), true).await?;
        for (name, owner) in [(NAME, &me.owner), (LOGIN, &login)] {
            let now = match me.send(BUS, "/org/freedesktop/DBus", BUS, "GetNameOwner", &name).await {
                Ok(m) => m.body().deserialize::<String>().ok(),
                Err(Fault::Refused(_)) => None,
                // The answer here, and not a lost one: it is not there yet.
                Err(Fault::Unknown(why)) if why == "org.freedesktop.DBus.Error.NameHasNoOwner" => None,
                Err(e) => return Err(e),
            };
            // Unless it has come or gone since: that was heard.
            owner.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(|| now.unwrap_or_default());
        }
        Ok((me, told))
    }

    fn owner(&self) -> Option<String> {
        self.owner.lock().unwrap_or_else(PoisonError::into_inner).clone().filter(|o| !o.is_empty())
    }

    pub fn is_there(&self) -> bool {
        self.owner().is_some()
    }

    async fn listen(&self, rule: &str, yes: bool) -> Result<(), Fault> {
        let what = if yes { "AddMatch" } else { "RemoveMatch" };
        self.send(BUS, "/org/freedesktop/DBus", BUS, what, &rule).await.map(drop)
    }

    /// Whose strength is heard: of every base station while somebody looks,
    /// else of the one that the computer is joined to.
    pub async fn listen_to(&mut self, is_looked_at: bool, joined: Option<&str>) -> Result<(), Fault> {
        let wanted = if is_looked_at { Some(format!("path_namespace='{POINTS}'")) } else { joined.map(|p| format!("path='{p}'")) };
        if wanted == self.ears {
            return Ok(());
        }
        let rule = |of: &str| format!("type='signal',sender='{NAME}',interface='{PROPERTIES}',member='PropertiesChanged',{of}");
        if let Some(old) = self.ears.take() {
            self.listen(&rule(&old), false).await?;
        }
        if let Some(new) = &wanted {
            self.listen(&rule(new), true).await?;
        }
        self.ears = wanted;
        Ok(())
    }

    async fn send<B: serde::Serialize + DynamicType>(&self, to: &str, path: &str, interface: &str, method: &str, body: &B) -> Result<Message, Fault> {
        let call = self.bus.call_method(Some(to), path, Some(interface), method, body);
        match tokio::time::timeout(TIME, call).await {
            Ok(Ok(reply)) => Ok(reply),
            Ok(Err(zbus::Error::MethodError(name, ..))) => {
                // The bus's words for one that is gone, or went before it answered.
                let is_lost = name.strip_prefix("org.freedesktop.DBus.Error.").is_some_and(|n| matches!(n, "NoReply" | "Disconnected" | "ServiceUnknown" | "NameHasNoOwner"));
                Err(if is_lost { Fault::Unknown(name.to_string()) } else { Fault::Refused(name.to_string()) })
            }
            // Not its text: it can hold what was sent.
            Ok(Err(_)) => Err(Fault::Unknown(format!("{method}: the bus"))),
            Err(_) => Err(Fault::Unknown(format!("{method}: nothing for {} s", TIME.as_secs()))),
        }
    }

    /// To NetworkManager as it is now, by its connection's name: a call never
    /// starts it.
    async fn call<B: serde::Serialize + DynamicType>(&self, path: &str, interface: &str, method: &str, body: &B) -> Result<Message, Fault> {
        let owner = self.owner().ok_or_else(|| Fault::Refused("it is not running".into()))?;
        self.send(&owner, path, interface, method, body).await
    }

    /// Whether something was heard and dropped since this was asked last: then
    /// only a new `read` tells how things are, with all settings asked for again.
    pub fn has_missed(&mut self) -> bool {
        let has_missed = self.has_missed.swap(false, Ordering::Relaxed);
        if has_missed {
            self.known.clear();
        }
        has_missed
    }

    /// The settings of this one are asked for again at the next `read`.
    pub fn forget(&mut self, profile: &str) {
        self.known.remove(profile);
    }

    /// Whether another process has NetworkManager's name than at the last `read`.
    fn is_another(&mut self) -> bool {
        let owner = self.owner();
        let is_another = owner != self.read_from;
        if is_another {
            self.known.clear();
            self.read_from = owner;
        }
        is_another
    }

    /// After NetworkManager was started again, a fault once: what was under way
    /// in the one before is not known, and its names mean something else now.
    pub async fn read(&mut self) -> Result<Picture, Fault> {
        let is_first = self.read_from.is_none();
        if self.is_another() && !is_first {
            return Err(Fault::Unknown("NetworkManager was stopped".into()));
        }
        type Objects = HashMap<OwnedObjectPath, HashMap<String, Properties>>;
        let unread = |what: &str| Fault::Unknown(format!("{what} cannot be read"));
        let answer = self.call("/org/freedesktop", OBJECTS, "GetManagedObjects", &()).await?;
        let objects: Objects = answer.body().deserialize().map_err(|_| unread("its state"))?;
        let objects: HashMap<String, _> = objects.into_iter().map(|(path, o)| (path.to_string(), o)).collect();
        let all = |interface: &'static str| objects.iter().filter_map(move |(path, o)| Some((path.as_str(), o.get(interface)?)));
        let main = all(NAME).find(|(path, _)| *path == PATH).ok_or_else(|| unread("its state"))?.1;

        self.known.retain(|path, _| objects.contains_key(path));
        self.versions = all(PROFILE).filter_map(|(path, of)| Some((path.into(), of.get("VersionId")?.downcast_ref::<u64>().ok()?))).collect();
        let mut profiles = Vec::new();
        for (path, of) in all(PROFILE) {
            if !self.known.contains_key(path) {
                let settings = match self.call(path, PROFILE, "GetSettings", &()).await {
                    Ok(answer) => answer.body().deserialize::<Settings>().map_err(|_| unread("a network"))?,
                    // Gone since: another look comes.
                    Err(Fault::Refused(_)) => continue,
                    Err(e) => return Err(e),
                };
                self.known.insert(path.into(), profile(path, &settings));
            }
            if let Some(Some(known)) = self.known.get(path) {
                let is_saved = number(of, "Flags") & 1 == 0 && !text(of, "Filename").unwrap_or_default().starts_with("/run/");
                profiles.push(Profile { is_saved, ..known.clone() });
            }
        }
        profiles.sort_by(|a, b| a.path.cmp(&b.path));

        let joins = |device: &str| -> Vec<Joined> {
            let one = |(path, a): (&str, &Properties)| {
                devices(a).find(|d| d == device)?;
                Some(Joined { path: path.into(), profile: self::path(a, "Connection")?, step: Step::of(number(a, "State")) })
            };
            let mut joins: Vec<_> = all(ACTIVE).filter_map(one).collect();
            joins.sort_by(|a, b| a.path.cmp(&b.path));
            joins
        };
        let is_managed = |device: &Properties| is(device, "Managed") != Some(false);
        let mut radios: Vec<Radio> = all(WIRELESS)
            .filter_map(|(path, r)| Some((path, r, objects.get(path)?.get(DEVICE)?)))
            .filter(|(_, _, d)| number(d, "DeviceType") == 2 && is_managed(d))
            .map(|(path, r, d)| {
                let (joins, now) = (joins(path), self::path(d, "ActiveConnection"));
                Radio {
                    path: path.into(),
                    looked: r.get("LastScan").and_then(|v| v.downcast_ref::<i64>().ok()).unwrap_or(-1),
                    joined: joins.iter().find(|j| Some(&j.path) == now.as_ref()).cloned(),
                    joins,
                    point: self::path(r, "ActiveAccessPoint"),
                    addresses: addresses([("Ip4Config", IP4), ("Ip6Config", IP6)].into_iter().filter_map(|(name, interface)| {
                        objects.get(&self::path(d, name)?)?.get(interface)
                    })),
                }
            })
            .collect();
        // With two of them: the one that is joined, else always the same.
        radios.sort_by(|a, b| (a.joined.is_none(), &a.path).cmp(&(b.joined.is_none(), &b.path)));
        let radio = radios.into_iter().next();
        let lists = radio.iter().filter_map(|r| objects.get(&r.path)?.get(WIRELESS)).flat_map(|r| paths(r, "AccessPoints"));
        let near: HashSet<String> = lists.chain(radio.iter().filter_map(|r| r.point.clone())).collect();
        let cables: Vec<_> = all(DEVICE).filter(|(_, d)| number(d, "DeviceType") == 1 && is_managed(d)).collect();
        let mut cable_joins: Vec<_> = cables.iter().filter(|(_, d)| number(d, "State") == 100).map(|(path, d)| self::path(d, "ActiveConnection").unwrap_or_else(|| path.to_string())).collect();
        cable_joins.sort();
        let now = Picture {
            is_on: is(main, "WirelessEnabled").unwrap_or(false),
            is_held_off: is(main, "WirelessHardwareEnabled") == Some(false),
            metered: match number(main, "Metered") {
                // Yes, and a guess that it is; no, and a guess that it is not.
                1 | 3 => Some(true),
                2 | 4 => Some(false),
                _ => None,
            },
            cable: cable(cables.iter().map(|(path, d)| {
                let is_plugged = objects.get(*path).and_then(|o| o.get(WIRED)).and_then(|w| is(w, "Carrier")) == Some(true);
                (number(d, "State"), is_plugged)
            })),
            cable_joins,
            radio,
            profiles,
            // Another radio's are out of reach for this one.
            points: all(POINT).filter(|(path, _)| near.contains(*path)).filter_map(|(path, p)| point(path, p)).collect(),
        };
        // Half of one and half of the next is no picture.
        if self.is_another() { Err(Fault::Unknown("NetworkManager was stopped".into())) } else { Ok(now) }
    }

    /// Looks around; with a name, also calls that one, as a network needs that
    /// hides it.
    pub async fn look(&self, radio: &Radio, name: Option<&[u8]>) -> Result<(), Fault> {
        let mut options: HashMap<&str, Value> = HashMap::new();
        if let Some(name) = name {
            options.insert("ssids", Value::from(vec![name.to_vec()]));
        }
        self.call(&radio.path, WIRELESS, "RequestScan", &options).await.map(drop)
    }

    /// Tries one, in memory alone. Its profile, and what is under way.
    pub async fn try_new<'n>(&self, radio: &Radio, new: &New<'n>) -> Result<(String, String), Fault> {
        let old = if let Some(like) = new.like { self.settings(&like.path).await? } else { HashMap::new() };
        let mut kept = kept(&old);
        if new.turn > 0 {
            kept.insert(TURN.into(), new.turn.to_string());
        }
        let mut all: Written<'n> = written(old);
        // What it notes about an old one, not a setting.
        all.entry("connection".into()).or_default().remove("timestamp");
        all.entry(WIFI.into()).or_default().remove("seen-bssids");
        let mut set = |part: &str, name: &str, value: Value<'n>| all.entry(part.into()).or_default().insert(name.into(), value);
        set("connection", "id", Value::from(new.network));
        set("connection", "uuid", Value::from(uuid()));
        set("connection", "type", Value::from(WIFI));
        set(WIFI, "ssid", Value::from(new.name.to_vec()));
        set(WIFI, "mode", Value::from("infrastructure"));
        set(WIFI, ADDRESS, Value::from(new.address));
        if new.is_hidden {
            set(WIFI, "hidden", Value::from(true));
        }
        if !kept.is_empty() {
            set("user", "data", Value::from(kept));
        }
        match new.lock {
            Lock::Open { is_encrypted: false } => {}
            Lock::Open { is_encrypted: true } => drop(set(LOCK, "key-mgmt", Value::from("owe"))),
            // "wpa-psk" is WPA2 and WPA3, whichever is the stronger there.
            Lock::Password { text, is_strong_only } => {
                set(LOCK, "key-mgmt", Value::from(if is_strong_only { "sae" } else { "wpa-psk" }));
                set(LOCK, "psk", Value::from(text));
            }
        }
        let options = HashMap::from([("persist", Value::from("memory"))]);
        let body = (all, object(&radio.path)?, object("/")?, options);
        let answer = self.call(PATH, NAME, "AddAndActivateConnection2", &body).await?;
        let (profile, joined, _): (OwnedObjectPath, OwnedObjectPath, Properties) =
            answer.body().deserialize().map_err(|_| Fault::Unknown("what it tries cannot be read".into()))?;
        Ok((profile.to_string(), joined.to_string()))
    }

    /// Joins one with what it has.
    pub async fn try_saved(&self, radio: &Radio, profile: &str) -> Result<String, Fault> {
        let answer = self.call(PATH, NAME, "ActivateConnection", &(object(profile)?, object(&radio.path)?, object("/")?)).await?;
        answer.body().deserialize::<OwnedObjectPath>().map(|p| p.to_string()).map_err(|_| Fault::Unknown("what it tries cannot be read".into()))
    }

    async fn settings(&self, profile: &str) -> Result<Settings, Fault> {
        let answer = self.call(profile, PROFILE, "GetSettings", &()).await?;
        answer.body().deserialize().map_err(|_| Fault::Unknown("a network cannot be read".into()))
    }

    /// Writes one setting of a network again. All others stay as they are, and
    /// so does its password, which is not among those that are read here. Refused
    /// where somebody else has changed it since the last `read`: theirs would be
    /// lost.
    async fn set(&mut self, profile: &Profile, part: &str, name: &str, value: Value<'_>) -> Result<(), Fault> {
        const TO_DISK: u32 = 1;
        const IN_MEMORY: u32 = 2;
        let mut all = written(self.settings(&profile.path).await?);
        all.entry(part.into()).or_default().insert(name.into(), value);
        let where_it_is = if profile.is_saved { TO_DISK } else { IN_MEMORY };
        let mut more: HashMap<&str, Value> = HashMap::new();
        if let Some(version) = self.versions.get(&profile.path) {
            more.insert("version-id", Value::from(*version));
        }
        self.known.remove(&profile.path);
        self.call(&profile.path, PROFILE, "Update2", &(all, where_it_is, more)).await.map(drop)
    }

    pub async fn set_joins_by_itself(&mut self, profile: &Profile, yes: bool) -> Result<(), Fault> {
        self.set(profile, "connection", BY_ITSELF, yes.into()).await
    }

    /// Seen by the network from the next join on.
    pub async fn set_address(&mut self, profile: &Profile, address: &str) -> Result<(), Fault> {
        self.set(profile, WIFI, ADDRESS, address.into()).await
    }

    pub async fn end(&self, joined: &str) -> Result<(), Fault> {
        self.call(PATH, NAME, "DeactivateConnection", &object(joined)?).await.map(drop)
    }

    /// What was tried is kept for the next start too, with the settings it has.
    pub async fn save(&self, profile: &str) -> Result<(), Fault> {
        const TO_DISK: u32 = 1;
        let as_it_is: HashMap<&str, HashMap<&str, Value>> = HashMap::new();
        let more: HashMap<&str, Value> = HashMap::new();
        self.call(profile, PROFILE, "Update2", &(as_it_is, TO_DISK, more)).await.map(drop)
    }

    pub async fn delete(&self, profile: &str) -> Result<(), Fault> {
        self.call(profile, PROFILE, "Delete", &()).await.map(drop)
    }

    pub async fn switch(&self, is_on: bool) -> Result<(), Fault> {
        self.call(PATH, PROPERTIES, "Set", &(NAME, "WirelessEnabled", Value::from(is_on))).await.map(drop)
    }
}

fn object(path: &str) -> Result<ObjectPath<'_>, Fault> {
    ObjectPath::try_from(path).map_err(|_| Fault::Refused("not a path".into()))
}
