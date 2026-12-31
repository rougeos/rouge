// SPDX-License-Identifier: GPL-3.0-only
//! Pure deterministic integer-math power and brightness state machine.
//!
//! Zero floating-point arithmetic. All brightness levels are integer basis
//! points (`0..=10_000`, where `10_000 == 100.00%`) and illuminance values are
//! integer millilux (`1 lux = 1_000 mlux`).
//!
//! Strict precedence (highest first):
//! 1. `Session.Active == false` -> make no hardware writes; wait silently until
//!    foregrounded, then apply current targets once.
//! 2. `LidClosed == true` -> force keyboard backlight to `0`; restore on open.
//! 3. Keyboard input-idle (`ext_idle_notifier_v1` v2) -> smooth fade keyboard
//!    backlight to `0`; first input fades back up immediately.
//! 4. Manual brightness key or Settings slider -> wins immediately over ALS
//!    using the single `policy` rule (`T601`).
//! 5. Ambient light curve -> integer millilux EMA, hysteresis deadband, rate
//!    limiting (`>= 1200 ms`, keeping pending readings for one deadline), and
//!    bright-room keyboard cutoff.

use serde::{Deserialize, Serialize};

use crate::policy::{self, MAX_IDLE_TIMEOUT_SEC, Preferences};
use crate::profiles::{
    BPS_MAX, CurvePoint, DisplayCurveConfig, HardwareProfile, KeyboardCurveConfig,
};
use crate::state::PersistedState;

/// Smooth fade tick cadence (25 ms == 40 Hz), armed ONLY while a fade is active.
pub const FADE_STEP_MS: u64 = 25;
/// Minimum rate-limiting interval for automatic ALS updates (`>= 1200 ms`).
pub const MIN_RATE_LIMIT_MS: u64 = 1_200;
/// Maximum time at startup with `auto_brightness == true` to hold the display's
/// initial sysfs brightness waiting for the first calibrated ALS reading.
pub const INITIAL_ALS_WAIT_MS: u64 = 3_000;

/// Evaluates a validated piecewise-linear lux-to-brightness curve using exact
/// integer arithmetic (zero floats).
pub fn evaluate_curve_bps(curve: &[CurvePoint], lux_mlux: u64) -> u16 {
    if curve.is_empty() {
        return 0;
    }
    if lux_mlux <= curve[0].lux_mlux {
        return curve[0].brightness_bps.min(BPS_MAX);
    }
    let last = curve[curve.len() - 1];
    if lux_mlux >= last.lux_mlux {
        return last.brightness_bps.min(BPS_MAX);
    }
    for win in curve.windows(2) {
        let (p0, p1) = (win[0], win[1]);
        if lux_mlux >= p0.lux_mlux && lux_mlux <= p1.lux_mlux {
            let dx = u128::from(p1.lux_mlux.saturating_sub(p0.lux_mlux));
            if dx == 0 {
                return p1.brightness_bps.min(BPS_MAX);
            }
            let num = u128::from(lux_mlux - p0.lux_mlux);
            let out = if p1.brightness_bps >= p0.brightness_bps {
                let dy = u128::from(p1.brightness_bps - p0.brightness_bps);
                u128::from(p0.brightness_bps) + (num * dy + dx / 2) / dx
            } else {
                let dy = u128::from(p0.brightness_bps - p1.brightness_bps);
                u128::from(p0.brightness_bps).saturating_sub((num * dy + dx / 2) / dx)
            };
            return out.min(u128::from(BPS_MAX)) as u16;
        }
    }
    last.brightness_bps.min(BPS_MAX)
}

/// Converts normalized brightness in basis points (`0..=10_000`) to a raw
/// integer hardware value in `0..=max_brightness` using half-up rounding.
pub fn bps_to_raw(bps: u16, max_brightness: u32) -> u32 {
    if bps == 0 || max_brightness == 0 {
        return 0;
    }
    let b = u64::from(bps.min(BPS_MAX));
    let m = u64::from(max_brightness);
    ((b * m + u64::from(BPS_MAX) / 2) / u64::from(BPS_MAX)).min(m) as u32
}

/// Converts normalized display brightness in basis points (`0..=10_000`) to a
/// raw integer hardware value, enforcing `bps >= floor_bps` and rounding UP
/// (ceiling) at the floor so the display raw step is ALWAYS `>= 1` and ALWAYS
/// `>= ceil(floor_bps * max_brightness / 10_000)` (never a black screen).
pub fn display_bps_to_raw(bps: u16, floor_bps: u16, max_brightness: u32) -> u32 {
    if max_brightness == 0 {
        return 0;
    }
    let floor = floor_bps.min(BPS_MAX);
    let m = u64::from(max_brightness);
    let min_raw = (u64::from(floor) * m)
        .div_ceil(u64::from(BPS_MAX))
        .clamp(1, m) as u32;
    let clamped = bps.clamp(floor, BPS_MAX);
    bps_to_raw(clamped, max_brightness).max(min_raw)
}

/// Converts a raw hardware brightness value in `0..=max_brightness` to basis
/// points (`0..=10_000`) using half-up rounding.
pub fn raw_to_bps(raw: u32, max_brightness: u32) -> u16 {
    if max_brightness == 0 {
        return 0;
    }
    let r = u64::from(raw.min(max_brightness));
    let m = u64::from(max_brightness);
    ((r * u64::from(BPS_MAX) + m / 2) / m).min(u64::from(BPS_MAX)) as u16
}

/// Pure integer exponential moving average (`alpha = num / den`).
/// Locks immediately to the first sample when `prev` is `None`.
pub fn smooth_ema_mlux(prev: Option<u64>, sample_mlux: u64, num: u32, den: u32) -> u64 {
    let Some(p) = prev else {
        return sample_mlux;
    };
    if den == 0 || num >= den {
        return sample_mlux;
    }
    let num128 = u128::from(num);
    let den128 = u128::from(den);
    let keep = den128 - num128;
    let weighted = u128::from(p)
        .saturating_mul(keep)
        .saturating_add(u128::from(sample_mlux).saturating_mul(num128));
    (weighted.saturating_add(den128 / 2) / den128).min(u128::from(u64::MAX)) as u64
}

/// Returns `true` when `current_mlux` differs from `anchor_mlux` by at least
/// `max(anchor * pct / 100, min_mlux)`.
pub fn exceeds_lux_hysteresis(
    anchor_mlux: u64,
    current_mlux: u64,
    pct: u16,
    min_mlux: u64,
) -> bool {
    let diff = current_mlux.abs_diff(anchor_mlux);
    let pct_thresh = ((u128::from(anchor_mlux) * u128::from(pct) + 50) / 100)
        .min(u128::from(u64::MAX)) as u64;
    let threshold = pct_thresh.max(min_mlux);
    if threshold == 0 {
        diff > 0
    } else {
        diff >= threshold
    }
}

/// Time-based linear fade interpolation in basis points (zero drift/floats).
pub fn interpolate_fade_bps(
    start_bps: u16,
    target_bps: u16,
    elapsed_ms: u64,
    duration_ms: u64,
) -> u16 {
    let start = start_bps.min(BPS_MAX);
    let target = target_bps.min(BPS_MAX);
    if duration_ms == 0 || elapsed_ms >= duration_ms || start == target {
        return target;
    }
    let e = u128::from(elapsed_ms);
    let d = u128::from(duration_ms);
    if target > start {
        let delta = u128::from(target - start);
        (u128::from(start) + (delta * e + d / 2) / d).min(u128::from(target)) as u16
    } else {
        let delta = u128::from(start - target);
        u128::from(start)
            .saturating_sub((delta * e + d / 2) / d)
            .max(u128::from(target)) as u16
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Display,
    Keyboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensorState {
    Ok,
    NoData,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HardwareCapabilities {
    pub kbd_max_brightness: Option<u32>,
    pub kbd_initial_raw: Option<u32>,
    pub panel_max_brightness: Option<u32>,
    pub panel_initial_raw: Option<u32>,
}

/// Public Varlink channel snapshot (`com.rougeos.Power.GetState` / `Subscribe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelSnapshot {
    pub available: bool,
    pub auto_capable: bool,
    pub auto_enabled: bool,
    pub effective_bps: u16,
    pub manual_bps: u16,
    pub dimmed: bool,
    pub sensor_state: SensorState,
}

/// Public Varlink state snapshot (`com.rougeos.Power.GetState` / `Subscribe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerStateSnapshot {
    pub display: ChannelSnapshot,
    pub keyboard: ChannelSnapshot,
    pub prefs: Preferences,
    /// Top-level capability summary for Settings:
    /// - `Some(false)` immediately when no available light has a profile curve,
    /// - `None` (`null` in JSON) while waiting for the first `SensorProxy`
    ///   `HasAmbientLight` answer,
    /// - `Some(true | false)` once sensor presence is known.
    pub auto_brightness_capable: Option<bool>,
}

/// Hardware write matching `org.freedesktop.login1.Session.SetBrightness`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrightnessWrite {
    pub subsystem: &'static str,
    pub device_name: String,
    pub raw_brightness: u32,
}

impl BrightnessWrite {
    pub fn target(&self) -> Target {
        if self.subsystem == "backlight" {
            Target::Display
        } else {
            Target::Keyboard
        }
    }
}

#[derive(Debug, Clone)]
struct ChannelRuntime {
    subsystem: &'static str,
    is_display: bool,
    floor_bps: u16,
    device_name: Option<String>,
    max_brightness: u32,
    current_bps: u16,
    fade_start_bps: u16,
    fade_target_bps: u16,
    fade_start_ms: u64,
    fade_duration_ms: u64,
    last_written_raw: Option<u32>,
    als_anchor_mlux: Option<u64>,
    last_auto_update_ms: Option<u64>,
    pending_als_mlux: Option<u64>,
    pending_als_deadline_ms: Option<u64>,
    override_active: bool,
    override_anchor_mlux: Option<u64>,
}

impl ChannelRuntime {
    #[allow(clippy::too_many_arguments)]
    fn new(
        subsystem: &'static str,
        is_display: bool,
        floor_bps: u16,
        device_name: Option<String>,
        max_brightness: Option<u32>,
        initial_raw: Option<u32>,
        desired_bps: u16,
        start_ms: u64,
    ) -> Self {
        let max_b = max_brightness.unwrap_or(0);
        let available = device_name.is_some() && max_b > 0;
        let floor = if is_display {
            floor_bps.min(BPS_MAX)
        } else {
            0
        };
        let target = if available {
            desired_bps.clamp(floor, BPS_MAX)
        } else {
            0
        };
        let written_raw = if available {
            initial_raw.map(|raw| raw.min(max_b))
        } else {
            None
        };
        Self {
            subsystem,
            is_display,
            floor_bps: floor,
            device_name,
            max_brightness: max_b,
            current_bps: target,
            fade_start_bps: target,
            fade_target_bps: target,
            fade_start_ms: start_ms,
            fade_duration_ms: 0,
            last_written_raw: written_raw,
            als_anchor_mlux: None,
            last_auto_update_ms: None,
            pending_als_mlux: None,
            pending_als_deadline_ms: None,
            override_active: false,
            override_anchor_mlux: None,
        }
    }

    fn is_available(&self) -> bool {
        self.device_name.is_some() && self.max_brightness > 0
    }

    fn is_fading(&self) -> bool {
        self.is_available() && self.current_bps != self.fade_target_bps
    }

    fn raw_for_bps(&self, bps: u16) -> u32 {
        if self.is_display {
            display_bps_to_raw(bps, self.floor_bps, self.max_brightness)
        } else {
            bps_to_raw(bps, self.max_brightness)
        }
    }

    fn set_target(&mut self, target_bps: u16, duration_ms: u64, now_ms: u64) {
        let target = if self.is_available() {
            target_bps.clamp(self.floor_bps, BPS_MAX)
        } else {
            0
        };
        if target == self.fade_target_bps {
            if duration_ms == 0 && self.current_bps != target {
                self.current_bps = target;
                self.fade_start_bps = target;
                self.fade_start_ms = now_ms;
                self.fade_duration_ms = 0;
            }
            return;
        }
        self.fade_start_bps = if self.is_available() {
            self.current_bps.clamp(self.floor_bps, BPS_MAX)
        } else {
            0
        };
        self.fade_target_bps = target;
        self.fade_start_ms = now_ms;
        self.fade_duration_ms = duration_ms;
        if duration_ms == 0 {
            self.current_bps = target;
        }
    }

    fn snap_to_target(&mut self, now_ms: u64) {
        self.current_bps = self.fade_target_bps;
        self.fade_start_bps = self.fade_target_bps;
        self.fade_start_ms = now_ms;
        self.fade_duration_ms = 0;
    }

    fn clear_written_cache(&mut self) {
        self.last_written_raw = None;
    }

    fn clear_als_tracking(&mut self) {
        self.als_anchor_mlux = None;
        self.last_auto_update_ms = None;
        self.pending_als_mlux = None;
        self.pending_als_deadline_ms = None;
    }

    /// Advance the fade clock and return the desired hardware write if the raw
    /// target differs from `last_written_raw`. Does NOT optimistically update
    /// `last_written_raw`; callers call `PowerEngine::on_write_succeeded` only
    /// after the writer reports success.
    fn advance_fade(&mut self, now_ms: u64, session_active: bool) -> Option<BrightnessWrite> {
        if !self.is_available() || !session_active {
            return None;
        }
        let elapsed = now_ms.saturating_sub(self.fade_start_ms);
        self.current_bps = interpolate_fade_bps(
            self.fade_start_bps,
            self.fade_target_bps,
            elapsed,
            self.fade_duration_ms,
        )
        .clamp(self.floor_bps, BPS_MAX);
        let raw = self.raw_for_bps(self.current_bps);
        if self.last_written_raw != Some(raw) {
            return self.device_name.as_ref().map(|name| BrightnessWrite {
                subsystem: self.subsystem,
                device_name: name.clone(),
                raw_brightness: raw,
            });
        }
        None
    }
}

pub struct PowerEngine {
    profile: HardwareProfile,
    prefs: Preferences,
    display_manual_bps: u16,
    keyboard_manual_bps: u16,
    kbd: ChannelRuntime,
    disp: ChannelRuntime,
    sensor_present: Option<bool>,
    sensor_state: SensorState,
    smoothed_mlux: Option<u64>,
    session_active: bool,
    lid_closed: bool,
    keyboard_idle: bool,
    kbd_bright_suppressed: bool,
    awaiting_initial_als: bool,
    startup_ms: u64,
}

impl PowerEngine {
    pub fn new(
        profile: HardwareProfile,
        persisted: PersistedState,
        caps: HardwareCapabilities,
        session_active: bool,
        lid_closed: bool,
        start_ms: u64,
    ) -> Result<Self, String> {
        profile.validate_for_runtime()?;
        persisted.validate()?;
        let prefs = persisted.preferences().sanitized();
        let disp_min = profile.display_min_brightness_bps();
        let display_manual_bps = persisted.display_manual_bps.clamp(disp_min, BPS_MAX);
        let keyboard_manual_bps = persisted.keyboard_manual_bps.min(BPS_MAX);
        let kbd_initial_target = if lid_closed { 0 } else { keyboard_manual_bps };
        let kbd = ChannelRuntime::new(
            "leds",
            false,
            0,
            profile.devices.kbd_led_name.clone(),
            caps.kbd_max_brightness,
            caps.kbd_initial_raw,
            kbd_initial_target,
            start_ms,
        );

        let panel_available = profile.devices.panel_backlight_name.is_some()
            && caps.panel_max_brightness.is_some_and(|m| m > 0);
        let panel_min_raw = if panel_available {
            display_bps_to_raw(disp_min, disp_min, caps.panel_max_brightness.unwrap())
        } else {
            0
        };
        let initial_panel_below_floor =
            panel_available && caps.panel_initial_raw.is_some_and(|r| r < panel_min_raw);

        // Hold initial sysfs panel level at startup ONLY when auto_brightness
        // is enabled, the profile has a display curve, the panel is available,
        // and the panel did NOT start at 0 or below the display floor.
        let awaiting_initial_als = prefs.auto_brightness
            && profile.display.is_some()
            && panel_available
            && caps.panel_initial_raw.is_some()
            && !initial_panel_below_floor;

        let disp_initial_target = if awaiting_initial_als {
            let max_b = caps.panel_max_brightness.unwrap();
            let raw = caps.panel_initial_raw.unwrap().min(max_b);
            raw_to_bps(raw, max_b).clamp(disp_min, BPS_MAX)
        } else if initial_panel_below_floor && prefs.auto_brightness && profile.display.is_some() {
            // Started at 0 or below floor: immediately lift panel to floor!
            disp_min
        } else {
            display_manual_bps
        };

        let disp = ChannelRuntime::new(
            "backlight",
            true,
            disp_min,
            profile.devices.panel_backlight_name.clone(),
            caps.panel_max_brightness,
            caps.panel_initial_raw,
            disp_initial_target,
            start_ms,
        );
        Ok(Self {
            profile,
            prefs,
            display_manual_bps,
            keyboard_manual_bps,
            kbd,
            disp,
            sensor_present: None,
            sensor_state: SensorState::Unavailable,
            smoothed_mlux: None,
            session_active,
            lid_closed,
            keyboard_idle: false,
            kbd_bright_suppressed: false,
            awaiting_initial_als,
            startup_ms: start_ms,
        })
    }

    pub fn display_min_bps(&self) -> u16 {
        self.profile.display_min_brightness_bps()
    }

    pub fn clamp_level(&self, target: Target, level_bps: u16) -> u16 {
        match target {
            Target::Display => level_bps.clamp(self.display_min_bps(), BPS_MAX),
            Target::Keyboard => level_bps.min(BPS_MAX),
        }
    }

    /// True when the sensor task should hold an ambient-light claim:
    /// the session is active, `auto_brightness` is on, AND at least one
    /// available light has a curve.
    pub fn wants_sensor_claim(&self) -> bool {
        self.session_active
            && self.prefs.auto_brightness
            && ((self.disp.is_available() && self.profile.display.is_some())
                || (self.kbd.is_available() && self.profile.keyboard.is_some()))
    }

    /// Deadline (in `now_ms` units) after which startup stops holding the
    /// initial sysfs display level if no ALS event arrived. Returns `None` once
    /// resolved so there is zero periodic timer at rest.
    pub fn initial_als_deadline_ms(&self) -> Option<u64> {
        if self.awaiting_initial_als {
            Some(self.startup_ms.saturating_add(INITIAL_ALS_WAIT_MS))
        } else {
            None
        }
    }

    /// Called if `INITIAL_ALS_WAIT_MS` elapses at startup without any ALS
    /// reading or unavailability notice: fades smoothly to `display_manual_bps`.
    pub fn on_initial_als_timeout(&mut self, now_ms: u64) -> Vec<BrightnessWrite> {
        if !self.awaiting_initial_als {
            return Vec::new();
        }
        self.awaiting_initial_als = false;
        self.apply_als_fallback(now_ms);
        self.flush_writes(now_ms)
    }

    /// Earliest deadline (in `now_ms` units) when a rate-limited ALS reading
    /// becomes eligible to apply. Returns `None` when no reading is pending.
    pub fn next_als_deadline_ms(&self) -> Option<u64> {
        match (
            self.disp.pending_als_deadline_ms,
            self.kbd.pending_als_deadline_ms,
        ) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Apply any pending rate-limited ALS reading whose deadline has elapsed.
    pub fn on_als_deadline(&mut self, now_ms: u64) -> Vec<BrightnessWrite> {
        if let Some(dl) = self.kbd.pending_als_deadline_ms
            && now_ms >= dl
        {
            self.kbd.pending_als_deadline_ms = None;
            if let Some(mlux) = self.kbd.pending_als_mlux.take() {
                self.update_keyboard_from_als(mlux, now_ms);
            }
        }
        if let Some(dl) = self.disp.pending_als_deadline_ms
            && now_ms >= dl
        {
            self.disp.pending_als_deadline_ms = None;
            if let Some(mlux) = self.disp.pending_als_mlux.take() {
                self.update_display_from_als(mlux, now_ms);
            }
        }
        self.flush_writes(now_ms)
    }

    /// Record that the writer task successfully wrote `raw` to hardware.
    /// `last_written_raw` is ONLY updated here, never optimistically.
    pub fn on_write_succeeded(&mut self, target: Target, raw: u32) {
        match target {
            Target::Display => self.disp.last_written_raw = Some(raw),
            Target::Keyboard => self.kbd.last_written_raw = Some(raw),
        }
    }

    pub fn preferences(&self) -> Preferences {
        self.prefs
    }

    pub fn persisted_state(&self) -> PersistedState {
        PersistedState::from_parts(self.prefs, self.display_manual_bps, self.keyboard_manual_bps)
    }

    pub fn is_session_active(&self) -> bool {
        self.session_active
    }

    pub fn is_lid_closed(&self) -> bool {
        self.lid_closed
    }

    pub fn is_keyboard_idle(&self) -> bool {
        self.keyboard_idle
    }

    /// Snapshot exposed over Varlink (`GetState` and `Subscribe`).
    pub fn snapshot(&self) -> PowerStateSnapshot {
        let has_curve_light = (self.disp.is_available() && self.profile.display.is_some())
            || (self.kbd.is_available() && self.profile.keyboard.is_some());
        let display_capable = self.display_auto_capable();
        let keyboard_capable = self.keyboard_auto_capable();
        let auto_brightness_capable = if !has_curve_light {
            Some(false)
        } else {
            self.sensor_present
                .map(|_| display_capable || keyboard_capable)
        };
        PowerStateSnapshot {
            display: ChannelSnapshot {
                available: self.disp.is_available(),
                auto_capable: display_capable,
                auto_enabled: self.prefs.auto_brightness,
                effective_bps: self.disp.current_bps,
                manual_bps: self.display_manual_bps,
                dimmed: false,
                sensor_state: self.sensor_state,
            },
            keyboard: ChannelSnapshot {
                available: self.kbd.is_available(),
                auto_capable: keyboard_capable,
                auto_enabled: self.prefs.auto_brightness,
                effective_bps: self.kbd.current_bps,
                manual_bps: self.keyboard_manual_bps,
                dimmed: self.lid_closed || self.keyboard_idle,
                sensor_state: self.sensor_state,
            },
            prefs: self.prefs,
            auto_brightness_capable,
        }
    }

    /// Returns `Some(FADE_STEP_MS)` ONLY when a fade is actively running and
    /// the session is foregrounded; `None` when steady (zero periodic timer).
    pub fn next_fade_delay_ms(&self) -> Option<u64> {
        if self.session_active && (self.kbd.is_fading() || self.disp.is_fading()) {
            Some(FADE_STEP_MS)
        } else {
            None
        }
    }

    /// Called when `org.freedesktop.login1` appears or restarts with a new bus
    /// owner: applies re-read `Active` and `LidClosed`, clears written caches
    /// on both channels, and emits current targets once when active.
    pub fn on_logind_reconnected(
        &mut self,
        active: bool,
        lid_closed: bool,
        now_ms: u64,
    ) -> Vec<BrightnessWrite> {
        self.session_active = active;
        if self.lid_closed != lid_closed {
            self.lid_closed = lid_closed;
            if lid_closed {
                self.kbd.set_target(0, 0, now_ms);
            } else if !self.keyboard_idle {
                let target = self.compute_keyboard_awake_target();
                self.kbd.set_target(target, 0, now_ms);
            }
        }
        self.kbd.snap_to_target(now_ms);
        self.disp.snap_to_target(now_ms);
        self.kbd.clear_written_cache();
        self.disp.clear_written_cache();
        if active {
            self.flush_writes(now_ms)
        } else {
            Vec::new()
        }
    }

    /// Precedence 1: `org.freedesktop.login1.Session.Active` changed.
    ///
    /// While `false`, zero hardware writes are emitted. When transitioning
    /// `false -> true`, clears the written cache and snaps/applies the current
    /// targets once on the next `flush_writes`.
    pub fn set_session_active(&mut self, active: bool, now_ms: u64) -> Vec<BrightnessWrite> {
        if self.session_active == active {
            return Vec::new();
        }
        self.session_active = active;
        self.kbd.snap_to_target(now_ms);
        self.disp.snap_to_target(now_ms);
        self.kbd.clear_written_cache();
        self.disp.clear_written_cache();
        if active {
            self.flush_writes(now_ms)
        } else {
            Vec::new()
        }
    }

    /// Called when a racing `logind.Session.SetBrightness` reports an inactive
    /// session. Enters inactive-wait with zero retries; target will be applied
    /// once when `Active` transitions back to `true`.
    pub fn on_inactive_session_race(&mut self, now_ms: u64) {
        self.session_active = false;
        self.kbd.snap_to_target(now_ms);
        self.disp.snap_to_target(now_ms);
        self.kbd.clear_written_cache();
        self.disp.clear_written_cache();
    }

    /// Precedence 2: `org.freedesktop.login1.Manager.LidClosed` changed.
    /// While closed, keyboard backlight is forced to `0` and restored on open.
    pub fn set_lid_closed(&mut self, closed: bool, now_ms: u64) -> Vec<BrightnessWrite> {
        if self.lid_closed == closed {
            return Vec::new();
        }
        self.lid_closed = closed;
        if closed {
            self.kbd.set_target(0, 0, now_ms);
        } else if !self.keyboard_idle {
            let fade_in = self
                .profile
                .keyboard
                .as_ref()
                .map(|k| k.fade_in_ms)
                .unwrap_or(0);
            let target = self.compute_keyboard_awake_target();
            self.kbd.set_target(target, fade_in, now_ms);
        }
        self.flush_writes(now_ms)
    }

    /// Precedence 3: Wayland `ext_idle_notifier_v1` v2 input-idle event
    /// (`get_input_idle_notification`). Ignores `Idled` when idle dimming is
    /// disabled (`keyboard_idle_timeout_sec == 0`).
    pub fn set_keyboard_idle(&mut self, idle: bool, now_ms: u64) -> Vec<BrightnessWrite> {
        if idle && self.prefs.keyboard_idle_timeout_sec == 0 {
            return Vec::new();
        }
        if self.keyboard_idle == idle {
            return Vec::new();
        }
        self.keyboard_idle = idle;
        if self.lid_closed {
            self.kbd.set_target(0, 0, now_ms);
        } else if idle {
            let fade_out = self
                .profile
                .keyboard
                .as_ref()
                .map(|k| k.fade_out_ms)
                .unwrap_or(0);
            self.kbd.set_target(0, fade_out, now_ms);
        } else {
            let fade_in = self
                .profile
                .keyboard
                .as_ref()
                .map(|k| k.fade_in_ms)
                .unwrap_or(0);
            let target = self.compute_keyboard_awake_target();
            self.kbd.set_target(target, fade_in, now_ms);
        }
        self.flush_writes(now_ms)
    }

    /// Precedence 4: User sets explicit brightness via Varlink `SetBrightness`.
    /// Display brightness is always clamped to `[display_min_bps, 10000]` so
    /// the screen never goes black; keyboard brightness may still reach `0`.
    /// Calling this for keyboard while idle remembers `keyboard_manual_bps`
    /// without clearing `keyboard_idle` or lighting the keyboard.
    pub fn set_brightness(
        &mut self,
        target: Target,
        level_bps: u16,
        now_ms: u64,
    ) -> (u16, Vec<BrightnessWrite>) {
        let level = self.clamp_level(target, level_bps);
        match target {
            Target::Display => {
                self.awaiting_initial_als = false;
                self.display_manual_bps = level;
                if self.prefs.auto_brightness && self.profile.display.is_some() {
                    self.disp.override_active = true;
                    self.disp.override_anchor_mlux = self.smoothed_mlux;
                } else {
                    self.disp.override_active = false;
                    self.disp.override_anchor_mlux = None;
                }
                self.disp.set_target(level, 0, now_ms);
                let writes = self.flush_writes(now_ms);
                (self.disp.current_bps, writes)
            }
            Target::Keyboard => {
                self.keyboard_manual_bps = level;
                if self.prefs.auto_brightness && self.profile.keyboard.is_some() {
                    self.kbd.override_active = true;
                    self.kbd.override_anchor_mlux = self.smoothed_mlux;
                } else {
                    self.kbd.override_active = false;
                    self.kbd.override_anchor_mlux = None;
                }
                if self.lid_closed || self.keyboard_idle {
                    // LidClosed and input-idle outrank explicit keyboard level;
                    // the physical key press brings WaylandIdleEvent::Resumed.
                    self.kbd.set_target(0, 0, now_ms);
                } else {
                    self.kbd.set_target(level, 0, now_ms);
                }
                let writes = self.flush_writes(now_ms);
                (self.kbd.current_bps, writes)
            }
        }
    }

    /// Preview the target basis-point level that `step_brightness` will apply:
    /// - Display starts from `current_bps` (what the user currently sees).
    /// - Keyboard starts from `fade_target_bps` when awake (or awake target
    ///   when dimmed by lid/idle) so stepping down right after waking during
    ///   fade-in does not store `0`.
    pub fn preview_step_level(&self, target: Target, delta_bps: i16) -> u16 {
        let (base, min_bps) = match target {
            Target::Display => (self.disp.current_bps, self.display_min_bps()),
            Target::Keyboard => {
                let b = if self.lid_closed || self.keyboard_idle {
                    self.compute_keyboard_awake_target()
                } else {
                    self.kbd.fade_target_bps
                };
                (b, 0)
            }
        };
        (i32::from(base) + i32::from(delta_bps))
            .clamp(i32::from(min_bps), i32::from(BPS_MAX)) as u16
    }

    /// Precedence 4: Relative brightness adjustment (`StepBrightness`).
    pub fn step_brightness(
        &mut self,
        target: Target,
        delta_bps: i16,
        now_ms: u64,
    ) -> (u16, Vec<BrightnessWrite>) {
        let next = self.preview_step_level(target, delta_bps);
        self.set_brightness(target, next, now_ms)
    }

    /// Apply preference updates (`SetPreferences`).
    /// - Unchanged `auto_brightness` does NOT clear an active manual hold.
    /// - Turning `auto_brightness` OFF keeps lights at their current levels
    ///   (updating `display_manual_bps` / `keyboard_manual_bps`) and clears
    ///   all ALS history so later re-enabling starts fresh in the new room.
    pub fn set_preferences(
        &mut self,
        auto_brightness: Option<bool>,
        keyboard_idle_timeout_sec: Option<u32>,
        now_ms: u64,
    ) -> Vec<BrightnessWrite> {
        if let Some(enabled) = auto_brightness
            && enabled != self.prefs.auto_brightness
        {
            if !enabled {
                if self.disp.is_available() {
                    self.display_manual_bps = self
                        .disp
                        .current_bps
                        .clamp(self.display_min_bps(), BPS_MAX);
                }
                if self.kbd.is_available() {
                    self.keyboard_manual_bps = if !self.lid_closed && !self.keyboard_idle {
                        self.kbd.current_bps.min(BPS_MAX)
                    } else {
                        self.compute_keyboard_awake_target().min(BPS_MAX)
                    };
                }
                self.prefs.auto_brightness = false;
                self.awaiting_initial_als = false;
                self.smoothed_mlux = None;
                self.kbd_bright_suppressed = false;
                self.disp.clear_als_tracking();
                self.kbd.clear_als_tracking();
                self.disp.override_active = false;
                self.disp.override_anchor_mlux = None;
                self.kbd.override_active = false;
                self.kbd.override_anchor_mlux = None;
                // Keep lights right where they are without fading back to stale levels.
                self.disp.set_target(self.display_manual_bps, 0, now_ms);
                if !self.lid_closed && !self.keyboard_idle {
                    self.kbd.set_target(self.keyboard_manual_bps, 0, now_ms);
                }
            } else {
                self.prefs.auto_brightness = true;
                self.disp.override_active = false;
                self.disp.override_anchor_mlux = None;
                if !self.awaiting_initial_als {
                    let fade = self.profile.display.as_ref().map(|d| d.fade_ms).unwrap_or(0);
                    let disp_target = self.compute_display_target();
                    self.disp.set_target(disp_target, fade, now_ms);
                }

                self.kbd.override_active = false;
                self.kbd.override_anchor_mlux = None;
                if !self.lid_closed && !self.keyboard_idle {
                    let ramp = self
                        .profile
                        .keyboard
                        .as_ref()
                        .map(|k| k.ramp_ms)
                        .unwrap_or(0);
                    let kbd_target = self.compute_keyboard_awake_target();
                    self.kbd.set_target(kbd_target, ramp, now_ms);
                }
            }
        }
        if let Some(timeout) = keyboard_idle_timeout_sec {
            let prev_timeout = self.prefs.keyboard_idle_timeout_sec;
            self.prefs.keyboard_idle_timeout_sec = timeout.min(MAX_IDLE_TIMEOUT_SEC);
            if (self.prefs.keyboard_idle_timeout_sec == 0
                || self.prefs.keyboard_idle_timeout_sec != prev_timeout)
                && self.keyboard_idle
            {
                self.keyboard_idle = false;
                if !self.lid_closed {
                    let fade_in = self
                        .profile
                        .keyboard
                        .as_ref()
                        .map(|k| k.fade_in_ms)
                        .unwrap_or(0);
                    let target = self.compute_keyboard_awake_target();
                    self.kbd.set_target(target, fade_in, now_ms);
                }
            }
        }
        self.flush_writes(now_ms)
    }

    /// Read-only ambient light sensor presence (`HasAmbientLight` on
    /// `net.hadess.SensorProxy`), updated even when `auto_brightness == false`.
    pub fn on_als_present(&mut self, present: bool, now_ms: u64) -> Vec<BrightnessWrite> {
        self.sensor_present = Some(present);
        if !present {
            self.awaiting_initial_als = false;
            self.sensor_state = SensorState::Unavailable;
            self.smoothed_mlux = None;
            self.kbd_bright_suppressed = false;
            self.disp.clear_als_tracking();
            self.kbd.clear_als_tracking();
            self.apply_als_fallback(now_ms);
            return self.flush_writes(now_ms);
        }
        Vec::new()
    }

    /// Precedence 5: Ambient light sensor delivered a calibrated millilux reading.
    pub fn on_als_lux_mlux(&mut self, raw_mlux: u64, now_ms: u64) -> Vec<BrightnessWrite> {
        self.sensor_present = Some(true);
        if !self.prefs.auto_brightness {
            return Vec::new();
        }
        self.awaiting_initial_als = false;
        let smoothed = smooth_ema_mlux(
            self.smoothed_mlux,
            raw_mlux,
            self.profile.sampling.als_smoothing_num,
            self.profile.sampling.als_smoothing_den,
        );
        self.smoothed_mlux = Some(smoothed);
        self.sensor_state = SensorState::Ok;
        self.update_keyboard_from_als(smoothed, now_ms);
        self.update_display_from_als(smoothed, now_ms);
        self.flush_writes(now_ms)
    }

    /// Ambient light sensor gave no valid reading within 3 s (keeps listening).
    pub fn on_als_no_data(&mut self, now_ms: u64) -> Vec<BrightnessWrite> {
        self.awaiting_initial_als = false;
        self.sensor_state = SensorState::NoData;
        self.smoothed_mlux = None;
        self.kbd_bright_suppressed = false;
        self.disp.clear_als_tracking();
        self.kbd.clear_als_tracking();
        self.apply_als_fallback(now_ms);
        self.flush_writes(now_ms)
    }

    /// Ambient light sensor service unavailable (absent at startup or lost
    /// during restart). Keeps any previously known `sensor_present` answer so
    /// an open Settings page does not flicker across a `SensorProxy` restart;
    /// if `SensorProxy` never answered at startup, records `Some(false)`.
    pub fn on_als_unavailable(&mut self, now_ms: u64) -> Vec<BrightnessWrite> {
        self.awaiting_initial_als = false;
        if self.sensor_present.is_none() {
            self.sensor_present = Some(false);
        }
        self.sensor_state = SensorState::Unavailable;
        self.smoothed_mlux = None;
        self.kbd_bright_suppressed = false;
        self.disp.clear_als_tracking();
        self.kbd.clear_als_tracking();
        self.apply_als_fallback(now_ms);
        self.flush_writes(now_ms)
    }

    /// Advance active fades and return any hardware writes whose integer raw
    /// step differs from `last_written_raw` (empty when steady or inactive).
    pub fn flush_writes(&mut self, now_ms: u64) -> Vec<BrightnessWrite> {
        let mut writes = Vec::new();
        if let Some(w) = self.kbd.advance_fade(now_ms, self.session_active) {
            writes.push(w);
        }
        if !self.awaiting_initial_als
            && let Some(w) = self.disp.advance_fade(now_ms, self.session_active)
        {
            writes.push(w);
        }
        writes
    }

    fn keyboard_auto_capable(&self) -> bool {
        self.kbd.is_available()
            && self.profile.keyboard.is_some()
            && self.sensor_present == Some(true)
    }

    fn display_auto_capable(&self) -> bool {
        self.disp.is_available()
            && self.profile.display.is_some()
            && self.sensor_present == Some(true)
    }

    fn apply_als_fallback(&mut self, now_ms: u64) {
        let fade = self.profile.display.as_ref().map(|d| d.fade_ms).unwrap_or(0);
        let disp_floor = self.display_min_bps();
        self.disp
            .set_target(self.display_manual_bps.clamp(disp_floor, BPS_MAX), fade, now_ms);
        if !self.lid_closed && !self.keyboard_idle {
            let ramp = self
                .profile
                .keyboard
                .as_ref()
                .map(|k| k.ramp_ms)
                .unwrap_or(0);
            self.kbd.set_target(self.keyboard_manual_bps, ramp, now_ms);
        }
    }

    fn update_keyboard_from_als(&mut self, smoothed_mlux: u64, now_ms: u64) {
        let Some(kbd_cfg) = self.profile.keyboard.clone() else {
            return;
        };

        if self.kbd.override_active {
            match self.kbd.override_anchor_mlux {
                None => {
                    // Key was pressed before first ALS reading or while sensor was away:
                    // anchor hold here without clobbering the user's chosen level.
                    self.kbd.override_anchor_mlux = Some(smoothed_mlux);
                }
                Some(ov_anchor)
                    if policy::should_clear_manual_override(ov_anchor, smoothed_mlux) =>
                {
                    self.kbd.override_active = false;
                    self.kbd.override_anchor_mlux = None;
                    self.kbd.als_anchor_mlux = None;
                }
                Some(_) => {}
            }
        }

        // Bright-room hysteresis cutoff (`bright_off_mlux > bright_on_mlux`).
        let prev_suppressed = self.kbd_bright_suppressed;
        if self.kbd_bright_suppressed {
            if smoothed_mlux <= kbd_cfg.bright_on_mlux {
                self.kbd_bright_suppressed = false;
            }
        } else if smoothed_mlux >= kbd_cfg.bright_off_mlux {
            self.kbd_bright_suppressed = true;
        }
        let bright_flipped = prev_suppressed != self.kbd_bright_suppressed;

        let min_interval = self
            .profile
            .sampling
            .min_change_interval_ms
            .max(MIN_RATE_LIMIT_MS);
        let update_now = match (self.kbd.als_anchor_mlux, self.kbd.last_auto_update_ms) {
            (None, _) => true,
            _ if bright_flipped => true,
            (Some(anchor), Some(last_ms)) => {
                if !exceeds_lux_hysteresis(
                    anchor,
                    smoothed_mlux,
                    self.profile.sampling.lux_hysteresis_pct,
                    self.profile.sampling.lux_hysteresis_min_mlux,
                ) {
                    self.kbd.pending_als_mlux = None;
                    self.kbd.pending_als_deadline_ms = None;
                    false
                } else if now_ms.saturating_sub(last_ms) >= min_interval {
                    true
                } else {
                    self.kbd.pending_als_mlux = Some(smoothed_mlux);
                    self.kbd.pending_als_deadline_ms = Some(last_ms.saturating_add(min_interval));
                    false
                }
            }
            (Some(anchor), None) => exceeds_lux_hysteresis(
                anchor,
                smoothed_mlux,
                self.profile.sampling.lux_hysteresis_pct,
                self.profile.sampling.lux_hysteresis_min_mlux,
            ),
        };

        if update_now {
            self.kbd.als_anchor_mlux = Some(smoothed_mlux);
            self.kbd.last_auto_update_ms = Some(now_ms);
            self.kbd.pending_als_mlux = None;
            self.kbd.pending_als_deadline_ms = None;
            if !self.lid_closed
                && !self.keyboard_idle
                && self.prefs.auto_brightness
                && !self.kbd.override_active
            {
                let target = self.compute_keyboard_auto_target(&kbd_cfg, smoothed_mlux);
                let duration = if bright_flipped {
                    if self.kbd_bright_suppressed {
                        kbd_cfg.fade_out_ms
                    } else {
                        kbd_cfg.fade_in_ms
                    }
                } else {
                    kbd_cfg.ramp_ms
                };
                self.kbd.set_target(target, duration, now_ms);
            }
        }
    }

    fn update_display_from_als(&mut self, smoothed_mlux: u64, now_ms: u64) {
        let Some(disp_cfg) = self.profile.display.clone() else {
            return;
        };

        if self.disp.override_active {
            match self.disp.override_anchor_mlux {
                None => {
                    self.disp.override_anchor_mlux = Some(smoothed_mlux);
                }
                Some(ov_anchor)
                    if policy::should_clear_manual_override(ov_anchor, smoothed_mlux) =>
                {
                    self.disp.override_active = false;
                    self.disp.override_anchor_mlux = None;
                    self.disp.als_anchor_mlux = None;
                }
                Some(_) => {}
            }
        }

        let min_interval = disp_cfg.min_change_interval_ms.max(MIN_RATE_LIMIT_MS);
        let update_now = match (self.disp.als_anchor_mlux, self.disp.last_auto_update_ms) {
            (None, _) => true,
            (Some(anchor), Some(last_ms)) => {
                if !exceeds_lux_hysteresis(
                    anchor,
                    smoothed_mlux,
                    disp_cfg.lux_hysteresis_pct,
                    disp_cfg.lux_hysteresis_min_mlux,
                ) {
                    self.disp.pending_als_mlux = None;
                    self.disp.pending_als_deadline_ms = None;
                    false
                } else if now_ms.saturating_sub(last_ms) >= min_interval {
                    true
                } else {
                    self.disp.pending_als_mlux = Some(smoothed_mlux);
                    self.disp.pending_als_deadline_ms = Some(last_ms.saturating_add(min_interval));
                    false
                }
            }
            (Some(anchor), None) => exceeds_lux_hysteresis(
                anchor,
                smoothed_mlux,
                disp_cfg.lux_hysteresis_pct,
                disp_cfg.lux_hysteresis_min_mlux,
            ),
        };

        if update_now {
            self.disp.als_anchor_mlux = Some(smoothed_mlux);
            self.disp.last_auto_update_ms = Some(now_ms);
            self.disp.pending_als_mlux = None;
            self.disp.pending_als_deadline_ms = None;
            if self.prefs.auto_brightness && !self.disp.override_active {
                let target = self.compute_display_auto_target(&disp_cfg, smoothed_mlux);
                self.disp.set_target(target, disp_cfg.fade_ms, now_ms);
            }
        }
    }

    fn compute_keyboard_auto_target(&self, cfg: &KeyboardCurveConfig, lux_mlux: u64) -> u16 {
        if self.kbd_bright_suppressed {
            return 0;
        }
        let base = evaluate_curve_bps(&cfg.curve, lux_mlux);
        if base > 0 && base < cfg.min_visible_bps {
            cfg.min_visible_bps
        } else {
            base
        }
    }

    fn compute_display_auto_target(&self, cfg: &DisplayCurveConfig, lux_mlux: u64) -> u16 {
        evaluate_curve_bps(&cfg.curve, lux_mlux)
            .clamp(cfg.min_brightness_bps, cfg.max_brightness_bps)
    }

    fn compute_keyboard_awake_target(&self) -> u16 {
        if self.prefs.auto_brightness
            && self.keyboard_auto_capable()
            && self.sensor_state == SensorState::Ok
            && !self.kbd.override_active
            && let Some(ref cfg) = self.profile.keyboard
            && let Some(lux) = self.kbd.als_anchor_mlux.or(self.smoothed_mlux)
        {
            return self.compute_keyboard_auto_target(cfg, lux);
        }
        self.keyboard_manual_bps.min(BPS_MAX)
    }

    fn compute_display_target(&self) -> u16 {
        if self.prefs.auto_brightness
            && self.display_auto_capable()
            && self.sensor_state == SensorState::Ok
            && !self.disp.override_active
            && let Some(ref cfg) = self.profile.display
            && let Some(lux) = self.disp.als_anchor_mlux.or(self.smoothed_mlux)
        {
            return self.compute_display_auto_target(cfg, lux);
        }
        self.display_manual_bps
            .clamp(self.display_min_bps(), BPS_MAX)
    }
}
