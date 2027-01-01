//! The power family: the source `power.battery`, read from the power service (UPower) on the
//! system bus.
//!
//! What the app is told, one line each time it changes:
//! - `unknown`: the helper could not read the service for another reason (said on stderr), or the
//!   service did not say whether there is a battery;
//! - `noService`: no power service is running, or none can be started, or there is no system bus
//!   that answers;
//! - a value: `isPresent` (false on a machine with no battery), then the level, the state, the
//!   two times, the health and the charge cycles, each `null` where the service does not know it.
//!
//! Nothing is polled. The helper subscribes to every signal the service sends (a device's
//! properties changed, a device added or removed) and to the service's name coming or going, and
//! reads the whole state again after that; but not after a change of properties that the source
//! does not tell (the service says a battery's voltage and rate at every reading, T3046). What is said while it reads is taken as it comes, and
//! means one more read, however much it was. The service is followed by its connection. So one that
//! restarts is read again when its name comes back, and a change made while it was away is not
//! missed.
//!
//! The one wait on a clock is after a failure: a connection, a subscription or a read that gets no
//! answer is tried again after a pause, 1 second doubled at each failure to 60, as the sound
//! family does. So an app started before the system bus, or while it is restarted, finds the
//! battery by itself; once it is read there is no clock any more.
use std::collections::HashMap;
use std::pin::pin;

use futures_lite::{StreamExt, future};
use serde_json::{Value as Json, json};
use zbus::message::Type as MessageType;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, Message, MessageStream};

use crate::bus::{self, Failure, Tries};
use crate::lines;

const BUS: &str = "org.freedesktop.DBus";
const SERVICE: &str = "org.freedesktop.UPower";
const ROOT: &str = "/org/freedesktop/UPower";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE: &str = "org.freedesktop.UPower.Device";
const SOURCE: &str = "power.battery";

/// UPower's device type for a battery (its documentation, `Device.Type`).
const TYPE_BATTERY: u32 = 2;

/// Why the state is read again; the last of these counts before the others.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Next {
    /// The service said something, or the pause after a failure is over.
    Read,
    /// Another connection has the service's name, or none.
    Owner,
    BusEnded,
}

/// Writes the source's state, and again at each change, for as long as the bus is there.
pub async fn run() {
    let mut last = String::new();
    let mut tries = Tries::new("power");
    let (conn, owners) = loop {
        match connect().await {
            Ok(connected) => break connected,
            Err(failure) => {
                send(&mut last, &json!({ "source": SOURCE, "state": failure.state }));
                tokio::time::sleep(tries.failed(failure)).await;
            }
        }
    };
    let mut heard = Heard { owners, signals: None, battery: Battery::NotRead };
    let mut is_followed = false;
    loop {
        let (got, came) = now(&conn, &mut heard, &mut is_followed).await;
        let next = match got {
            Ok(line) => {
                send(&mut last, &line);
                tries.worked();
                match came {
                    Some(next) => next,
                    None => heard.next().await,
                }
            }
            Err(failure) => {
                send(&mut last, &json!({ "source": SOURCE, "state": failure.state }));
                let pause = tokio::time::sleep(tries.failed(failure));
                match came {
                    Some(next) => next,
                    None => future::or(heard.next(), async { pause.await; Next::Read }).await,
                }
            }
        };
        match next {
            Next::Read => {}
            Next::Owner => is_followed = false,
            // The helper ends, and the package starts it again.
            Next::BusEnded => return,
        }
    }
}

/// The source's line now, and why it is to be read again already.
async fn now(conn: &Connection, heard: &mut Heard, is_followed: &mut bool) -> (Result<Json, Failure>, Option<Next>) {
    let mut before = None;
    // (Before the read, so that a change between the two is not lost.)
    if !*is_followed {
        heard.signals = None;
        let (signals, came) = heard.during(bus::step("follow the service", signals_now(conn))).await;
        match signals {
            Ok(signals) => heard.signals = signals,
            Err(failure) => return (Err(failure), came),
        }
        (*is_followed, before) = (true, came);
    }
    // (Of another battery, or none, while this one is read: every device's change counts.)
    heard.battery = Battery::NotRead;
    let (read, came) = heard.during(read(conn)).await;
    let line = read.map(|(line, battery)| {
        heard.battery = battery;
        line
    });
    (line, before.max(came))
}

struct Heard {
    /// The changes of who has the service's name.
    owners: MessageStream,
    /// What the connection that has it says; none without one.
    signals: Option<MessageStream>,
    /// The device whose health and cycles are told.
    battery: Battery,
}

enum Battery {
    /// Not known: never read, or being read.
    NotRead,
    None,
    At(String),
}

/// Whether the signal may change what is told. Anything but a change of properties may (a device
/// that comes or goes); of a change of properties, only one of a property that is read.
fn tells(message: &Message, battery: &Battery) -> bool {
    let header = message.header();
    if header.member().is_none_or(|member| member.as_str() != "PropertiesChanged") {
        return true;
    }
    let body = message.body();
    let Ok((interface, changed, invalidated)) = body.deserialize::<(&str, HashMap<&str, Value<'_>>, Vec<&str>)>() else {
        return true;
    };
    let path = header.path().map_or("", |path| path.as_str());
    interface == DEVICE
        && changed.keys().copied().chain(invalidated).any(|name| match name {
            "IsPresent" | "Percentage" | "State" | "TimeToEmpty" | "TimeToFull" | "WarningLevel" if path == DISPLAY => true,
            // Which device is the battery that is read.
            "Type" | "PowerSupply" => path != DISPLAY,
            "Capacity" | "ChargeCycles" => match battery {
                Battery::NotRead => path != DISPLAY,
                Battery::None => false,
                Battery::At(at) => at == path,
            },
            _ => false,
        })
}

impl Heard {
    async fn next(&mut self) -> Next {
        let owner = async { self.owners.next().await.map_or(Next::BusEnded, |_| Next::Owner) };
        let said = async {
            let Some(signals) = &mut self.signals else { return future::pending().await };
            loop {
                match signals.next().await {
                    None => return Next::BusEnded,
                    Some(Ok(message)) if !tells(&message, &self.battery) => {}
                    Some(_) => return Next::Read,
                }
            }
        };
        future::or(owner, said).await
    }

    /// What `work` gives, and what came meanwhile. That is taken as it comes: the connection reads
    /// an answer only once it has room for what was said before it.
    async fn during<T>(&mut self, work: impl Future<Output = T>) -> (T, Option<Next>) {
        let mut work = pin!(work);
        let mut came = None;
        loop {
            match future::or(async { Ok(work.as_mut().await) }, async { Err(self.next().await) }).await {
                Ok(got) => return (got, came),
                Err(Next::BusEnded) => return (work.await, Some(Next::BusEnded)),
                Err(next) => came = came.max(Some(next)),
            }
        }
    }
}

/// Writes the line, unless it says what the last one said.
fn send(last: &mut String, line: &Json) {
    let text = line.to_string();
    if text != *last {
        lines::send(line);
        *last = text;
    }
}

/// One try: the system bus (where DBUS_SYSTEM_BUS_ADDRESS says, a private bus in the checks, else
/// the system's), then the subscription on it.
async fn connect() -> Result<(Connection, MessageStream), Failure> {
    let conn = bus::connection("system bus", Connection::system()).await?;
    let owners = async {
        let rule = MatchRule::builder().msg_type(MessageType::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        MessageStream::for_match_rule(rule.arg(0, SERVICE)?.build(), &conn, Some(8)).await
    };
    let owners = bus::step("subscribe", owners).await?;
    Ok((conn, owners))
}

/// Every signal under the service's objects, of the connection that has its name now.
async fn signals_now(conn: &Connection) -> zbus::Result<Option<MessageStream>> {
    let owner: String = match conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &(SERVICE,)).await {
        Ok(reply) => reply.body().deserialize()?,
        Err(e) if is_no_service(&e) => return Ok(None),
        Err(e) => return Err(e),
    };
    let rule = MatchRule::builder().msg_type(MessageType::Signal).sender(owner)?.path_namespace(ROOT)?.build();
    MessageStream::for_match_rule(rule, conn, Some(64)).await.map(Some)
}

/// The source's line now. An error: there was no answer. (With nobody at the name the bus may start
/// the service for it, which is a change of owner then.)
async fn read(conn: &Connection) -> Result<(Json, Battery), Failure> {
    let got = bus::step("read the battery", async { Ok(reading(conn).await) }).await?;
    let mut read = Battery::NotRead;
    let line = match got {
        Ok((r, battery)) => {
            read = battery;
            match battery_value(&r) {
                Some(value) => json!({ "source": SOURCE, "state": "value", "value": value }),
                None => {
                    eprintln!("kit-system: power: the service does not say whether there is a battery");
                    json!({ "source": SOURCE, "state": "unknown" })
                }
            }
        }
        Err(e) if is_no_service(&e) => json!({ "source": SOURCE, "state": "noService" }),
        Err(e) => {
            eprintln!("kit-system: power: {e}");
            json!({ "source": SOURCE, "state": "unknown" })
        }
    };
    Ok((line, read))
}

fn is_no_service(e: &zbus::Error) -> bool {
    match e {
        zbus::Error::MethodError(name, _, _) => matches!(
            name.as_str(),
            "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner"
        ),
        _ => false,
    }
}

async fn properties(conn: &Connection, path: &str) -> zbus::Result<HashMap<String, OwnedValue>> {
    let reply = conn
        .call_method(Some(SERVICE), path, Some("org.freedesktop.DBus.Properties"), "GetAll", &(DEVICE,))
        .await?;
    reply.body().deserialize()
}

/// The display device (what the service sums up for the whole machine), and the first battery
/// that powers the machine, for what only a battery says (its health, its cycles).
async fn reading(conn: &Connection) -> zbus::Result<(Reading, Battery)> {
    let display = properties(conn, DISPLAY).await?;
    let devices: Vec<OwnedObjectPath> = conn
        .call_method(Some(SERVICE), ROOT, Some(SERVICE), "EnumerateDevices", &())
        .await?
        .body()
        .deserialize()?;
    let mut battery = None;
    let mut at = Battery::None;
    for path in devices {
        if let Ok(p) = properties(conn, path.as_str()).await
            && number(&p, "Type") == Some(TYPE_BATTERY as f64)
            && boolean(&p, "PowerSupply") == Some(true)
        {
            battery = Some(p);
            at = Battery::At(path.as_str().to_string());
            break;
        }
    }
    let reading = Reading {
        is_present: boolean(&display, "IsPresent"),
        percentage: number(&display, "Percentage"),
        state: number(&display, "State"),
        time_to_empty: number(&display, "TimeToEmpty"),
        time_to_full: number(&display, "TimeToFull"),
        capacity: battery.as_ref().and_then(|b| number(b, "Capacity")),
        charge_cycles: battery.as_ref().and_then(|b| number(b, "ChargeCycles")),
        warning: number(&display, "WarningLevel"),
    };
    Ok((reading, at))
}

fn boolean(p: &HashMap<String, OwnedValue>, key: &str) -> Option<bool> {
    match p.get(key).map(|v| &**v) {
        Some(Value::Bool(b)) => Some(*b),
        _ => None,
    }
}

/// A number of any of D-Bus's numeric types, as UPower's properties use several.
fn number(p: &HashMap<String, OwnedValue>, key: &str) -> Option<f64> {
    match p.get(key).map(|v| &**v) {
        Some(Value::F64(x)) => Some(*x),
        Some(Value::U32(x)) => Some(*x as f64),
        Some(Value::I32(x)) => Some(*x as f64),
        Some(Value::I64(x)) => Some(*x as f64),
        Some(Value::U64(x)) => Some(*x as f64),
        Some(Value::U8(x)) => Some(*x as f64),
        Some(Value::U16(x)) => Some(*x as f64),
        Some(Value::I16(x)) => Some(*x as f64),
        _ => None,
    }
}

/// What was read, each `None` where the service gave nothing.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Reading {
    pub is_present: Option<bool>,
    pub percentage: Option<f64>,
    pub state: Option<f64>,
    pub time_to_empty: Option<f64>,
    pub time_to_full: Option<f64>,
    pub capacity: Option<f64>,
    pub charge_cycles: Option<f64>,
    pub warning: Option<f64>,
}

/// The value the app is given; none where the service did not say whether there is a battery, which
/// is not the same as saying that there is none. A thing the service does not know is `null`, never
/// 0: UPower says "not known" with 0 for a time, with -1 (and some machines with 0) for the cycles,
/// and with 0 for the health.
pub fn battery_value(r: &Reading) -> Option<Json> {
    if !r.is_present? {
        return Some(json!({
            "isPresent": false, "percentage": null, "state": null, "timeToEmpty": null,
            "timeToFull": null, "health": null, "chargeCycles": null, "warning": null,
        }));
    }
    let positive = |v: Option<f64>| v.filter(|x| *x > 0.0);
    let state = match r.state.map(|s| s as u32) {
        Some(1) => json!("charging"),
        Some(2) | Some(6) => json!("discharging"),
        Some(3) => json!("empty"),
        Some(4) => json!("full"),
        // Pending charge: on power, not charging (a charge limit, or nearly full).
        Some(5) => json!("notCharging"),
        _ => Json::Null,
    };
    // UPower's own judgement of how low it is, by its settings: 1 none, 2 discharging (of a UPS),
    // 3 low, 4 critical, 5 the action it takes. 0 is "not known".
    let warning = match r.warning.map(|w| w as u32) {
        Some(1 | 2) => json!("none"),
        Some(3) => json!("low"),
        Some(4) => json!("critical"),
        Some(5) => json!("action"),
        _ => Json::Null,
    };
    Some(json!({
        "isPresent": true,
        // Full and within a few points of it is 100: the service works the level out again from the energy
        // and gets 99.06 of a battery it calls full (T3050). One held lower on purpose keeps its number.
        "percentage": r.percentage.filter(|p| (0.0..=100.0).contains(p)).map(|p| if state == "full" && p >= 95.0 { 100.0 } else { p }),
        "state": state,
        "timeToEmpty": positive(r.time_to_empty).map(whole_minutes),
        "timeToFull": positive(r.time_to_full).map(whole_minutes),
        "health": positive(r.capacity).map(|c| (c * 10.0).round() / 10.0),
        "chargeCycles": positive(r.charge_cycles),
        "warning": warning,
    }))
}

/// The seconds to the whole minute below: a time is shown in minutes, and the service's estimate moves by seconds.
fn whole_minutes(seconds: f64) -> f64 {
    (seconds / 60.0).floor() * 60.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_battery() -> Reading {
        Reading {
            is_present: Some(true),
            percentage: Some(57.0),
            state: Some(2.0),
            time_to_empty: Some(5400.0),
            time_to_full: Some(0.0),
            capacity: Some(91.26),
            charge_cycles: Some(212.0),
            warning: Some(1.0),
        }
    }

    fn value(r: &Reading) -> Json {
        battery_value(r).expect("a value")
    }

    #[test]
    fn a_battery_on_battery_power() {
        assert_eq!(
            value(&on_battery()),
            json!({ "isPresent": true, "percentage": 57.0, "state": "discharging", "timeToEmpty": 5400.0,
                    "timeToFull": null, "health": 91.3, "chargeCycles": 212.0, "warning": "none" })
        );
    }

    #[test]
    fn what_is_not_known_is_null_never_zero() {
        let r = Reading { time_to_empty: Some(0.0), capacity: Some(0.0), charge_cycles: Some(-1.0), state: Some(0.0), ..on_battery() };
        let v = value(&r);
        for key in ["timeToEmpty", "timeToFull", "health", "chargeCycles", "state"] {
            assert_eq!(v[key], Json::Null, "{key}");
        }
        let v = value(&Reading { charge_cycles: Some(0.0), capacity: None, ..on_battery() });
        assert_eq!((v["chargeCycles"].clone(), v["health"].clone()), (Json::Null, Json::Null));
    }

    #[test]
    fn no_battery_is_a_value_not_a_missing_service() {
        let v = value(&Reading { is_present: Some(false), percentage: Some(0.0), ..Reading::default() });
        assert_eq!(v["isPresent"], json!(false));
        assert_eq!(v["percentage"], Json::Null);
    }

    #[test]
    fn a_battery_not_said_to_be_absent_is_not_known() {
        assert_eq!(battery_value(&Reading::default()), None);
        assert_eq!(battery_value(&Reading { is_present: None, ..on_battery() }), None);
    }

    #[test]
    fn the_services_warning_is_passed_on() {
        for (level, word) in [(1.0, json!("none")), (2.0, json!("none")), (3.0, json!("low")), (4.0, json!("critical")), (5.0, json!("action")), (0.0, Json::Null), (9.0, Json::Null)] {
            let v = value(&Reading { warning: Some(level), ..on_battery() });
            assert_eq!(v["warning"], word, "{level}");
        }
    }

    #[test]
    fn a_full_battery_near_the_top_is_at_100() {
        let level = |percentage: f64, state: f64| value(&Reading { percentage: Some(percentage), state: Some(state), ..on_battery() })["percentage"].clone();
        assert_eq!(level(99.06, 4.0), json!(100.0));
        assert_eq!(level(95.0, 4.0), json!(100.0));
        assert_eq!(level(80.0, 4.0), json!(80.0));
        assert_eq!(level(99.06, 2.0), json!(99.06));
    }

    #[test]
    fn the_states() {
        let state = |s: f64| value(&Reading { state: Some(s), ..on_battery() })["state"].clone();
        assert_eq!(
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0].map(state),
            [json!("charging"), json!("discharging"), json!("empty"), json!("full"), json!("notCharging"), json!("discharging"), Json::Null]
        );
    }
}
