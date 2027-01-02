//! `kit-system-fake-power`: a stand-in for the power service (UPower), for the checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts), it takes the service's
//! name and answers what `kit-system power` reads: `EnumerateDevices`, and the properties of the
//! display device and of one battery, with the change signal the real service sends.
//!
//! Its standard input takes one line of JSON a change, the properties by their D-Bus names:
//! `{"display":{"Percentage":58},"battery":{"ChargeCycles":-1}}`, or `{"battery":null}` to take the
//! battery away; `{"display":{"IsPresent":null}}` makes the service not say whether there is one.
//! A change says only the properties that differ, as the real service does. `{"voltage":12.1}` changes
//! the battery's voltage alone, which is not read. `{"reads":true}` is answered `fake-power: reads N`, how
//! often `EnumerateDevices` was called.
//! `{"others":N}`: before each answer to `EnumerateDevices` another connection sends whoever asked N
//! signals of the same form; `{"unanswered":N}`: so many of its calls get their answer only after 5 s.
//! `quit`, or the end of the input, ends it: the service goes from the bus.
//! It prints `fake-power: ready` once it holds the name, and `fake-power: set` after each change.
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicU64, Ordering};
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

/// `has_battery`, `others` and `unanswered`, and the connection of the others.
struct Root(Arc<Mutex<bool>>, Arc<Mutex<(u64, u64)>>, zbus::Connection, Arc<AtomicU64>);

#[interface(name = "org.freedesktop.UPower")]
impl Root {
    async fn enumerate_devices(&self, #[zbus(header)] header: zbus::message::Header<'_>) -> Vec<OwnedObjectPath> {
        self.3.fetch_add(1, Ordering::SeqCst);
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
        if *self.0.lock().unwrap() {
            vec![OwnedObjectPath::try_from(BATTERY).unwrap()]
        } else {
            vec![]
        }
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
    let reads = Arc::new(AtomicU64::new(0));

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
            .serve_at(ROOT, Root(has_battery.clone(), how.clone(), other, reads.clone()))?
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
            if change.get("reads").is_some() {
                say(&format!("fake-power: reads {}", reads.load(Ordering::SeqCst)));
                continue;
            }
            if let Some(voltage) = change.get("voltage").and_then(serde_json::Value::as_f64) {
                let changed = HashMap::from([("Voltage", Value::F64(voltage)), ("EnergyRate", Value::F64(voltage / 2.0))]);
                for path in [DISPLAY, BATTERY] {
                    conn.emit_signal(None::<BusName>, path, "org.freedesktop.DBus.Properties", "PropertiesChanged", &(DEVICE, &changed, Vec::<&str>::new())).await?;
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
                        if key == "battery" && !std::mem::replace(&mut *has_battery.lock().unwrap(), true) {
                            let came = OwnedObjectPath::try_from(BATTERY)?;
                            conn.emit_signal(None::<BusName>, ROOT, SERVICE, "DeviceAdded", &(came,)).await?;
                        }
                        let (changed, invalidated) = {
                            let mut s = state.lock().unwrap();
                            let mut before = s.changed();
                            for (k, v) in props {
                                s.set(k, v);
                            }
                            let mut changed = s.changed();
                            changed.retain(|key, value| before.remove(key).as_ref() != Some(value));
                            let after = s.changed();
                            let invalidated: Vec<&str> = before.keys().copied().filter(|key| !after.contains_key(key)).collect();
                            (changed, invalidated)
                        };
                        conn.emit_signal(
                            None::<BusName>,
                            path,
                            "org.freedesktop.DBus.Properties",
                            "PropertiesChanged",
                            &(DEVICE, changed, invalidated),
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
