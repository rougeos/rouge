// SPDX-License-Identifier: MIT
//! udisks and the login service on the system bus: how things are, read whole,
//! and the few calls that change something. Their words end in this file.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use futures_lite::StreamExt;
use rouge_peer::log;
use tokio::sync::Notify;
use tokio::time::Instant;
use zbus::message::{Message, Type};
use zbus::zvariant::{Array, DynamicType, ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MessageStream};

use crate::base::{Content, Disk, Fault, Mount, People, Person, Volume};
use crate::device::{Device, Mounted, unescaped};
use crate::messages::{Kind, Name};

const SOCKET: &str = "/run/dbus/system_bus_socket";
const BUS: &str = "org.freedesktop.DBus";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const UDISKS: &str = "org.freedesktop.UDisks2";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const DRIVE: &str = "org.freedesktop.UDisks2.Drive";
const FILES: &str = "org.freedesktop.UDisks2.Filesystem";
const PARTITION: &str = "org.freedesktop.UDisks2.Partition";
const LOGIN: &str = "org.freedesktop.login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SEAT: &str = "/org/freedesktop/login1/seat/seat0";

/// People's accounts (os/files/services/users).
pub const PEOPLE: std::ops::RangeInclusive<u32> = 1000..=60000;
/// Where udisks opens volumes, in a folder for each person.
const MEDIA: &str = "/run/media/";
/// For an answer that has nothing to wait for. What writes to a disk or reads
/// from it has no limit.
const TIME: Duration = Duration::from_secs(10);

type Properties = HashMap<String, OwnedValue>;
pub type Objects = HashMap<OwnedObjectPath, HashMap<String, Properties>>;

fn text<'a>(all: &'a Properties, name: &str) -> &'a str {
    all.get(name).and_then(|v| v.downcast_ref::<&str>().ok()).unwrap_or_default()
}

fn path(all: &Properties, name: &str) -> Option<String> {
    let path = all.get(name)?.downcast_ref::<&ObjectPath>().ok()?.to_string();
    (path != "/").then_some(path)
}

fn is(all: &Properties, name: &str) -> bool {
    all.get(name).and_then(|v| v.downcast_ref::<bool>().ok()).unwrap_or(false)
}

fn number(all: &Properties, name: &str) -> u64 {
    all.get(name).and_then(|v| v.downcast_ref::<u64>().ok().or_else(|| v.downcast_ref::<u32>().ok().map(u64::from))).unwrap_or(0)
}

fn device_file(value: &Value) -> Option<String> {
    let bytes = value.downcast_ref::<&Array>().ok()?;
    let bytes: Vec<u8> = bytes.iter().filter_map(|b| b.downcast_ref::<u8>().ok()).take_while(|b| *b != 0).collect();
    Some(String::from_utf8(bytes).ok()?.strip_prefix("/dev/")?.to_owned())
}

/// The kernel's name of a device, such as sdb1.
fn device(block: &Properties) -> Option<String> {
    device_file(block.get("Device")?)
}

/// The number that the disk had at the last event of this device that udisks has
/// read. A drive or a reader stays when what is in it is changed, and the kernel
/// has a new number at once. systemd's rules make a link of the event's number, for
/// partitions too (60-persistent-storage.rules), and udisks hands on the links.
fn seq_told(block: &Properties) -> Option<u64> {
    let links = block.get("Symlinks")?.downcast_ref::<&Array>().ok()?;
    links.iter().find_map(|link| device_file(link)?.strip_prefix("disk/by-diskseq/")?.split('-').next()?.parse().ok())
}

fn numbers(block: &Properties) -> String {
    let device = number(block, "DeviceNumber") as libc::dev_t;
    format!("{}:{}", libc::major(device), libc::minor(device))
}

/// Of a folder in which udisks opened something for a person.
fn person(folder: &str) -> Option<&str> {
    let (person, volume) = folder.strip_prefix(MEDIA)?.split_once('/')?;
    (!person.is_empty() && person != "root" && !volume.is_empty() && !volume.contains('/')).then_some(person)
}

/// By its name: see `disks::folder_of_view`. udisks' own end with a number alone.
fn is_view(folder: &str) -> bool {
    folder.rsplit_once("-v").is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn kind(device: &str, drive: Option<&Properties>, is_removable: bool) -> Kind {
    let media = drive.and_then(|d| d.get("MediaCompatibility")?.downcast_ref::<&Array>().ok());
    let has = |start: &str| media.is_some_and(|m| m.iter().any(|m| m.downcast_ref::<&str>().is_ok_and(|m| m.starts_with(start))));
    if device.starts_with("sr") {
        Kind::Optical
    } else if device.starts_with("mmcblk") || has("flash") {
        Kind::Card
    } else if is_removable || has("thumb") {
        Kind::Stick
    } else {
        Kind::Disk
    }
}

fn maker_and_model(drive: &Properties) -> Option<Name> {
    let (maker, model) = (text(drive, "Vendor").trim(), text(drive, "Model").trim());
    let is_said_twice = model.to_lowercase().starts_with(&maker.to_lowercase());
    Name::of(if is_said_twice { model.to_owned() } else { format!("{maker} {model}") }.as_bytes())
}

/// The external disks in udisks' list, put together with what the kernel and
/// udev say of them.
pub fn disks(objects: &Objects, of: &Device, mounts: &[Mounted]) -> Vec<Disk> {
    let all = |interface: &'static str| objects.iter().filter_map(move |(path, o)| Some((path.as_str(), o, o.get(interface)?)));
    let whole: Vec<_> = all(BLOCK).filter(|(_, o, _)| !o.contains_key(PARTITION)).collect();
    let drive = |path: &str| all(DRIVE).find(|(p, ..)| *p == path).map(|(.., d)| d);
    // One file system on several disks is written to on all of them, and an eject is of
    // one. So it is not offered, on none of them.
    let part_of = |block: &Properties, name: &str| of.property(&numbers(block), name);
    let members: Vec<_> = all(BLOCK).filter(|(.., b)| text(b, "IdType") == "btrfs").map(|(path, o, b)| {
        (o.get(PARTITION).and_then(|p| self::path(p, "Table")).unwrap_or(path.to_owned()), part_of(b, "ID_FS_UUID"), part_of(b, "ID_FS_UUID_SUB"))
    }).collect();
    let is_spread = |disk: &str, block: &Properties| {
        let (whole, part) = (part_of(block, "ID_FS_UUID"), part_of(block, "ID_FS_UUID_SUB"));
        text(block, "IdType") == "btrfs" && members.iter().any(|(d, w, p)| d != disk && *w == whole && *p != part)
    };
    let sibling = |path: &str| drive(path).map(|d| text(d, "SiblingId")).filter(|s| !s.is_empty());

    let mut disks = Vec::new();
    for (path, object, block) in &whole {
        let (Some(name), numbers_of_disk) = (device(block), numbers(block)) else { continue };
        if of.property(&numbers_of_disk, "ROUGE_EXTERNAL").as_deref() != Some("1") {
            continue;
        }
        let size = number(block, "Size");
        // A reader without a card has a size of none.
        let Some(seq) = of.seq(&name).filter(|_| size > 0) else { continue };
        let drive_path = self::path(block, "Drive");
        let drive_of = drive_path.as_deref().and_then(drive);
        // udisks opens nothing on a disk that it takes for one inside.
        let is_openable = drive_of.is_some_and(|d| is(d, "Removable"));

        let (disk, mut is_machines) = (*path, of.is_held(&name));
        let mut volume = |path: &str, object: &HashMap<String, Properties>, block: &Properties, place: u32| -> Option<Volume> {
            let (name, numbers) = (device(block)?, numbers(block));
            let here = mounts.iter().filter(|m| m.numbers == numbers || m.source.strip_prefix("/dev/") == Some(&name));
            let mut mounts: Vec<Mount> = Vec::new();
            for (person, m) in here.clone().filter_map(|m| Some((person(&m.folder)?, m))) {
                if mounts.iter().all(|m| m.person != person) {
                    mounts.push(Mount { person: person.to_owned(), folder: m.folder.clone(), is_read_only: m.is_read_only, is_view: is_view(&m.folder) });
                }
            }
            // Also by a part that is not shown.
            is_machines |= of.is_held(&name) || (mounts.is_empty() && here.count() > 0);
            let content = match text(block, "IdUsage") {
                _ if is_spread(disk, block) => Content::Unreadable,
                _ if object.contains_key(FILES) && is_openable => Content::Files,
                "crypto" => Content::Encrypted,
                _ => Content::Unreadable,
            };
            // Of a file system, udisks has our name for the folder in its place.
            let label = of.property(&numbers, "ROUGE_LABEL").map(|l| unescaped(&l));
            let label = label.or_else(|| (!object.contains_key(FILES)).then(|| text(block, "IdLabel").as_bytes().to_vec()));
            Some(Volume {
                place,
                path: path.to_owned(),
                name: label.and_then(|l| Name::of(&l)),
                file_system: Some(text(block, "IdType").to_owned()).filter(|t| !t.is_empty()),
                size: number(block, "Size"),
                content,
                is_locked: is(block, "ReadOnly"),
                mounts,
            })
        };
        let parts = all(PARTITION).filter(|(_, _, p)| self::path(p, "Table").as_deref() == Some(*path));
        let parts = parts.filter_map(|(path, object, p)| Some((path, object, object.get(BLOCK)?, p)));
        let parts = parts.filter_map(|(path, object, block, p)| Some((volume(path, object, block, number(p, "Number") as u32)?, block, p)));
        // Not the parts that hold others, nor those that are only there to start a
        // computer from the disk: udisks knows them.
        let mut volumes: Vec<Volume> = parts.filter(|(_, block, p)| !is(p, "IsContainer") && !is(block, "HintIgnore")).map(|(v, ..)| v).collect();
        volumes.sort_by_key(|v| v.place);
        if volumes.is_empty() {
            volumes.extend(volume(path, object, block, 0));
        }

        let is_known = |part: &String| all(PARTITION).any(|(_, o, _)| o.get(BLOCK).and_then(device).as_ref() == Some(part));
        // Also a part that is not shown. Those of the last card are there for a while.
        let parts = all(PARTITION).filter(|(_, _, p)| self::path(p, "Table").as_deref() == Some(*path));
        let told: Vec<_> = parts.filter_map(|(_, o, _)| o.get(BLOCK)).chain([*block]).map(seq_told).collect();
        // Without udev's word for a file system its name is not known.
        let parts = all(PARTITION).filter(|(_, _, p)| self::path(p, "Table").as_deref() == Some(*path));
        let mut files = parts.filter(|(_, o, _)| o.contains_key(FILES)).filter_map(|(_, o, _)| o.get(BLOCK));
        let is_whole = told.iter().all(|s| *s == Some(seq)) && of.partitions(&name).iter().all(is_known) && files.all(|b| of.is_known(&numbers(b)));
        let is_of_last = told.iter().any(|s| s.is_some_and(|s| s != seq));
        let kind = kind(&name, drive_of, of.is_removable(&name));
        // A disk is switched off only if no other one would go with it, such as
        // another card in the same reader.
        let is_alone = |mine: &String| {
            let others = whole.iter().filter(|(p, ..)| p != path).filter_map(|(.., b)| self::path(b, "Drive"));
            others.into_iter().all(|other| other != *mine && (sibling(&other).is_none() || sibling(&other) != sibling(mine)))
        };
        let can = |what: &str| drive_of.is_some_and(|d| is(d, what));
        disks.push(Disk {
            seq,
            device: name,
            name: drive_of.and_then(maker_and_model),
            kind,
            size,
            switch: drive_path.clone().filter(|d| matches!(kind, Kind::Stick | Kind::Disk) && can("CanPowerOff") && is_alone(d)),
            tray: drive_path.filter(|_| kind == Kind::Optical && can("Ejectable")),
            is_machines,
            is_whole,
            is_of_last,
            volumes,
        });
    }
    disks
}

pub struct Bus {
    bus: Connection,
    slept: Rc<Cell<Option<Instant>>>,
}

impl Bus {
    /// Listens from here on: `changed` is told when something may be different.
    /// The service ends with the bus.
    pub async fn new(changed: Rc<Notify>) -> Result<Bus, String> {
        // Connected here: the library would start a thread for it.
        let stream = tokio::net::UnixStream::connect(SOCKET).await.map_err(|e| format!("the bus: {e}"))?;
        let bus = zbus::connection::Builder::unix_stream(stream).build().await.map_err(|_| "the bus does not take the service")?;
        let mut stream = MessageStream::from(&bus);
        let slept = Rc::new(Cell::new(None));
        let me = Bus { bus, slept: slept.clone() };
        let ask = |e: Fault| format!("the bus: {e}");
        let mut owners = HashMap::new();
        for name in [UDISKS, LOGIN] {
            me.listen(&format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{name}'")).await.map_err(ask)?;
            me.listen(&format!("type='signal',sender='{name}'")).await.map_err(ask)?;
            let owner = me.send(BUS, "/org/freedesktop/DBus", BUS, "GetNameOwner", &name, Some(TIME)).await;
            if let Some(owner) = there(owner).map_err(ask)? {
                owners.insert(name.to_owned(), owner.body().deserialize::<String>().map_err(|_| ask(unread("a name's owner")))?);
            }
        }
        // On a task of its own: the library stops reading, answers too, when a
        // stream that nobody empties is full.
        tokio::task::spawn_local(async move {
            while let Some(message) = stream.next().await {
                let Ok(message) = message else { continue };
                if message.message_type() != Type::Signal {
                    continue;
                }
                let header = message.header();
                let sender = header.sender().map(|s| s.as_str()).unwrap_or_default();
                if sender == BUS {
                    let Ok((name, _, now)) = message.body().deserialize::<(String, String, String)>() else { continue };
                    if ![UDISKS, LOGIN].contains(&name.as_str()) {
                        continue;
                    }
                    owners.insert(name, now);
                } else if !owners.values().any(|o| o == sender) {
                    continue; // any program can send one that looks the same
                } else if header.member().is_some_and(|m| m.as_str() == "PrepareForSleep") {
                    slept.set(Some(Instant::now()));
                }
                changed.notify_one();
            }
            log!("rouge-disks: the bus is gone");
            std::process::exit(1);
        });
        Ok(me)
    }

    async fn listen(&self, rule: &str) -> Result<(), Fault> {
        self.send(BUS, "/org/freedesktop/DBus", BUS, "AddMatch", &rule, Some(TIME)).await.map(drop)
    }

    async fn send<B: serde::Serialize + DynamicType>(&self, to: &str, path: &str, interface: &str, method: &str, body: &B, limit: Option<Duration>) -> Result<Message, Fault> {
        let call = self.bus.call_method(Some(to), path, Some(interface), method, body);
        let end = match limit {
            Some(limit) => tokio::time::timeout(limit, call).await.map_err(|_| Fault::Lost(format!("{method}: nothing for {} s", limit.as_secs())))?,
            None => call.await,
        };
        end.map_err(|e| match e {
            zbus::Error::MethodError(name, ..) => fault(&name),
            // Not its text: it can hold what was sent.
            _ => Fault::Lost(format!("{method}: the bus")),
        })
    }

    async fn property<T: TryFrom<OwnedValue>>(&self, path: &str, interface: &str, name: &str) -> Result<T, Fault> {
        let answer = self.send(LOGIN, path, PROPERTIES, "Get", &(interface, name), Some(TIME)).await?;
        let value: OwnedValue = answer.body().deserialize().map_err(|_| unread(name))?;
        T::try_from(value).map_err(|_| unread(name))
    }

    /// Starts udisks, if it is not there.
    pub async fn objects(&self) -> Result<Objects, Fault> {
        let answer = self.send(UDISKS, "/org/freedesktop/UDisks2", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects", &(), Some(TIME)).await?;
        answer.body().deserialize().map_err(|_| unread("the disks"))
    }

    pub async fn people(&self) -> Result<People, Fault> {
        const USER: &str = "org.freedesktop.login1.User";
        const SESSION: &str = "org.freedesktop.login1.Session";
        let answer = self.send(LOGIN, "/org/freedesktop/login1", MANAGER, "ListUsers", &(), Some(TIME)).await?;
        let users: Vec<(u32, String, OwnedObjectPath)> = answer.body().deserialize().map_err(|_| unread("who is signed in"))?;
        let is_preparing = async |what: &str| self.property("/org/freedesktop/login1", MANAGER, what).await;
        let mut people = People {
            is_shutting_down: is_preparing("PreparingForShutdown").await?,
            is_sleeping: is_preparing("PreparingForSleep").await?,
            ..People::default()
        };
        for (uid, name, path) in users.into_iter().filter(|(uid, ..)| PEOPLE.contains(uid)) {
            match self.property::<String>(&path, USER, "State").await {
                Ok(state) if matches!(state.as_str(), "opening" | "online" | "active") => people.signed_in.push(Person { uid, name }),
                // Closing, or only with programs that go on without them; or
                // gone since they were listed.
                Ok(_) | Err(Fault::Refused(_)) => {}
                Err(e) => return Err(e),
            }
        }
        // No screen, or nobody at it.
        let session: Properties = match self.property::<OwnedValue>(SEAT, "org.freedesktop.login1.Seat", "ActiveSession").await {
            Ok(active) => {
                let Ok((id, path)) = <(String, OwnedObjectPath)>::try_from(active) else { return Err(unread("the screen")) };
                if id.is_empty() {
                    return Ok(people);
                }
                match self.send(LOGIN, &path, PROPERTIES, "GetAll", &SESSION, Some(TIME)).await {
                    Ok(all) => all.body().deserialize().map_err(|_| unread("the session"))?,
                    Err(Fault::Refused(_)) => return Ok(people),
                    Err(e) => return Err(e),
                }
            }
            Err(Fault::Refused(_)) => return Ok(people),
            Err(e) => return Err(e),
        };
        let user = session.get("User").and_then(|u| u.try_clone().ok()).and_then(|u| <(u32, OwnedObjectPath)>::try_from(u).ok());
        if text(&session, "State") == "active" && text(&session, "Class").starts_with("user") {
            people.at_screen = user.map(|(uid, _)| uid).filter(|uid| PEOPLE.contains(uid));
            people.is_locked = is(&session, "LockedHint");
        }
        Ok(people)
    }

    /// When the login service said last that a sleep begins, or that it is over.
    pub fn slept(&self) -> Option<Instant> {
        self.slept.get()
    }

    /// One of the calls of udisks that change something. Nobody is asked for a
    /// password: what polkit does not allow is refused.
    async fn change(&self, path: &str, interface: &str, method: &str, mut options: HashMap<&str, Value<'_>>) -> Result<Message, Fault> {
        options.insert("auth.no_user_interaction", Value::from(true));
        self.send(UDISKS, path, interface, method, &options, None).await
    }

    pub async fn look_again(&self, volume: &str) -> Result<(), Fault> {
        self.change(volume, BLOCK, "Rescan", HashMap::new()).await.map(drop)
    }

    pub async fn open(&self, volume: &str, person: &str, is_read_only: bool) -> Result<String, Fault> {
        let mut options = HashMap::from([("as-user", Value::from(person))]);
        if is_read_only {
            options.insert("options", Value::from("ro"));
        }
        let answer = self.change(volume, FILES, "Mount", options).await?;
        answer.body().deserialize().map_err(|_| unread("the folder"))
    }

    /// Never with `force`: that takes the folder away and says that all is well
    /// while a program goes on writing.
    pub async fn close(&self, volume: &str) -> Result<(), Fault> {
        self.change(volume, FILES, "Unmount", HashMap::new()).await.map(drop)
    }

    pub async fn switch_off(&self, drive: &str) -> Result<(), Fault> {
        self.change(drive, DRIVE, "PowerOff", HashMap::new()).await.map(drop)
    }

    pub async fn open_tray(&self, drive: &str) -> Result<(), Fault> {
        self.change(drive, DRIVE, "Eject", HashMap::new()).await.map(drop)
    }
}

/// Who has a name on the bus. None: nobody yet, and who comes is heard. Not to
/// know it would mean to hear nothing of them.
fn there<T>(owner: Result<T, Fault>) -> Result<Option<T>, Fault> {
    match owner {
        Err(Fault::Lost(why)) if why == "org.freedesktop.DBus.Error.NameHasNoOwner" => Ok(None),
        owner => owner.map(Some),
    }
}

fn unread(what: &str) -> Fault {
    Fault::Lost(format!("{what} cannot be read"))
}

fn fault(name: &str) -> Fault {
    match name.rsplit_once('.') {
        Some(("org.freedesktop.UDisks2.Error", "DeviceBusy")) => Fault::Busy,
        Some(("org.freedesktop.UDisks2.Error", "NotMounted")) => Fault::NotOpen,
        // The bus's words for one that is gone, or went before it answered.
        Some(("org.freedesktop.DBus.Error", "NoReply" | "Disconnected" | "ServiceUnknown" | "NameHasNoOwner" | "TimedOut" | "Timeout")) => Fault::Lost(name.to_owned()),
        _ => Fault::Refused(name.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn value(v: impl Into<Value<'static>>) -> OwnedValue {
        v.into().try_to_owned().unwrap()
    }

    fn at(path: &str) -> OwnedValue {
        value(ObjectPath::try_from(path.to_owned()).unwrap())
    }

    /// udisks' list of these devices: name, minor number, the disk it is a part
    /// of with its place there, its drive, what is on it.
    struct List {
        objects: Objects,
        device: Device,
    }

    impl List {
        fn new(what: &str) -> List {
            let root = std::env::temp_dir().join(format!("rouge-disks-list-{}-{what}", std::process::id()));
            fs::create_dir_all(&root).unwrap();
            List { objects: Objects::new(), device: Device { sys: root.clone(), udev: root.clone(), mounts: root } }
        }

        fn object(&mut self, path: &str, interface: &str, all: Vec<(&str, OwnedValue)>) {
            let path = OwnedObjectPath::try_from(format!("{PLACE}{path}")).unwrap();
            let all = all.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
            self.objects.entry(path).or_default().insert(interface.to_owned(), all);
        }

        fn drive(&mut self, name: &str, model: &str, sibling: &str, media: &[&str]) {
            let media: Vec<String> = media.iter().map(|m| m.to_string()).collect();
            let all = vec![
                ("Vendor", value("SanDisk")), ("Model", value(model.to_owned())), ("SiblingId", value(sibling.to_owned())), ("Removable", value(true)),
                ("CanPowerOff", value(true)), ("Ejectable", value(true)), ("MediaCompatibility", value(media)),
            ];
            self.object(&format!("drives/{name}"), DRIVE, all);
        }

        fn block(&mut self, name: &str, minor: u32, drive: &str, usage: &str, kind: &str) {
            let known = self.device.udev.join(format!("b8:{minor}"));
            if !known.exists() {
                fs::write(known, "").unwrap();
            }
            let mut bytes = format!("/dev/{name}").into_bytes();
            bytes.push(0);
            let numbers = libc::makedev(8, minor);
            let all = vec![
                ("Device", value(bytes)), ("DeviceNumber", value(numbers)), ("Drive", at(&if drive.is_empty() { "/".into() } else { format!("{PLACE}drives/{drive}") })),
                ("Size", value(1000u64)), ("IdUsage", value(usage.to_owned())), ("IdType", value(kind.to_owned())), ("IdLabel", value("not to be shown")),
                ("ReadOnly", value(false)), ("HintIgnore", value(kind == "efi")),
            ];
            self.object(&format!("block_devices/{name}"), BLOCK, all);
            if usage == "filesystem" {
                self.object(&format!("block_devices/{name}"), FILES, vec![]);
            }
        }

        fn part(&mut self, name: &str, of: &str, place: u32) {
            self.object(&format!("block_devices/{name}"), PARTITION, vec![("Table", at(&format!("{PLACE}block_devices/{of}"))), ("Number", value(place))]);
            if let Ok(seq) = fs::read_to_string(self.device.sys.join("class/block").join(of).join("diskseq")) {
                self.told(name, &[&format!("/dev/disk/by-diskseq/{seq}-part{place}")]);
            }
        }

        /// The links that a device had at the last event that udisks has read.
        fn told(&mut self, name: &str, links: &[&str]) {
            let path = OwnedObjectPath::try_from(format!("{PLACE}block_devices/{name}")).unwrap();
            let links: Vec<Vec<u8>> = links.iter().map(|l| format!("{l}\0").into_bytes()).collect();
            self.objects.get_mut(&path).unwrap().get_mut(BLOCK).unwrap().insert("Symlinks".into(), value(links));
        }

        /// The kernel's number of it, and udisks has looked at it since.
        fn seq(&mut self, name: &str, minor: u32, seq: u64, is_external: bool) {
            self.told(name, &["/dev/disk/by-id/usb-SanDisk-0:0", &format!("/dev/disk/by-diskseq/{seq}")]);
            let folder = self.device.sys.join("class/block").join(name);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("diskseq"), seq.to_string()).unwrap();
            fs::write(folder.join("removable"), "1").unwrap();
            let external = if is_external { "E:ROUGE_EXTERNAL=1\n" } else { "" };
            fs::write(self.device.udev.join(format!("b8:{minor}")), external).unwrap();
        }

        fn label(&self, minor: u32, label: &str) {
            fs::write(self.device.udev.join(format!("b8:{minor}")), format!("E:ROUGE_EXTERNAL=1\nE:ROUGE_LABEL={label}\n")).unwrap();
        }

        /// A part with btrfs: the file system's ID, and its own in it.
        fn member(&self, minor: u32, whole: &str, part: &str) {
            fs::write(self.device.udev.join(format!("b8:{minor}")), format!("E:ID_FS_UUID={whole}\nE:ID_FS_UUID_SUB={part}\n")).unwrap();
        }

        fn read(&self, mounts: &[Mounted]) -> Vec<Disk> {
            let mut all = disks(&self.objects, &self.device, mounts);
            all.sort_by_key(|d| d.seq);
            all
        }
    }

    impl Drop for List {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.device.sys);
        }
    }

    const PLACE: &str = "/org/freedesktop/UDisks2/";

    fn mount(numbers: &str, source: &str, folder: &str) -> Mounted {
        Mounted { numbers: numbers.into(), source: source.into(), folder: folder.into(), is_read_only: false }
    }

    #[test]
    fn what_is_on_a_disk() {
        let mut list = List::new("what");
        list.drive("a", "Cruzer Blade", "", &[]);
        list.block("sda", 0, "a", "", "");
        list.seq("sda", 0, 41, true);
        for (i, (usage, kind)) in [("filesystem", "efi"), ("filesystem", "exfat"), ("crypto", "crypto_LUKS"), ("", "")].into_iter().enumerate() {
            let place = i as u32 + 1;
            list.block(&format!("sda{place}"), place, "a", usage, kind);
            list.part(&format!("sda{place}"), "sda", place);
        }
        // As at a pull: udev has forgotten it, and udisks not yet.
        fs::remove_file(list.device.udev.join("b8:2")).unwrap();
        assert_eq!(list.read(&[]).iter().map(|d| (d.is_whole, d.volumes[0].name.clone())).collect::<Vec<_>>(), [(false, None)]);
        list.label(2, r"MY\x20HOLIDAY");
        assert!(list.read(&[])[0].is_whole);
        // The system's own disk, on USB too: udev has said nothing of it.
        list.block("sdb", 16, "a", "filesystem", "ext4");
        list.seq("sdb", 16, 40, false);
        let all = list.read(&[mount("8:2", "x", "/run/media/ann/boot-41-p2-7")]);
        assert_eq!(all.len(), 1);
        let disk = &all[0];
        assert_eq!((disk.seq, disk.device.as_str(), disk.name.as_ref().unwrap().text(), disk.kind), (41, "sda", "SanDisk Cruzer Blade", Kind::Stick));
        let volumes: Vec<_> = disk.volumes.iter().map(|v| (v.place, v.name.as_ref().map(Name::text), v.file_system.as_deref(), v.content)).collect();
        assert_eq!(volumes, [(2, Some("MY HOLIDAY"), Some("exfat"), Content::Files), (3, Some("not to be shown"), Some("crypto_LUKS"), Content::Encrypted), (4, Some("not to be shown"), None, Content::Unreadable)]);
        assert_eq!(disk.volumes[0].mounts, [Mount { person: "ann".into(), folder: "/run/media/ann/boot-41-p2-7".into(), is_read_only: false, is_view: false }]);
        assert!(!disk.is_machines);
        // By three, one of them twice, and once more by nobody that is a person.
        let folders = ["/mnt", "/run/media/bob/boot-41-p2-7", "/run/media/ann/boot-41-p2-v9", "/run/media/bob/boot-41-p2-v10", "/run/media/eve/boot-41-p2-v"];
        let disk = list.read(&folders.map(|f| mount("8:2", "x", f))).remove(0);
        let mounts: Vec<_> = disk.volumes[0].mounts.iter().map(|m| (m.person.as_str(), m.folder.as_str(), m.is_view)).collect();
        assert_eq!((mounts, disk.is_machines), (vec![("bob", folders[1], false), ("ann", folders[2], true), ("eve", folders[4], false)], false));
        // Opened by nobody that is a person.
        for folder in ["/mnt", "/run/media/root/x", "/run/media/ann", "/run/media/ann/x/y", "/run/media//x"] {
            let disk = list.read(&[mount("0:44", "/dev/sda2", folder)]).remove(0);
            assert!(disk.is_machines && disk.volumes[0].mounts.is_empty(), "{folder}");
        }
        // Also by the first part, which is not in the list of volumes.
        assert!(list.read(&[mount("8:1", "/dev/sda1", "/boot")])[0].is_machines);
        fs::create_dir_all(list.device.sys.join("class/block/sda1/holders/md0")).unwrap();
        assert!(list.read(&[])[0].is_machines);
    }

    /// btrfs can be one file system on several disks, and is written to on all of them.
    #[test]
    fn one_file_system_on_two_disks() {
        let mut list = List::new("spread");
        list.drive("a", "Cruzer Blade", "", &[]);
        for (i, name) in ["sda", "sdb", "sdc"].into_iter().enumerate() {
            let minor = 16 * i as u32;
            list.block(name, minor, "a", "", "");
            list.seq(name, minor, 41 + i as u64, i < 2);
            list.block(&format!("{name}1"), minor + 1, "a", "filesystem", "btrfs");
            list.part(&format!("{name}1"), name, 1);
        }
        let contents = |list: &List| list.read(&[]).iter().map(|d| d.volumes[0].content).collect::<Vec<_>>();
        // Three of their own.
        for (minor, whole, part) in [(1, "x", "1"), (17, "y", "2"), (33, "z", "3")] {
            list.member(minor, whole, part);
        }
        assert_eq!(contents(&list), [Content::Files, Content::Files]);
        // The first and the second are one.
        list.member(17, "x", "2");
        assert_eq!(contents(&list), [Content::Unreadable, Content::Unreadable]);
        // The first and one of the computer's own.
        list.member(17, "y", "2");
        list.member(33, "x", "3");
        assert_eq!(contents(&list), [Content::Unreadable, Content::Files]);
        // Two parts of one disk go out together.
        list.member(33, "z", "3");
        list.block("sda2", 2, "a", "filesystem", "btrfs");
        list.part("sda2", "sda", 2);
        list.member(2, "x", "2");
        assert_eq!(contents(&list), [Content::Files, Content::Files]);
    }

    #[test]
    fn a_disk_without_parts_and_one_with_nothing() {
        let mut list = List::new("whole");
        list.drive("a", "SanDisk Ultra", "", &["thumb"]);
        list.block("sda", 0, "a", "filesystem", "exfat");
        list.seq("sda", 0, 41, true);
        list.drive("b", "Card", "", &["flash_sd"]);
        list.block("sdb", 16, "b", "", "");
        list.seq("sdb", 16, 42, true);
        // udisks knows no drive for it, and would open nothing on it.
        list.block("sdc", 32, "", "filesystem", "exfat");
        list.seq("sdc", 32, 43, true);
        let all = list.read(&[]);
        let is = |d: &Disk| (d.name.as_ref().map(|n| n.text().to_owned()), d.kind, d.volumes.iter().map(|v| (v.place, v.content)).collect::<Vec<_>>(), d.switch.is_some());
        assert_eq!(is(&all[0]), (Some("SanDisk Ultra".into()), Kind::Stick, vec![(0, Content::Files)], true));
        assert_eq!(is(&all[1]), (Some("SanDisk Card".into()), Kind::Card, vec![(0, Content::Unreadable)], false));
        assert_eq!(is(&all[2]), (None, Kind::Stick, vec![(0, Content::Unreadable)], false));
        // As at a pull: udev has forgotten it, and udisks not yet. It never stays without its
        // name.
        list.label(0, "HOLIDAY");
        assert_eq!(list.read(&[])[0].volumes[0].name, Name::of(b"HOLIDAY"));
        fs::remove_file(list.device.udev.join("b8:0")).unwrap();
        assert_eq!(list.read(&[]).iter().map(|d| d.seq).collect::<Vec<_>>(), [42, 43]);
    }

    /// The kernel has its partitions at once, and udisks one after the other.
    #[test]
    fn a_disk_whose_parts_are_still_to_come() {
        let mut list = List::new("parts");
        list.drive("a", "Cruzer Blade", "", &[]);
        list.block("sda", 0, "a", "", "");
        list.seq("sda", 0, 41, true);
        for part in ["sda1", "sda2"] {
            let folder = list.device.sys.join("class/block/sda").join(part);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("partition"), "1").unwrap();
        }
        let is = |list: &List| list.read(&[]).iter().map(|d| (d.is_whole, d.volumes.iter().map(|v| v.place).collect::<Vec<_>>())).collect::<Vec<_>>();
        assert_eq!(is(&list), [(false, vec![0])]);
        list.block("sda1", 1, "a", "filesystem", "efi");
        list.part("sda1", "sda", 1);
        assert_eq!(is(&list), [(false, vec![0])], "one that is not shown is known too");
        list.block("sda2", 2, "a", "filesystem", "exfat");
        list.part("sda2", "sda", 2);
        assert_eq!(is(&list), [(true, vec![2])]);
    }

    /// The kernel has a new number for a disc at once, and udisks still tells what
    /// was there before it.
    #[test]
    fn a_disc_that_was_not_looked_at_yet() {
        let mut list = List::new("disc");
        list.drive("a", "DVD", "", &["optical_cd"]);
        list.block("sr0", 0, "a", "", "");
        list.seq("sr0", 0, 41, true);
        let is = |list: &List| list.read(&[]).iter().map(|d| (d.seq, d.is_whole, d.is_of_last, d.volumes[0].content)).collect::<Vec<_>>();
        assert_eq!(is(&list), [(41, true, false, Content::Unreadable)]);
        fs::write(list.device.sys.join("class/block/sr0/diskseq"), "42\n").unwrap();
        assert_eq!(is(&list), [(42, false, true, Content::Unreadable)]);
        // Without a number, it is not known of which disk that is.
        list.told("sr0", &["/dev/disk/by-id/usb-SanDisk-0:0"]);
        assert_eq!(is(&list), [(42, false, false, Content::Unreadable)]);
        list.block("sr0", 0, "a", "filesystem", "iso9660");
        list.seq("sr0", 0, 42, true);
        assert_eq!(is(&list), [(42, true, false, Content::Files)]);
    }

    /// A card is changed in its reader. The disk's event is read first, and the last
    /// card's partitions are there until somebody opens the new one.
    #[test]
    fn a_card_with_the_partitions_of_the_last_one() {
        let mut list = List::new("cards");
        list.drive("a", "Card", "", &["flash_sd"]);
        list.block("sda", 0, "a", "", "");
        list.seq("sda", 0, 41, true);
        list.block("sda1", 1, "a", "filesystem", "exfat");
        list.part("sda1", "sda", 1);
        let folder = list.device.sys.join("class/block/sda/sda1");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("partition"), "1").unwrap();
        let is = |list: &List| list.read(&[]).iter().map(|d| (d.seq, d.is_whole, d.is_of_last)).collect::<Vec<_>>();
        assert_eq!(is(&list), [(41, true, false)]);
        list.seq("sda", 0, 42, true);
        assert_eq!(is(&list), [(42, false, true)]);
        // Also when the kernel has none on it any more, or has the new one.
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(is(&list), [(42, false, true)]);
        list.told("sda1", &[]);
        assert_eq!(is(&list), [(42, false, false)]);
        list.part("sda1", "sda", 1);
        assert_eq!(is(&list), [(42, true, false)]);
        // Each of them has to say it, the disk too.
        list.told("sda", &["/dev/disk/by-diskseq/41"]);
        assert_eq!(is(&list), [(42, false, true)]);
    }

    #[test]
    fn what_hangs_on_one_plug_is_not_switched_off() {
        let mut list = List::new("plug");
        for (name, minor, drive, sibling) in [("sda", 0, "a", "x"), ("sdb", 16, "b", "x"), ("sdc", 32, "c", ""), ("sdd", 48, "c", ""), ("sde", 64, "e", "")] {
            list.drive(drive, "Cruzer", sibling, &[]);
            list.block(name, minor, drive, "filesystem", "exfat");
            list.seq(name, minor, u64::from(minor) + 1, true);
        }
        assert_eq!(list.read(&[]).iter().map(|d| d.switch.is_some()).collect::<Vec<_>>(), [false, false, false, false, true]);
    }

    #[test]
    fn what_udisks_answers() {
        assert_eq!(fault("org.freedesktop.UDisks2.Error.DeviceBusy"), Fault::Busy);
        assert_eq!(fault("org.freedesktop.UDisks2.Error.NotMounted"), Fault::NotOpen);
        assert!(matches!(fault("org.freedesktop.UDisks2.Error.NotAuthorized"), Fault::Refused(_)));
        assert!(matches!(fault("org.freedesktop.DBus.Error.NoReply"), Fault::Lost(_)));
        // Who has a name: somebody, nobody yet, or it is not known.
        assert_eq!(there(Ok(":1.7")), Ok(Some(":1.7")));
        assert_eq!(there::<()>(Err(fault("org.freedesktop.DBus.Error.NameHasNoOwner"))), Ok(None));
        for name in ["org.freedesktop.DBus.Error.NoReply", "org.freedesktop.DBus.Error.AccessDenied"] {
            assert!(there::<()>(Err(fault(name))).is_err());
        }
    }
}
