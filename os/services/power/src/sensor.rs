// SPDX-License-Identifier: MIT
//! Non-blocking `net.hadess.SensorProxy` ambient light client.
//!
//! - Reads `HasAmbientLight`; NEVER calls `ClaimLight` if `false`.
//! - Bounds `ClaimLight` + initial valid reading wait to `3 s`; on timeout,
//!   error, or `no_data`, immediately calls `ReleaseLight` with ONE log line so
//!   manual keys and idle dimming stay 100% responsive.
//! - Event-driven on `LightLevel` `PropertiesChanged` with ZERO periodic timer.
//! - Converts D-Bus `f64` illuminance to exact integer millilux strictly at the
//!   wire boundary.

use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;

use futures_lite::StreamExt;
use tokio::sync::{mpsc, watch};
use zbus::message::Type as MessageType;
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream};

const SENSOR_SERVICE: &str = "net.hadess.SensorProxy";
const SENSOR_PATH: &str = "/net/hadess/SensorProxy";
const SENSOR_IFACE: &str = "net.hadess.SensorProxy";
const DBUS_PROPS_IFACE: &str = "org.freedesktop.DBus.Properties";

/// Hard upper bound for `ClaimLight` + initial valid reading.
pub const CLAIM_TIMEOUT: Duration = Duration::from_secs(3);
/// Bound for `ReleaseLight` cleanup calls.
pub const RELEASE_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorEvent {
    /// Valid calibrated ambient illuminance in integer millilux.
    LuxMlux(u64),
    /// Sensor is present but gave no valid reading within 3 s or failed.
    NoData,
    /// No ambient light sensor available (`HasAmbientLight == false` or no proxy).
    Unavailable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightProperties {
    pub has_ambient_light: bool,
    pub unit: String,
    pub level: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProxySignal {
    PropertiesChanged {
        has_ambient_light: Option<bool>,
        unit: Option<String>,
        level: Option<f64>,
    },
    ServiceLost,
}

/// Convert a D-Bus `f64` lux value into exact integer millilux at the wire
/// boundary. Rejects negative, `NaN`, and infinite values.
pub fn f64_lux_to_mlux(lux: f64) -> Option<u64> {
    if !lux.is_finite() || lux < 0.0 {
        return None;
    }
    let scaled = lux * 1_000.0;
    if !scaled.is_finite() || scaled >= (u64::MAX as f64) {
        return Some(u64::MAX);
    }
    Some((scaled + 0.5) as u64)
}

/// Testable transport abstraction over `net.hadess.SensorProxy`.
pub trait SensorTransport {
    fn has_ambient_light(&mut self) -> impl Future<Output = Result<bool, String>> + '_;
    fn claim_light(&mut self) -> impl Future<Output = Result<(), String>> + '_;
    fn release_light(&mut self) -> impl Future<Output = Result<(), String>> + '_;
    fn read_light_properties(
        &mut self,
    ) -> impl Future<Output = Result<LightProperties, String>> + '_;
    fn next_signal(&mut self) -> impl Future<Output = Option<ProxySignal>> + '_;
}

/// Run the sensor claim & event-driven listening workflow over `transport`.
///
/// Guarantees:
/// - Never calls `claim_light` if `has_ambient_light` is `false`.
/// - Total time for `claim_light` + initial valid reading is bounded by `CLAIM_TIMEOUT` (3 s).
/// - On timeout/error/no_data, immediately calls `release_light`, logs ONE line,
///   emits `SensorEvent::NoData`, and exits cleanly.
/// - Zero periodic timer once listening.
pub async fn run_sensor_with_transport<T: SensorTransport>(
    mut transport: T,
    tx: mpsc::Sender<SensorEvent>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let has_als = match tokio::time::timeout(CLAIM_TIMEOUT, transport.has_ambient_light()).await {
        Ok(Ok(v)) => v,
        Ok(Err(_)) | Err(_) => {
            let _ = tx.send(SensorEvent::Unavailable).await;
            return;
        }
    };
    if !has_als {
        let _ = tx.send(SensorEvent::Unavailable).await;
        return;
    }

    let deadline = tokio::time::Instant::now() + CLAIM_TIMEOUT;

    let claimed = tokio::select! {
        _ = shutdown_rx.changed() => return,
        res = tokio::time::timeout_at(deadline, transport.claim_light()) => res,
    };
    match claimed {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            eprintln!("rouge-power: ambient light ClaimLight failed ({e}); releasing claim");
            let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
            let _ = tx.send(SensorEvent::NoData).await;
            return;
        }
        Err(_) => {
            eprintln!("rouge-power: ambient light ClaimLight timed out after 3s; releasing claim");
            let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
            let _ = tx.send(SensorEvent::NoData).await;
            return;
        }
    }

    // Track current unit across initial read and PropertiesChanged updates.
    let mut current_unit = String::new();
    let mut got_initial = false;

    if let Ok(Ok(props)) =
        tokio::time::timeout_at(deadline, transport.read_light_properties()).await
    {
        if !props.has_ambient_light {
            let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
            let _ = tx.send(SensorEvent::Unavailable).await;
            return;
        }
        current_unit = props.unit;
        // An immediate non-zero reading in lux is already valid; 0.0 lux may be
        // an unpopulated initial value on uncalibrated sensors, so we wait up to
        // the 3 s deadline for a real PropertiesChanged event when level == 0.
        if current_unit == "lux"
            && let Some(lvl) = props.level
            && lvl > 0.0
            && let Some(mlux) = f64_lux_to_mlux(lvl)
        {
            got_initial = true;
            if tx.send(SensorEvent::LuxMlux(mlux)).await.is_err() {
                let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                return;
            }
        }
    }

    // Wait for initial valid PropertiesChanged reading within the remaining 3 s budget.
    while !got_initial {
        let ev = tokio::select! {
            _ = shutdown_rx.changed() => {
                let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                return;
            }
            res = tokio::time::timeout_at(deadline, transport.next_signal()) => res,
        };
        match ev {
            Ok(Some(ProxySignal::PropertiesChanged {
                has_ambient_light,
                unit,
                level,
            })) => {
                if has_ambient_light == Some(false) {
                    let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                    let _ = tx.send(SensorEvent::Unavailable).await;
                    return;
                }
                if let Some(u) = unit {
                    current_unit = u;
                }
                if current_unit == "lux"
                    && let Some(lvl) = level
                    && let Some(mlux) = f64_lux_to_mlux(lvl)
                {
                    got_initial = true;
                    if tx.send(SensorEvent::LuxMlux(mlux)).await.is_err() {
                        let _ =
                            tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                        return;
                    }
                }
            }
            Ok(Some(ProxySignal::ServiceLost)) | Ok(None) => {
                eprintln!("rouge-power: ambient light sensor unavailable during claim; releasing");
                let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                let _ = tx.send(SensorEvent::NoData).await;
                return;
            }
            Err(_) => {
                eprintln!(
                    "rouge-power: ambient light sensor returned no valid reading within 3s; releasing claim"
                );
                let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                let _ = tx.send(SensorEvent::NoData).await;
                return;
            }
        }
    }

    // Event-driven listening loop: zero periodic timer while steady.
    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                return;
            }
            sig = transport.next_signal() => {
                match sig {
                    Some(ProxySignal::PropertiesChanged { has_ambient_light, unit, level }) => {
                        if has_ambient_light == Some(false) {
                            let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                            let _ = tx.send(SensorEvent::Unavailable).await;
                            return;
                        }
                        if let Some(u) = unit {
                            current_unit = u;
                        }
                        if current_unit == "lux"
                            && let Some(lvl) = level
                            && let Some(mlux) = f64_lux_to_mlux(lvl)
                            && tx.send(SensorEvent::LuxMlux(mlux)).await.is_err()
                        {
                            let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                            return;
                        }
                    }
                    Some(ProxySignal::ServiceLost) | None => {
                        let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                        let _ = tx.send(SensorEvent::Unavailable).await;
                        return;
                    }
                }
            }
        }
    }
}

/// Real `zbus` transport for `net.hadess.SensorProxy`.
pub struct ZbusSensorTransport {
    conn: Connection,
    signals: futures_lite::stream::Or<MessageStream, MessageStream>,
}

impl ZbusSensorTransport {
    pub async fn connect() -> Result<Self, String> {
        let conn = tokio::time::timeout(CLAIM_TIMEOUT, Connection::system())
            .await
            .map_err(|_| "system bus connect timed out".to_string())?
            .map_err(|e| format!("system bus connect: {e}"))?;

        let props_rule = MatchRule::builder()
            .msg_type(MessageType::Signal)
            .path(SENSOR_PATH)
            .map_err(|e| format!("sensor path rule: {e}"))?
            .interface(DBUS_PROPS_IFACE)
            .map_err(|e| format!("sensor props iface: {e}"))?
            .member("PropertiesChanged")
            .map_err(|e| format!("sensor props member: {e}"))?
            .build();
        let owner_rule = MatchRule::builder()
            .msg_type(MessageType::Signal)
            .sender("org.freedesktop.DBus")
            .map_err(|e| format!("dbus sender rule: {e}"))?
            .interface("org.freedesktop.DBus")
            .map_err(|e| format!("dbus iface rule: {e}"))?
            .member("NameOwnerChanged")
            .map_err(|e| format!("dbus member rule: {e}"))?
            .arg(0, SENSOR_SERVICE)
            .map_err(|e| format!("dbus arg0 rule: {e}"))?
            .build();

        let a = MessageStream::for_match_rule(props_rule, &conn, Some(32))
            .await
            .map_err(|e| format!("subscribe sensor props: {e}"))?;
        let b = MessageStream::for_match_rule(owner_rule, &conn, Some(8))
            .await
            .map_err(|e| format!("subscribe sensor owner: {e}"))?;

        Ok(Self {
            conn,
            signals: a.or(b),
        })
    }
}

impl SensorTransport for ZbusSensorTransport {
    async fn has_ambient_light(&mut self) -> Result<bool, String> {
        let reply = self
            .conn
            .call_method(
                Some(SENSOR_SERVICE),
                SENSOR_PATH,
                Some(DBUS_PROPS_IFACE),
                "Get",
                &(SENSOR_IFACE, "HasAmbientLight"),
            )
            .await
            .map_err(|e| e.to_string())?;
        let val: OwnedValue = reply.body().deserialize().map_err(|e| e.to_string())?;
        match &*val {
            Value::Bool(b) => Ok(*b),
            _ => Err("HasAmbientLight is not a bool".into()),
        }
    }

    async fn claim_light(&mut self) -> Result<(), String> {
        self.conn
            .call_method(
                Some(SENSOR_SERVICE),
                SENSOR_PATH,
                Some(SENSOR_IFACE),
                "ClaimLight",
                &(),
            )
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    async fn release_light(&mut self) -> Result<(), String> {
        self.conn
            .call_method(
                Some(SENSOR_SERVICE),
                SENSOR_PATH,
                Some(SENSOR_IFACE),
                "ReleaseLight",
                &(),
            )
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    async fn read_light_properties(&mut self) -> Result<LightProperties, String> {
        let reply = self
            .conn
            .call_method(
                Some(SENSOR_SERVICE),
                SENSOR_PATH,
                Some(DBUS_PROPS_IFACE),
                "GetAll",
                &(SENSOR_IFACE,),
            )
            .await
            .map_err(|e| e.to_string())?;
        let map: HashMap<String, OwnedValue> =
            reply.body().deserialize().map_err(|e| e.to_string())?;
        let has_ambient_light = match map.get("HasAmbientLight").map(|v| &**v) {
            Some(Value::Bool(b)) => *b,
            _ => false,
        };
        let unit = match map.get("LightLevelUnit").map(|v| &**v) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let level = match map.get("LightLevel").map(|v| &**v) {
            Some(Value::F64(f)) => Some(*f),
            _ => None,
        };
        Ok(LightProperties {
            has_ambient_light,
            unit,
            level,
        })
    }

    async fn next_signal(&mut self) -> Option<ProxySignal> {
        while let Some(msg) = self.signals.next().await {
            let Ok(msg) = msg else { continue };
            let header = msg.header();
            let member = header.member().map(|m| m.as_str());
            if member == Some("NameOwnerChanged") {
                if let Ok((_name, _old, new_owner)) =
                    msg.body().deserialize::<(String, String, String)>()
                    && new_owner.is_empty()
                {
                    return Some(ProxySignal::ServiceLost);
                }
                continue;
            }
            if member == Some("PropertiesChanged")
                && let Ok((iface, changed, _)) = msg
                    .body()
                    .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
                && iface == SENSOR_IFACE
            {
                let has_ambient_light = match changed.get("HasAmbientLight").map(|v| &**v) {
                    Some(Value::Bool(b)) => Some(*b),
                    _ => None,
                };
                let unit = match changed.get("LightLevelUnit").map(|v| &**v) {
                    Some(Value::Str(s)) => Some(s.to_string()),
                    _ => None,
                };
                let level = match changed.get("LightLevel").map(|v| &**v) {
                    Some(Value::F64(f)) => Some(*f),
                    _ => None,
                };
                if has_ambient_light.is_some() || unit.is_some() || level.is_some() {
                    return Some(ProxySignal::PropertiesChanged {
                        has_ambient_light,
                        unit,
                        level,
                    });
                }
            }
        }
        None
    }
}

/// Spawn the non-blocking ambient light sensor task on the current Tokio runtime.
pub fn spawn_sensor_task(
    tx: mpsc::Sender<SensorEvent>,
    shutdown_rx: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        match ZbusSensorTransport::connect().await {
            Ok(transport) => run_sensor_with_transport(transport, tx, shutdown_rx).await,
            Err(_) => {
                let _ = tx.send(SensorEvent::Unavailable).await;
            }
        }
    });
}
