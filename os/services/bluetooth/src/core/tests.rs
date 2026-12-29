// SPDX-License-Identifier: GPL-3.0-only
//! The one thread against a BlueZ and a login service of the tests' own.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::mpsc::sync_channel;
use std::time::Instant as Clock;

use futures_lite::StreamExt;
use tokio::sync::mpsc::UnboundedReceiver as Tasks;
use zbus::message::Type;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MessageStream};

use super::*;
use crate::folder::Folders;
use crate::folder::tests::{ONE, TWO, accounts, sys};
use crate::messages::{Added, Link, PairedBy, Refused};

const BLUEZ_IS: &str = ":1.1";
const LOGIN_IS: &str = ":1.2";
const ADAPTER: &str = "/org/bluez/hci0";
const AGENT: &str = "/com/rougeos/bluetooth/agent";
const ANN: Who = Who::Program(1000);
const HERS: u64 = 7;

#[derive(Clone, Default)]
struct Thing {
    name: String,
    icon: String,
    is_paired: bool,
    is_trusted: bool,
    is_connected: bool,
}

#[derive(Default)]
struct World {
    is_powered: bool,
    is_pairable: bool,
    is_searching: bool,
    is_locked: bool,
    /// Bob is at the screen, not Ann.
    is_bobs: bool,
    /// What was kept of who paired what, when BlueZ was asked to pair.
    noted_at_pair: Option<String>,
    notes: PathBuf,
    devices: BTreeMap<String, Thing>,
    /// The call of Pair that waits, and the number of our question.
    pairing: Option<(zbus::Message, String, std::num::NonZeroU32)>,
    /// What the agent said to a question of ours about another device.
    said_of_stranger: Vec<String>,
    stranger: Option<std::num::NonZeroU32>,
    /// A question to ask about this device.
    to_ask: Option<String>,
    to_authorize: Option<String>,
    /// How often the list was read.
    reads: u32,
    /// CancelPairing answers, and the Pair goes on waiting.
    is_slow_to_cancel: bool,
    /// Calls that are refused, by member.
    refuses: Vec<&'static str>,
    /// A Pair whose end was still to come when another was asked for.
    old_pairing: Option<zbus::Message>,
    /// The Pair that waits now succeeds; the old one fails.
    to_succeed: bool,
    to_fail_old: bool,
    /// Pair says that the device is paired already.
    is_paired_already: bool,
}

fn at(device: &str) -> String {
    format!("{ADAPTER}/{device}")
}

fn value(v: impl Into<Value<'static>>) -> OwnedValue {
    v.into().try_to_owned().unwrap()
}

impl World {
    fn objects(&self) -> HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>> {
        let path = |p: &str| OwnedObjectPath::try_from(p.to_owned()).unwrap();
        let mut all = HashMap::new();
        let adapter = [("Address", value("00:11:22:33:44:55")), ("Powered", value(self.is_powered)), ("Pairable", value(self.is_pairable)), ("Discovering", value(self.is_searching))];
        all.insert(path(ADAPTER), HashMap::from([("org.bluez.Adapter1".to_owned(), adapter.map(|(k, v)| (k.to_owned(), v)).into_iter().collect())]));
        for (p, d) in &self.devices {
            let mut list = vec![
                ("Name", value(d.name.clone())),
                ("Icon", value(d.icon.clone())),
                ("Paired", value(d.is_paired)),
                ("Trusted", value(d.is_trusted)),
                ("Connected", value(d.is_connected)),
            ];
            if self.is_searching {
                list.push(("RSSI", value(-40i16)));
            }
            all.insert(path(p), HashMap::from([("org.bluez.Device1".to_owned(), list.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())]));
        }
        all
    }

    async fn ask(&mut self, server: &Connection, member: &str, device: &str, key: u32) -> std::num::NonZeroU32 {
        let path = ObjectPath::try_from(device.to_owned()).unwrap();
        let call = zbus::Message::method_call(AGENT, member).unwrap().sender(BLUEZ_IS).unwrap().interface("org.bluez.Agent1").unwrap();
        let call = call.build(&(path, key)).unwrap();
        let serial = call.primary_header().serial_num();
        server.send(&call).await.unwrap();
        serial
    }

    async fn ask_to_authorize(&mut self, server: &Connection, device: &str) -> std::num::NonZeroU32 {
        let path = ObjectPath::try_from(device.to_owned()).unwrap();
        let call = zbus::Message::method_call(AGENT, "RequestAuthorization").unwrap().sender(BLUEZ_IS).unwrap().interface("org.bluez.Agent1").unwrap();
        let call = call.build(&(path,)).unwrap();
        let serial = call.primary_header().serial_num();
        server.send(&call).await.unwrap();
        serial
    }

    async fn hear(&mut self, server: &Connection, message: zbus::Message) {
        let header = message.header();
        if let Some(serial) = header.reply_serial() {
            let is_no = message.message_type() == Type::Error;
            if self.stranger == Some(serial) {
                self.said_of_stranger.push(header.error_name().map_or("yes".into(), |e| e.to_string()));
            } else if self.pairing.as_ref().is_some_and(|p| p.2 == serial) && !(is_no && self.is_slow_to_cancel) {
                let (call, device, _) = self.pairing.take().unwrap();
                if is_no {
                    server.reply_error(&call.header(), "org.bluez.Error.AuthenticationFailed", &"").await.unwrap();
                } else {
                    let d = self.devices.get_mut(&device).unwrap();
                    d.is_paired = true;
                    server.reply(&call.header(), &()).await.unwrap();
                }
            }
            return;
        }
        if message.message_type() != Type::MethodCall {
            return;
        }
        let member = header.member().unwrap().to_string();
        let path = header.path().unwrap().to_string();
        let body = message.body();
        let what = if member == "Set" { body.deserialize::<(String, String, Value)>().unwrap().1 } else { member.clone() };
        if self.refuses.contains(&what.as_str()) {
            server.reply_error(&header, "org.bluez.Error.Failed", &"").await.unwrap();
            return;
        }
        match member.as_str() {
            "GetNameOwner" => {
                let name: String = body.deserialize().unwrap();
                server.reply(&header, &if name == "org.bluez" { BLUEZ_IS } else { LOGIN_IS }).await.unwrap();
            }
            "Get" => {
                let session = (String::from("c1"), ObjectPath::try_from("/org/freedesktop/login1/session/c1").unwrap());
                server.reply(&header, &Value::from(session)).await.unwrap();
            }
            "GetAll" => {
                let uid = if self.is_bobs { 1001u32 } else { 1000 };
                let user = (uid, ObjectPath::try_from("/org/freedesktop/login1/user/_1000").unwrap());
                let all = HashMap::from([
                    ("User", Value::from(user)),
                    ("State", Value::from("active")),
                    ("Class", Value::from("user")),
                    ("LockedHint", Value::from(self.is_locked)),
                ]);
                server.reply(&header, &all).await.unwrap();
            }
            "GetManagedObjects" => {
                self.reads += 1;
                server.reply(&header, &self.objects()).await.unwrap()
            }
            "Set" => {
                let (_, name, v): (String, String, Value) = body.deserialize().unwrap();
                let is = bool::try_from(v).unwrap();
                match name.as_str() {
                    "Powered" => {
                        self.is_powered = is;
                        if !is {
                            self.devices.values_mut().for_each(|d| d.is_connected = false);
                        }
                    }
                    "Pairable" => self.is_pairable = is,
                    "Trusted" => self.devices.get_mut(&path).unwrap().is_trusted = is,
                    other => panic!("the service sets {other}"),
                }
                server.reply(&header, &()).await.unwrap();
            }
            "StartDiscovery" | "StopDiscovery" => {
                self.is_searching = member == "StartDiscovery";
                server.reply(&header, &()).await.unwrap();
            }
            "AddMatch" | "RegisterAgent" | "RequestDefaultAgent" | "SetDiscoveryFilter" => server.reply(&header, &()).await.unwrap(),
            "Connect" | "Disconnect" => {
                self.devices.get_mut(&path).unwrap().is_connected = member == "Connect";
                server.reply(&header, &()).await.unwrap();
            }
            "RemoveDevice" => {
                let device: OwnedObjectPath = body.deserialize().unwrap();
                self.devices.remove(device.as_str()).unwrap();
                server.reply(&header, &()).await.unwrap();
            }
            "Pair" => {
                if self.is_paired_already {
                    self.devices.get_mut(&path).unwrap().is_paired = true;
                    server.reply_error(&header, "org.bluez.Error.AlreadyExists", &"").await.unwrap();
                    return;
                }
                self.old_pairing = self.pairing.take().map(|p| p.0);
                self.noted_at_pair = std::fs::read_to_string(&self.notes).ok();
                let serial = self.ask(server, "RequestConfirmation", &path, 42).await;
                self.pairing = Some((message.clone(), path, serial));
            }
            "CancelPairing" => {
                if !self.is_slow_to_cancel
                    && let Some((call, ..)) = self.pairing.take() {
                    server.reply_error(&call.header(), "org.bluez.Error.AuthenticationCanceled", &"").await.unwrap();
                }
                server.reply(&header, &()).await.unwrap();
            }
            other => panic!("the service calls {other}"),
        }
    }
}

type Task = Box<dyn FnOnce(&mut World) + Send>;

struct Bed {
    hub: Arc<Hub>,
    folder: std::path::PathBuf,
    world: UnboundedSender<Task>,
}

async fn stand_in(mut world: World, mut to_do: Tasks<Task>) -> Connection {
    let (ours, its) = tokio::net::UnixStream::pair().unwrap();
    let server = zbus::connection::Builder::unix_stream(its).server(zbus::Guid::generate()).unwrap().p2p().build();
    let client = zbus::connection::Builder::unix_stream(ours).p2p().build();
    let (server, client) = tokio::join!(server, client);
    let (server, client) = (server.unwrap(), client.unwrap());
    let mut calls = MessageStream::from(&server);
    tokio::spawn(async move {
        loop {
            tokio::select! {
                call = calls.next() => match call {
                    Some(Ok(call)) => world.hear(&server, call).await,
                    _ => return,
                },
                task = to_do.recv() => {
                    let Some(task) = task else { return };
                    task(&mut world);
                    if std::mem::take(&mut world.to_succeed) {
                        let (call, device, _) = world.pairing.take().unwrap();
                        world.devices.get_mut(&device).unwrap().is_paired = true;
                        server.reply(&call.header(), &()).await.unwrap();
                    }
                    if std::mem::take(&mut world.to_fail_old) {
                        let call = world.old_pairing.take().unwrap();
                        server.reply_error(&call.header(), "org.bluez.Error.AuthenticationFailed", &"").await.unwrap();
                    }
                    if let Some(device) = world.to_ask.take() {
                        world.stranger = Some(world.ask(&server, "RequestConfirmation", &device, 1).await);
                    }
                    if let Some(device) = world.to_authorize.take() {
                        world.stranger = Some(world.ask_to_authorize(&server, &device).await);
                    }
                    let changed = zbus::Message::signal(ADAPTER, "org.freedesktop.DBus.Properties", "PropertiesChanged").unwrap();
                    server.send(&changed.sender(BLUEZ_IS).unwrap().build(&()).unwrap()).await.unwrap();
                }
            }
        }
    });
    client
}

fn bed(name: &str, kept: Option<&str>, prepare: impl FnOnce(&mut World)) -> Bed {
    let folder = std::env::temp_dir().join(format!("rouge-bluetooth-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    for part in ["run", "state", "sys/class/bluetooth/hci0"] {
        std::fs::create_dir_all(folder.join(part)).unwrap();
    }
    if let Some(kept) = kept {
        std::fs::write(folder.join("state").join(OFF), kept).unwrap();
    }
    let notes = folder.join("state/people.json");
    let mut world = World { is_powered: true, is_pairable: true, notes, ..World::default() };
    // Ann and Bob, both signed in.
    accounts(&folder.join("accounts"), &[(1000, "ann"), (1001, "bob")]);
    sys(&folder.join("sys"), &[(ONE, ONE, "dm-1", Some("home-ann")), (TWO, TWO, "dm-2", Some("home-bob"))]);
    prepare(&mut world);
    let (orders, orders_rx) = unbounded_channel();
    let hub = Arc::new(Hub::new(orders));
    let (tasks, to_do) = unbounded_channel::<Task>();
    let (shared, place) = (hub.clone(), folder.clone());
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        tokio::task::LocalSet::new().block_on(&runtime, async move {
            let client = stand_in(world, to_do).await;
            let (tell, heard) = unbounded_channel();
            let bus = Bus::on(client, tell).await.unwrap();
            let ended = run(bus, shared, &place.join("run"), place.join("state"), Folders { accounts: place.join("accounts"), sys: place.join("sys") }, heard, orders_rx).await;
            rouge_peer::log!("the service ended: {ended:?}");
        });
    });
    let bed = Bed { hub, folder, world: tasks };
    bed.until("the list", |t| t.person.clone());
    bed
}

impl Bed {
    fn until<T>(&self, what: &str, is: impl Fn(&crate::hub::Told) -> Option<T>) -> T {
        let end = Clock::now() + Duration::from_secs(5);
        loop {
            if let Some(found) = is(&self.hub.told()) {
                return found;
            }
            assert!(Clock::now() < end, "never: {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn call(&self, call: Call) -> Result<(), Fault> {
        let (tell, told) = sync_channel(1);
        self.hub.orders.send(Order::Call { who: ANN, from: HERS, call, by_administrator: false, tell }).unwrap();
        told.recv_timeout(Duration::from_secs(5)).expect("an answer")
    }

    /// The list as it is at this moment.
    fn list(&self) -> Watched {
        self.hub.told().person.clone().unwrap()
    }

    fn add(&self) -> String {
        let (tell, told) = sync_channel(1);
        self.hub.orders.send(Order::Add { who: ANN, from: HERS, tell }).unwrap();
        told.recv_timeout(Duration::from_secs(5)).unwrap().unwrap()
    }

    fn added<T>(&self, what: &str, is: impl Fn(&Added) -> Option<T>) -> T {
        self.until(what, |t| t.add.as_ref().and_then(|(_, a)| a.as_ref().ok()).and_then(&is))
    }

    fn change(&self, task: impl FnOnce(&mut World) + Send + 'static) {
        self.world.send(Box::new(task)).unwrap();
    }

    /// What the stand-in has now.
    fn world<T: Send + 'static>(&self, ask: impl FnOnce(&mut World) -> T + Send + 'static) -> T {
        let (tell, told) = sync_channel(1);
        self.change(move |w| tell.send(ask(w)).unwrap());
        told.recv_timeout(Duration::from_secs(5)).unwrap()
    }
}

impl Drop for Bed {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn headphones(is_paired: bool) -> Thing {
    Thing { name: "Desk headphones".into(), icon: "audio-headset".into(), is_paired, ..Thing::default() }
}

#[test]
fn the_list_is_new_when_the_reply_comes() {
    let bed = bed("order", None, |w| {
        w.devices.insert(at("h"), headphones(true));
    });
    let device = bed.list().devices[0].device.clone();
    bed.call(Call::Connect { device: device.clone() }).unwrap();
    assert_eq!(bed.list().devices[0].link, Link::Connected);
    bed.call(Call::Disconnect { device: device.clone() }).unwrap();
    assert_eq!(bed.list().devices[0].link, Link::NotConnected);
    bed.call(Call::SetPower { on: false }).unwrap();
    assert_eq!(bed.list().power, Power::Off);
    bed.call(Call::SetPower { on: true }).unwrap();
    assert_eq!(bed.list().power, Power::On);
    // Paired before the service kept who did it: an administrator's to forget.
    bed.call_as_administrator(Call::Forget { device: device.clone() }).unwrap();
    assert!(bed.list().devices.is_empty());
    assert_eq!(bed.call(Call::Forget { device }), Err(Fault::Refused(Refused::Changed)));
}

#[test]
fn a_pairing_with_a_number_to_compare_yes_and_no() {
    let bed = bed("pair", None, |w| {
        w.devices.insert(at("h"), headphones(false));
    });
    let session = bed.add();
    let found = bed.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
    assert!(bed.world(|w| w.is_pairable && w.is_searching));

    let pair = Call::Pair { session: session.clone(), found: found.clone() };
    bed.call(pair.clone()).unwrap();
    let question = bed.added("a question", |a| a.pairing.as_ref()?.question.clone());
    assert_eq!((question.kind, question.number.as_deref()), (QuestionKind::Compare, Some("000042")));
    assert_eq!(bed.call(pair.clone()), Err(Fault::Unavailable(Unavailable::Busy)));
    // BlueZ has asked, and nobody has answered: no yes by itself.
    std::thread::sleep(Duration::from_millis(200));
    assert!(bed.world(|w| w.pairing.is_some() && !w.devices[&at("h")].is_paired));
    let answer = |is_yes, question| Call::Answer { session: session.clone(), question, is_yes, code: None };
    assert_eq!(bed.call(answer(true, question.question + 1)), Err(Fault::Refused(Refused::Changed)));
    bed.call(answer(false, question.question)).unwrap();
    let ended = bed.added("its end", |a| a.ended.clone());
    assert_eq!((ended.end, ended.number), (End::RefusedHere, 1));
    assert_eq!(bed.added("the row", |a| a.found.first().map(|f| f.found.clone())), found);

    bed.call(pair).unwrap();
    let question = bed.added("a new question", |a| a.pairing.as_ref()?.question.clone());
    bed.call(answer(true, question.question)).unwrap();
    let ended = bed.added("its end", |a| a.ended.clone().filter(|e| e.number == 2));
    assert_eq!(ended.end, End::Paired);
    bed.until("the device", |t| t.person.as_ref().filter(|w| w.devices.len() == 1).map(drop));
    assert!(bed.world(|w| w.devices[&at("h")].is_trusted));
    bed.added("no row left", |a| a.found.is_empty().then_some(()));
}

#[test]
fn a_question_nobody_asked_for_is_refused() {
    let bed = bed("stranger", None, |w| {
        w.devices.insert(at("h"), headphones(false));
        w.devices.insert(at("s"), Thing { name: "A stranger".into(), icon: "phone".into(), ..Thing::default() });
    });
    let refused = |count: usize| {
        bed.change(|w| w.to_ask = Some(at("s")));
        let end = Clock::now() + Duration::from_secs(5);
        while bed.world(|w| w.said_of_stranger.len()) < count {
            assert!(Clock::now() < end, "no answer");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(bed.world(|w| w.said_of_stranger.clone()), vec![ERROR_REJECTED; count]);
    };
    // With no Add.
    refused(1);
    // And during a pairing of another device, whose question stays.
    let session = bed.add();
    let found = bed.added("the headphones", |a| a.found.iter().find(|f| f.kind == Kind::Headphones).map(|f| f.found.clone()));
    bed.call(Call::Pair { session, found }).unwrap();
    let question = bed.added("a question", |a| a.pairing.as_ref()?.question.clone());
    refused(2);
    assert_eq!(bed.added("still asked", |a| a.pairing.as_ref()?.question.clone()), question);
}

#[test]
fn a_caller_that_leaves_and_a_screen_that_locks_end_everything() {
    let bed = bed("leave", None, |w| {
        w.devices.insert(at("h"), headphones(false));
    });
    for is_locked in [false, true] {
        let session = bed.add();
        let found = bed.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
        bed.call(Call::Pair { session: session.clone(), found }).unwrap();
        bed.added("a question", |a| a.pairing.as_ref()?.question.clone());
        if is_locked {
            bed.change(|w| w.is_locked = true);
            bed.until("stopped", |t| t.add.as_ref().and_then(|(_, a)| a.as_ref().err()).filter(|f| **f == Fault::Stopped(Stopped::Locked)).map(drop));
        } else {
            bed.hub.orders.send(Order::Closed { session }).unwrap();
            bed.until("gone", |t| t.add.is_none().then_some(()));
        }
        let left = bed.world(|w| (w.pairing.is_some(), w.is_pairable, w.is_searching, w.devices[&at("h")].is_paired));
        assert_eq!(left, (false, false, false, false), "locked: {is_locked}");
    }
    assert_eq!(bed.call(Call::SetPower { on: false }), Err(Fault::Refused(Refused::Locked)));
}

#[test]
fn what_was_kept_holds_over_a_start_and_a_damaged_file_leaves_it_off() {
    for (name, kept, power) in [("none", None, Power::On), ("no", Some("no"), Power::On), ("yes", Some("yes"), Power::Off), ("damaged", Some("\0\0"), Power::Off)] {
        let bed = bed(name, kept, |_| {});
        bed.until(name, |t| t.person.as_ref().filter(|w| w.power == power).map(drop));
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(bed.list().power, power, "{name}");
    }
}

#[test]
fn a_switch_that_bluez_refuses_is_not_kept() {
    let bed = bed("refused-off", None, |w| w.refuses.push("Powered"));
    assert_eq!(bed.call(Call::SetPower { on: false }), Err(Fault::Unavailable(Unavailable::Failed)));
    assert_eq!(std::fs::read(bed.folder.join("state").join(OFF)).unwrap(), b"no");
    assert_eq!(bed.list().power, Power::On);
}

#[test]
fn a_row_and_its_number_stay_when_the_device_goes_during_a_pairing() {
    let bed = bed("gone", None, |w| {
        w.devices.insert(at("h"), headphones(false));
        w.devices.insert(at("i"), headphones(false));
    });
    let session = bed.add();
    let second = bed.added("both", |a| a.found.iter().find(|f| f.number == 2).map(|f| f.found.clone()));
    bed.call(Call::Pair { session: session.clone(), found: second.clone() }).unwrap();
    bed.added("a question", |a| a.pairing.as_ref()?.question.clone());
    bed.change(|w| {
        w.devices.remove(&at("i"));
    });
    std::thread::sleep(Duration::from_millis(100));
    bed.call(Call::Cancel { session }).unwrap();
    let ended = bed.added("its end", |a| a.ended.clone());
    assert_eq!((ended.end, &ended.found, ended.name.map(|n| n.text)), (End::RefusedHere, &second, Some("Desk headphones".into())));
    let rows = bed.added("the rows", |a| Some(a.found.iter().map(|f| (f.found.clone(), f.number)).collect::<Vec<_>>()));
    assert!(rows.len() == 2 && rows.contains(&(second, 2)), "{rows:?}");
}

#[test]
fn a_device_that_cannot_be_trusted_is_not_said_to_be_paired_() {
    let bed = bed("trust", None, |w| {
        w.devices.insert(at("h"), headphones(false));
        w.refuses.push("Trusted");
    });
    let session = bed.add();
    let found = bed.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
    bed.call(Call::Pair { session: session.clone(), found }).unwrap();
    let question = bed.added("a question", |a| a.pairing.as_ref()?.question.clone());
    bed.call(Call::Answer { session, question: question.question, is_yes: true, code: None }).unwrap();
    let ended = bed.added("its end", |a| a.ended.clone());
    assert_eq!((ended.end, ended.device), (End::NotKnown, None));
}

#[test]
fn nothing_is_said_yes_to_after_a_no() {
    let bed = bed("late", None, |w| {
        w.devices.insert(at("h"), headphones(false));
        w.is_slow_to_cancel = true;
    });
    let session = bed.add();
    let found = bed.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
    bed.call(Call::Pair { session: session.clone(), found }).unwrap();
    bed.added("a question", |a| a.pairing.as_ref()?.question.clone());
    bed.call(Call::Cancel { session }).unwrap();
    bed.change(|w| w.to_authorize = Some(at("h")));
    let end = Clock::now() + Duration::from_secs(5);
    while bed.world(|w| w.said_of_stranger.is_empty()) {
        assert!(Clock::now() < end, "no answer");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(bed.world(|w| w.said_of_stranger.clone()), vec![ERROR_CANCELED]);
}

#[test]
fn outside_an_add_the_adapter_is_not_pairable() {
    let bed = bed("pairable", None, |_| {});
    let is_pairable = || bed.world(|w| w.is_pairable);
    assert!(!is_pairable());
    let session = bed.add();
    assert!(is_pairable());
    bed.hub.orders.send(Order::Closed { session }).unwrap();
    bed.until("gone", |t| t.add.is_none().then_some(()));
    assert!(!is_pairable());
    // What root sets later stays.
    bed.change(|w| w.is_pairable = true);
    std::thread::sleep(Duration::from_millis(100));
    assert!(is_pairable());
}

#[test]
fn with_nobody_watching_nothing_is_read_by_the_clock() {
    let bed = bed("quiet", None, |_| {});
    std::thread::sleep(Duration::from_millis(100));
    let before = bed.world(|w| w.reads);
    std::thread::sleep(Duration::from_millis(600));
    // `bed.world` itself says that something changed: one read for each.
    let after = bed.world(|w| w.reads);
    assert!(after - before <= 1, "{before} then {after}");

    let (tell, told) = sync_channel(1);
    bed.hub.orders.send(Order::Watching { tell }).unwrap();
    told.recv_timeout(Duration::from_secs(5)).unwrap();
    let before = bed.world(|w| w.reads);
    std::thread::sleep(Duration::from_millis(600));
    let watched = bed.world(|w| w.reads);
    assert!(watched - before >= 3, "watched: {before} then {watched}");

    bed.hub.orders.send(Order::Unwatched).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let before = bed.world(|w| w.reads);
    std::thread::sleep(Duration::from_millis(600));
    let after = bed.world(|w| w.reads);
    assert!(after - before <= 1, "after: {before} then {after}");
}

#[test]
fn a_keyboard_that_is_listed_late_keeps_bluetooth_off() {
    let bed = bed("late-keyboard", Some("yes"), |w| {
        w.devices.insert(at("k"), Thing { name: "Desk keyboard".into(), icon: "input-keyboard".into(), is_paired: true, ..Thing::default() });
    });
    let input = bed.folder.join("sys/class/input/input0");
    for part in ["id", "capabilities"] {
        std::fs::create_dir_all(input.join(part)).unwrap();
    }
    std::fs::write(input.join("id/bustype"), "0003").unwrap();
    std::fs::write(input.join("capabilities/key"), "fffffffffffffffe").unwrap();
    bed.until("off", |t| t.person.as_ref().filter(|w| w.power == Power::Off).map(drop));
    assert!(!bed.world(|w| w.is_powered));
}

#[test]
fn switched_off_stays_off_when_the_adapter_is_switched_on_by_another_once_each_time() {
    let bed = bed("came-on", Some("yes"), |_| {});
    bed.until("off", |t| t.person.as_ref().filter(|w| w.power == Power::Off).map(drop));
    // As after an aeroplane key pressed twice.
    bed.change(|w| w.is_powered = true);
    std::thread::sleep(Duration::from_millis(200));
    assert!(!bed.world(|w| w.is_powered));
    // At once again: it is left on.
    bed.change(|w| w.is_powered = true);
    std::thread::sleep(Duration::from_millis(200));
    assert!(bed.world(|w| w.is_powered));
}

impl Bed {
    fn call_as_administrator(&self, call: Call) -> Result<(), Fault> {
        let (tell, told) = sync_channel(1);
        self.hub.orders.send(Order::Call { who: ANN, from: HERS, call, by_administrator: true, tell }).unwrap();
        told.recv_timeout(Duration::from_secs(5)).expect("an answer")
    }

    /// The one device of the list, once it says who paired it so.
    fn device(&self, paired_by: PairedBy) -> crate::messages::Device {
        self.until("the device and who paired it", |t| t.person.as_ref()?.devices.first().filter(|d| d.paired_by == paired_by).cloned())
    }

    /// Pairs the headphones, the person saying yes.
    fn pair_headphones(&self) {
        let session = self.add();
        let found = self.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
        self.call(Call::Pair { session: session.clone(), found }).unwrap();
        let question = self.added("a question", |a| a.pairing.as_ref()?.question.clone());
        self.call(Call::Answer { session: session.clone(), question: question.question, is_yes: true, code: None }).unwrap();
        self.added("its end", |a| a.ended.clone());
        self.hub.orders.send(Order::Closed { session }).unwrap();
        self.until("gone", |t| t.add.is_none().then_some(()));
    }

    /// Paired by root's own tool: past the service.
    fn pair_as_root_does(&self) {
        self.change(|w| {
            w.devices.insert(at("h"), headphones(true));
        });
        self.hub.orders.send(Order::Watching { tell: sync_channel(1).0 }).unwrap();
    }

    fn notes(&self) -> String {
        std::fs::read_to_string(self.folder.join("state/people.json")).unwrap_or_default()
    }

    /// Somebody else comes to the screen.
    fn comes(&self, is_bob: bool) {
        self.change(move |w| w.is_bobs = is_bob);
        self.hub.orders.send(Order::Watching { tell: sync_channel(1).0 }).unwrap();
    }
}

const ANNS_NOTE: &str = r#"{"00:11:22:33:44:55/h":{"number":1000,"folder":"11111111-2222-3333-4444-555555555555"}}"#;

fn may(device: &crate::messages::Device) -> Vec<&str> {
    device.may.iter().map(String::as_str).collect()
}

#[test]
fn a_device_is_of_who_paired_it_and_others_need_an_administrator() {
    let bed = bed("own", None, |w| {
        w.devices.insert(at("h"), headphones(false));
    });
    bed.pair_headphones();
    // Written before BlueZ was asked: there is no moment without the note.
    assert_eq!(bed.world(|w| w.noted_at_pair.clone()).as_deref(), Some(ANNS_NOTE));
    let hers = bed.device(PairedBy::Me);
    assert_eq!(may(&hers), ["connect", "disconnect", "forget"]);
    bed.comes(true);
    let another = bed.device(PairedBy::Another);
    assert_eq!(may(&another), ["connect", "disconnect"]);
    // Bob may not; an administrator may.
    let (tell, told) = sync_channel(1);
    let call = Call::Forget { device: another.device.clone() };
    bed.hub.orders.send(Order::Call { who: Who::Program(1001), from: HERS, call: call.clone(), by_administrator: false, tell }).unwrap();
    assert_eq!(told.recv_timeout(Duration::from_secs(5)).unwrap(), Err(Fault::Refused(Refused::NotAdministrator)));
    assert!(bed.world(|w| w.devices.contains_key(&at("h"))));
    let (tell, told) = sync_channel(1);
    bed.hub.orders.send(Order::Call { who: Who::Program(1001), from: HERS, call, by_administrator: true, tell }).unwrap();
    assert_eq!(told.recv_timeout(Duration::from_secs(5)).unwrap(), Ok(()));
    assert!(bed.world(|w| w.devices.is_empty()));
    assert_eq!(bed.notes(), "{}");
}

#[test]
fn whoever_paired_it_forgets_it_and_a_pairing_from_before_is_nobodys() {
    let bed = bed("theirs", None, |w| {
        w.devices.insert(at("h"), headphones(true));
    });
    let device = bed.device(PairedBy::Unknown);
    assert_eq!(may(&device), ["connect", "disconnect"]);
    let forget = Call::Forget { device: device.device.clone() };
    assert_eq!(bed.call(forget.clone()), Err(Fault::Refused(Refused::NotAdministrator)));
    assert_eq!(bed.call_as_administrator(forget), Ok(()));
    bed.change(|w| {
        w.devices.insert(at("h"), headphones(false));
    });
    bed.pair_headphones();
    let hers = bed.device(PairedBy::Me);
    assert_ne!(hers.device, device.device);
    assert_eq!(bed.call(Call::Forget { device: hers.device }), Ok(()));
    assert_eq!(bed.notes(), "{}");
}

#[test]
fn a_device_forgotten_and_paired_again_has_another_name() {
    let bed = bed("again", None, |w| {
        w.devices.insert(at("h"), headphones(false));
    });
    bed.pair_headphones();
    let first = bed.device(PairedBy::Me);
    // Somebody else forgets it and pairs it, between the page and the call.
    bed.change(|w| {
        w.devices.remove(&at("h"));
    });
    bed.until("gone", |t| t.person.as_ref().filter(|w| w.devices.is_empty()).map(drop));
    bed.comes(true);
    bed.pair_as_root_does();
    bed.comes(false);
    let second = bed.device(PairedBy::Unknown);
    assert_ne!(second.device, first.device);
    assert_eq!(bed.call(Call::Forget { device: first.device }), Err(Fault::Refused(Refused::Changed)));
    assert!(bed.world(|w| w.devices[&at("h")].is_paired));
}

#[test]
fn a_note_with_no_pairing_behind_it_goes() {
    // The service was stopped between the note and the pairing.
    let bed = bed("cut", None, |w| {
        std::fs::write(&w.notes, ANNS_NOTE).unwrap();
    });
    bed.until("the note is gone", |_| (bed.notes() == "{}").then_some(()));
    bed.pair_as_root_does();
    bed.device(PairedBy::Unknown);
}

#[test]
fn a_pairing_that_fails_leaves_no_note() {
    let bed = bed("failed", None, |w| {
        w.devices.insert(at("h"), headphones(false));
    });
    let session = bed.add();
    let found = bed.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
    bed.call(Call::Pair { session: session.clone(), found }).unwrap();
    bed.added("a question", |a| a.pairing.as_ref()?.question.clone());
    assert_eq!(bed.notes(), ANNS_NOTE);
    bed.call(Call::Cancel { session }).unwrap();
    bed.added("its end", |a| a.ended.clone());
    assert_eq!(bed.notes(), "{}");
}

/// An Add, and the headphones' pairing up to its question.
fn to_question(bed: &Bed) -> String {
    let session = bed.add();
    let found = bed.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
    bed.call(Call::Pair { session: session.clone(), found }).unwrap();
    bed.added("a question", |a| a.pairing.as_ref()?.question.clone());
    session
}

/// Closes the Add while BlueZ's Pair goes on.
fn leaves_with_the_pairing_under_way(bed: &Bed, session: String) {
    bed.change(|w| w.is_slow_to_cancel = true);
    bed.hub.orders.send(Order::Closed { session }).unwrap();
    bed.until("gone", |t| t.add.is_none().then_some(()));
}

#[test]
fn a_pairing_that_ends_late_is_still_of_who_began_it() {
    let bed = bed("late", None, |w| {
        w.devices.insert(at("h"), headphones(false));
    });
    let session = to_question(&bed);
    leaves_with_the_pairing_under_way(&bed, session);
    assert_eq!(bed.notes(), ANNS_NOTE);
    bed.change(|w| w.to_succeed = true);
    bed.device(PairedBy::Me);
    assert_eq!(bed.notes(), ANNS_NOTE);
}

#[test]
fn an_old_failure_leaves_a_newer_note() {
    let bed = bed("old", None, |w| {
        w.devices.insert(at("h"), headphones(false));
    });
    let session = to_question(&bed);
    leaves_with_the_pairing_under_way(&bed, session);
    to_question(&bed);
    bed.change(|w| w.to_succeed = true);
    bed.device(PairedBy::Me);
    bed.change(|w| w.to_fail_old = true);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(bed.notes(), ANNS_NOTE);
}

#[test]
fn paired_already_keeps_the_note() {
    let bed = bed("already", None, |w| {
        w.devices.insert(at("h"), headphones(false));
        w.is_paired_already = true;
    });
    let session = bed.add();
    let found = bed.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
    bed.call(Call::Pair { session, found }).unwrap();
    assert_eq!(bed.added("its end", |a| a.ended.clone()).end, End::Paired);
    bed.device(PairedBy::Me);
}

#[test]
fn without_the_account_nothing_is_paired_until_it_is_told() {
    let bed = bed("untold", None, |w| {
        w.devices.insert(at("h"), headphones(false));
    });
    // The account service does not answer for Bob.
    std::fs::rename(bed.folder.join("accounts"), bed.folder.join("away")).unwrap();
    bed.comes(true);
    bed.until("Bob", |t| t.screen.as_ref().filter(|s| s.uid == 1001).map(drop));
    let bob = Who::Program(1001);
    let (tell, told) = sync_channel(1);
    bed.hub.orders.send(Order::Add { who: bob, from: HERS, tell }).unwrap();
    let session = told.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
    let found = bed.added("the headphones", |a| a.found.first().map(|f| f.found.clone()));
    let pair = |bed: &Bed| {
        let (tell, told) = sync_channel(1);
        let call = Call::Pair { session: session.clone(), found: found.clone() };
        bed.hub.orders.send(Order::Call { who: bob, from: HERS, call, by_administrator: false, tell }).unwrap();
        told.recv_timeout(Duration::from_secs(5)).unwrap()
    };
    assert_eq!(pair(&bed), Err(Fault::Unavailable(Unavailable::Failed)));
    assert!(bed.world(|w| w.pairing.is_none()) && bed.notes().is_empty());
    std::fs::rename(bed.folder.join("away"), bed.folder.join("accounts")).unwrap();
    std::thread::sleep(ACCOUNT_RETRY);
    assert_eq!(pair(&bed), Ok(()));
}
