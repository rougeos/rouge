// SPDX-License-Identifier: GPL-3.0-only
//! Non-blocking `net.hadess.SensorProxy` ambient light client.
//!
//! - Reads `HasAmbientLight` read-only (NO `ClaimLight`!) once per owner of
//!   `net.hadess.SensorProxy` and on its `PropertiesChanged`, emitting
//!   `SensorEvent::Present(bool)` whatever `auto_brightness` says so Settings
//!   always knows whether automatic brightness is available (`auto_capable`).
//! - Never calls `ClaimLight` when `auto_claim == false` or `HasAmbientLight == false`.
//! - Keeps the claim alive as long as `net.hadess.SensorProxy` stays on the bus
//!   and automatic brightness is enabled: after 3 s without a valid reading `> 0`,
//!   emits `SensorEvent::NoData` ONCE (restoring manual level) and keeps listening;
//!   the first reading `> 0` starts automatic, and any later `0` lux reading is
//!   treated like any other reading.
//! - Verifies every `PropertiesChanged` signal's D-Bus sender against the tracked
//!   unique owner (`GetNameOwner` + `NameOwnerChanged` + `sender='net.hadess.SensorProxy'`
//!   match rule); duplicate `NameOwnerChanged` for the already-known owner is a no-op.
//! - On shutdown, does NOT call `ReleaseLight`: `iio-sensor-proxy` releases a
//!   client's claim automatically when its D-Bus connection closes.
//! - Rejects NaN, negative, infinite, or `> 1_000_000` lux values at the wire boundary.

use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;

use futures_lite::StreamExt;
use tokio::sync::{mpsc, watch};
use zbus::message::Type as MessageType;
use zbus::names::OwnedUniqueName;
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream};

use crate::logind::sender_matches_owner;

const SENSOR_SERVICE: &str = "net.hadess.SensorProxy";
const SENSOR_PATH: &str = "/net/hadess/SensorProxy";
const SENSOR_IFACE: &str = "net.hadess.SensorProxy";
const DBUS_SERVICE: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
const DBUS_IFACE: &str = "org.freedesktop.DBus";
const DBUS_PROPS_IFACE: &str = "org.freedesktop.DBus.Properties";

/// Hard upper bound for `ClaimLight` and initial valid reading wait before
/// emitting `SensorEvent::NoData` (while keeping the claim alive).
pub const CLAIM_TIMEOUT: Duration = Duration::from_secs(3);
/// Bound for releasing a claim when `auto_brightness` is turned off mid-session.
pub const RELEASE_TIMEOUT: Duration = Duration::from_secs(2);
/// Upper sanity bound on ambient illuminance in lux (`1_000_000 lux`).
pub const MAX_LUX: f64 = 1_000_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorEvent {
    /// Read-only ambient light sensor presence (`HasAmbientLight` on
    /// `net.hadess.SensorProxy`), emitted even when `auto_brightness == false`.
    Present(bool),
    /// Valid calibrated ambient illuminance in integer millilux.
    LuxMlux(u64),
    /// Sensor is present but gave no valid reading `> 0` within 3 s or failed.
    NoData,
    /// No ambient light sensor available (`HasAmbientLight == false` or no proxy).
    Unavailable,
    /// An established system D-Bus connection unexpectedly closed.
    BusDisconnected,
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
    ServiceAppeared,
}

/// Result of applying a `NameOwnerChanged` update to a tracked unique owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerChange {
    Unchanged,
    Lost,
    Appeared,
}

/// Update `tracked` with `new_owner` from `NameOwnerChanged`. A duplicate
/// notice for the already-known owner returns `OwnerChange::Unchanged`.
pub fn apply_owner_change(
    tracked: &mut Option<OwnedUniqueName>,
    new_owner: &str,
) -> OwnerChange {
    if new_owner.is_empty() {
        if tracked.take().is_some() {
            OwnerChange::Lost
        } else {
            OwnerChange::Unchanged
        }
    } else {
        let parsed = OwnedUniqueName::try_from(new_owner.to_string()).ok();
        if parsed == *tracked {
            OwnerChange::Unchanged
        } else {
            *tracked = parsed;
            OwnerChange::Appeared
        }
    }
}

/// Convert a D-Bus `f64` lux value into exact integer millilux at the wire
/// boundary. Rejects negative, `NaN`, infinite, and `> 1_000_000` lux values.
pub fn f64_lux_to_mlux(lux: f64) -> Option<u64> {
    if !lux.is_finite() || !(0.0..=MAX_LUX).contains(&lux) {
        return None;
    }
    Some((lux * 1_000.0 + 0.5) as u64)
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

/// Desired ambient-light claim state sent from the main service loop to the
/// sensor task.
///
/// - `want_claim` is `true` only when the session is active, automatic
///   brightness is enabled, and an available light has a profile curve.
/// - `active_epoch` increments whenever `logind` reports the session becoming
///   active (`SessionActive(true)` or `Reconnected { active: true }`), so a
///   `ClaimLight` refused before the session reached foreground is retried once
///   when the session activates without any timer or `SensorProxy` restart,
///   while a refusal on an already-active session never loops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SensorClaim {
    pub want_claim: bool,
    pub active_epoch: u64,
}

impl SensorClaim {
    pub const fn new(want_claim: bool, active_epoch: u64) -> Self {
        Self {
            want_claim,
            active_epoch,
        }
    }
}

impl From<bool> for SensorClaim {
    fn from(want_claim: bool) -> Self {
        Self::new(want_claim, 0)
    }
}

enum OwnerOutcome {
    Done,
    Reappeared,
    WaitForReappear,
}

/// Run the sensor presence-probing, auto-gated claiming, event-driven
/// listening, and restart-recovery loop over `transport`.
///
/// - Probes `HasAmbientLight` (read-only, NO `ClaimLight`) once per owner of
///   `net.hadess.SensorProxy` and tracks `PropertiesChanged`, whatever
///   `auto_claim_rx` says.
/// - Calls `ClaimLight` ONLY when `has_ambient_light && auto_claim.want_claim`.
/// - Releases the claim (`ReleaseLight`) whenever `want_claim` becomes `false`
///   (e.g. session becomes inactive on account switch, or automatic brightness
///   is turned off).
/// - On `ClaimLight` failure, emits `SensorEvent::NoData` once and does NOT
///   loop; retries once if `active_epoch` advances (session becomes active),
///   if `want_claim` cycles `false -> true`, or if `SensorProxy` restarts.
pub async fn run_sensor_with_transport<T: SensorTransport>(
    mut transport: T,
    mut auto_claim_rx: watch::Receiver<SensorClaim>,
    tx: mpsc::Sender<SensorEvent>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    loop {
        match run_one_owner_lifecycle(&mut transport, &mut auto_claim_rx, &tx, &mut shutdown_rx)
            .await
        {
            OwnerOutcome::Done => return,
            OwnerOutcome::Reappeared => continue,
            OwnerOutcome::WaitForReappear => {
                if !wait_for_service_reappear(
                    &mut transport,
                    &mut auto_claim_rx,
                    &tx,
                    &mut shutdown_rx,
                )
                .await
                {
                    return;
                }
            }
        }
    }
}

async fn wait_for_service_reappear<T: SensorTransport>(
    transport: &mut T,
    auto_claim_rx: &mut watch::Receiver<SensorClaim>,
    tx: &mpsc::Sender<SensorEvent>,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> bool {
    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => return false,
            res = auto_claim_rx.changed() => {
                if res.is_err() {
                    return false;
                }
                let _ = auto_claim_rx.borrow_and_update();
                return true;
            }
            sig = transport.next_signal() => match sig {
                Some(ProxySignal::ServiceAppeared)
                | Some(ProxySignal::PropertiesChanged { has_ambient_light: Some(true), .. }) => {
                    return true;
                }
                Some(_) => continue,
                None => {
                    let _ = tx.send(SensorEvent::BusDisconnected).await;
                    return false;
                }
            },
        }
    }
}

async fn run_one_owner_lifecycle<T: SensorTransport>(
    transport: &mut T,
    auto_claim_rx: &mut watch::Receiver<SensorClaim>,
    tx: &mpsc::Sender<SensorEvent>,
    shutdown_rx: &mut watch::Receiver<bool>,
) -> OwnerOutcome {
    // Probe HasAmbientLight read-only ONCE per owner (even when auto_brightness == false).
    let mut has_als = tokio::select! {
        _ = shutdown_rx.changed() => return OwnerOutcome::Done,
        res = tokio::time::timeout(CLAIM_TIMEOUT, transport.has_ambient_light()) => match res {
            Ok(Ok(v)) => v,
            Ok(Err(_)) | Err(_) => {
                if tx.send(SensorEvent::Unavailable).await.is_err() {
                    return OwnerOutcome::Done;
                }
                return OwnerOutcome::WaitForReappear;
            }
        }
    };
    if tx.send(SensorEvent::Present(has_als)).await.is_err() {
        return OwnerOutcome::Done;
    }

    // Active epoch at which ClaimLight was last refused for this SensorProxy
    // owner. Cleared when want_claim turns false, has_als turns false, or a
    // claim succeeds, so refusal on an already-active session never loops,
    // while a subsequent SessionActive(true) (new active_epoch) retries once.
    let mut refused_epoch: Option<u64> = None;

    loop {
        // Read-only watch mode whenever sensor is absent, auto_claim is off, or
        // ClaimLight was already refused in the current active epoch: ZERO
        // ClaimLight calls while tracking HasAmbientLight & owner loss.
        loop {
            let req = *auto_claim_rx.borrow_and_update();
            if !req.want_claim || !has_als {
                refused_epoch = None;
            }
            if has_als && req.want_claim && refused_epoch != Some(req.active_epoch) {
                break;
            }
            tokio::select! {
                _ = shutdown_rx.changed() => return OwnerOutcome::Done,
                res = auto_claim_rx.changed() => {
                    if res.is_err() {
                        return OwnerOutcome::Done;
                    }
                }
                sig = transport.next_signal() => match sig {
                    Some(ProxySignal::PropertiesChanged { has_ambient_light: Some(v), .. }) => {
                        if v != has_als {
                            has_als = v;
                            if !has_als {
                                refused_epoch = None;
                            }
                            if tx.send(SensorEvent::Present(has_als)).await.is_err() {
                                return OwnerOutcome::Done;
                            }
                        }
                    }
                    Some(ProxySignal::PropertiesChanged { .. }) => {}
                    Some(ProxySignal::ServiceLost) => {
                        if tx.send(SensorEvent::Unavailable).await.is_err() {
                            return OwnerOutcome::Done;
                        }
                        return OwnerOutcome::WaitForReappear;
                    }
                    Some(ProxySignal::ServiceAppeared) => {
                        if tx.send(SensorEvent::Unavailable).await.is_err() {
                            return OwnerOutcome::Done;
                        }
                        return OwnerOutcome::Reappeared;
                    }
                    None => {
                        let _ = tx.send(SensorEvent::BusDisconnected).await;
                        return OwnerOutcome::Done;
                    }
                }
            }
        }

        // Claimed mode: has_als == true && want_claim == true && refused_epoch != Some(active_epoch).
        let claim_epoch = auto_claim_rx.borrow().active_epoch;
        let deadline = tokio::time::Instant::now() + CLAIM_TIMEOUT;
        let claimed = {
            let mut claim_fut =
                std::pin::pin!(tokio::time::timeout_at(deadline, transport.claim_light()));
            loop {
                tokio::select! {
                    _ = shutdown_rx.changed() => return OwnerOutcome::Done,
                    res = auto_claim_rx.changed() => {
                        if res.is_err() {
                            return OwnerOutcome::Done;
                        }
                        if !auto_claim_rx.borrow_and_update().want_claim {
                            break None;
                        }
                    }
                    res = &mut claim_fut => break Some(res),
                }
            }
        };
        let Some(claimed) = claimed else {
            // C1: release any claim that may have succeeded on the wire.
            let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
            refused_epoch = None;
            continue;
        };
        match claimed {
            Ok(Ok(())) => {
                refused_epoch = None;
            }
            Ok(Err(e)) => {
                log!("rouge-power: ambient light ClaimLight failed ({e})");
                if tx.send(SensorEvent::NoData).await.is_err() {
                    return OwnerOutcome::Done;
                }
                refused_epoch = Some(claim_epoch);
                continue;
            }
            Err(_) => {
                log!("rouge-power: ambient light ClaimLight timed out after 3s");
                // C1: release any late claim before returning to watch mode.
                let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                if tx.send(SensorEvent::NoData).await.is_err() {
                    return OwnerOutcome::Done;
                }
                refused_epoch = Some(claim_epoch);
                continue;
            }
        }

        let mut current_unit = String::new();
        let mut seen_nonzero_reading = false;
        let mut no_data_deadline = Some(deadline);

        if let Ok(Ok(props)) =
            tokio::time::timeout_at(deadline, transport.read_light_properties()).await
        {
            if !props.has_ambient_light {
                let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                has_als = false;
                if tx.send(SensorEvent::Present(false)).await.is_err() {
                    return OwnerOutcome::Done;
                }
                continue;
            }
            current_unit = props.unit;
            // First valid reading must be > 0; 0.0 before any > 0 reading may be an
            // unpopulated/dark initial property.
            if current_unit == "lux"
                && let Some(lvl) = props.level
                && lvl > 0.0
                && let Some(mlux) = f64_lux_to_mlux(lvl)
            {
                seen_nonzero_reading = true;
                no_data_deadline = None;
                if tx.send(SensorEvent::LuxMlux(mlux)).await.is_err() {
                    return OwnerOutcome::Done;
                }
            }
        }

        // Single event-driven listening loop: keeps the claim alive as long as
        // SensorProxy stays on the bus and auto_claim stays true.
        loop {
            let timeout_fut = async {
                match no_data_deadline {
                    Some(dl) => tokio::time::sleep_until(dl).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                _ = shutdown_rx.changed() => {
                    // iio-sensor-proxy releases our claim automatically when the
                    // D-Bus connection closes; no explicit ReleaseLight on shutdown.
                    return OwnerOutcome::Done;
                }
                res = auto_claim_rx.changed() => {
                    if res.is_err() {
                        return OwnerOutcome::Done;
                    }
                    if !auto_claim_rx.borrow_and_update().want_claim {
                        let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                        break;
                    }
                }
                _ = timeout_fut, if no_data_deadline.is_some() => {
                    no_data_deadline = None;
                    if !seen_nonzero_reading {
                        log!(
                            "rouge-power: ambient light sensor returned no valid reading within 3s; falling back to manual while continuing to listen"
                        );
                        if tx.send(SensorEvent::NoData).await.is_err() {
                            return OwnerOutcome::Done;
                        }
                    }
                }
                sig = transport.next_signal() => match sig {
                    Some(ProxySignal::PropertiesChanged { has_ambient_light, unit, level }) => {
                        if has_ambient_light == Some(false) {
                            let _ = tokio::time::timeout(RELEASE_TIMEOUT, transport.release_light()).await;
                            has_als = false;
                            if tx.send(SensorEvent::Present(false)).await.is_err() {
                                return OwnerOutcome::Done;
                            }
                            break;
                        }
                        if let Some(u) = unit {
                            current_unit = u;
                        }
                        if current_unit == "lux"
                            && let Some(lvl) = level
                            && let Some(mlux) = f64_lux_to_mlux(lvl)
                        {
                            if !seen_nonzero_reading {
                                if mlux == 0 {
                                    continue;
                                }
                                seen_nonzero_reading = true;
                                no_data_deadline = None;
                            }
                            if tx.send(SensorEvent::LuxMlux(mlux)).await.is_err() {
                                return OwnerOutcome::Done;
                            }
                        }
                    }
                    Some(ProxySignal::ServiceLost) => {
                        if tx.send(SensorEvent::Unavailable).await.is_err() {
                            return OwnerOutcome::Done;
                        }
                        return OwnerOutcome::WaitForReappear;
                    }
                    Some(ProxySignal::ServiceAppeared) => {
                        if tx.send(SensorEvent::Unavailable).await.is_err() {
                            return OwnerOutcome::Done;
                        }
                        return OwnerOutcome::Reappeared;
                    }
                    None => {
                        let _ = tx.send(SensorEvent::BusDisconnected).await;
                        return OwnerOutcome::Done;
                    }
                }
            }
        }
    }
}

/// Real `zbus` transport for `net.hadess.SensorProxy`.
pub struct ZbusSensorTransport {
    conn: Connection,
    _listen_conn: Connection,
    owner: Option<OwnedUniqueName>,
    signals: futures_lite::stream::Or<MessageStream, MessageStream>,
}

impl ZbusSensorTransport {
    pub async fn connect() -> Result<Self, String> {
        let conn = tokio::time::timeout(CLAIM_TIMEOUT, Connection::system())
            .await
            .map_err(|_| "system bus connect timed out".to_string())?
            .map_err(|e| format!("system bus connect: {e}"))?;
        let listen_conn = tokio::time::timeout(CLAIM_TIMEOUT, Connection::system())
            .await
            .map_err(|_| "system bus listen connect timed out".to_string())?
            .map_err(|e| format!("system bus listen connect: {e}"))?;
        Self::connect_with_conns(conn, listen_conn).await
    }

    /// Connect over an already-established D-Bus `Connection` (also used for
    /// live private-bus sender-verification and restart-recovery tests).
    pub async fn connect_with_conn(conn: Connection) -> Result<Self, String> {
        Self::connect_with_conns(conn.clone(), conn).await
    }

    /// Connect with method calls on `conn` and signal streams on `listen_conn`.
    pub async fn connect_with_conns(
        conn: Connection,
        listen_conn: Connection,
    ) -> Result<Self, String> {
        // Subscribe to NameOwnerChanged BEFORE querying GetNameOwner so owner
        // transitions cannot race with startup.
        let owner_rule = MatchRule::builder()
            .msg_type(MessageType::Signal)
            .sender(DBUS_SERVICE)
            .map_err(|e| format!("dbus sender rule: {e}"))?
            .interface(DBUS_IFACE)
            .map_err(|e| format!("dbus iface rule: {e}"))?
            .member("NameOwnerChanged")
            .map_err(|e| format!("dbus member rule: {e}"))?
            .arg(0, SENSOR_SERVICE)
            .map_err(|e| format!("dbus arg0 rule: {e}"))?
            .build();
        let props_rule = MatchRule::builder()
            .msg_type(MessageType::Signal)
            .sender(SENSOR_SERVICE)
            .map_err(|e| format!("sensor sender rule: {e}"))?
            .path(SENSOR_PATH)
            .map_err(|e| format!("sensor path rule: {e}"))?
            .interface(DBUS_PROPS_IFACE)
            .map_err(|e| format!("sensor props iface: {e}"))?
            .member("PropertiesChanged")
            .map_err(|e| format!("sensor props member: {e}"))?
            .build();

        let owner_stream = tokio::time::timeout(
            CLAIM_TIMEOUT,
            MessageStream::for_match_rule(owner_rule, &listen_conn, Some(8)),
        )
        .await
        .map_err(|_| "subscribe sensor owner timed out".to_string())?
        .map_err(|e| format!("subscribe sensor owner: {e}"))?;
        let props_stream = tokio::time::timeout(
            CLAIM_TIMEOUT,
            MessageStream::for_match_rule(props_rule, &listen_conn, Some(32)),
        )
        .await
        .map_err(|_| "subscribe sensor props timed out".to_string())?
        .map_err(|e| format!("subscribe sensor props: {e}"))?;

        let owner = query_name_owner(&conn, SENSOR_SERVICE).await;

        Ok(Self {
            conn,
            _listen_conn: listen_conn,
            owner,
            signals: owner_stream.or(props_stream),
        })
    }

    fn record_reply_sender(&mut self, msg: &zbus::Message) {
        if let Some(sender) = msg.header().sender() {
            self.owner = Some(OwnedUniqueName::from(sender.to_owned()));
        }
    }
}

async fn query_name_owner(conn: &Connection, name: &str) -> Option<OwnedUniqueName> {
    let reply = tokio::time::timeout(
        CLAIM_TIMEOUT,
        conn.call_method(
            Some(DBUS_SERVICE),
            DBUS_PATH,
            Some(DBUS_IFACE),
            "GetNameOwner",
            &(name,),
        ),
    )
    .await
    .ok()?
    .ok()?;
    let owner_str: String = reply.body().deserialize().ok()?;
    OwnedUniqueName::try_from(owner_str).ok()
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
        self.record_reply_sender(&reply);
        let val: OwnedValue = reply.body().deserialize().map_err(|e| e.to_string())?;
        match &*val {
            Value::Bool(b) => Ok(*b),
            _ => Err("HasAmbientLight is not a bool".into()),
        }
    }

    async fn claim_light(&mut self) -> Result<(), String> {
        let reply = self
            .conn
            .call_method(
                Some(SENSOR_SERVICE),
                SENSOR_PATH,
                Some(SENSOR_IFACE),
                "ClaimLight",
                &(),
            )
            .await
            .map_err(|e| e.to_string())?;
        self.record_reply_sender(&reply);
        Ok(())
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
        self.record_reply_sender(&reply);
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
        loop {
            let msg = tokio::select! {
                () = self.conn.closed() => return None,
                msg = self.signals.next() => msg?,
            };
            let Ok(msg) = msg else { return None };
            let header = msg.header();
            let member = header.member().map(|m| m.as_str());
            let sender = header.sender().map(|s| s.as_str());

            if member == Some("NameOwnerChanged") {
                if sender != Some(DBUS_SERVICE) {
                    continue;
                }
                if let Ok((name, _old, new_owner)) =
                    msg.body().deserialize::<(String, String, String)>()
                    && name == SENSOR_SERVICE
                {
                    match apply_owner_change(&mut self.owner, &new_owner) {
                        OwnerChange::Unchanged => continue,
                        OwnerChange::Lost => return Some(ProxySignal::ServiceLost),
                        OwnerChange::Appeared => return Some(ProxySignal::ServiceAppeared),
                    }
                }
                continue;
            }

            if member == Some("PropertiesChanged") {
                if !sender_matches_owner(sender, self.owner.as_ref()) {
                    continue;
                }
                if let Ok((iface, changed, _)) = msg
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
        }
    }
}

/// Spawn the non-blocking ambient light sensor task on the current Tokio runtime.
pub fn spawn_sensor_task(
    auto_claim_rx: watch::Receiver<SensorClaim>,
    tx: mpsc::Sender<SensorEvent>,
    shutdown_rx: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        match ZbusSensorTransport::connect().await {
            Ok(transport) => {
                run_sensor_with_transport(transport, auto_claim_rx, tx, shutdown_rx).await
            }
            Err(_) => {
                let _ = tx.send(SensorEvent::Unavailable).await;
            }
        }
    });
}
