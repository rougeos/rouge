// SPDX-License-Identifier: GPL-3.0-only
//! BlueZ and the login service on the system bus: how things are, read whole;
//! what is heard; BlueZ's questions; and the calls that change something.
//! Their words end in this file.

use std::collections::HashMap;
use std::time::Duration;

use futures_lite::StreamExt;
use rouge_peer::log;
use tokio::sync::mpsc::UnboundedSender;
use zbus::message::{Header, Message, Type};
use zbus::zvariant::{DynamicType, ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MessageStream};

use crate::messages::PairedBy;
use crate::model::{Adapter, Dev, Picture};

const SOCKET: &str = "/run/dbus/system_bus_socket";
const BUS: &str = "org.freedesktop.DBus";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const OBJECTS: &str = "org.freedesktop.DBus.ObjectManager";
const BLUEZ: &str = "org.bluez";
const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";
const BATTERY: &str = "org.bluez.Battery1";
const AGENTS: &str = "org.bluez.AgentManager1";
const AGENT: &str = "org.bluez.Agent1";
const LOGIN: &str = "org.freedesktop.login1";
const SEAT: &str = "/org/freedesktop/login1/seat/seat0";
const AGENT_PATH: &str = "/com/rougeos/bluetooth/agent";
/// What the service's agent can do.
const CAPABILITY: &str = "KeyboardDisplay";

/// For an answer that has nothing to wait for.
pub const TIME: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 10 });

type Properties = HashMap<String, OwnedValue>;
type Objects = HashMap<OwnedObjectPath, HashMap<String, Properties>>;

/// Why a call brought nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// It said no; the error's name, never its text, which can hold a name.
    Refused(String),
    /// No answer, or one that cannot be read.
    Lost,
}

impl Fault {
    pub fn name(&self) -> &str {
        match self {
            Fault::Refused(name) => name.strip_prefix("org.bluez.Error.").unwrap_or(name),
            Fault::Lost => "no answer",
        }
    }
}

/// What BlueZ asks of the person who pairs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    PinCode,
    ShowPinCode(String),
    Passkey,
    ShowPasskey(u32, u16),
    Confirm(u32),
    Authorize,
    Service,
}

/// What is heard, as the core is told it.
pub enum Heard {
    /// Something of BlueZ's may be different.
    Bluez,
    /// BlueZ went, or came.
    BluezOwner,
    /// A question of BlueZ's, with the device it is about; the message is
    /// answered with `answer` or `refuse`.
    Asked(Message, String, Ask),
    /// BlueZ takes back the question it asked.
    AskGone,
    /// Who is at the screen, or whether it is locked, may be different.
    Login,
    /// The computer is about to sleep (true), or has woken.
    Sleep(bool),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    pub uid: u32,
    pub class: String,
    pub is_locked: bool,
}

#[derive(Clone)]
pub struct Bus {
    bus: Connection,
}

impl Bus {
    /// Listens from here on. The service ends with the bus.
    pub async fn new(tell: UnboundedSender<Heard>) -> Result<Bus, String> {
        // Connected here: the library would start a thread for it.
        let stream = tokio::net::UnixStream::connect(SOCKET).await.map_err(|e| format!("the bus: {e}"))?;
        let bus = zbus::connection::Builder::unix_stream(stream).build().await.map_err(|_| "the bus does not take the service")?;
        Bus::on(bus, tell).await
    }

    /// The same on a connection that is there: the tests' own.
    pub async fn on(bus: Connection, tell: UnboundedSender<Heard>) -> Result<Bus, String> {
        let mut stream = MessageStream::from(&bus);
        let me = Bus { bus };
        let ask = |e: Fault| format!("the bus: {}", e.name());
        let mut owners = HashMap::new();
        for name in [BLUEZ, LOGIN] {
            me.listen(&format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{name}'")).await.map_err(ask)?;
            me.listen(&format!("type='signal',sender='{name}'")).await.map_err(ask)?;
            match me.send(BUS, "/org/freedesktop/DBus", BUS, "GetNameOwner", &name, TIME).await {
                Ok(owner) => {
                    let owner = owner.body().deserialize::<String>().map_err(|_| "a name's owner cannot be read")?;
                    owners.insert(name.to_owned(), owner);
                }
                Err(Fault::Refused(why)) if why == "org.freedesktop.DBus.Error.NameHasNoOwner" => {}
                Err(e) => return Err(ask(e)),
            }
        }
        // On a task of its own: the library stops reading, answers too, when a
        // stream that nobody empties is full.
        let replies = me.bus.clone();
        tokio::task::spawn_local(async move {
            while let Some(message) = stream.next().await {
                let Ok(message) = message else { continue };
                let header = message.header();
                let sender = header.sender().map(|s| s.as_str()).unwrap_or_default().to_owned();
                let is_from = |name: &str| owners.get(name).is_some_and(|o| *o == sender);
                let member = header.member().map(|m| m.as_str().to_owned()).unwrap_or_default();
                let heard = match message.message_type() {
                    Type::Signal if sender == BUS => {
                        let Ok((name, _, now)) = message.body().deserialize::<(String, String, String)>() else { continue };
                        if name != BLUEZ && name != LOGIN {
                            continue;
                        }
                        let is_bluez = name == BLUEZ;
                        match now.is_empty() {
                            true => owners.remove(&name),
                            false => owners.insert(name, now),
                        };
                        if is_bluez { Heard::BluezOwner } else { Heard::Login }
                    }
                    // Any program can send a signal that looks the same.
                    Type::Signal if is_from(BLUEZ) => Heard::Bluez,
                    Type::Signal if is_from(LOGIN) => match (member.as_str(), message.body().deserialize::<bool>()) {
                        ("PrepareForSleep", Ok(is_going)) => Heard::Sleep(is_going),
                        _ => Heard::Login,
                    },
                    // And any program can call: BlueZ alone is answered.
                    Type::MethodCall if header.path().is_some_and(|p| p.as_str() == AGENT_PATH) && header.interface().is_some_and(|i| i.as_str() == AGENT) && is_from(BLUEZ) => {
                        // These two ask nothing, and are still calls.
                        if matches!(member.as_str(), "Cancel" | "Release") {
                            let _ = replies.reply(&header, &()).await;
                        }
                        match question(&member, &message) {
                            Some(Heard::Asked(_, device, ask)) => Heard::Asked(message.clone(), device, ask),
                            Some(other) => other,
                            None => continue,
                        }
                    }
                    _ => continue,
                };
                if tell.send(heard).is_err() {
                    break;
                }
            }
            log!("rouge-bluetooth: the bus is gone");
            // A test's own bus ends with its test, and the process goes on.
            if !cfg!(test) {
                std::process::exit(1);
            }
        });
        Ok(me)
    }

    async fn listen(&self, rule: &str) -> Result<(), Fault> {
        self.send(BUS, "/org/freedesktop/DBus", BUS, "AddMatch", &rule, TIME).await.map(drop)
    }

    async fn send<B: serde::Serialize + DynamicType>(&self, to: &str, path: &str, interface: &str, method: &str, body: &B, limit: Duration) -> Result<Message, Fault> {
        let call = self.bus.call_method(Some(to), path, Some(interface), method, body);
        let end = tokio::time::timeout(limit, call).await.map_err(|_| Fault::Lost)?;
        end.map_err(|e| match e {
            zbus::Error::MethodError(name, ..) => match name.as_str() {
                // The bus's words for one that is gone, or went before it
                // answered.
                "org.freedesktop.DBus.Error.NoReply" | "org.freedesktop.DBus.Error.Disconnected" | "org.freedesktop.DBus.Error.ServiceUnknown" => Fault::Lost,
                name => Fault::Refused(name.to_owned()),
            },
            _ => Fault::Lost,
        })
    }

    /// BlueZ's list. None: BlueZ is not there.
    pub async fn read(&self) -> Result<Picture, Fault> {
        let answer = self.send(BLUEZ, "/", OBJECTS, "GetManagedObjects", &(), TIME).await?;
        let objects: Objects = answer.body().deserialize().map_err(|_| Fault::Lost)?;
        Ok(picture(&objects))
    }

    pub async fn register_agent(&self) -> Result<(), Fault> {
        let path = ObjectPath::from_static_str_unchecked(AGENT_PATH);
        let manager = "/org/bluez";
        match self.send(BLUEZ, manager, AGENTS, "RegisterAgent", &(&path, CAPABILITY), TIME).await {
            Ok(_) => {}
            Err(Fault::Refused(why)) if why == "org.bluez.Error.AlreadyExists" => {}
            Err(e) => return Err(e),
        }
        self.send(BLUEZ, manager, AGENTS, "RequestDefaultAgent", &(&path,), TIME).await.map(drop)
    }

    pub async fn answer<B: serde::Serialize + DynamicType>(&self, to: &Message, body: &B) {
        let header: Header = to.header();
        if self.bus.reply(&header, body).await.is_err() {
            log!("rouge-bluetooth: a question of BlueZ's was not answered");
        }
    }

    /// Says no to a question: `Rejected`, or `Canceled` for one taken back.
    pub async fn refuse(&self, to: &Message, error: &str) {
        let header: Header = to.header();
        if self.bus.reply_error(&header, error, &"").await.is_err() {
            log!("rouge-bluetooth: a question of BlueZ's was not refused");
        }
    }

    async fn set(&self, path: &str, interface: &str, name: &str, value: Value<'_>) -> Result<(), Fault> {
        self.send(BLUEZ, path, PROPERTIES, "Set", &(interface, name, value), TIME).await.map(drop)
    }

    pub async fn set_powered(&self, adapter: &str, on: bool) -> Result<(), Fault> {
        self.set(adapter, ADAPTER, "Powered", Value::from(on)).await
    }

    pub async fn set_pairable(&self, adapter: &str, on: bool) -> Result<(), Fault> {
        self.set(adapter, ADAPTER, "Pairable", Value::from(on)).await
    }

    pub async fn set_trusted(&self, device: &str) -> Result<(), Fault> {
        self.set(device, DEVICE, "Trusted", Value::from(true)).await
    }

    pub async fn search(&self, adapter: &str) -> Result<(), Fault> {
        let filter = HashMap::from([("Transport", Value::from("auto")), ("DuplicateData", Value::from(false))]);
        self.send(BLUEZ, adapter, ADAPTER, "SetDiscoveryFilter", &(filter,), TIME).await?;
        match self.send(BLUEZ, adapter, ADAPTER, "StartDiscovery", &(), TIME).await {
            Err(Fault::Refused(why)) if why == "org.bluez.Error.InProgress" => Ok(()),
            other => other.map(drop),
        }
    }

    pub async fn stop_search(&self, adapter: &str) -> Result<(), Fault> {
        self.send(BLUEZ, adapter, ADAPTER, "StopDiscovery", &(), TIME).await.map(drop)
    }

    pub async fn pair(&self, device: &str) -> Result<(), Fault> {
        // BlueZ ends it itself; this is for one that says nothing.
        self.send(BLUEZ, device, DEVICE, "Pair", &(), Duration::from_secs(180)).await.map(drop)
    }

    pub async fn cancel_pairing(&self, device: &str) -> Result<(), Fault> {
        self.send(BLUEZ, device, DEVICE, "CancelPairing", &(), TIME).await.map(drop)
    }

    pub async fn connect(&self, device: &str, limit: Duration) -> Result<(), Fault> {
        self.send(BLUEZ, device, DEVICE, "Connect", &(), limit).await.map(drop)
    }

    pub async fn disconnect(&self, device: &str) -> Result<(), Fault> {
        self.send(BLUEZ, device, DEVICE, "Disconnect", &(), TIME).await.map(drop)
    }

    pub async fn remove(&self, adapter: &str, device: &str) -> Result<(), Fault> {
        let path = ObjectPath::try_from(device).map_err(|_| Fault::Lost)?;
        self.send(BLUEZ, adapter, ADAPTER, "RemoveDevice", &(path,), TIME).await.map(drop)
    }

    async fn property(&self, path: &str, interface: &str, name: &str) -> Result<OwnedValue, Fault> {
        let answer = self.send(LOGIN, path, PROPERTIES, "Get", &(interface, name), TIME).await?;
        answer.body().deserialize().map_err(|_| Fault::Lost)
    }

    /// Who is at the screen. None: nobody, or there is no screen.
    pub async fn screen(&self) -> Result<Option<Screen>, Fault> {
        let active = match self.property(SEAT, "org.freedesktop.login1.Seat", "ActiveSession").await {
            Ok(active) => active,
            Err(Fault::Refused(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let Ok((id, path)) = <(String, OwnedObjectPath)>::try_from(active) else { return Err(Fault::Lost) };
        if id.is_empty() {
            return Ok(None);
        }
        let all = match self.send(LOGIN, &path, PROPERTIES, "GetAll", &"org.freedesktop.login1.Session", TIME).await {
            Ok(all) => all,
            Err(Fault::Refused(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let session: Properties = all.body().deserialize().map_err(|_| Fault::Lost)?;
        let user = session.get("User").and_then(|u| u.try_clone().ok()).and_then(|u| <(u32, OwnedObjectPath)>::try_from(u).ok());
        let Some((uid, _)) = user else { return Err(Fault::Lost) };
        let is_locked = session.get("LockedHint").and_then(|v| v.downcast_ref::<bool>().ok()).ok_or(Fault::Lost)?;
        Ok((text(&session, "State") == "active").then(|| Screen { uid, class: text(&session, "Class").to_owned(), is_locked }))
    }
}

fn text<'a>(all: &'a Properties, name: &str) -> &'a str {
    all.get(name).and_then(|v| v.downcast_ref::<&str>().ok()).unwrap_or_default()
}

fn is(all: &Properties, name: &str) -> bool {
    all.get(name).and_then(|v| v.downcast_ref::<bool>().ok()).unwrap_or(false)
}

/// The first adapter and its devices.
fn picture(objects: &Objects) -> Picture {
    let adapter = objects
        .iter()
        .filter_map(|(path, o)| Some((path.as_str(), o.get(ADAPTER)?)))
        .min_by_key(|(path, _)| (path.len(), *path))
        .map(|(path, all)| (Adapter { path: path.to_owned(), address: text(all, "Address").to_owned(), is_powered: is(all, "Powered"), is_pairable: is(all, "Pairable") }, is(all, "Discovering")));
    let Some((adapter, is_searching)) = adapter else { return Picture::default() };
    let mut devices: Vec<Dev> = objects
        .iter()
        .filter_map(|(path, o)| {
            let all = o.get(DEVICE)?;
            path.as_str().strip_prefix(&adapter.path)?.strip_prefix('/')?;
            let battery = o.get(BATTERY).and_then(|b| b.get("Percentage")?.downcast_ref::<u8>().ok()).filter(|b| *b <= 100);
            Some(Dev {
                path: path.as_str().to_owned(),
                name: Some(text(all, "Name")).filter(|n| !n.is_empty()).map(str::to_owned),
                icon: text(all, "Icon").to_owned(),
                is_paired: is(all, "Paired"),
                is_trusted: is(all, "Trusted"),
                paired_by: PairedBy::Unknown,
                is_connected: is(all, "Connected"),
                is_heard: is_searching && all.contains_key("RSSI"),
                battery,
            })
        })
        .collect();
    devices.sort_by(|a, b| a.path.cmp(&b.path));
    Picture { adapter: Some(adapter), devices }
}

fn question(member: &str, message: &Message) -> Option<Heard> {
    let body = message.body();
    let device = |path: OwnedObjectPath| path.as_str().to_owned();
    let (path, ask) = match member {
        "RequestPinCode" => (body.deserialize::<OwnedObjectPath>().ok()?, Ask::PinCode),
        "DisplayPinCode" => {
            let (p, code): (OwnedObjectPath, String) = body.deserialize().ok()?;
            (p, Ask::ShowPinCode(code))
        }
        "RequestPasskey" => (body.deserialize::<OwnedObjectPath>().ok()?, Ask::Passkey),
        "DisplayPasskey" => {
            let (p, key, entered): (OwnedObjectPath, u32, u16) = body.deserialize().ok()?;
            (p, Ask::ShowPasskey(key, entered))
        }
        "RequestConfirmation" => {
            let (p, key): (OwnedObjectPath, u32) = body.deserialize().ok()?;
            (p, Ask::Confirm(key))
        }
        "RequestAuthorization" => (body.deserialize::<OwnedObjectPath>().ok()?, Ask::Authorize),
        "AuthorizeService" => {
            let (p, _uuid): (OwnedObjectPath, String) = body.deserialize().ok()?;
            (p, Ask::Service)
        }
        "Cancel" => return Some(Heard::AskGone),
        // Release: BlueZ takes the agent back as it stops.
        _ => return None,
    };
    Some(Heard::Asked(message.clone(), device(path), ask))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(list: &[(&str, Value<'static>)]) -> Properties {
        list.iter().map(|(k, v)| (k.to_string(), v.try_to_owned().unwrap())).collect()
    }

    #[test]
    fn the_first_adapter_and_its_devices_alone() {
        let mut objects = Objects::new();
        let at = |p: &str| OwnedObjectPath::try_from(p.to_owned()).unwrap();
        let add = |objects: &mut Objects, path: &str, interface: &str, list: &[(&str, Value<'static>)]| {
            objects.entry(at(path)).or_default().insert(interface.into(), all(list));
        };
        add(&mut objects, "/org/bluez/hci1", ADAPTER, &[("Powered", false.into())]);
        add(&mut objects, "/org/bluez/hci0", ADAPTER, &[("Powered", true.into()), ("Discovering", true.into())]);
        add(&mut objects, "/org/bluez/hci0/dev_A", DEVICE, &[("Paired", true.into()), ("RSSI", (-40i16).into()), ("Name", "Mouse".into())]);
        add(&mut objects, "/org/bluez/hci0/dev_A", BATTERY, &[("Percentage", 70u8.into())]);
        add(&mut objects, "/org/bluez/hci1/dev_B", DEVICE, &[("Paired", true.into())]);
        let p = picture(&objects);
        assert_eq!(p.adapter.as_ref().unwrap().path, "/org/bluez/hci0");
        assert_eq!(p.devices.len(), 1);
        let d = &p.devices[0];
        assert!(d.is_paired && d.is_heard && d.battery == Some(70) && d.name.as_deref() == Some("Mouse"));
    }
}
