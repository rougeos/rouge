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
//! reads the whole state again after each. So a service that restarts is read again when its name
//! comes back, and a change made while it was away is not missed.
//!
//! The one wait on a clock is at the start: a connection or a subscription that fails, or gets no
//! answer, is tried again after a pause, 1 second doubled at each failure to 60, as the sound
//! family does. So an app started before the system bus, or while it is restarted, finds the
//! battery by itself; once subscribed there is no clock any more.
use std::collections::HashMap;
use std::time::Duration;

use futures_lite::StreamExt;
use futures_lite::stream::Or;
use serde_json::{Value as Json, json};
use zbus::message::Type as MessageType;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream};

use crate::lines;

const SERVICE: &str = "org.freedesktop.UPower";
const ROOT: &str = "/org/freedesktop/UPower";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE: &str = "org.freedesktop.UPower.Device";
const SOURCE: &str = "power.battery";

/// UPower's device type for a battery (its documentation, `Device.Type`).
const TYPE_BATTERY: u32 = 2;

/// How long the bus has to answer the connection, and then the subscription.
const START_LIMIT: Duration = Duration::from_secs(3);
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LAST_PAUSE: Duration = Duration::from_secs(60);

type Events = Or<MessageStream, MessageStream>;

/// Writes the source's state, and again at each change, for as long as the bus is there.
pub async fn run() {
    let mut last = String::new();
    let mut last_reason = String::new();
    let mut pause = FIRST_PAUSE;
    let (conn, mut events) = loop {
        match connect().await {
            Ok(connected) => break connected,
            Err(Failure { state, reason }) => {
                // Said once, however many tries it lasts.
                if reason != last_reason {
                    eprintln!("kit-system: power: {reason}; tried again until it is there");
                    last_reason = reason;
                }
                send(&mut last, &json!({ "source": SOURCE, "state": state }));
            }
        }
        tokio::time::sleep(pause).await;
        pause = (pause * 2).min(LAST_PAUSE);
    };
    loop {
        send(&mut last, &read(&conn).await);
        // The next signal from the service, or of its name. The bus going ends the stream: the
        // helper ends, and the package starts it again.
        match events.next().await {
            Some(_) => {}
            None => return,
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

/// Why a try at the start failed, and what the source says meanwhile.
struct Failure {
    state: &'static str,
    reason: String,
}

/// One try: the system bus (where DBUS_SYSTEM_BUS_ADDRESS says, a private bus in the checks, else
/// the system's), then the subscription on it. A bus that takes the connection and never answers
/// is no bus.
async fn connect() -> Result<(Connection, Events), Failure> {
    let failure = |state, reason| Failure { state, reason };
    let conn = match tokio::time::timeout(START_LIMIT, Connection::system()).await {
        Ok(Ok(conn)) => conn,
        Ok(Err(e)) => return Err(failure("noService", format!("no system bus: {e}"))),
        Err(_) => return Err(failure("noService", "no system bus: it does not answer".into())),
    };
    match tokio::time::timeout(START_LIMIT, subscribe(&conn)).await {
        Ok(Ok(events)) => Ok((conn, events)),
        Ok(Err(e)) => Err(failure("unknown", format!("cannot subscribe: {e}"))),
        Err(_) => Err(failure("unknown", "cannot subscribe: no answer".into())),
    }
}

/// Every signal under the service's objects, and its name's changes of owner, in one stream.
/// Subscribed before the first read, so that a change between the two is not lost. (By the
/// objects' path, not the sender's name: a well-known name is not the sender of a message, and
/// the connection could not match it by itself.)
async fn subscribe(conn: &Connection) -> zbus::Result<Events> {
    let from_service = MatchRule::builder().msg_type(MessageType::Signal).path_namespace(ROOT)?.build();
    let owner = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .sender("org.freedesktop.DBus")?
        .interface("org.freedesktop.DBus")?
        .member("NameOwnerChanged")?
        .arg(0, SERVICE)?
        .build();
    let a = MessageStream::for_match_rule(from_service, conn, Some(64)).await?;
    let b = MessageStream::for_match_rule(owner, conn, Some(8)).await?;
    Ok(a.or(b))
}

/// The source's line now.
async fn read(conn: &Connection) -> Json {
    match reading(conn).await {
        Ok(r) => match battery_value(&r) {
            Some(value) => json!({ "source": SOURCE, "state": "value", "value": value }),
            None => {
                eprintln!("kit-system: power: the service does not say whether there is a battery");
                json!({ "source": SOURCE, "state": "unknown" })
            }
        },
        Err(e) if is_no_service(&e) => json!({ "source": SOURCE, "state": "noService" }),
        Err(e) => {
            eprintln!("kit-system: power: {e}");
            json!({ "source": SOURCE, "state": "unknown" })
        }
    }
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
async fn reading(conn: &Connection) -> zbus::Result<Reading> {
    let display = properties(conn, DISPLAY).await?;
    let devices: Vec<OwnedObjectPath> = conn
        .call_method(Some(SERVICE), ROOT, Some(SERVICE), "EnumerateDevices", &())
        .await?
        .body()
        .deserialize()?;
    let mut battery = None;
    for path in devices {
        if let Ok(p) = properties(conn, path.as_str()).await {
            if number(&p, "Type") == Some(TYPE_BATTERY as f64) && boolean(&p, "PowerSupply") == Some(true) {
                battery = Some(p);
                break;
            }
        }
    }
    Ok(Reading {
        is_present: boolean(&display, "IsPresent"),
        percentage: number(&display, "Percentage"),
        state: number(&display, "State"),
        time_to_empty: number(&display, "TimeToEmpty"),
        time_to_full: number(&display, "TimeToFull"),
        capacity: battery.as_ref().and_then(|b| number(b, "Capacity")),
        charge_cycles: battery.as_ref().and_then(|b| number(b, "ChargeCycles")),
    })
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
}

/// The value the app is given; none where the service did not say whether there is a battery, which
/// is not the same as saying that there is none. A thing the service does not know is `null`, never
/// 0: UPower says "not known" with 0 for a time, with -1 (and some machines with 0) for the cycles,
/// and with 0 for the health.
pub fn battery_value(r: &Reading) -> Option<Json> {
    if !r.is_present? {
        return Some(json!({
            "isPresent": false, "percentage": null, "state": null, "timeToEmpty": null,
            "timeToFull": null, "health": null, "chargeCycles": null,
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
    Some(json!({
        "isPresent": true,
        "percentage": r.percentage.filter(|p| (0.0..=100.0).contains(p)),
        "state": state,
        "timeToEmpty": positive(r.time_to_empty),
        "timeToFull": positive(r.time_to_full),
        "health": positive(r.capacity).map(|c| (c * 10.0).round() / 10.0),
        "chargeCycles": positive(r.charge_cycles),
    }))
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
                    "timeToFull": null, "health": 91.3, "chargeCycles": 212.0 })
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
    fn the_states() {
        let state = |s: f64| value(&Reading { state: Some(s), ..on_battery() })["state"].clone();
        assert_eq!(
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0].map(state),
            [json!("charging"), json!("discharging"), json!("empty"), json!("full"), json!("notCharging"), json!("discharging"), Json::Null]
        );
    }
}
