//! `kit-system-fake-power`: a stand-in for the power service (UPower), for the checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts), it takes the service's
//! name and answers what `kit-system power` reads: `EnumerateDevices`, and the properties of the
//! display device and of one battery, with the change signal the real service sends.
//!
//! Its standard input takes one line of JSON a change, the properties by their D-Bus names:
//! `{"display":{"Percentage":58},"battery":{"ChargeCycles":-1}}`, or `{"battery":null}` to take the
//! battery away; `{"display":{"IsPresent":null}}` makes the service not say whether there is one.
//! `{"line":{"macsmc_ac":true}}`: a line power device's `Online`, added if the machine has none of
//! that name, taken away with `null`. `{"machine":"m1Laptop"}`: the line power devices of an Apple
//! M1 laptop, its own adapter and two USB-C ports, all offline.
//! `{"others":N}`: before each answer to `EnumerateDevices` another connection sends whoever asked N
//! signals of the same form; `{"unanswered":N}`: so many of its calls get their answer only after 5 s.
//! `quit`, or the end of the input, ends it: the service goes from the bus.
//! It prints `fake-power: ready` once it holds the name, and `fake-power: set` after each change.
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

use zbus::interface;
use zbus::names::BusName;
use zbus::zvariant::{OwnedObjectPath, Value};

const SERVICE: &str = "org.freedesktop.UPower";
const ROOT: &str = "/org/freedesktop/UPower";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const BATTERY: &str = "/org/freedesktop/UPower/devices/battery_BAT0";
const DEVICE: &str = "org.freedesktop.UPower.Device";

#[derive(Clone, Debug)]
struct State {
    kind: u32,
    power_supply: bool,
    /// None: the service does not say (a property it does not give).
    is_present: Option<bool>,
    percentage: f64,
    state: u32,
    time_to_empty: i64,
    time_to_full: i64,
    capacity: f64,
    charge_cycles: i32,
    warning_level: u32,
}

impl State {
    fn set(&mut self, key: &str, v: &serde_json::Value) {
        let n = v.as_f64().unwrap_or(0.0);
        match key {
            "Type" => self.kind = n as u32,
            "PowerSupply" => self.power_supply = v.as_bool().unwrap_or(false),
            "IsPresent" => self.is_present = v.as_bool(),
            "Percentage" => self.percentage = n,
            "State" => self.state = n as u32,
            "TimeToEmpty" => self.time_to_empty = n as i64,
            "TimeToFull" => self.time_to_full = n as i64,
            "Capacity" => self.capacity = n,
            "ChargeCycles" => self.charge_cycles = n as i32,
            "WarningLevel" => self.warning_level = n as u32,
            _ => eprintln!("fake-power: no property {key}"),
        }
    }

    fn changed(&self) -> HashMap<&'static str, Value<'static>> {
        let mut all = HashMap::from([
            ("Type", Value::U32(self.kind)),
            ("PowerSupply", Value::Bool(self.power_supply)),
            ("Percentage", Value::F64(self.percentage)),
            ("State", Value::U32(self.state)),
            ("TimeToEmpty", Value::I64(self.time_to_empty)),
            ("TimeToFull", Value::I64(self.time_to_full)),
            ("Capacity", Value::F64(self.capacity)),
            ("ChargeCycles", Value::I32(self.charge_cycles)),
            ("WarningLevel", Value::U32(self.warning_level)),
        ]);
        if let Some(is_present) = self.is_present {
            all.insert("IsPresent", Value::Bool(is_present));
        }
        all
    }
}

struct Device(Arc<Mutex<State>>);

#[interface(name = "org.freedesktop.UPower.Device")]
impl Device {
    #[zbus(property, name = "Type")]
    fn kind(&self) -> u32 {
        self.0.lock().unwrap().kind
    }
    #[zbus(property)]
    fn power_supply(&self) -> bool {
        self.0.lock().unwrap().power_supply
    }
    #[zbus(property)]
    fn is_present(&self) -> zbus::fdo::Result<bool> {
        let said = self.0.lock().unwrap().is_present;
        said.ok_or_else(|| zbus::fdo::Error::UnknownProperty("IsPresent".into()))
    }
    #[zbus(property)]
    fn percentage(&self) -> f64 {
        self.0.lock().unwrap().percentage
    }
    #[zbus(property)]
    fn state(&self) -> u32 {
        self.0.lock().unwrap().state
    }
    #[zbus(property)]
    fn time_to_empty(&self) -> i64 {
        self.0.lock().unwrap().time_to_empty
    }
    #[zbus(property)]
    fn time_to_full(&self) -> i64 {
        self.0.lock().unwrap().time_to_full
    }
    #[zbus(property)]
    fn capacity(&self) -> f64 {
        self.0.lock().unwrap().capacity
    }
    #[zbus(property)]
    fn charge_cycles(&self) -> i32 {
        self.0.lock().unwrap().charge_cycles
    }
    #[zbus(property)]
    fn warning_level(&self) -> u32 {
        self.0.lock().unwrap().warning_level
    }
}

/// A line power device: an adapter or a port.
struct Line(Arc<Mutex<bool>>);

#[interface(name = "org.freedesktop.UPower.Device")]
impl Line {
    #[zbus(property, name = "Type")]
    fn kind(&self) -> u32 {
        1
    }
    #[zbus(property)]
    fn power_supply(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn online(&self) -> bool {
        *self.0.lock().unwrap()
    }
}

type Lines = Arc<Mutex<BTreeMap<String, Arc<Mutex<bool>>>>>;

const M1_LAPTOP: [&str; 3] = ["macsmc_ac", "tps6598x_source_psy_0", "tps6598x_source_psy_1"];

fn line_path(name: &str) -> zbus::zvariant::Result<OwnedObjectPath> {
    OwnedObjectPath::try_from(format!("{ROOT}/devices/line_power_{name}"))
}

/// `has_battery`, `others` and `unanswered`, the connection of the others, and the line power devices.
struct Root(Arc<Mutex<bool>>, Arc<Mutex<(u64, u64)>>, zbus::Connection, Lines);

#[interface(name = "org.freedesktop.UPower")]
impl Root {
    async fn enumerate_devices(&self, #[zbus(header)] header: zbus::message::Header<'_>) -> Vec<OwnedObjectPath> {
        let (others, is_unanswered) = {
            let mut its = self.1.lock().unwrap();
            let is_unanswered = its.1 > 0;
            its.1 = its.1.saturating_sub(1);
            (its.0, is_unanswered)
        };
        for _ in 0..others {
            let to = header.sender().map(|sender| BusName::from(sender.to_owned()));
            let sent = self.2.emit_signal(to, DISPLAY, "org.freedesktop.DBus.Properties", "PropertiesChanged", &(DEVICE,)).await;
            sent.expect("a signal of another's");
        }
        if is_unanswered {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
        let mut devices: Vec<OwnedObjectPath> = self.3.lock().unwrap().keys().map(|name| line_path(name).unwrap()).collect();
        if *self.0.lock().unwrap() {
            devices.push(OwnedObjectPath::try_from(BATTERY).unwrap());
        }
        devices
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let display = Arc::new(Mutex::new(State {
        kind: 2, power_supply: true, is_present: Some(true), percentage: 57.0, state: 2,
        time_to_empty: 5400, time_to_full: 0, capacity: 0.0, charge_cycles: 0, warning_level: 1,
    }));
    let battery = Arc::new(Mutex::new(State {
        kind: 2, power_supply: true, is_present: Some(true), percentage: 57.0, state: 2,
        time_to_empty: 5400, time_to_full: 0, capacity: 91.0, charge_cycles: 212, warning_level: 1,
    }));
    let has_battery = Arc::new(Mutex::new(true));
    let how = Arc::new(Mutex::new((0, 0)));
    let lines = Lines::default();

    // Lines from the input, on a thread that sleeps in its read.
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if tx.send(line).is_err() {
                break;
            }
        }
        std::process::exit(0);
    });

    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async move {
        let other = zbus::Connection::session().await?;
        let conn = zbus::connection::Builder::session()?
            .name(SERVICE)?
            .serve_at(ROOT, Root(has_battery.clone(), how.clone(), other, lines.clone()))?
            .serve_at(DISPLAY, Device(display.clone()))?
            .serve_at(BATTERY, Device(battery.clone()))?
            .build()
            .await?;
        say("fake-power: ready");
        while let Some(line) = rx.recv().await {
            if line.trim() == "quit" {
                std::process::exit(0);
            }
            let Ok(change) = serde_json::from_str::<serde_json::Value>(&line) else {
                eprintln!("fake-power: not JSON: {line}");
                continue;
            };
            for (key, is_first) in [("others", true), ("unanswered", false)] {
                if let Some(n) = change.get(key).and_then(serde_json::Value::as_u64) {
                    let mut how = how.lock().unwrap();
                    *(if is_first { &mut how.0 } else { &mut how.1 }) = n;
                }
            }
            let mut told: Vec<(String, Option<bool>)> = Vec::new();
            if change.get("machine").and_then(serde_json::Value::as_str) == Some("m1Laptop") {
                told.extend(M1_LAPTOP.map(|name| (name.to_owned(), Some(false))));
            }
            if let Some(line) = change.get("line").and_then(serde_json::Value::as_object) {
                told.extend(line.iter().map(|(name, online)| (name.clone(), online.as_bool())));
            }
            for (name, online) in told {
                let path = line_path(&name)?;
                let known = lines.lock().unwrap().get(&name).cloned();
                match (known, online) {
                    (Some(its), Some(online)) => {
                        *its.lock().unwrap() = online;
                        let changed = HashMap::from([("Online", Value::Bool(online))]);
                        conn.emit_signal(
                            None::<BusName>,
                            &path,
                            "org.freedesktop.DBus.Properties",
                            "PropertiesChanged",
                            &(DEVICE, changed, Vec::<&str>::new()),
                        )
                        .await?;
                    }
                    (None, Some(online)) => {
                        let its = Arc::new(Mutex::new(online));
                        conn.object_server().at(&path, Line(its.clone())).await?;
                        lines.lock().unwrap().insert(name, its);
                        conn.emit_signal(None::<BusName>, ROOT, SERVICE, "DeviceAdded", &(path,)).await?;
                    }
                    (Some(_), None) => {
                        lines.lock().unwrap().remove(&name);
                        conn.object_server().remove::<Line, _>(&path).await?;
                        conn.emit_signal(None::<BusName>, ROOT, SERVICE, "DeviceRemoved", &(path,)).await?;
                    }
                    (None, None) => {}
                }
            }
            for (key, path, state) in [("display", DISPLAY, &display), ("battery", BATTERY, &battery)] {
                match change.get(key) {
                    Some(serde_json::Value::Null) if key == "battery" => {
                        *has_battery.lock().unwrap() = false;
                        let gone = OwnedObjectPath::try_from(BATTERY)?;
                        conn.emit_signal(None::<BusName>, ROOT, SERVICE, "DeviceRemoved", &(gone,)).await?;
                    }
                    Some(serde_json::Value::Object(props)) => {
                        if key == "battery" {
                            *has_battery.lock().unwrap() = true;
                        }
                        let changed = {
                            let mut s = state.lock().unwrap();
                            for (k, v) in props {
                                s.set(k, v);
                            }
                            s.changed()
                        };
                        conn.emit_signal(
                            None::<BusName>,
                            path,
                            "org.freedesktop.DBus.Properties",
                            "PropertiesChanged",
                            &(DEVICE, changed, Vec::<&str>::new()),
                        )
                        .await?;
                    }
                    _ => {}
                }
            }
            say("fake-power: set");
        }
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}

fn say(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{text}");
    let _ = out.flush();
}
