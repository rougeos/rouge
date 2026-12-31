// SPDX-License-Identifier: GPL-3.0-only
//! The thread that joins networks against a NetworkManager of the tests' own,
//! over a private connection. It says what the real one was heard to say with
//! virtual radios (os/tests/network-answers-guest.py).

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex};
use std::sync::mpsc::channel;

use futures_lite::StreamExt;
use serde_json::Value as Json;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use zbus::message::{Message, Type};
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MessageStream};

use super::*;
use crate::people::tests::people;
use crate::messages::Call;
use crate::folder::Folders;
use crate::folder::tests::{ONE, TWO, accounts};
use crate::screen::{AtScreen, Who};

const NM: &str = "org.freedesktop.NetworkManager";
const TOP: &str = "/org/freedesktop/NetworkManager";
const RADIO: &str = "/org/freedesktop/NetworkManager/Devices/3";
const CABLE: &str = "/org/freedesktop/NetworkManager/Devices/2";
const OURS: &str = ":1.5";
const LOGIN: &str = ":1.3";
const RIGHT: &str = "correct horse";
const PASSWORD: u32 = 0x100;
const STRONG: u32 = 0x400;

type Settings = HashMap<String, HashMap<String, OwnedValue>>;

/// How a base station meets a computer with the right password.
#[derive(Clone, Copy, PartialEq)]
enum Meets {
    LetsIn,
    /// Ends with this reason.
    Ends(u32),
    /// Says nothing.
    Waits,
}

#[derive(Clone)]
struct Station {
    name: Vec<u8>,
    flags: u32,
    password: Option<&'static str>,
    strength: u8,
    meets: Meets,
    is_hidden: bool,
    /// Still in the list, and not heard for a while.
    is_gone: bool,
}

struct Kept {
    settings: Settings,
    is_saved: bool,
    /// Another one after each change.
    version: u64,
}

/// A method, and what happens then.
type Then = (&'static str, fn(&mut World));

#[derive(Default)]
struct World {
    is_stopped: bool,
    is_off: bool,
    is_held: bool,
    has_no_radio: bool,
    cable: u32,
    /// Counts what the cable was joined to.
    cable_turn: u32,
    /// A cable that NetworkManager leaves alone.
    is_cable_ignored: bool,
    stations: Vec<Station>,
    /// The addresses of the radio's port, IPv4 and IPv6, and of the cable's.
    ip4: Vec<&'static str>,
    ip6: Vec<&'static str>,
    cable_ip: Vec<&'static str>,
    /// What only another radio hears.
    strays: Vec<Station>,
    /// The names that were called, so that a hidden one answers.
    called: BTreeSet<Vec<u8>>,
    profiles: BTreeMap<String, Kept>,
    active: Option<(String, String, u32)>,
    /// Not joined by itself: left, or its password did not work.
    blocked: BTreeSet<String>,
    looked: i64,
    count: u32,
    /// Methods that are refused, those that get a yes and do nothing, those that
    /// get no answer, and those that were called.
    refuses: BTreeSet<&'static str>,
    ignores: BTreeSet<&'static str>,
    silences: BTreeSet<&'static str>,
    /// Those that are done, and whose answer is lost.
    loses: BTreeSet<&'static str>,
    /// Who is at the screen.
    at: Arc<Mutex<Option<u32>>>,
    /// Takes a write, and the network has no address all the same.
    keeps_no_address: bool,
    /// What happens at the next call of this one, before it is looked at.
    then: Option<Then>,
    /// A look around finds what is there, and nobody says when it is over.
    is_mute: bool,
    /// So much is said during the next read that some of it is not heard.
    is_flooding: bool,
    /// So often is there another profile to take away once one was; and then
    /// NetworkManager is gone.
    breeds: usize,
    /// Gone with the answer to this call.
    stops_soon: bool,
    calls: Vec<String>,
    /// Said before the answer to the call under way, and after it.
    first: Vec<Message>,
    out: Vec<Message>,
    /// The attempt whose end comes a little later.
    due: Option<String>,
}

/// Puts one object's interface into what the stand-in says it manages.
type Add<'a> = dyn FnMut(&str, &str, &[(&'static str, Value<'static>)]) + 'a;

fn station(name: &str, flags: u32) -> Station {
    let password = (flags & (PASSWORD | STRONG) != 0).then_some(RIGHT);
    Station { name: name.into(), flags, password, strength: 80, meets: Meets::LetsIn, is_hidden: false, is_gone: false }
}

fn get(settings: &Settings, part: &str, name: &str) -> Option<String> {
    settings.get(part)?.get(name)?.downcast_ref::<&str>().ok().map(String::from)
}

fn ssid(settings: &Settings) -> Vec<u8> {
    Vec::<u8>::try_from(settings["802-11-wireless"]["ssid"].try_clone().unwrap()).unwrap()
}

fn object(path: &str) -> ObjectPath<'static> {
    ObjectPath::try_from(path.to_string()).unwrap()
}

impl World {
    fn signal<B: serde::Serialize + zbus::zvariant::DynamicType>(&mut self, sender: &str, path: &str, interface: &str, name: &str, body: &B) {
        let signal = Message::signal(path, interface, name).unwrap().sender(sender).unwrap();
        self.out.push(signal.build(body).unwrap());
    }

    fn changed(&mut self) {
        let what: HashMap<&str, Value> = HashMap::from([("ActiveConnections", Value::from(0u32))]);
        self.signal(OURS, TOP, "org.freedesktop.DBus.Properties", "PropertiesChanged", &(NM, what, Vec::<&str>::new()));
    }

    fn radio(&mut self, from: u32, to: u32, reason: u32) {
        self.signal(OURS, RADIO, &format!("{NM}.Device"), "StateChanged", &(to, from, reason));
    }

    fn tried(&mut self, path: &str, state: u32) {
        self.signal(OURS, path, &format!("{NM}.Connection.Active"), "StateChanged", &(state, 0u32));
    }

    /// A profile as root would make it.
    fn keep(&mut self, id: &str, name: &str, password: Option<&str>, is_saved: bool) -> String {
        let of = |all: &[(&str, Value)]| all.iter().map(|(k, v)| (k.to_string(), v.try_to_owned().unwrap())).collect::<HashMap<_, _>>();
        self.count += 1;
        let mut settings = Settings::from([
            ("connection".into(), of(&[("id", id.into()), ("uuid", format!("{:08x}-0000-4000-8000-000000000000", self.count).into()), ("type", "802-11-wireless".into())])),
            ("802-11-wireless".into(), of(&[("ssid", name.as_bytes().to_vec().into()), ("assigned-mac-address", format!("02:00:00:00:00:{:02X}", self.count).into())])),
        ]);
        if let Some(password) = password {
            settings.insert("802-11-wireless-security".into(), of(&[("key-mgmt", "wpa-psk".into()), ("psk", password.into())]));
        }
        let path = format!("{TOP}/Settings/{}", self.count);
        self.profiles.insert(path.clone(), Kept { settings, is_saved, version: 1 });
        path
    }

    /// Root's own tool changes another setting.
    fn edits(&mut self, name: &str) {
        let (path, kept) = self.profiles.iter_mut().find(|(_, k)| ssid(&k.settings) == name.as_bytes()).unwrap();
        kept.version += 1;
        kept.settings.get_mut("connection").unwrap().insert("metered".into(), Value::from(1i32).try_to_owned().unwrap());
        let path = path.clone();
        self.signal(OURS, &path, &format!("{NM}.Settings.Connection"), "Updated", &());
    }

    fn near(&self) -> impl Iterator<Item = (usize, &Station)> {
        self.stations.iter().enumerate().filter(|(_, s)| !s.is_hidden || self.called.contains(&s.name))
    }

    fn activate(&mut self, profile: &str) -> String {
        if let Some((path, _, state)) = self.active.take() {
            self.radio(if state == 2 { 100 } else { 50 }, 110, 60);
            self.tried(&path, 4);
        }
        self.count += 1;
        let path = format!("{TOP}/ActiveConnection/{}", self.count);
        self.active = Some((path.clone(), profile.into(), 1));
        let of = HashMap::from([("Connection", Value::from(object(profile))), ("Devices", vec![object(RADIO)].into()), ("State", 1u32.into())]);
        let of = HashMap::from([(format!("{NM}.Connection.Active"), of)]);
        self.signal(OURS, "/org/freedesktop", "org.freedesktop.DBus.ObjectManager", "InterfacesAdded", &(object(&path), of));
        self.radio(30, 40, 0);
        self.tried(&path, 1);
        self.due = Some(path.clone());
        self.changed();
        path
    }

    /// The end of the attempt that is due.
    fn meet(&mut self) {
        let Some((path, profile, _)) = self.active.clone().filter(|(p, ..)| Some(p) == self.due.take().as_ref()) else { return };
        let settings = &self.profiles[&profile].settings;
        let (name, password) = (ssid(settings), get(settings, "802-11-wireless-security", "psk"));
        let station = self.stations.iter().find(|s| s.name == name).cloned();
        let reason = match station {
            None => 53,
            Some(s) if s.password.is_some() && s.password != password.as_deref() => 7,
            Some(Station { meets: Meets::LetsIn, .. }) => {
                self.active = Some((path.clone(), profile, 2));
                self.radio(90, 100, 0);
                self.tried(&path, 2);
                return self.changed();
            }
            Some(Station { meets: Meets::Ends(reason), .. }) => reason,
            Some(_) => return,
        };
        self.active = None;
        self.radio(60, 120, reason);
        self.tried(&path, 4);
        self.radio(120, 30, 0);
        self.blocked.insert(profile);
        self.changed();
        self.join_by_itself();
    }

    fn join_by_itself(&mut self) {
        if self.active.is_some() || self.is_off {
            return;
        }
        let is_near = |kept: &Kept| self.near().any(|(_, s)| s.name == ssid(&kept.settings));
        let next = self.profiles.iter().find(|(path, kept)| !self.blocked.contains(*path) && is_near(kept)).map(|(path, _)| path.clone());
        if let Some(next) = next {
            self.activate(&next);
        }
    }

    fn end(&mut self, reason: u32) {
        if let Some((path, profile, state)) = self.active.take() {
            self.radio(if state == 2 { 100 } else { 50 }, 30, reason);
            self.tried(&path, 4);
            self.blocked.insert(profile);
            self.changed();
        }
    }

    fn objects(&self) -> HashMap<OwnedObjectPath, HashMap<String, HashMap<&'static str, Value<'static>>>> {
        let mut all: HashMap<OwnedObjectPath, HashMap<String, HashMap<&str, Value>>> = HashMap::new();
        let mut add = |path: &str, interface: &str, of: &[(&'static str, Value<'static>)]| {
            let of = of.iter().map(|(k, v)| (*k, v.try_clone().unwrap())).collect();
            all.entry(object(path).into()).or_default().insert(interface.into(), of);
        };
        // A port's settings of each kind, and which object the port names.
        let config = |add: &mut Add, kind: u8, port: u8, all: &[&'static str]| {
            let data: Vec<HashMap<String, Value>> = all.iter().map(|a| HashMap::from([("address".into(), Value::from(*a)), ("prefix".into(), Value::from(24u32))])).collect();
            let path = format!("{TOP}/IP{kind}Config/{port}");
            add(&path, &format!("{NM}.IP{kind}Config"), &[("AddressData", data.into())]);
            path
        };
        let (wifi4, wifi6) = (config(&mut add, 4, 3, &self.ip4), config(&mut add, 6, 3, &self.ip6));
        add(TOP, NM, &[("WirelessEnabled", (!self.is_off).into()), ("WirelessHardwareEnabled", (!self.is_held).into()), ("Metered", 4u32.into())]);
        if self.cable != 0 {
            add(CABLE, &format!("{NM}.Device"), &[("DeviceType", 1u32.into()), ("Managed", (!self.is_cable_ignored).into()), ("State", self.cable.into()), ("ActiveConnection", object(&format!("{TOP}/ActiveConnection/cable{}", self.cable_turn)).into())]);
            add(CABLE, &format!("{NM}.Device.Wired"), &[("Carrier", (self.cable > 20).into())]);
            let its = config(&mut add, 4, 2, &self.cable_ip);
            add(CABLE, &format!("{NM}.Device"), &[("DeviceType", 1u32.into()), ("Managed", (!self.is_cable_ignored).into()), ("State", self.cable.into()), ("ActiveConnection", object(&format!("{TOP}/ActiveConnection/cable{}", self.cable_turn)).into()), ("Ip4Config", object(&its).into())]);
        }
        if !self.has_no_radio {
            let on = self.active.as_ref().map_or("/", |(path, ..)| path);
            add(RADIO, &format!("{NM}.Device"), &[("DeviceType", 2u32.into()), ("Managed", true.into()), ("ActiveConnection", object(on).into()), ("Ip4Config", object(&wifi4).into()), ("Ip6Config", object(&wifi6).into())]);
            let name = self.active.as_ref().filter(|(.., s)| *s == 2).map(|(_, p, _)| ssid(&self.profiles[p].settings));
            let point = self.near().find(|(_, s)| Some(&s.name) == name.as_ref()).map_or("/".into(), |(n, _)| format!("{TOP}/AccessPoint/{n}"));
            let points: Vec<_> = self.near().map(|(n, _)| object(&format!("{TOP}/AccessPoint/{n}"))).collect();
            add(RADIO, &format!("{NM}.Device.Wireless"), &[("LastScan", self.looked.into()), ("ActiveAccessPoint", object(&point).into()), ("AccessPoints", points.into())]);
        }
        for (n, s) in self.near().chain(self.strays.iter().enumerate().map(|(n, s)| (n + 100, s))) {
            let seen = since_start().as_secs() as i32 - if s.is_gone { 30 } else { 0 };
            let of = [("LastSeen", seen.into()), ("Ssid", s.name.clone().into()), ("Strength", s.strength.into()), ("RsnFlags", s.flags.into()), ("WpaFlags", 0u32.into()), ("Flags", 0u32.into())];
            add(&format!("{TOP}/AccessPoint/{n}"), &format!("{NM}.AccessPoint"), &of);
        }
        for (path, kept) in &self.profiles {
            add(path, &format!("{NM}.Settings.Connection"), &[("Flags", u32::from(!kept.is_saved).into()), ("Filename", "".into()), ("VersionId", kept.version.into())]);
        }
        if let Some((path, profile, state)) = &self.active {
            let of = [("Connection", object(profile).into()), ("Devices", vec![object(RADIO)].into()), ("State", (*state).into())];
            add(path, &format!("{NM}.Connection.Active"), &of);
        }
        all
    }

    /// What is asked of it. None: refused.
    async fn answer(&mut self, bus: &Connection, call: &Message) -> Option<()> {
        let (header, body) = (call.header(), call.body());
        let (path, method) = (header.path()?.to_string(), header.member()?.to_string());
        self.calls.push(method.clone());
        if let Some((_, then)) = self.then.take_if(|(at, _)| *at == method) {
            then(self);
        }
        for signal in self.first.drain(..) {
            bus.send(&signal).await.unwrap();
        }
        if self.silences.contains(&*method) {
            return Some(());
        }
        if self.is_stopped && method != "AddMatch" && method != "RemoveMatch" || self.refuses.contains(&*method) {
            return None;
        }
        let ok = match &*method {
            "AddMatch" | "RemoveMatch" => bus.reply(&header, &()).await,
            "GetNameOwner" if body.deserialize::<String>().unwrap() == NM => bus.reply(&header, &OURS).await,
            "GetNameOwner" => bus.reply(&header, &LOGIN).await,
            "GetManagedObjects" => {
                let objects = self.objects();
                if std::mem::take(&mut self.is_flooding) {
                    for _ in 0..2000 {
                        let what: HashMap<&str, Value> = HashMap::from([("Strength", Value::from(80u8))]);
                        self.signal(OURS, &format!("{TOP}/AccessPoint/0"), "org.freedesktop.DBus.Properties", "PropertiesChanged", &(format!("{NM}.AccessPoint"), what, Vec::<&str>::new()));
                    }
                    self.cable = 100;
                    self.changed();
                    for signal in self.out.drain(..) {
                        bus.send(&signal).await.unwrap();
                    }
                }
                bus.reply(&header, &objects).await
            }
            "GetSettings" => {
                let mut settings: Settings = HashMap::new();
                for (part, of) in &self.profiles.get(&path)?.settings {
                    let open = of.iter().filter(|(k, _)| *k != "psk").map(|(k, v)| (k.clone(), v.try_clone().unwrap()));
                    settings.insert(part.clone(), open.collect());
                }
                bus.reply(&header, &settings).await
            }
            "RequestScan" => {
                let options: HashMap<String, OwnedValue> = body.deserialize().unwrap();
                if let Some(names) = options.get("ssids") {
                    self.called.extend(Vec::<Vec<u8>>::try_from(names.try_clone().unwrap()).unwrap());
                }
                if !self.is_mute {
                    self.looked += 1;
                    self.changed();
                }
                bus.reply(&header, &()).await
            }
            "AddAndActivateConnection2" => {
                let (settings, ..): (Settings, OwnedObjectPath, OwnedObjectPath, HashMap<String, OwnedValue>) = body.deserialize().unwrap();
                self.count += 1;
                let profile = format!("{TOP}/Settings/{}", self.count);
                self.profiles.insert(profile.clone(), Kept { settings, is_saved: false, version: 1 });
                let active = self.activate(&profile);
                bus.reply(&header, &(object(&profile), object(&active), HashMap::<&str, Value>::new())).await
            }
            "ActivateConnection" => {
                let (profile, ..): (OwnedObjectPath, OwnedObjectPath, OwnedObjectPath) = body.deserialize().unwrap();
                let active = self.activate(profile.as_str());
                bus.reply(&header, &object(&active)).await
            }
            "DeactivateConnection" | "Set" if self.ignores.contains(&*method) => bus.reply(&header, &()).await,
            "DeactivateConnection" => {
                self.end(39);
                self.join_by_itself();
                bus.reply(&header, &()).await
            }
            "Update2" | "Delete" if self.ignores.contains(&*method) => bus.reply(&header, &HashMap::<&str, Value>::new()).await,
            "Update2" => {
                let (settings, place, more): (Settings, u32, HashMap<String, OwnedValue>) = body.deserialize().unwrap();
                let kept = self.profiles.get_mut(&path)?;
                if more.get("version-id").is_some_and(|v| v.downcast_ref::<u64>().unwrap() != kept.version) {
                    return None;
                }
                kept.version += 1;
                kept.is_saved |= place == 1;
                if !settings.is_empty() {
                    // All of it anew, but for a password that is not sent.
                    let password = kept.settings.get_mut("802-11-wireless-security").and_then(|l| l.remove("psk"));
                    kept.settings = settings;
                    if self.keeps_no_address {
                        kept.settings.get_mut("802-11-wireless").unwrap().remove("assigned-mac-address");
                    }
                    if let (Some(lock), Some(password)) = (kept.settings.get_mut("802-11-wireless-security"), password) {
                        lock.entry("psk".into()).or_insert(password);
                    }
                    self.signal(OURS, &path, &format!("{NM}.Settings.Connection"), "Updated", &());
                }
                self.changed();
                if self.loses.contains(&*method) {
                    return Some(());
                }
                bus.reply(&header, &HashMap::<&str, Value>::new()).await
            }
            "Delete" => {
                if self.active.as_ref().is_some_and(|(_, p, _)| *p == path) {
                    self.end(38);
                }
                self.profiles.remove(&path)?;
                if self.breeds > 0 {
                    self.breeds -= 1;
                    self.keep("bbbbbbbbbbbbbbbb", "Cafe", None, false);
                    self.stops_soon = self.breeds == 0;
                }
                self.changed();
                self.join_by_itself();
                bus.reply(&header, &()).await
            }
            "Set" => {
                let (_, _, on): (String, String, Value) = body.deserialize().unwrap();
                self.is_off = !bool::try_from(on).unwrap();
                self.end(40);
                self.changed();
                self.join_by_itself();
                if self.loses.contains(&*method) {
                    return Some(());
                }
                bus.reply(&header, &()).await
            }
            other => panic!("the service calls {other}"),
        };
        ok.unwrap();
        if std::mem::take(&mut self.stops_soon) {
            self.stop(true);
        }
        Some(())
    }

    /// The radio's port has these from now on, and says so as NetworkManager
    /// does.
    fn readdress(&mut self, ip4: &[&'static str], ip6: &[&'static str]) {
        (self.ip4, self.ip6) = (ip4.to_vec(), ip6.to_vec());
        for kind in [4, 6] {
            let what: HashMap<&str, Value> = HashMap::from([("AddressData", Value::from(0u32))]);
            let interface = format!("{NM}.IP{kind}Config");
            self.signal(OURS, &format!("{TOP}/IP{kind}Config/3"), "org.freedesktop.DBus.Properties", "PropertiesChanged", &(interface, what, Vec::<&str>::new()));
        }
    }

    /// Who says that the computer goes to sleep, or has woken.
    fn sleeps(&mut self, sender: &str, is_going: bool) {
        self.signal(sender, "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "PrepareForSleep", &is_going);
    }

    fn stop(&mut self, is_stopped: bool) {
        self.is_stopped = is_stopped;
        self.active = None;
        let (old, new) = if is_stopped { (OURS, "") } else { ("", OURS) };
        self.signal("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameOwnerChanged", &(NM, old, new));
    }
}

type Task = Box<dyn FnOnce(&mut World) + Send>;

struct Bed {
    hub: Arc<Hub>,
    /// Who is at the screen.
    at: Arc<Mutex<Option<u32>>>,
    folder: PathBuf,
    world: UnboundedSender<Task>,
}

const ANN: Who = Who::Program(1000);

/// The stand-in, from here on, and a connection to it.
async fn stand_in(prepare: impl FnOnce(&mut World) + Send + 'static, mut to_do: UnboundedReceiver<Task>) -> Connection {
    let (ours, its) = tokio::net::UnixStream::pair().unwrap();
    let guid = zbus::Guid::generate();
    let server = zbus::connection::Builder::unix_stream(its).server(guid).unwrap().p2p().build();
    let client = zbus::connection::Builder::unix_stream(ours).p2p().build();
    let (server, client) = tokio::join!(server, client);
    let (server, client) = (server.unwrap(), client.unwrap());
    tokio::spawn(async move {
        let mut world = World::default();
        prepare(&mut world);
        world.out.clear();
        let mut calls = MessageStream::from(&server);
        let mut due = (None, tokio::time::Instant::now());
        loop {
            // From when it is due, however much is asked meanwhile.
            if due.0 != world.due {
                due = (world.due.clone(), tokio::time::Instant::now() + Duration::from_millis(15));
            }
            tokio::select! {
                call = calls.next() => {
                    let Some(Ok(call)) = call else { return };
                    if call.message_type() == Type::MethodCall && world.answer(&server, &call).await.is_none() {
                        // The bus's own word for a name that nobody has.
                        let is_owner = call.header().member().is_some_and(|m| m.as_str() == "GetNameOwner");
                        let name = if is_owner { "org.freedesktop.DBus.Error.NameHasNoOwner" } else { "org.example.No" };
                        server.reply_error(&call.header(), name, &"Home is not to be logged").await.unwrap();
                    }
                }
                task = to_do.recv() => match task { Some(task) => task(&mut world), None => return },
                () = tokio::time::sleep_until(due.1), if world.due.is_some() => world.meet(),
            }
            for signal in world.out.drain(..) {
                server.send(&signal).await.unwrap();
            }
        }
    });
    client
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()
}

/// With Ann at the screen, who never chose.
fn bed(name: &str, prepare: impl FnOnce(&mut World) + Send + 'static) -> Bed {
    bed_in(people(name).0, prepare)
}

/// Nothing is kept but that this account has Wi-Fi off.
fn has_it_off(folder: &Path, number: u32) {
    let account = serde_json::json!({"number": number, "folder": if number == 1000 { ONE } else { TWO }});
    std::fs::write(folder.join("state/people.json"), serde_json::json!({"off": [account], "saved": {}}).to_string()).unwrap();
}

fn bed_in(folder: PathBuf, prepare: impl FnOnce(&mut World) + Send + 'static) -> Bed {
    bed_of(folder, Arc::new(Mutex::new(Some(1000))), prepare)
}

fn bed_of(folder: PathBuf, at: Arc<Mutex<Option<u32>>>, prepare: impl FnOnce(&mut World) + Send + 'static) -> Bed {
    bed_wired(folder, at, None, prepare)
}

fn bed_wired(folder: PathBuf, at: Arc<Mutex<Option<u32>>>, wired: Option<watch::Receiver<Option<Wired>>>, prepare: impl FnOnce(&mut World) + Send + 'static) -> Bed {
    let _ = std::fs::create_dir(folder.join("area"));
    let (shown, seen) = (at.clone(), at.clone());
    let hub = Arc::new(Hub::new(move || shown.lock().unwrap().map(|uid| AtScreen { uid, class: "user".into() })));
    let (tasks, to_do) = unbounded_channel::<Task>();
    let (shared, place) = (hub.clone(), folder.clone());
    std::thread::spawn(move || {
        runtime().block_on(async move {
            let prepare = |w: &mut World| {
                w.at = seen;
                prepare(w);
            };
            let client = stand_in(prepare, to_do).await;
            let file = StateFile::new(&place).unwrap();
            let folders = Folders { accounts: place.join("accounts"), sys: place.join("sys") };
            let people = People::new(place.join("state"), folders);
            let ended = serve(&shared, file, people, client, &place.join("area"), &place.join("online"), None, wired).await;
            rouge_peer::log!("the service ended: {ended:?}");
        });
    });
    Bed { hub, at, folder, world: tasks }
}

fn wish(method: &str, parameters: Json) -> Wish {
    let call = serde_json::json!({"method": format!("com.rougeos.Network.{method}"), "parameters": parameters});
    let Ok(Call::Do(wish)) = crate::messages::parse(call.to_string().as_bytes()) else { panic!("{call}") };
    wish
}

fn join(name: &str, password: &str) -> Wish {
    let base64 = |text: &str| crate::messages::to_base64(text.as_bytes());
    match password {
        "" => wish("Join", serde_json::json!({"name": base64(name), "security": "open"})),
        _ => wish("Join", serde_json::json!({"name": base64(name), "security": "password", "password": base64(password)})),
    }
}

fn join_saved(network: &str, password: &str) -> Wish {
    match password {
        "" => wish("JoinSaved", serde_json::json!({"network": network})),
        _ => wish("JoinSaved", serde_json::json!({"network": network, "password": crate::messages::to_base64(password.as_bytes())})),
    }
}

fn not_joined(why: NotJoined) -> Reply {
    Reply::End(End::NotJoined(why))
}

fn unavailable(why: Unavailable) -> Reply {
    Reply::End(End::Unavailable(why))
}

impl Bed {
    fn ask(&self, wish: Wish) -> Reply {
        self.hub.ask(ANN, wish, Duration::from_secs(80), &|_| false).unwrap()
    }

    fn world<T: Send + 'static>(&self, f: impl FnOnce(&mut World) -> T + Send + 'static) -> T {
        let (tell, told) = channel();
        self.world.send(Box::new(move |w| drop(tell.send(f(w))))).unwrap_or_else(|_| panic!("it has ended"));
        told.recv().unwrap()
    }

    /// The file, null when there is none.
    fn state(&self) -> Json {
        std::fs::read(self.folder.join("state.json")).map_or(Json::Null, |b| serde_json::from_slice(&b).unwrap())
    }

    fn until(&self, what: &str, test: impl Fn(&Json) -> bool) -> Json {
        for _ in 0..3000 {
            let state = self.state();
            if test(&state) {
                return state;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("not {what}: {}", self.state());
    }

    /// The name of the network that the computer is on.
    fn joined(&self) -> Option<String> {
        self.state()["wifi"]["joined"]["name"]["text"].as_str().map(String::from)
    }

    fn until_on(&self, name: &str) -> Json {
        self.until(&format!("on {name}"), |s| s["wifi"]["joined"]["name"]["text"] == name && s["wifi"]["joining"].is_null())
    }

    /// Every profile: its id, its Wi-Fi's name, whether it is saved.
    fn profiles(&self) -> Vec<(String, String, bool)> {
        self.world(|w| w.profiles.values().map(|k| (get(&k.settings, "connection", "id").unwrap(), String::from_utf8(ssid(&k.settings)).unwrap(), k.is_saved)).collect())
    }

    /// The list, once the first look around is over.
    fn near(&self) -> Vec<Json> {
        let place = self.hub.look(1000).ok().unwrap();
        for _ in 0..3000 {
            let near = place.now().unwrap();
            if !near.is_looking {
                return near.networks.iter().map(|n| serde_json::to_value(n).unwrap()).collect();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("it looks around for ever");
    }
}

const HOME: &str = "00112233445566aa";

/// On Home, which is saved, with others near by.
fn at_home(w: &mut World) {
    w.stations = vec![station("Home", PASSWORD), station("Work", PASSWORD | STRONG), station("Cafe", 0)];
    w.keep(HOME, "Home", Some(RIGHT), true);
    w.join_by_itself();
}

#[test]
fn a_new_network_is_joined_and_then_saved() {
    let bed = bed("new", at_home);
    let before = bed.until_on("Home");
    assert_eq!((&before["internet"], &before["metered"], &before["kept"]), (&"unknown".into(), &false.into(), &false.into()));
    let Reply::Joined { network: Some(network), password_saved: true } = bed.ask(join("Work", RIGHT)) else { panic!() };
    // The file says it already.
    let state = bed.state();
    assert_eq!(state["wifi"], serde_json::json!({"on": true, "joined": {"name": {"text": "Work", "bytes": "V29yaw=="}, "security": "password", "bars": 3, "network": network, "addresses": []}}));
    assert!(state["saved"].as_u64() > before["saved"].as_u64());
    // Under a name of ours: the file it is kept in is called by it.
    assert!(network.len() == 16 && !network.contains("Work"));
    assert_eq!(bed.profiles(), [(HOME.into(), "Home".into(), true), (network.clone(), "Work".into(), true)]);
    assert!(bed.world(|w| w.profiles.values().last().map(|k| get(&k.settings, "802-11-wireless-security", "key-mgmt").unwrap())) == Some("wpa-psk".into()));
    // Again, and by its identifier: it is there already, and nothing is done.
    bed.world(|w| w.calls.clear());
    assert_eq!(bed.ask(join_saved(&network, "")), Reply::JoinedSaved { password_saved: true });
    assert!(bed.world(|w| w.calls.iter().all(|c| !c.contains("Activate"))));
    assert!(matches!(bed.ask(join("Cafe", "")), Reply::Joined { network: Some(_), password_saved: true }));
    assert_eq!(bed.joined().as_deref(), Some("Cafe"));
}

#[test]
fn each_way_that_a_join_fails() {
    let bed = bed("fails", at_home);
    bed.until_on("Home");
    for (password, meets, why) in [
        ("incorrect horse", Meets::LetsIn, NotJoined::WrongPassword),
        (RIGHT, Meets::Ends(5), NotJoined::NoAddress),
        (RIGHT, Meets::Ends(8), NotJoined::Refused),
        (RIGHT, Meets::Ends(53), NotJoined::Refused),
        (RIGHT, Meets::Ends(37), NotJoined::Interrupted),
    ] {
        bed.world(move |w| w.stations[1].meets = meets);
        assert_eq!(bed.ask(join("Work", password)), not_joined(why));
        assert!(bed.state()["wifi"]["joining"]["asked"] != true, "{}", bed.state());
        // Nothing is left of it, and the computer goes back.
        assert_eq!(bed.profiles(), [(HOME.into(), "Home".into(), true)], "{why:?}");
        bed.world(|w| {
            w.blocked.clear();
            w.join_by_itself();
        });
        bed.until_on("Home");
    }
    // The same end, and hardly heard, or not any more.
    for (strength, is_gone) in [(20, false), (80, true)] {
        bed.world(move |w| {
            let work = &mut w.stations[1];
            (work.strength, work.is_gone, work.meets) = (strength, is_gone, Meets::Ends(53));
        });
        assert_eq!(bed.ask(join("Work", RIGHT)), not_joined(NotJoined::OutOfReach));
        bed.world(|w| {
            w.blocked.clear();
            w.join_by_itself();
        });
        bed.until_on("Home");
    }
    // Nobody there by that name: the computer stays where it is.
    bed.world(|w| w.calls.clear());
    assert_eq!(bed.ask(join("Nobody", RIGHT)), not_joined(NotJoined::OutOfReach));
    assert!(bed.world(|w| w.calls.iter().all(|c| !c.contains("Activate"))));
    assert_eq!(bed.joined().as_deref(), Some("Home"));
    // Not taken at all.
    bed.world(|w| w.refuses.insert("AddAndActivateConnection2"));
    assert_eq!(bed.ask(join("Work", RIGHT)), unavailable(Unavailable::Failed));
    let password = Reply::End(End::Refused(Refused::Value("password")));
    assert_eq!(bed.ask(join("Work", "short")), password);
    assert_eq!(bed.ask(wish("Join", serde_json::json!({"name": "V29yaw==", "security": "password"}))), password);
    assert_eq!(bed.ask(join_saved("0123", "")), Reply::End(End::Refused(Refused::Changed)));
}

#[test]
fn a_reason_counts_only_from_the_one_who_has_the_name() {
    let bed = bed("forged", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
    });
    bed.until_on("Home");
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
        bed.world(|w| {
            let (path, ..) = w.active.take().unwrap();
            let device = format!("{NM}.Device");
            w.radio(60, 120, 5);
            w.signal(":1.66", RADIO, &device, "StateChanged", &(120u32, 60u32, 7u32));
            w.tried(&path, 4);
            w.changed();
        });
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::NoAddress));
    });
}

#[test]
fn a_reason_that_comes_late_is_waited_for() {
    let bed = bed("late", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
    });
    bed.until_on("Home");
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
        let path = bed.world(|w| {
            w.changed();
            w.active.take().unwrap().0
        });
        std::thread::sleep(Duration::from_millis(120));
        bed.world(move |w| {
            w.radio(60, 120, 7);
            w.tried(&path, 4);
        });
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::WrongPassword));
    });
}

#[test]
fn a_network_that_hides_its_name_is_called_and_no_other() {
    let bed = bed("hidden", |w| {
        at_home(w);
        w.stations.push(Station { is_hidden: true, ..station("Attic", STRONG) });
        w.stations.push(Station { flags: 0x200, ..station("Office", 0) });
    });
    bed.until_on("Home");
    assert!(matches!(bed.ask(join("Work", RIGHT)), Reply::Joined { network: Some(_), .. }));
    assert!(bed.world(|w| w.called.is_empty()));
    // WPA3 alone takes a short password, and is never joined with less.
    bed.world(|w| w.stations[3].password = Some("short"));
    assert!(matches!(bed.ask(join("Attic", "short")), Reply::Joined { network: Some(_), .. }));
    let (hidden, key) = bed.world(|w| {
        let of = |name: &[u8]| w.profiles.values().find(|k| ssid(&k.settings) == name).unwrap();
        let hidden = |name: &[u8]| of(name).settings["802-11-wireless"].contains_key("hidden");
        ((hidden(b"Attic"), hidden(b"Work")), get(&of(b"Attic").settings, "802-11-wireless-security", "key-mgmt"))
    });
    assert_eq!((hidden, key.as_deref()), ((true, false), Some("sae")));
    assert_eq!(bed.ask(join("Office", RIGHT)), Reply::End(End::Refused(Refused::Unsupported)));
}

#[test]
fn a_join_goes_by_what_is_near_now() {
    let bed = bed("now", |w| {
        at_home(w);
        w.stations.push(station("Attic", STRONG));
    });
    bed.until_on("Home");
    // Nobody looks, and nobody is told: its router takes WPA2 alone now, and
    // another one is there.
    bed.world(|w| {
        w.stations[3].flags = PASSWORD;
        w.stations.push(station("Cellar", PASSWORD));
        w.calls.clear();
    });
    assert!(matches!(bed.ask(join("Attic", RIGHT)), Reply::Joined { .. }));
    let key = bed.world(|w| w.profiles.values().last().and_then(|k| get(&k.settings, "802-11-wireless-security", "key-mgmt")));
    assert_eq!(key.as_deref(), Some("wpa-psk"));
    assert!(matches!(bed.ask(join("Cellar", RIGHT)), Reply::Joined { .. }));
    assert!(bed.world(|w| w.calls.iter().all(|c| c != "RequestScan")));
}

#[test]
fn a_look_around_whose_end_nobody_says() {
    let bed = bed("mute", |w| {
        at_home(w);
        w.stations.push(Station { is_hidden: true, ..station("Attic", PASSWORD) });
        w.is_mute = true;
    });
    bed.until_on("Home");
    assert!(matches!(bed.ask(join("Attic", RIGHT)), Reply::Joined { network: Some(_), .. }));
    assert_eq!(bed.near().len(), 4);
}

#[test]
fn a_new_password_takes_the_place_of_the_old_one_once_it_works() {
    let bed = bed("password", |w| {
        w.stations = vec![Station { password: Some("another horse"), ..station("Home", PASSWORD) }];
        w.keep(HOME, "Home", Some(RIGHT), true);
    });
    bed.until("read", |s| !s.is_null());
    // Tried by itself, and over before anybody could look: the kept one does
    // not work any more.
    bed.world(|w| {
        w.join_by_itself();
        w.meet();
    });
    let home = |bed: &Bed| bed.near().into_iter().find(|n| n["name"]["text"] == "Home").unwrap();
    assert_eq!((&home(&bed)["wrong_password"], &home(&bed)["network"]), (&true.into(), &HOME.into()));
    assert_eq!(bed.ask(join_saved(HOME, "")), not_joined(NotJoined::WrongPassword));
    assert_eq!(bed.ask(join_saved(HOME, "a third horse")), not_joined(NotJoined::WrongPassword));
    let kept = |bed: &Bed| bed.world(|w| w.profiles.values().map(|k| (get(&k.settings, "802-11-wireless-security", "psk").unwrap(), k.is_saved)).collect::<Vec<_>>());
    assert_eq!(kept(&bed), [(RIGHT.into(), true)]);
    assert_eq!(bed.ask(join_saved(HOME, "another horse")), Reply::JoinedSaved { password_saved: true });
    assert_eq!(bed.state()["wifi"]["joined"]["network"], HOME);
    bed.until("one of them", |_| kept(&bed) == [("another horse".into(), true)]);
    assert_eq!(bed.profiles(), [(HOME.into(), "Home".into(), true)]);
    assert_eq!(home(&bed)["wrong_password"], false);
    // Counted, beside what somebody else keeps there.
    let own = |bed: &Bed| {
        let data = bed.world(|w| w.profiles.values().next().and_then(|k| k.settings["user"]["data"].try_clone().ok()));
        BTreeMap::<String, String>::from_iter(HashMap::<String, String>::try_from(data.unwrap()).unwrap())
    };
    assert_eq!(own(&bed), BTreeMap::from([("rouge.turn".into(), "1".into())]));
    bed.world(|w| {
        let data = HashMap::from([("rouge.turn", "1"), ("example.note", "in the attic")]);
        w.profiles.values_mut().next().unwrap().settings.get_mut("user").unwrap().insert("data".into(), Value::from(data).try_to_owned().unwrap());
        w.signal(OURS, &w.profiles.keys().next().unwrap().clone(), &format!("{NM}.Settings.Connection"), "Updated", &());
        w.stations[0].password = Some("a fourth horse");
    });
    assert_eq!(bed.ask(join_saved(HOME, "a fourth horse")), Reply::JoinedSaved { password_saved: true });
    bed.until("one of them", |_| kept(&bed) == [("a fourth horse".into(), true)]);
    assert_eq!(own(&bed), BTreeMap::from([("example.note".into(), "in the attic".into()), ("rouge.turn".into(), "2".into())]));
}

#[test]
fn a_new_password_for_a_network_that_root_made() {
    let bed = bed("root", |w| {
        w.stations = vec![Station { password: Some("another horse"), ..station("Home", PASSWORD) }];
        w.keep("Made by hand", "Home", Some(RIGHT), true);
    });
    bed.until("read", |s| !s.is_null());
    let network = bed.near()[0]["network"].as_str().unwrap().to_string();
    assert_eq!(network, "00000001000040008000000000000000");
    assert_eq!(bed.ask(join("Home", "another horse")), Reply::Joined { network: Some(network.clone()), password_saved: true });
    bed.until("one of them", |_| bed.profiles().len() == 1);
    assert_eq!(bed.state()["wifi"]["joined"]["network"], network);
}

#[test]
fn an_attempt_that_began_before_the_service_did() {
    let bed = bed("before", |w| {
        w.stations = vec![Station { password: Some("another horse"), meets: Meets::Waits, ..station("Home", PASSWORD) }];
        w.keep(HOME, "Home", Some("another horse"), true);
        w.join_by_itself();
    });
    let state = bed.until("joining", |s| s["wifi"]["joining"]["network"] == HOME);
    assert_eq!(state["wifi"]["joining"]["asked"], false);
    bed.world(|w| {
        w.stations[0].password = Some(RIGHT);
        w.due = w.active.as_ref().map(|(path, ..)| path.clone());
        w.meet();
    });
    bed.until("over", |s| s["wifi"]["joining"].is_null());
    assert_eq!(bed.near()[0]["wrong_password"], true);
}

#[test]
fn joined_and_not_saved() {
    let bed = bed("full", |w| {
        at_home(w);
        w.refuses.insert("Update2");
    });
    bed.until_on("Home");
    assert_eq!(bed.ask(join("Work", RIGHT)), Reply::Joined { network: None, password_saved: false });
    assert_eq!(bed.state()["wifi"]["joined"]["name"]["text"], "Work");
    assert!(bed.state()["wifi"]["joined"]["network"].is_null());
    assert_eq!(bed.ask(join("Cafe", "")), Reply::Joined { network: None, password_saved: true });
    // A new password at a saved one: the old one is still the one that is kept.
    bed.world(|w| w.stations[0].password = Some("another horse"));
    assert_eq!(bed.ask(join("Home", "another horse")), Reply::Joined { network: Some(HOME.into()), password_saved: false });
    assert_eq!(bed.state()["wifi"]["joined"]["network"], HOME);
}

/// A yes, and nothing was written: the profile says so.
#[test]
fn a_yes_alone_saves_nothing() {
    let bed = bed("yes-alone", |w| {
        at_home(w);
        w.ignores.insert("Update2");
    });
    bed.until_on("Home");
    assert_eq!(bed.ask(join("Work", RIGHT)), Reply::Joined { network: None, password_saved: false });
    assert!(bed.state()["wifi"]["joined"]["network"].is_null());
    bed.world(|w| w.stations[0].password = Some("another horse"));
    assert_eq!(bed.ask(join_saved(HOME, "another horse")), Reply::JoinedSaved { password_saved: false });
}

#[test]
fn a_yes_that_changes_nothing_is_not_asked_for_again_and_again() {
    let idle = "bbbbbbbbbbbbbbbb";
    let bed = bed("ignored", move |w| {
        at_home(w);
        w.keep(idle, "Cafe", None, false);
        w.ignores.extend(["Update2", "Delete"]);
    });
    bed.until_on("Home");
    let count = |bed: &Bed, method: &'static str| bed.world(move |w| w.calls.iter().filter(|c| *c == method).count());
    bed.until("taken away", |_| count(&bed, "Delete") > 0);
    assert!(matches!(bed.ask(join("Work", RIGHT)), Reply::Joined { .. }));
    bed.world(|w| w.calls.clear());
    std::thread::sleep(Duration::from_millis(300));
    // Nor when it hears of something else.
    bed.world(World::changed);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!((count(&bed, "Update2"), count(&bed, "Delete")), (0, 0));
    assert!(bed.world(|w| w.calls.len()) < 5);
}

#[test]
fn one_that_could_not_be_saved_at_first_still_gives_way() {
    let bed = bed("gives-way", |w| {
        at_home(w);
        w.refuses.insert("Update2");
    });
    bed.until_on("Home");
    assert_eq!(bed.ask(join("Work", RIGHT)), Reply::Joined { network: None, password_saved: false });
    // Root saves it, and later the router has another password.
    let network = bed.world(|w| {
        w.refuses.clear();
        let work = w.profiles.values_mut().last().unwrap();
        work.is_saved = true;
        let id = get(&work.settings, "connection", "id").unwrap();
        w.stations[1].password = Some("another horse");
        w.changed();
        id
    });
    bed.until("saved", |s| s["wifi"]["joined"]["network"] == *network);
    assert_eq!(bed.ask(join("Work", "another horse")), Reply::Joined { network: Some(network.clone()), password_saved: true });
    bed.until("one of them", |_| bed.profiles() == [(HOME.into(), "Home".into(), true), (network.clone(), "Work".into(), true)]);
}

#[test]
fn what_is_missed_is_read() {
    let bed = bed("missed", at_home);
    assert_eq!(bed.until_on("Home")["cable"], "none");
    bed.world(|w| {
        w.is_flooding = true;
        w.changed();
    });
    bed.until("by cable", |s| s["cable"] == "joined");
}

#[test]
fn the_last_one_who_asks_is_heard() {
    let bed = bed("last", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
    });
    bed.until_on("Home");
    let joining = |s: &Json| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null();
    std::thread::scope(|t| {
        let first = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", joining);
        assert!(matches!(bed.ask(join("Cafe", "")), Reply::Joined { network: Some(_), .. }));
        assert_eq!(first.join().unwrap(), not_joined(NotJoined::Replaced));
        let second = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", joining);
        assert_eq!(bed.ask(Wish::Leave), Reply::Done);
        assert_eq!(second.join().unwrap(), not_joined(NotJoined::Replaced));
        let third = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", joining);
        assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::Done);
        assert_eq!(third.join().unwrap(), not_joined(NotJoined::Interrupted));
    });
    assert_eq!(bed.state()["wifi"], serde_json::json!({"on": false}));
    assert_eq!(bed.profiles().len(), 2);
}

#[test]
fn leaving_and_the_switch() {
    let bed = bed("leave", at_home);
    bed.until_on("Home");
    assert_eq!(bed.ask(Wish::Leave), Reply::Done);
    assert_eq!(bed.state()["wifi"], serde_json::json!({"on": true}));
    assert_eq!(bed.state()["internet"], "offline");
    // On none: no error.
    assert_eq!(bed.ask(Wish::Leave), Reply::Done);
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::Done);
    assert_eq!(bed.ask(Wish::Leave), Reply::Done);
    assert_eq!(bed.ask(join("Work", RIGHT)), unavailable(Unavailable::Off));
    assert_eq!(bed.state()["wifi"], serde_json::json!({"on": false}));
    assert_eq!(bed.ask(Wish::SetWifi(true)), Reply::Done);
    // To the one that was left, by itself and once.
    bed.until_on("Home");
    // Off and on without having left: that is NetworkManager's.
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::Done);
    bed.world(|w| w.calls.clear());
    assert_eq!(bed.ask(Wish::SetWifi(true)), Reply::Done);
    assert!(bed.world(|w| w.calls.iter().all(|c| c != "ActivateConnection")));
    assert!(matches!(bed.ask(join("Home", RIGHT)), Reply::Joined { .. }));
    bed.until_on("Home");
    bed.world(|w| w.refuses.extend(["Set", "DeactivateConnection"]));
    assert_eq!(bed.ask(Wish::SetWifi(false)), unavailable(Unavailable::Failed));
    assert_eq!(bed.ask(Wish::Leave), unavailable(Unavailable::Failed));
    bed.world(|w| {
        w.is_held = true;
        w.end(40);
    });
    let state = bed.until("held off", |s| s["wifi"]["held_off_by"] == "switch");
    assert_eq!(state["wifi"]["on"], false);
    assert_eq!(bed.ask(Wish::SetWifi(true)), unavailable(Unavailable::HeldOff));
    bed.world(|w| {
        (w.has_no_radio, w.cable) = (true, 100);
        w.changed();
    });
    let state = bed.until("by cable", |s| s["cable"] == "joined");
    assert!(state["wifi"].is_null() && state["internet"] == "unknown");
    assert_eq!(bed.ask(join("Work", RIGHT)), unavailable(Unavailable::NoDevice));
    assert_eq!(bed.hub.look(1000).err(), Some(Unavailable::NoDevice));
}

/// Left, and from then on not to be joined by itself.
#[test]
fn no_way_back_to_one_that_is_not_joined_by_itself() {
    let bed = bed("no-way-back", at_home);
    bed.until_on("Home");
    assert_eq!(bed.ask(Wish::Leave), Reply::Done);
    let (all, _) = bed.saved();
    assert!(matches!(bed.change(&all["Home"], Some(false)), Reply::Changed { .. }));
    for on in [false, true] {
        assert_eq!(bed.ask(Wish::SetWifi(on)), Reply::Done);
    }
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(bed.state()["wifi"], serde_json::json!({"on": true}));
    assert!(bed.world(|w| w.calls.iter().all(|c| c != "ActivateConnection")));
}

const BOB: Who = Who::Program(1001);

fn list(by_administrator: bool) -> Wish {
    Wish::ListSaved { by_administrator }
}

impl Bed {
    fn ask_as(&self, who: Who, wish: Wish) -> Reply {
        self.hub.ask(who, wish, Duration::from_secs(80), &|_| false).unwrap()
    }

    /// Another session in front; None: the sign-in screen, or nobody.
    fn comes(&self, person: Option<u32>) {
        *self.at.lock().unwrap() = person;
        // The login service's word is not here: anything that happens.
        self.world(World::changed);
    }

    /// The list for a caller, by the networks' names, and its revision.
    fn saved_for(&self, who: Who, by_administrator: bool) -> (BTreeMap<String, Json>, u64) {
        let Reply::Saved { networks, revision } = self.ask_as(who, list(by_administrator)) else { panic!() };
        let named = |n: &Saved| (serde_json::to_value(&n.name).unwrap()["text"].as_str().unwrap().to_string(), serde_json::to_value(n).unwrap());
        let all: BTreeMap<_, _> = networks.iter().map(named).collect();
        assert_eq!(all.len(), networks.len(), "two look the same");
        (all, revision)
    }

    fn saved(&self) -> (BTreeMap<String, Json>, u64) {
        self.saved_for(ANN, false)
    }

    fn change(&self, of: &Json, join_by_itself: Option<bool>) -> Reply {
        self.ask(Wish::Change { network: of["network"].as_str().unwrap().into(), revision: of["revision"].as_u64().unwrap(), join_by_itself })
    }

    fn forget_as(&self, who: Who, of: &Json, by_administrator: bool) -> Reply {
        self.ask_as(who, Wish::Forget { network: of["network"].as_str().unwrap().into(), revision: of["revision"].as_u64().unwrap(), by_administrator })
    }

    /// What is written of each account.
    fn kept(&self) -> Json {
        serde_json::from_slice(&std::fs::read(self.folder.join("state/people.json")).unwrap()).unwrap()
    }
}

#[test]
fn the_list_and_a_change_of_one() {
    let bed = bed("list", |w| {
        at_home(w);
        w.keep(HOME.replace('a', "b").as_str(), "Cafe", None, true);
        w.stations.push(Station { password: Some("another horse"), ..station("Attic", PASSWORD) });
    });
    bed.until_on("Home");
    let (all, revision) = bed.saved();
    assert_eq!(bed.state()["saved"], revision);
    let home = &all["Home"];
    assert_eq!(*home, serde_json::json!({
        "network": HOME, "revision": home["revision"], "name": {"text": "Home", "bytes": "SG9tZQ=="}, "security": "password",
        "join_by_itself": true, "wrong_password": false, "address": "02:00:00:00:00:01", "saved_by": "unknown", "may": ["change", "password"],
    }));
    assert_eq!(all["Cafe"]["may"], serde_json::json!(["change"]));
    // Only what is named, and only of that one.
    let Reply::Changed { revision: new } = bed.change(home, Some(false)) else { panic!() };
    assert!(new > revision && bed.state()["saved"] == new);
    let (after, now) = bed.saved();
    assert_eq!((&after["Home"]["join_by_itself"], &after["Home"]["revision"], now), (&false.into(), &new.into(), new));
    assert_eq!(after["Cafe"], all["Cafe"]);
    let lock = |bed: &Bed| bed.world(|w| w.profiles.values().next().map(|k| (get(&k.settings, "802-11-wireless-security", "psk"), k.settings.contains_key("802-11-wireless"))));
    assert_eq!(lock(&bed), Some((Some(RIGHT.into()), true)));
    assert_eq!(bed.joined().as_deref(), Some("Home"));
    // What was read before it says nothing any more.
    assert_eq!(bed.change(home, Some(true)), Reply::End(End::Refused(Refused::Changed)));
    // As it is already, and nothing named: nothing is written.
    bed.world(|w| w.calls.clear());
    assert_eq!(bed.change(&after["Home"], Some(false)), Reply::Changed { revision: new });
    assert_eq!(bed.change(&after["Home"], None), Reply::Changed { revision: new });
    assert!(bed.world(|w| w.calls.iter().all(|c| c != "Update2")));
    // Not taken.
    bed.world(|w| w.refuses.insert("Update2"));
    assert_eq!(bed.change(&after["Home"], Some(true)), unavailable(Unavailable::Failed));
    // A password that does not work is seen in the list, and the network is
    // still the same one.
    bed.world(|w| {
        w.refuses.clear();
        w.keep("cccccccccccccccc", "Attic", Some(RIGHT), true);
        w.changed();
    });
    bed.until("one more", |s| s["saved"].as_u64() > Some(new));
    let (before, _) = bed.saved();
    let attic = before["Attic"]["network"].as_str().unwrap();
    assert_eq!(bed.ask(join_saved(attic, "")), not_joined(NotJoined::WrongPassword));
    let (after, now) = bed.saved();
    assert_eq!((&after["Attic"]["wrong_password"], &after["Attic"]["revision"]), (&true.into(), &before["Attic"]["revision"]));
    assert!(bed.state()["saved"] == now && Some(now) > before["Attic"]["revision"].as_u64());
}

#[test]
fn whoever_saved_a_network_first_may_forget_it_and_an_administrator_any() {
    let bed = bed("forget", at_home);
    bed.until_on("Home");
    let not_administrator = Reply::End(End::Refused(Refused::NotAdministrator));
    assert!(matches!(bed.ask(join("Work", RIGHT)), Reply::Joined { .. }));
    let (ann, _) = bed.saved();
    assert_eq!((&ann["Work"]["saved_by"], &ann["Work"]["may"]), (&"me".into(), &serde_json::json!(["change", "forget", "password"])));
    // Bob joins it, and gives it another password: it stays hers.
    bed.comes(Some(1001));
    let work = ann["Work"]["network"].as_str().unwrap().to_string();
    assert_eq!(bed.ask_as(BOB, join_saved(&work, "")), Reply::JoinedSaved { password_saved: true });
    bed.world(|w| w.stations[1].password = Some("another horse"));
    assert!(matches!(bed.ask_as(BOB, join("Work", "another horse")), Reply::Joined { .. }));
    bed.until("one of them", |_| bed.profiles().len() == 2);
    assert!(matches!(bed.ask_as(BOB, join("Cafe", "")), Reply::Joined { .. }));
    let (bob, _) = bed.saved_for(BOB, false);
    for (name, by, may) in [("Work", "another", false), ("Home", "unknown", false), ("Cafe", "me", true)] {
        assert_eq!((&bob[name]["saved_by"], bob[name]["may"].as_array().unwrap().contains(&"forget".into())), (&by.into(), may), "{name}");
    }
    assert_eq!(bob["Work"]["network"], work);
    bed.world(|w| w.calls.clear());
    assert_eq!(bed.forget_as(BOB, &bob["Work"], false), not_administrator);
    assert_eq!(bed.forget_as(BOB, &bob["Home"], false), not_administrator);
    assert!(bed.world(|w| w.calls.iter().all(|c| c != "Delete")));
    // His own, which he is on: left, and gone.
    assert_eq!(bed.forget_as(BOB, &bob["Cafe"], false), Reply::Done);
    let state = bed.state();
    assert!(state["wifi"]["joined"]["name"]["text"] != "Cafe" && !bed.profiles().iter().any(|(_, name, _)| name == "Cafe"));
    assert_eq!(bed.forget_as(BOB, &bob["Cafe"], false), Reply::End(End::Refused(Refused::Changed)));
    // Saved again it is another one, and nothing is left of the first.
    assert!(matches!(bed.ask_as(BOB, join("Cafe", "")), Reply::Joined { .. }));
    assert!(!bed.kept().to_string().contains(bob["Cafe"]["network"].as_str().unwrap()));
    let (again, _) = bed.saved_for(BOB, true);
    assert_ne!(again["Cafe"]["network"], bob["Cafe"]["network"]);
    // An administrator any, and root; the setup has none of its own.
    for name in ["Work", "Home"] {
        assert!(again[name]["may"].as_array().unwrap().contains(&"forget".into()));
    }
    assert_eq!(bed.forget_as(BOB, &again["Work"], true), Reply::Done);
    let (root, _) = bed.saved_for(Who::Root, true);
    assert_eq!((&root["Cafe"]["saved_by"], &root["Home"]["saved_by"]), (&"another".into(), &"unknown".into()));
    assert_eq!(bed.forget_as(Who::Root, &root["Home"], true), Reply::Done);
    assert_eq!(bed.profiles().len(), 1);
    // Bob's account is gone: it is nobody's that is known.
    bed.comes(Some(1000));
    let (ann, _) = bed.saved();
    assert_eq!(ann["Cafe"]["saved_by"], "another");
    accounts(&bed.folder.join("accounts"), &[(1000, "ann")]);
    let (after, revision) = bed.saved();
    assert_eq!((&after["Cafe"]["saved_by"], &after["Cafe"]["revision"]), (&"unknown".into(), &ann["Cafe"]["revision"]));
    assert_eq!(bed.state()["saved"], revision);
    assert!(!bed.kept().to_string().contains("1001"));
    // Its warning was the same one.
    assert_eq!(bed.forget_as(ANN, &ann["Cafe"], true), Reply::Done);
}

/// The note of whose a network is comes before the network is tried.
#[test]
fn a_cut_between_the_note_and_the_network() {
    let at_work = |w: &mut World| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
    };
    let first = bed("cut", at_work);
    first.until_on("Home");
    let network = std::thread::scope(|t| {
        t.spawn(|| first.ask(join("Work", RIGHT)));
        while !first.world(|w| w.calls.iter().any(|c| c == "AddAndActivateConnection2")) {
            std::thread::sleep(Duration::from_millis(5));
        }
        // Here it is cut.
        let network = first.profiles()[1].clone();
        assert!(!network.2 && first.kept()["saved"][&network.0]["number"] == 1000, "{}", first.kept());
        for (to, kept) in [("cut-kill", true), ("cut-power", false)] {
            let (folder, _) = people(to);
            std::fs::copy(first.folder.join("state/people.json"), folder.join("state/people.json")).unwrap();
            let id = network.0.clone();
            let bed = bed_in(folder, move |w| {
                at_home(w);
                if kept {
                    // NetworkManager has it still, and has joined it since.
                    let path = w.keep(&id, "Work", Some(RIGHT), false);
                    w.activate(&path);
                    w.meet();
                }
            });
            if kept {
                bed.until_on("Work");
                bed.until("saved", |_| bed.profiles().iter().all(|p| p.2));
                assert_eq!(bed.saved().0["Work"]["saved_by"], "me");
                continue;
            }
            // Gone with the power. Whoever saves it now has it.
            bed.until_on("Home");
            assert!(!bed.saved().0.contains_key("Work"));
            bed.comes(Some(1001));
            assert!(matches!(bed.ask_as(BOB, join("Work", RIGHT)), Reply::Joined { .. }));
            assert_eq!(bed.saved_for(BOB, false).0["Work"]["saved_by"], "me");
            assert!(!bed.kept().to_string().contains(&network.0));
        }
        network.0
    });
    assert_eq!(network.len(), 16);
}

#[test]
fn a_network_that_is_forgotten_while_it_is_joined_anew() {
    let bed = bed("forget-joining", at_home);
    bed.until_on("Home");
    bed.world(|w| {
        w.stations[0].password = Some("another horse");
        w.stations[0].meets = Meets::Waits;
    });
    let (all, _) = bed.saved();
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join_saved(HOME, "another horse")));
        bed.until("joining", |s| s["wifi"]["joining"]["asked"] == true && s["wifi"]["joined"].is_null());
        // Both of its profiles take the change.
        let Reply::Changed { .. } = bed.change(&all["Home"], Some(false)) else { panic!() };
        assert!(bed.world(|w| w.profiles.len() == 2 && w.profiles.values().all(|k| !bool::try_from(k.settings["connection"]["autoconnect"].try_clone().unwrap()).unwrap())));
        let (all, _) = bed.saved();
        assert_eq!(bed.forget_as(ANN, &all["Home"], true), Reply::Done);
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::Replaced));
    });
    assert!(bed.profiles().is_empty() && bed.state()["wifi"] == serde_json::json!({"on": true}), "{}", bed.state());
    // Saved anew, and joined with another password once more; then a no after
    // that join was ended for it.
    bed.world(|w| w.stations[0].meets = Meets::LetsIn);
    assert!(matches!(bed.ask(join("Home", "another horse")), Reply::Joined { .. }));
    let (all, _) = bed.saved();
    bed.world(|w| {
        w.stations[0].password = Some("a third horse");
        w.stations[0].meets = Meets::Waits;
    });
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join_saved(all["Home"]["network"].as_str().unwrap(), "a third horse")));
        bed.until("joining", |s| s["wifi"]["joining"]["asked"] == true && s["wifi"]["joined"].is_null());
        bed.world(|w| w.then = Some(("Delete", |w| w.then = Some(("Delete", |w| {
            w.refuses.insert("Delete");
        })))));
        assert_eq!(bed.forget_as(ANN, &all["Home"], false), Reply::End(End::NotKnown));
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::Replaced));
    });
    bed.world(|w| w.refuses.clear());
    // Nobody says what became of it.
    bed.world(|w| {
        w.stations[1].meets = Meets::LetsIn;
        w.silences.insert("Delete");
    });
    assert!(matches!(bed.ask(join("Work", RIGHT)), Reply::Joined { .. }));
    let (all, _) = bed.saved();
    assert_eq!(bed.forget_as(ANN, &all["Work"], false), Reply::End(End::NotKnown));
    // Hers still, as it is still there; also where it was said to be gone.
    assert_eq!(bed.saved().0["Work"]["saved_by"], "me");
    bed.world(|w| {
        w.silences.clear();
        w.ignores.insert("Delete");
    });
    assert_eq!(bed.forget_as(ANN, &all["Work"], false), Reply::End(End::NotKnown));
    assert_eq!(bed.saved().0["Work"]["saved_by"], "me");
}

/// The one that is tried with a new password takes the saved one's place.
#[test]
fn a_change_is_done_when_both_profiles_have_it() {
    let bed = bed("both", at_home);
    bed.until_on("Home");
    bed.world(|w| {
        w.stations[0].password = Some("another horse");
        w.stations[0].meets = Meets::Waits;
    });
    let (all, _) = bed.saved();
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join_saved(HOME, "another horse")));
        bed.until("joining", |s| s["wifi"]["joining"]["asked"] == true && s["wifi"]["joined"].is_null());
        // The second yes is an empty one.
        bed.world(|w| w.then = Some(("Update2", |w| w.then = Some(("Update2", |w| {
            w.ignores.insert("Update2");
        })))));
        assert_eq!(bed.change(&all["Home"], Some(false)), Reply::End(End::NotKnown));
        assert_eq!(bed.ask(Wish::Leave), Reply::Done);
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::Replaced));
    });
}

/// A no to its end does not say that it is over.
/// NetworkManager does not always end a join at a sleep, so the service does.
#[test]
fn a_join_that_a_sleep_cuts_ends_as_interrupted() {
    let bed = bed("slept", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
    });
    bed.until_on("Home");
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
        // Anybody can say it, and a wake alone cuts nothing.
        bed.world(|w| w.sleeps(":1.66", true));
        bed.world(|w| w.sleeps(LOGIN, false));
        std::thread::sleep(Duration::from_millis(200));
        assert!(!reply.is_finished());
        bed.world(|w| w.sleeps(LOGIN, true));
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::Interrupted));
    });
    // Nothing is left of it, and the computer goes back.
    assert_eq!(bed.profiles(), [(HOME.into(), "Home".into(), true)]);
    bed.until_on("Home");
}

/// One that joins by itself is left to NetworkManager: ending it would keep it
/// from being joined again after the wake.
#[test]
fn a_sleep_ends_the_join_of_a_saved_network_only_where_it_is_not_joined_by_itself() {
    for (name, joins_by_itself) in [("slept-saved", true), ("slept-saved-off", false)] {
        let bed = bed(name, move |w| {
            at_home(w);
            w.stations[1].meets = Meets::Waits;
            let path = w.keep("0000000000000002", "Work", Some(RIGHT), true);
            let kept = w.profiles.get_mut(&path).unwrap();
            kept.settings.get_mut("connection").unwrap().insert("autoconnect".into(), Value::from(joins_by_itself).try_to_owned().unwrap());
        });
        bed.until_on("Home");
        std::thread::scope(|t| {
            let reply = t.spawn(|| bed.ask(join_saved("0000000000000002", "")));
            bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
            bed.world(|w| w.calls.clear());
            bed.world(|w| w.sleeps(LOGIN, true));
            assert_eq!(reply.join().unwrap(), not_joined(NotJoined::Interrupted));
        });
        let is_ended = bed.world(|w| w.calls.iter().any(|c| c == "DeactivateConnection"));
        assert_eq!(is_ended, !joins_by_itself, "{name}");
        assert_eq!(bed.profiles().len(), 2);
    }
}

/// Also one that is still looked for.
#[test]
fn a_sleep_ends_a_join_that_still_looks_for_its_network() {
    let bed = bed("slept-looking", |w| {
        at_home(w);
        // No look around comes to its end.
        w.is_mute = true;
    });
    bed.until_on("Home");
    bed.world(|w| w.calls.clear());
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join("Nobody", RIGHT)));
        while !bed.world(|w| w.calls.iter().any(|c| c == "RequestScan")) {
            std::thread::sleep(Duration::from_millis(10));
        }
        bed.world(|w| w.sleeps(LOGIN, true));
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::Interrupted));
    });
    assert!(bed.world(|w| w.calls.iter().all(|c| !c.contains("Activate"))));
    assert_eq!(bed.joined().as_deref(), Some("Home"));
}

#[test]
fn a_join_that_cannot_be_ended_is_not_over() {
    let bed = bed("goes-on", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
        w.refuses.insert("Delete");
    });
    bed.until_on("Home");
    let joining = |s: &Json| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null();
    std::thread::scope(|t| {
        let first = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", joining);
        assert_eq!(bed.ask(Wish::Leave), Reply::Done);
        assert_eq!(first.join().unwrap(), Reply::End(End::NotKnown));
        // It was over when its end was asked for.
        let second = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", joining);
        bed.world(|w| w.then = Some(("Delete", |w| w.end(39))));
        assert_eq!(bed.ask(Wish::Leave), Reply::Done);
        assert_eq!(second.join().unwrap(), not_joined(NotJoined::Replaced));
    });
}

#[test]
fn each_network_has_an_address_of_its_own() {
    let bed = bed("address", |w| {
        at_home(w);
        // Root's own, without one and with a word instead.
        let path = w.keep("Made by hand", "Cafe", None, true);
        w.profiles.get_mut(&path).unwrap().settings.get_mut("802-11-wireless").unwrap().remove("assigned-mac-address");
        let path = w.keep("With a word", "Attic", None, true);
        w.profiles.get_mut(&path).unwrap().settings.get_mut("802-11-wireless").unwrap().insert("assigned-mac-address".into(), Value::from("permanent").try_to_owned().unwrap());
    });
    bed.until_on("Home");
    bed.until("an address", |_| bed.saved().0["Cafe"]["address"].is_string());
    assert!(matches!(bed.ask(join("Work", RIGHT)), Reply::Joined { .. }));
    let (all, _) = bed.saved();
    let address = |name: &str| all[name]["address"].as_str().unwrap().to_string();
    for name in ["Cafe", "Work"] {
        // For one device, and none that a maker gives out.
        let first = u8::from_str_radix(&address(name)[..2], 16).unwrap();
        assert!(address(name).len() == 17 && first & 3 == 2, "{}", address(name));
    }
    assert!(all["Attic"]["address"].is_null());
    assert!(address("Cafe") != address("Work") && address("Home") == "02:00:00:00:00:01");
    // It stays with a new password, whatever else NetworkManager says of it.
    bed.world(|w| {
        w.stations[1].password = Some("another horse");
        let kept = w.profiles.values_mut().find(|k| ssid(&k.settings) == b"Work").unwrap();
        kept.settings.get_mut("802-11-wireless").unwrap().insert("cloned-mac-address".into(), Value::from(vec![2u8, 0, 0, 0, 0, 9]).try_to_owned().unwrap());
        let path = w.profiles.iter().find(|(_, k)| ssid(&k.settings) == b"Work").unwrap().0.clone();
        w.signal(OURS, &path, &format!("{NM}.Settings.Connection"), "Updated", &());
    });
    assert!(matches!(bed.ask(join("Work", "another horse")), Reply::Joined { .. }));
    bed.until("one of them", |_| bed.profiles().len() == 4);
    assert_eq!(bed.saved().0["Work"]["address"], address("Work"));
    assert!(bed.world(|w| w.profiles.values().all(|k| !k.settings["802-11-wireless"].contains_key("cloned-mac-address"))));
}

/// Root changes a network after we have looked at it, and before we write.
#[test]
fn what_root_has_written_since_stays() {
    let bed = bed("since", |w| {
        at_home(w);
        let path = w.keep("Made by hand", "Cafe", None, true);
        w.profiles.get_mut(&path).unwrap().settings.get_mut("802-11-wireless").unwrap().remove("assigned-mac-address");
        w.then = Some(("Update2", |w| w.edits("Cafe")));
    });
    bed.until_on("Home");
    let is_edited = |bed: &Bed, name: &'static str| bed.world(move |w| w.profiles.values().any(|k| ssid(&k.settings) == name.as_bytes() && k.settings["connection"].contains_key("metered")));
    // Its address is given at the next look.
    bed.until("an address", |_| bed.saved().0["Cafe"]["address"].is_string());
    assert!(is_edited(&bed, "Cafe"));
    let (all, _) = bed.saved();
    bed.world(|w| w.then = Some(("Update2", |w| w.edits("Home"))));
    assert_eq!(bed.change(&all["Home"], Some(false)), unavailable(Unavailable::Failed));
    assert!(matches!(bed.change(&all["Home"], Some(false)), Reply::Changed { .. }));
    assert!(is_edited(&bed, "Home"));
}

/// A yes each time, and each is heard as a change.
#[test]
fn an_address_that_is_not_kept_is_not_given_for_ever() {
    let bed = bed("not-kept", |w| {
        at_home(w);
        let path = w.keep("Made by hand", "Cafe", None, true);
        w.profiles.get_mut(&path).unwrap().settings.get_mut("802-11-wireless").unwrap().remove("assigned-mac-address");
        w.keeps_no_address = true;
    });
    bed.until_on("Home");
    let tries = |bed: &Bed, least: usize| {
        let count = |bed: &Bed| bed.world(|w| w.calls.iter().filter(|c| *c == "Update2").count());
        bed.until("tried", |_| count(bed) >= least);
        std::thread::sleep(Duration::from_millis(400));
        count(bed)
    };
    assert_eq!(tries(&bed, 3), 3);
    // A tool that writes the same again, each time.
    bed.world(|w| w.edits("Cafe"));
    assert_eq!(tries(&bed, 3), 3);
    // Changed by somebody, and it can keep one now.
    bed.world(|w| {
        w.keeps_no_address = false;
        let kept = w.profiles.values_mut().find(|k| ssid(&k.settings) == b"Cafe").unwrap();
        kept.settings.get_mut("connection").unwrap().insert("autoconnect".into(), Value::from(false).try_to_owned().unwrap());
        w.edits("Cafe");
    });
    bed.until("an address", |_| bed.saved().0["Cafe"]["address"].is_string());
    assert_eq!(tries(&bed, 4), 4);
}

#[test]
fn each_person_finds_wifi_as_they_left_it() {
    let bed = bed("person", at_home);
    bed.until_on("Home");
    let on = |bed: &Bed| bed.state()["wifi"]["on"].as_bool().unwrap();
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::Done);
    // Signed out, and in again; and somebody who cannot be told.
    for person in [None, Some(1000), Some(1002)] {
        bed.comes(person);
        std::thread::sleep(Duration::from_millis(200));
        assert!(!on(&bed), "{person:?}");
    }
    // Bob never chose.
    bed.comes(Some(1001));
    bed.until("on", |s| s["wifi"]["on"] == true);
    bed.comes(Some(1000));
    bed.until("off", |s| s["wifi"]["on"] == false);
    bed.comes(Some(1001));
    bed.until("on again", |s| s["wifi"]["on"] == true);
    // Off for her ends what he has under way; root and the setup choose for
    // nobody.
    bed.world(|w| w.stations[1].meets = Meets::Waits);
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask_as(BOB, join("Work", RIGHT)));
        bed.until("joining", |s| s["wifi"]["joining"]["asked"] == true && s["wifi"]["joined"].is_null());
        bed.comes(Some(1000));
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::Interrupted));
    });
    assert_eq!(bed.ask_as(Who::Root, Wish::SetWifi(true)), Reply::Done);
    assert_eq!(bed.kept()["off"][0]["number"], 1000);
    bed.comes(None);
    bed.comes(Some(1000));
    std::thread::sleep(Duration::from_millis(200));
    assert!(on(&bed), "the same person again");
    // One that NetworkManager does not take is tried again.
    bed.world(|w| w.refuses.insert("Set"));
    bed.comes(Some(1001));
    bed.comes(Some(1000));
    std::thread::sleep(Duration::from_millis(200));
    bed.world(|w| w.refuses.clear());
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::Done);
    bed.world(|w| w.refuses.insert("Set"));
    bed.comes(Some(1001));
    std::thread::sleep(Duration::from_millis(200));
    assert!(!on(&bed));
    bed.world(|w| w.refuses.clear());
    bed.until("on after all", |s| s["wifi"]["on"] == true);
}

/// Whoever comes is seen, though nobody says so and nothing else happens.
#[test]
fn who_comes_is_seen_though_it_is_not_told() {
    let bed = bed("untold", at_home);
    bed.until_on("Home");
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::Done);
    // Until nothing of that is heard any more, which would be a reason to look.
    std::thread::sleep(PERSON_AGAIN / 2);
    *bed.at.lock().unwrap() = Some(1001);
    bed.until("on", |s| s["wifi"]["on"] == true);
}

/// What the first call of somebody finds is their own switch.
#[test]
fn a_call_is_judged_by_the_switch_of_who_has_come() {
    let (folder, _) = people("first-call");
    has_it_off(&folder, 1001);
    let bed = bed_in(folder, at_home);
    bed.until_on("Home");
    *bed.at.lock().unwrap() = Some(1001);
    assert_eq!(bed.ask_as(BOB, join("Cafe", "")), unavailable(Unavailable::Off));
    *bed.at.lock().unwrap() = Some(1000);
    assert!(matches!(bed.ask(join("Cafe", "")), Reply::Joined { .. }));
}

/// Somebody else comes to the screen while the switch is set: it is the choice
/// of the one who asked all the same.
#[test]
fn a_choice_is_of_the_one_who_made_it() {
    let bed = bed("meanwhile", at_home);
    bed.until_on("Home");
    bed.world(|w| w.then = Some(("Set", |w| *w.at.lock().unwrap() = Some(1001))));
    bed.ask(Wish::SetWifi(false));
    bed.until("on for Bob", |s| s["wifi"]["on"] == true);
    assert_eq!(bed.kept()["off"][0]["number"], 1000);
    bed.comes(Some(1000));
    bed.until("off for Ann", |s| s["wifi"]["on"] == false);
}

/// Set for the next one, with no answer, and the first one is back before it is
/// tried again.
#[test]
fn a_switch_without_an_answer_is_as_nobody_left_it() {
    let bed = bed("unanswered", at_home);
    bed.until_on("Home");
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::Done);
    bed.world(|w| w.loses.insert("Set"));
    bed.comes(Some(1001));
    while bed.world(|w| w.is_off) {
        std::thread::sleep(Duration::from_millis(5));
    }
    bed.world(|w| w.loses.clear());
    bed.comes(Some(1000));
    bed.until("off again", |_| bed.world(|w| w.is_off));
}

/// Somebody whose account can be told only later: until then what they said
/// holds, and it is not set back afterwards but kept.
#[test]
fn what_a_person_said_is_not_set_back_once_they_can_be_told() {
    let bed = bed("later", at_home);
    bed.until_on("Home");
    let (there, away) = (bed.folder.join("sys/fs/btrfs").join(TWO), bed.folder.join("away"));
    std::fs::rename(&there, &away).unwrap();
    bed.comes(Some(1001));
    assert_eq!(bed.ask_as(BOB, Wish::SetWifi(false)), Reply::Done);
    std::fs::rename(&away, &there).unwrap();
    // Longer than until the next try.
    std::thread::sleep(PERSON_AGAIN + Duration::from_millis(500));
    assert_eq!(bed.state()["wifi"]["on"], false);
    bed.comes(Some(1000));
    bed.until("on for Ann", |s| s["wifi"]["on"] == true);
    bed.comes(Some(1001));
    bed.until("off for Bob", |s| s["wifi"]["on"] == false);
}

/// At the computer's start, or in the middle of a session.
#[test]
fn a_service_that_starts_goes_by_who_is_there() {
    for (name, off, person, is_off_first, is_on) in [
        ("anew-off", 1000, 1000, true, false),
        // NetworkManager's own file was lost.
        ("anew-lost", 1000, 1000, false, false),
        ("anew-another", 1000, 1001, true, true),
        ("anew-another-off", 1001, 1001, false, false),
    ] {
        let (folder, _) = people(name);
        has_it_off(&folder, off);
        let at = Arc::new(Mutex::new(Some(person)));
        let bed = bed_of(folder, at, move |w| {
            w.is_off = is_off_first;
            at_home(w);
        });
        bed.until(name, |s| s["wifi"]["on"] == is_on);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(bed.state()["wifi"]["on"], is_on, "{name}");
        assert_eq!(bed.world(|w| w.calls.iter().filter(|c| *c == "Set").count()), usize::from(is_off_first == is_on), "{name}");
    }
}

#[test]
fn what_an_earlier_process_left() {
    let [joined, idle] = ["aaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbb"];
    let bed = bed("left", move |w| {
        w.stations = vec![station("Work", PASSWORD), station("Cafe", 0)];
        // Cut before it was saved, and beside the one whose place it takes.
        w.keep(joined, "Work", Some("another horse"), true);
        let new = w.keep(joined, "Work", Some(RIGHT), false);
        w.keep(idle, "Cafe", None, false);
        // Root's own, by its own name: left alone.
        w.keep("Workshop", "Workshop", Some(RIGHT), false);
        w.activate(&new);
        w.meet();
    });
    let state = bed.until_on("Work");
    assert_eq!(state["wifi"]["joined"]["network"], joined);
    bed.until("in order", |_| bed.profiles() == [(joined.into(), "Work".into(), true), ("Workshop".into(), "Workshop".into(), false)]);
    assert_eq!(bed.world(|w| w.profiles.values().next().and_then(|k| get(&k.settings, "802-11-wireless-security", "psk"))), Some(RIGHT.into()));
}

#[test]
fn without_a_network_manager_nothing_is_known() {
    let bed = bed("stopped", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
    });
    bed.until_on("Home");
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
        bed.world(|w| w.stop(true));
        assert_eq!(reply.join().unwrap(), Reply::End(End::NotKnown));
    });
    bed.until("gone", Json::is_null);
    assert_eq!(bed.ask(Wish::Leave), unavailable(Unavailable::NotRunning));
    assert_eq!(bed.hub.look(1000).err(), Some(Unavailable::NotRunning));
    bed.world(|w| {
        w.stop(false);
        w.join_by_itself();
    });
    bed.until_on("Home");
    // What was only tried is gone.
    bed.until("in order", |_| bed.profiles() == [(HOME.into(), "Home".into(), true)]);
    // Stopped and started between two looks: its names mean something else.
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
        bed.world(|w| {
            w.signal("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameOwnerChanged", &(NM, OURS, ":1.9"));
            w.signal("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameOwnerChanged", &(NM, ":1.9", OURS));
            w.stop(true);
            w.stop(false);
            w.profiles.retain(|_, k| k.is_saved);
        });
        let end = reply.join().unwrap();
        assert!(matches!(end, Reply::End(End::NotKnown | End::NotJoined(_))), "{end:?}");
    });
}

#[test]
fn a_list_is_looked_for_and_only_while_it_is_open() {
    let bed = bed("near", |w| {
        at_home(w);
        w.stations.push(Station { strength: 50, ..station("Home", PASSWORD) });
        w.stations.push(Station { strength: 30, ..station("Home", 0) });
        w.stations.push(Station { flags: 0x200, strength: 50, ..station("School", 0) });
    });
    bed.until_on("Home");
    assert!(bed.world(|w| w.calls.iter().all(|c| c != "RequestScan")));
    let rows: Vec<_> = bed.near().iter().map(|n| format!("{} {} {} {}", n["name"]["text"], n["security"], n["bars"], n["network"])).collect();
    let home = format!(r#""Home" "password" 3 "{HOME}""#);
    let rest = [r#""Cafe" "open" 3 null"#, r#""Work" "password" 3 null"#, r#""School" "enterprise" 2 null"#, r#""Home" "open" 1 null"#];
    assert_eq!(rows, [rest[0], &home, rest[1], rest[2], rest[3]]);
    let looks = bed.world(|w| w.looked);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(bed.world(|w| w.looked), looks);
}

#[test]
fn a_success_that_the_file_does_not_say_is_none() {
    // So many looks in a row lead to a change that it is given up for a moment
    // (ROUNDS), or not quite so many; then NetworkManager is gone.
    for rounds in [2, ROUNDS] {
        let bed = bed(&format!("unsaid-{rounds}"), |w| w.stations = vec![station("Work", PASSWORD)]);
        bed.until("read", |s| !s.is_null());
        bed.world(move |w| {
            w.breeds = rounds;
            w.keep("bbbbbbbbbbbbbbbb", "Cafe", None, false);
        });
        assert_eq!(bed.ask(Wish::Leave), Reply::End(End::NotKnown), "{rounds}");
    }
    // Joined, and gone while it was saved.
    let bed = bed("unsaid", |w| {
        w.stations = vec![station("Work", PASSWORD)];
        w.then = Some(("Update2", |w| w.stops_soon = true));
    });
    bed.until("read", |s| !s.is_null());
    assert_eq!(bed.ask(join("Work", RIGHT)), Reply::End(End::NotKnown));
}

#[test]
fn on_it_already_is_said_of_now() {
    let bed = bed("already", at_home);
    bed.until_on("Home");
    // It is gone, and nobody has said so.
    bed.world(|w| {
        w.active = None;
        w.calls.clear();
    });
    assert_eq!(bed.ask(join_saved(HOME, "")), Reply::JoinedSaved { password_saved: true });
    assert!(bed.world(|w| w.active.is_some() && w.calls.iter().any(|c| c == "ActivateConnection")));
}

#[test]
fn the_switch_is_done_when_the_file_says_so() {
    let off = |w: &mut World| {
        at_home(w);
        w.is_off = true;
        w.end(40);
    };
    // Held off, or the radio gone, by the time that it was turned on.
    let (folder, _) = people("held");
    has_it_off(&folder, 1000);
    let bed = bed_in(folder, move |w| {
        off(w);
        w.then = Some(("Set", |w| w.is_held = true));
    });
    bed.until("off", |s| s["wifi"]["on"] == false);
    assert_eq!(bed.ask(Wish::SetWifi(true)), unavailable(Unavailable::HeldOff));
    assert_eq!(bed.state()["wifi"], serde_json::json!({"on": false, "held_off_by": "switch"}));
    bed.world(|w| {
        (w.is_held, w.is_off) = (false, true);
        w.then = Some(("Set", |w| w.has_no_radio = true));
        w.changed();
    });
    bed.until("off", |s| s["wifi"] == serde_json::json!({"on": false}));
    assert_eq!(bed.ask(Wish::SetWifi(true)), unavailable(Unavailable::NoDevice));
    assert!(bed.state()["wifi"].is_null());
}

#[test]
fn nothing_has_changed_is_said_only_where_that_was_seen() {
    let bed = bed("late-switch", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
        w.ignores.extend(["Set", "DeactivateConnection"]);
    });
    bed.until_on("Home");
    // Taken, and nothing comes of it in time: it still can.
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::End(End::NotKnown));
    assert_eq!(bed.ask(Wish::Leave), Reply::End(End::NotKnown));
    bed.world(|w| {
        w.ignores.clear();
        w.refuses.extend(["Set", "DeactivateConnection"]);
    });
    assert_eq!(bed.ask(Wish::SetWifi(false)), unavailable(Unavailable::Failed));
    // A no, and something is different all the same.
    bed.world(|w| w.then = Some(("Set", |w| w.end(40))));
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::End(End::NotKnown));
    bed.world(|w| {
        w.blocked.clear();
        w.join_by_itself();
    });
    bed.until_on("Home");
    // A no after a join was given up for it.
    std::thread::scope(|t| {
        for (then, end) in [(Wish::Leave, Reply::End(End::NotKnown)), (join("Cafe", ""), Reply::End(End::NotKnown))] {
            let first = t.spawn(|| bed.ask(join("Work", RIGHT)));
            bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
            bed.world(|w| w.refuses.insert("AddAndActivateConnection2"));
            assert_eq!(bed.ask(then), end);
            assert_eq!(first.join().unwrap(), not_joined(NotJoined::Replaced));
            bed.world(|w| {
                w.refuses.remove("AddAndActivateConnection2");
                w.blocked.clear();
                w.join_by_itself();
            });
            bed.until_on("Home");
        }
    });
}

#[test]
fn what_was_given_up_is_never_saved() {
    let bed = bed("given-up", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
        w.silences.insert("Delete");
    });
    bed.until_on("Home");
    // Its time is over, and nobody says that it was taken away.
    assert_eq!(bed.ask(join("Work", RIGHT)), Reply::End(End::NotKnown));
    // It is let in all the same.
    bed.world(|w| {
        w.stations[1].meets = Meets::LetsIn;
        w.due = w.active.as_ref().map(|(path, ..)| path.clone());
        w.meet();
    });
    let state = bed.until_on("Work");
    assert!(state["wifi"]["joined"]["network"].is_null());
    bed.world(World::changed);
    std::thread::sleep(Duration::from_millis(300));
    assert!(bed.world(|w| w.calls.iter().all(|c| c != "Update2")));
    // And taken away as soon as somebody listens.
    bed.world(|w| w.silences.clear());
    bed.until("taken away", |_| bed.profiles() == [(HOME.into(), "Home".into(), true)]);
}

#[test]
fn a_join_that_comes_to_no_end_is_ended() {
    let bed = bed("no-end", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
        w.silences.insert("DeactivateConnection");
    });
    bed.until_on("Home");
    let begun = std::time::Instant::now();
    assert_eq!(bed.ask(join("Work", RIGHT)), not_joined(NotJoined::TimedOut));
    assert!(begun.elapsed() >= JOIN && begun.elapsed() < JOIN + Duration::from_secs(1), "{:?}", begun.elapsed());
    assert_eq!(bed.profiles(), [(HOME.into(), "Home".into(), true)]);
    // A saved one that is replaced, and no answer to its end. The computer goes
    // back to Home by itself. It is taken off it once it is there, and not
    // before: a wish to join what it is on is answered at once.
    bed.until_on("Home");
    bed.world(|w| {
        w.stations[0].meets = Meets::Waits;
        w.end(39);
    });
    std::thread::scope(|t| {
        let first = t.spawn(|| bed.ask(join_saved(HOME, "")));
        bed.until("joining", |s| s["wifi"]["joining"]["asked"] == true);
        while !bed.world(|w| w.calls.iter().any(|c| c == "ActivateConnection")) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(matches!(bed.ask(join("Cafe", "")), Reply::Joined { network: Some(_), .. }));
        assert_eq!(first.join().unwrap(), Reply::End(End::NotKnown));
    });
}

#[test]
fn a_look_that_was_refused_first_does_not_keep_it_awake() {
    let bed = bed("awake", |w| {
        at_home(w);
        w.refuses.insert("RequestScan");
        w.is_mute = true;
    });
    bed.until_on("Home");
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(join("Nobody", RIGHT)));
        while !bed.world(|w| w.calls.iter().any(|c| c == "RequestScan")) {
            std::thread::sleep(Duration::from_millis(5));
        }
        bed.world(|w| w.refuses.clear());
        assert_eq!(reply.join().unwrap(), not_joined(NotJoined::OutOfReach));
    });
    // Two looks of a second each: every 20 ms would be a hundred.
    let turns = bed.hub.turns.load(std::sync::atomic::Ordering::Relaxed);
    assert!(turns < 40, "{turns}");
}

#[test]
fn whether_it_is_saved_is_read_when_the_answer_is_lost() {
    let at_work = |w: &mut World| w.stations = vec![station("Work", PASSWORD)];
    let lost = bed("lost", move |w| {
        at_work(w);
        w.loses.insert("Update2");
    });
    lost.until("read", |s| !s.is_null());
    let Reply::Joined { network: Some(network), password_saved: true } = lost.ask(join("Work", RIGHT)) else { panic!() };
    assert_eq!(lost.state()["wifi"]["joined"]["network"], *network);
    // Nothing was done.
    let not_done = bed("lost-not-done", move |w| {
        at_work(w);
        w.silences.insert("Update2");
    });
    not_done.until("read", |s| !s.is_null());
    assert_eq!(not_done.ask(join("Work", RIGHT)), Reply::Joined { network: None, password_saved: false });
    // Nobody is there to say it.
    let gone = bed("lost-gone", move |w| {
        at_work(w);
        w.silences.insert("Update2");
        w.then = Some(("Update2", |w| w.stop(true)));
    });
    gone.until("read", |s| !s.is_null());
    assert_eq!(gone.ask(join("Work", RIGHT)), Reply::End(End::NotKnown));
}

/// Two saved ones of Home, which nobody can take away: the older, and one with
/// the third password after it.
fn two_of_home(w: &mut World) -> (String, String) {
    w.stations = vec![station("Home", PASSWORD)];
    let older = w.keep(HOME, "Home", Some(RIGHT), true);
    let newer = w.keep(HOME, "Home", Some("another horse"), true);
    let data = Value::from(HashMap::from([("rouge.turn", "3")])).try_to_owned().unwrap();
    w.profiles.get_mut(&newer).unwrap().settings.insert("user".into(), HashMap::from([("data".into(), data)]));
    w.refuses.insert("Delete");
    (older, newer)
}

#[test]
fn of_two_saved_ones_the_newer_is_joined() {
    let bed = bed("which", |w| {
        let (older, _) = two_of_home(w);
        w.stations[0].password = Some("another horse");
        w.blocked.insert(older);
    });
    bed.until("read", |s| !s.is_null());
    assert_eq!(bed.ask(join_saved(HOME, "")), Reply::JoinedSaved { password_saved: true });
    assert_eq!(bed.ask(Wish::Leave), Reply::Done);
    let by_name = wish("Join", serde_json::json!({"name": crate::messages::to_base64(b"Home"), "security": "password"}));
    assert_eq!(bed.ask(by_name), Reply::Joined { network: Some(HOME.into()), password_saved: true });
    // Also on the way back.
    assert_eq!(bed.ask(Wish::Leave), Reply::Done);
    assert_eq!(bed.ask(Wish::SetWifi(false)), Reply::Done);
    assert_eq!(bed.ask(Wish::SetWifi(true)), Reply::Done);
    bed.until_on("Home");
}

#[test]
fn a_new_password_counts_from_the_highest_there_is() {
    // On the older one: its password holds after all.
    let bed = bed("highest", |w| {
        let (older, _) = two_of_home(w);
        w.activate(&older);
        w.meet();
    });
    bed.until_on("Home");
    bed.world(|w| w.stations[0].password = Some("a fourth horse"));
    assert_eq!(bed.ask(join_saved(HOME, "a fourth horse")), Reply::JoinedSaved { password_saved: true });
    let turn = bed.world(|w| {
        let new = w.profiles.values().find(|k| get(&k.settings, "802-11-wireless-security", "psk").as_deref() == Some("a fourth horse")).unwrap();
        HashMap::<String, String>::try_from(new.settings["user"]["data"].try_clone().unwrap()).unwrap()["rouge.turn"].clone()
    });
    assert_eq!(turn, "4");
}

#[test]
fn it_can_be_there_before_networkmanager() {
    let bed = bed("before", |w| {
        at_home(w);
        w.stop(true);
    });
    while !bed.world(|w| w.calls.iter().any(|c| c == "GetNameOwner")) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(bed.ask(join("Home", RIGHT)), unavailable(Unavailable::NotRunning));
    assert!(bed.state().is_null());
    // The same process goes on once it is there.
    bed.world(|w| {
        w.stop(false);
        let home = w.profiles.keys().next().unwrap().clone();
        w.activate(&home);
    });
    bed.until_on("Home");
}

#[test]
fn of_two_passwords_the_newer_one_stays() {
    for newer_first in [false, true] {
        let bed = bed(&format!("newer-{newer_first}"), move |w| {
            // Root's, and what a service that was killed has saved beside it.
            let of = |w: &mut World, is_new: bool| {
                let id = if is_new { "00000009000040008000000000000000" } else { "Made by hand" };
                w.count = if is_new == newer_first { 1 } else { 8 };
                let path = w.keep(id, "Home", Some(if is_new { "another horse" } else { RIGHT }), true);
                let settings = &mut w.profiles.get_mut(&path).unwrap().settings;
                if is_new {
                    let data = Value::from(HashMap::from([("rouge.turn", "1")])).try_to_owned().unwrap();
                    settings.insert("user".into(), HashMap::from([("data".into(), data)]));
                } else {
                    let uuid = Value::from("00000009-0000-4000-8000-000000000000").try_to_owned().unwrap();
                    settings.get_mut("connection").unwrap().insert("uuid".into(), uuid);
                }
            };
            of(w, false);
            of(w, true);
        });
        bed.until("one of them", |_| bed.profiles().len() == 1);
        assert_eq!(bed.profiles()[0].0, "00000009000040008000000000000000");
        assert_eq!(bed.world(|w| w.calls.iter().filter(|c| *c == "Delete").count()), 1);
    }
}

#[test]
fn half_of_one_and_half_of_the_next_is_no_picture() {
    let (world, to_do) = unbounded_channel::<Task>();
    runtime().block_on(async move {
        let bus = stand_in(
            |w| {
                at_home(w);
                w.keep("cccccccccccccccc", "a name that is longer than it can be", None, true);
                w.keep("dddddddddddddddd", "", None, true);
                w.strays.push(station("Next door", 0));
                w.is_cable_ignored = true;
                w.cable = 100;
            },
            to_do,
        )
        .await;
        let (mut manager, _heard) = Manager::new(bus).await.unwrap();
        let now = manager.read().await.unwrap();
        // Only names that the interface can say, what this radio hears, and the
        // cables that are NetworkManager's.
        assert_eq!(now.profiles.iter().map(|p| &*p.network).collect::<Vec<_>>(), [HOME]);
        assert_eq!((now.points.len(), now.cable), (3, None));
        // Another process has the name before all is read.
        let replace: Task = Box::new(|w| {
            w.then = Some(("GetSettings", |w| {
                w.signal("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameOwnerChanged", &(NM, OURS, ":1.9"));
                let signals = std::mem::take(&mut w.out);
                w.first.extend(signals);
            }));
        });
        world.send(replace).unwrap_or_else(|_| panic!("it has ended"));
        manager.forget(&now.profiles[0].path);
        assert!(matches!(manager.read().await, Err(Fault::Unknown(_))));
        // Of the new one alone.
        assert!(manager.read().await.is_ok());
    });
}

#[test]
fn a_join_ends_in_its_time_while_nobody_can_look_around() {
    let bed = bed("no-look", |w| {
        at_home(w);
        w.refuses.insert("RequestScan");
    });
    bed.until_on("Home");
    let begun = std::time::Instant::now();
    assert_eq!(bed.ask(join("Nobody", RIGHT)), not_joined(NotJoined::TimedOut));
    assert!(begun.elapsed() >= JOIN && begun.elapsed() < JOIN + Duration::from_secs(1), "{:?}", begun.elapsed());
    // No answer at all says nothing of the network.
    bed.world(|w| w.silences.insert("RequestScan"));
    assert_eq!(bed.ask(join("Nobody", RIGHT)), Reply::End(End::NotKnown));
}

#[test]
fn an_order_is_begun_only_for_who_may_still_ask() {
    let bed = bed("still", |w| {
        at_home(w);
        w.silences.insert("Set");
    });
    bed.until_on("Home");
    std::thread::scope(|t| {
        // It waits for an answer for a while.
        let first = t.spawn(|| bed.ask(Wish::SetWifi(false)));
        while !bed.world(|w| w.calls.iter().any(|c| c == "Set")) {
            std::thread::sleep(Duration::from_millis(5));
        }
        // One leaves; for the other, somebody else comes to the screen.
        assert_eq!(bed.hub.ask(ANN, join("Cafe", ""), Duration::from_secs(80), &|_| true), None);
        let second = t.spawn(|| bed.ask(Wish::Leave));
        while !bed.hub.has_orders() {
            std::thread::sleep(Duration::from_millis(5));
        }
        *bed.at.lock().unwrap() = Some(1001);
        assert_eq!(second.join().unwrap(), Reply::End(End::Refused(Refused::NotAllowed)));
        assert_eq!(first.join().unwrap(), Reply::End(End::NotKnown));
    });
    assert!(bed.world(|w| w.calls.iter().all(|c| c != "DeactivateConnection" && c != "AddAndActivateConnection2")));
    assert_eq!(bed.joined().as_deref(), Some("Home"));
}

#[test]
fn an_order_that_begins_too_late_ends_nothing() {
    let bed = bed("too-late", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
        w.silences.insert("Set");
    });
    bed.until_on("Home");
    std::thread::scope(|t| {
        let first = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
        // It waits for an answer for a while; the others' time goes by.
        let switch = t.spawn(|| bed.ask(Wish::SetWifi(false)));
        while !bed.world(|w| w.calls.iter().any(|c| c == "Set")) {
            std::thread::sleep(Duration::from_millis(5));
        }
        let leave = t.spawn(|| bed.ask(Wish::Leave));
        let other = t.spawn(|| bed.ask(join("Cafe", "")));
        while bed.hub.age(JOIN) < 2 {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(leave.join().unwrap(), unavailable(Unavailable::Failed));
        assert_eq!(other.join().unwrap(), not_joined(NotJoined::TimedOut));
        assert_eq!(switch.join().unwrap(), Reply::End(End::NotKnown));
        // The one under way does not notice.
        assert_eq!(bed.state()["wifi"]["joining"]["name"]["text"], "Work");
        bed.world(|w| {
            w.stations[1].meets = Meets::LetsIn;
            w.due = w.active.as_ref().map(|(path, ..)| path.clone());
        });
        assert!(matches!(first.join().unwrap(), Reply::Joined { network: Some(_), .. }));
    });
}

#[test]
fn what_is_refused_ends_nothing() {
    let bed = bed("ends-nothing", |w| {
        at_home(w);
        w.stations[1].meets = Meets::Waits;
        w.stations.push(station("Attic", PASSWORD));
        w.stations.push(Station { password: Some("vélo électrique"), ..station("Cellar", STRONG) });
        let company = w.keep("Office", "Office", Some("x"), true);
        let lock = w.profiles.get_mut(&company).unwrap().settings.get_mut("802-11-wireless-security").unwrap();
        lock.insert("key-mgmt".into(), Value::from("wpa-eap").try_to_owned().unwrap());
    });
    bed.until_on("Home");
    std::thread::scope(|t| {
        let first = t.spawn(|| bed.ask(join("Work", RIGHT)));
        bed.until("joining", |s| s["wifi"]["joining"]["name"]["text"] == "Work" && s["wifi"]["joined"].is_null());
        let refused = |why| Reply::End(End::Refused(why));
        for (wish, why) in [
            (join("Attic", "short"), Refused::Value("password")),
            (join("Attic", "vélo électrique"), Refused::Value("password")),
            (join_saved("00000002000040008000000000000000", ""), Refused::Changed),
            (join_saved(&bed.world(|w| get(&w.profiles.values().find(|k| ssid(&k.settings) == b"Office").unwrap().settings, "connection", "uuid").unwrap().replace('-', "")), ""), Refused::Unsupported),
        ] {
            assert_eq!(bed.ask(wish), refused(why));
        }
        assert_eq!(bed.state()["wifi"]["joining"]["name"]["text"], "Work");
        bed.world(|w| {
            w.stations[1].meets = Meets::LetsIn;
            w.due = w.active.as_ref().map(|(path, ..)| path.clone());
        });
        assert!(matches!(first.join().unwrap(), Reply::Joined { network: Some(_), password_saved: true }));
    });
    // WPA3 alone takes any text.
    assert!(matches!(bed.ask(join("Cellar", "vélo électrique")), Reply::Joined { network: Some(_), password_saved: true }));
}

#[test]
fn the_bars_do_not_move_at_a_step() {
    let moves = |all: &[u8]| {
        let mut now = None;
        all.iter()
            .map(|s| {
                now = Some(bars(*s, now));
                now.unwrap()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(moves(&[0, 39, 40, 38, 33, 31, 64, 65, 58, 56, 100, 10]), [1, 1, 2, 2, 2, 1, 2, 3, 3, 2, 3, 1]);
}

// ---- Whether the internet is there ----

/// In rouge-online's place: each question waits for what the test answers.
struct Online(UnixListener);

impl Online {
    fn new(bed: &Bed) -> Online {
        let listener = UnixListener::bind(bed.folder.join("online")).unwrap();
        listener.set_nonblocking(true).unwrap();
        Online(listener)
    }

    /// Looks once in any case.
    fn is_asked(&self, time: Duration) -> Option<UnixStream> {
        let end = Instant::now() + time;
        loop {
            if let Ok((s, _)) = self.0.accept() {
                return Some(s);
            }
            if Instant::now() >= end {
                return None;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn asked(&self) -> UnixStream {
        self.is_asked(Duration::from_secs(5)).expect("nobody asks")
    }

    fn says(&self, line: &str) {
        self.asked().write_all(line.as_bytes()).unwrap();
    }
}

const CHECK: fn() -> Wish = || wish("CheckInternet", serde_json::json!({}));
const SIGN_IN: Reply = Reply::Internet(Internet::SignIn);
const UNKNOWN: Reply = Reply::Internet(Internet::Unknown);
const OFFLINE: Reply = Reply::Internet(Internet::Offline);
const NOT_CHECKED: (Option<&str>, bool) = (Some("unknown"), false);

/// What the file says of it: the word, and whether it was checked. What to open
/// is there only with a `sign_in` that was.
fn internet(state: &Json) -> (Option<&str>, bool) {
    let said = (state["internet"].as_str(), state["internet_checked"].is_u64());
    assert!(state["sign_in_open"].is_null() || said == (Some("sign_in"), true), "{state}");
    said
}

impl Bed {
    /// One check that is answered with this.
    fn check(&self, online: &Online, line: &str) -> Reply {
        std::thread::scope(|t| {
            let reply = t.spawn(|| self.ask(CHECK()));
            online.says(line);
            reply.join().unwrap()
        })
    }

    /// Something else on the cable; 20: nothing.
    fn cable(&self, state: u32, turn: u32) {
        self.world(move |w| {
            (w.cable, w.cable_turn) = (state, turn);
            w.changed();
        });
    }
}

#[test]
fn a_check_and_what_the_file_says_of_it() {
    let bed = bed("check", at_home);
    let online = Online::new(&bed);
    // Nobody asks by itself.
    assert_eq!(internet(&bed.until_on("Home")), NOT_CHECKED);
    assert!(online.is_asked(Duration::from_millis(300)).is_none());

    let before = since_start().as_secs();
    assert_eq!(bed.check(&online, "sign_in\n"), SIGN_IN);
    let state = bed.state();
    assert_eq!(internet(&state), (Some("sign_in"), true));
    assert!((before..=since_start().as_secs()).contains(&state["internet_checked"].as_u64().unwrap()));
    std::thread::sleep(CHECK_AGAIN);
    assert_eq!(bed.check(&online, "unknown\n"), UNKNOWN);
    assert_eq!(internet(&bed.state()), (Some("unknown"), true));
}

/// With a server of ours: its words, and what the sign-in window opens.
#[test]
fn what_to_open_goes_with_its_sign_in() {
    let bed = bed("check-open", at_home);
    let online = Online::new(&bed);
    bed.until_on("Home");
    for (line, word, open) in [
        ("sign_in 203.0.113.7\n", "sign_in", Some("http://203.0.113.7/")),
        ("sign_in\n", "sign_in", None),
        ("sign_in 2001:db8::7\n", "sign_in", Some("http://[2001:db8::7]/")),
        ("online\n", "online", None),
        ("no_internet\n", "no_internet", None),
    ] {
        bed.check(&online, line);
        let state = bed.state();
        assert_eq!((internet(&state), state["sign_in_open"].as_str()), ((Some(word), true), open), "{line}");
        std::thread::sleep(CHECK_AGAIN);
    }
    // Gone as soon as the network is left (and with every other change of it:
    // what_was_found_is_of_one_join).
    bed.check(&online, "sign_in 203.0.113.7\n");
    assert!(bed.state()["sign_in_open"].is_string());
    assert_eq!(bed.ask(wish("Leave", serde_json::json!({}))), Reply::Done);
    let state = bed.state();
    assert!(internet(&state) == (Some("offline"), false) && state["sign_in_open"].is_null(), "{state}");
}

/// The desktop asks every five seconds, and one that is early is not turned
/// away.
#[test]
fn whoever_asks_often_hears_the_last_answer() {
    let bed = bed("check-every", at_home);
    let online = Online::new(&bed);
    bed.until_on("Home");
    assert_eq!(bed.check(&online, "sign_in\n"), SIGN_IN);
    let (begun, state) = (Instant::now(), bed.state());
    let replies: Vec<_> = (0..20).map(|_| bed.ask(CHECK())).collect();
    assert!(replies.iter().all(|r| *r == SIGN_IN), "{replies:?}");
    assert!(begun.elapsed() < CHECK_AGAIN);
    assert_eq!(bed.state(), state);
    std::thread::sleep(CHECK_AGAIN);
    assert!(online.is_asked(Duration::ZERO).is_none(), "asked again");
}

#[test]
fn a_check_holds_nothing_up() {
    let bed = bed("check-slow", at_home);
    let online = Online::new(&bed);
    bed.until_on("Home");
    std::thread::scope(|t| {
        let one = t.spawn(|| bed.ask(CHECK()));
        let _silent = online.asked();
        let two = t.spawn(|| bed.ask(CHECK()));
        std::thread::sleep(Duration::from_millis(100));
        let begun = Instant::now();
        assert_eq!(bed.ask(wish("Leave", serde_json::json!({}))), Reply::Done);
        assert!(begun.elapsed() < Duration::from_millis(700), "{:?}", begun.elapsed());
        // What it was about is gone: both hear at once how things are.
        assert_eq!((one.join().unwrap(), two.join().unwrap()), (OFFLINE, OFFLINE));
        assert!(begun.elapsed() < Duration::from_millis(700), "{:?}", begun.elapsed());
    });
    assert!(online.is_asked(Duration::from_millis(100)).is_none(), "asked twice");
    assert_eq!(internet(&bed.state()), (Some("offline"), false));
}

#[test]
fn a_check_without_an_answer() {
    let bed = bed("check-none", at_home);
    bed.until_on("Home");
    let failed = unavailable(Unavailable::Failed);
    // Nobody there to ask.
    assert_eq!(bed.ask(CHECK()), failed);
    assert_eq!(internet(&bed.state()), NOT_CHECKED);
    let online = Online::new(&bed);
    assert_eq!(bed.check(&online, "sign_in\n"), SIGN_IN);
    // What the file says already stays.
    for line in ["", "sign_in", "offline\n", "online 203.0.113.7\n", "Sign_in\n", "sign_in\n\n", "sign_in http://a.example/\n", "unknown\nsign_in\n"] {
        std::thread::sleep(CHECK_AGAIN);
        assert_eq!(bed.check(&online, line), failed, "{line:?}");
        assert_eq!(internet(&bed.state()), (Some("sign_in"), true));
    }
    // And nobody hears it as the answer of the check that failed.
    let begun = Instant::now();
    assert_eq!(bed.check(&online, "unknown\n"), UNKNOWN);
    assert!(begun.elapsed() > CHECK_AGAIN / 2, "{:?}", begun.elapsed());
    std::thread::sleep(CHECK_AGAIN);
    std::thread::scope(|t| {
        let begun = Instant::now();
        let reply = t.spawn(|| bed.ask(CHECK()));
        let _silent = online.asked();
        assert_eq!(reply.join().unwrap(), failed);
        assert!(begun.elapsed() < OTHER, "{:?}", begun.elapsed());
    });
}

#[test]
fn what_was_found_is_of_one_join() {
    let bed = bed("check-joins", at_home);
    let online = Online::new(&bed);
    bed.until_on("Home");
    assert_eq!(bed.check(&online, "sign_in 203.0.113.7\n"), SIGN_IN);
    assert!(matches!(bed.ask(join("Cafe", "")), Reply::Joined { .. }));
    assert_eq!(internet(&bed.state()), NOT_CHECKED);
    assert_eq!(bed.check(&online, "sign_in 203.0.113.7\n"), SIGN_IN);
    // A cable as well, another network on it, and none: the last is what the
    // computer was on before, and what was found then is gone for good.
    for (turn, cable, is_plugged) in [(1, 100, true), (2, 100, true), (2, 20, false)] {
        bed.cable(cable, turn);
        bed.until("another", |s| internet(s) == NOT_CHECKED && (s["cable"] == "joined") == is_plugged);
        assert_eq!(bed.check(&online, "sign_in 203.0.113.7\n"), SIGN_IN);
        let state = bed.state();
        assert!(internet(&state) == (Some("sign_in"), true) && state["sign_in_open"].is_string(), "{state}");
    }
    bed.cable(100, 3);
    bed.until("a cable", |s| s["cable"] == "joined");
    bed.cable(20, 3);
    bed.until("no cable", |s| s["cable"] == "unplugged");
    assert_eq!(internet(&bed.state()), NOT_CHECKED);
    // By cable alone.
    bed.world(|w| {
        w.cable = 100;
        w.end(1);
        w.changed();
    });
    bed.until("off Wi-Fi", |s| s["cable"] == "joined" && s["wifi"]["joined"].is_null());
    assert_eq!(bed.check(&online, "sign_in 203.0.113.7\n"), SIGN_IN);
    assert_eq!(internet(&bed.state()), (Some("sign_in"), true));
    // On nothing: said without asking.
    bed.cable(20, 3);
    bed.until("offline", |s| internet(s) == (Some("offline"), false));
    assert_eq!(bed.ask(CHECK()), OFFLINE);
    assert!(online.is_asked(CHECK_AGAIN).is_none());
    // NetworkManager counts from the start again: nothing is of its old names.
    bed.world(|w| w.stop(true));
    bed.until("not known", Json::is_null);
    assert_eq!(bed.ask(CHECK()), unavailable(Unavailable::NotRunning));
}

/// Also when the network is still there after it, as a cable's can be.
#[test]
fn a_sleep_ends_what_was_found() {
    let bed = bed("check-sleep", at_home);
    let online = Online::new(&bed);
    bed.until_on("Home");
    for is_going in [true, false] {
        assert_eq!(bed.check(&online, "sign_in\n"), SIGN_IN);
        // Anybody can say it, and one is believed.
        bed.world(move |w| w.sleeps(":1.66", is_going));
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(internet(&bed.state()), (Some("sign_in"), true));
        bed.world(move |w| w.sleeps(LOGIN, is_going));
        bed.until("forgotten", |s| internet(s) == NOT_CHECKED);
    }
    // One that was under way says nothing of the time after it.
    std::thread::sleep(CHECK_AGAIN);
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(CHECK()));
        let mut late = online.asked();
        bed.world(|w| w.sleeps(LOGIN, false));
        assert_eq!(reply.join().unwrap(), UNKNOWN);
        let _ = late.write_all(b"sign_in\n");
    });
    assert_eq!(internet(&bed.state()), NOT_CHECKED);
    // One that still waits for its turn is made after it.
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(CHECK()));
        std::thread::sleep(Duration::from_millis(100));
        assert!(online.is_asked(Duration::ZERO).is_none(), "too soon");
        bed.world(|w| w.sleeps(LOGIN, false));
        online.says("sign_in\n");
        assert_eq!(reply.join().unwrap(), SIGN_IN);
    });
    assert_eq!(internet(&bed.state()), (Some("sign_in"), true));
    assert_eq!(bed.joined().as_deref(), Some("Home"));
}

#[test]
fn a_check_comes_not_too_soon_after_the_last() {
    let bed = bed("check-often", at_home);
    let online = Online::new(&bed);
    bed.until_on("Home");
    assert_eq!(bed.check(&online, "unknown\n"), UNKNOWN);
    let begun = Instant::now();
    assert!(matches!(bed.ask(join("Cafe", "")), Reply::Joined { .. }));
    std::thread::scope(|t| {
        let reply = t.spawn(|| bed.ask(CHECK()));
        // It waits, and nothing else does; also when it is on another network
        // by the time that it is made.
        assert!(online.is_asked(CHECK_AGAIN.saturating_sub(begun.elapsed() + Duration::from_millis(400))).is_none());
        bed.cable(100, 1);
        online.says("sign_in\n");
        assert_eq!(reply.join().unwrap(), SIGN_IN);
    });
    assert_eq!((internet(&bed.state()), &bed.state()["cable"]), ((Some("sign_in"), true), &"joined".into()));
}

fn cable_joined() -> Option<Wired> {
    Some(Wired { cable: Cable::Joined, joins: vec!["cable 1".into()] })
}

/// A service whose cables are networkd's, and what stands for its watch.
fn wired_bed(name: &str) -> (Bed, watch::Sender<Option<Wired>>) {
    let (said, wired) = watch::channel(None);
    (bed_wired(people(name).0, Arc::new(Mutex::new(Some(1000))), Some(wired), |_| {}), said)
}

#[test]
fn no_file_before_the_cables_are_known() {
    let (bed, said) = wired_bed("cables-soon");
    std::thread::sleep(CABLES_TIME / 2);
    assert_eq!(bed.state(), Json::Null);
    said.send(cable_joined()).unwrap();
    let first = bed.until("there", |s| !s.is_null());
    assert_eq!((first["cable"].as_str(), first["internet"].as_str()), (Some("joined"), Some("unknown")));
}

#[test]
fn a_networkd_that_says_nothing_does_not_take_the_file_away() {
    let began = std::time::Instant::now();
    let (bed, said) = wired_bed("cables-never");
    let first = bed.until("there", |s| !s.is_null());
    assert!(began.elapsed() >= CABLES_TIME);
    assert_eq!((first["cable"].as_str(), first["wifi"]["on"].as_bool()), (Some("none"), Some(true)));
    // It answers after all.
    said.send(cable_joined()).unwrap();
    bed.until("joined by cable", |s| s["cable"] == "joined");
}

fn addresses(state: &Json) -> Json {
    state["wifi"]["joined"]["addresses"].clone()
}

#[test]
fn the_addresses_are_the_wifi_ports_own_and_follow_it() {
    let bed = bed("addresses", |w| {
        at_home(w);
        w.cable = 100;
        w.cable_ip = vec!["198.51.100.7"];
        w.ip4 = vec!["169.254.7.7", "192.0.2.23"];
        w.ip6 = vec!["fe80::23", "::1", "2001:DB8:0::23", "not one", "192.0.2.23"];
    });
    // IPv4 first, each written plainly once, nothing that stops at the link,
    // and not the cable's.
    let first = bed.until_on("Home");
    assert_eq!(addresses(&first), serde_json::json!(["192.0.2.23", "2001:db8::23"]));

    // A renewal with the same ones: nothing is written.
    let written = || std::fs::metadata(bed.folder.join("state.json")).unwrap().ino();
    std::thread::sleep(Duration::from_millis(1100));
    let before = written();
    bed.world(|w| w.readdress(&["169.254.7.7", "192.0.2.23"], &["fe80::23", "2001:db8::23"]));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(written(), before);

    // Another one is said at once; the next one only a second after it.
    let start = std::time::Instant::now();
    bed.world(|w| w.readdress(&["192.0.2.99"], &[]));
    bed.until("renewed", |s| addresses(s) == serde_json::json!(["192.0.2.99"]));
    let said = std::time::Instant::now();
    assert!(said - start < Duration::from_millis(900), "{:?}", said - start);
    // Late in that second, so that nothing else that wakes the service once a
    // second comes in time: it wakes for this by itself.
    std::thread::sleep(Duration::from_millis(500));
    bed.world(|w| w.readdress(&["192.0.2.99"], &["2001:db8::99"]));
    bed.until("IPv6 later", |s| addresses(s) == serde_json::json!(["192.0.2.99", "2001:db8::99"]));
    let waited = said.elapsed();
    assert!(waited > Duration::from_millis(800) && waited < Duration::from_millis(1300), "{waited:?}");

    // One that goes, and all of them.
    bed.world(|w| w.readdress(&[], &[]));
    bed.until("none", |s| addresses(s) == serde_json::json!([]));

    // Eight at the most.
    bed.world(|w| w.readdress(&["192.0.2.1", "192.0.2.2", "192.0.2.3", "192.0.2.4", "192.0.2.5"], &["2001:db8::1", "2001:db8::2", "2001:db8::3", "2001:db8::4"]));
    let many = bed.until("many", |s| addresses(s) != serde_json::json!([]));
    assert_eq!(addresses(&many).as_array().unwrap().len(), 8);

    // The radio on another network in one look, as when it goes over by itself:
    // never the list of the one before, however new that is.
    bed.world(|w| {
        let next = w.keep("cccccccccccccccc", "Cafe", None, true);
        (w.ip4, w.ip6) = (vec!["192.0.2.60"], Vec::new());
        w.count += 1;
        w.active = Some((format!("{TOP}/ActiveConnection/{}", w.count), next, 2));
        w.changed();
    });
    assert_eq!(addresses(&bed.until_on("Cafe")), serde_json::json!(["192.0.2.60"]));

    // Another network has its own at once, and after leaving there is none.
    bed.world(|w| (w.ip4, w.ip6) = (vec!["192.0.2.50"], Vec::new()));
    assert_eq!(bed.ask(join("Work", RIGHT)), Reply::Joined { network: Some(bed.state()["wifi"]["joined"]["network"].as_str().unwrap().into()), password_saved: true });
    assert_eq!(addresses(&bed.state()), serde_json::json!(["192.0.2.50"]));
    assert_eq!(bed.ask(wish("Leave", serde_json::json!({}))), Reply::Done);
    assert!(!bed.state().to_string().contains("192.0.2.50"), "{}", bed.state());
}
