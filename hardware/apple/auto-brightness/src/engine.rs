// SPDX-License-Identifier: MIT
//! Pure deterministic auto-brightness and keyboard idle-dimming state machine.
//!
//! Designed for Rouge's zero-privilege session architecture:
//! - Brightness outputs emit `(subsystem, device_name, raw_brightness)` writes
//!   matching `org.freedesktop.login1.Session.SetBrightness`.
//! - Ambient illuminance inputs accept millilux readings (e.g. from
//!   `net.hadess.SensorProxy`) and handle uncalibrated `ENODATA` / missing ALS
//!   gracefully without panicking or spamming notices.
//! - Keyboard activity / idle state integrates with compositor idle
//!   notifications (`set_compositor_idle` / `record_activity`) with zero
//!   `/dev/input` device access.
//! - Machine hardware profiles (`HardwareProfile`) are strictly separated from
//!   per-user runtime preferences (`UserPreferences`).

use crate::profiles::{
    CurvePoint, DisplayCurveConfig, HardwareProfile, KeyboardCurveConfig, BPS_MAX,
};

/// Smooth fade tick cadence (25 ms == 40 Hz).
pub const FADE_STEP_MS: u64 = 25;
/// Ambient shift required to automatically clear a temporary manual override
/// (at least 50% relative change AND at least 15 lux).
pub const OVERRIDE_RESET_LUX_PCT: u16 = 50;
pub const OVERRIDE_RESET_MIN_MLUX: u64 = 15_000;
/// Maximum allowed user-configured keyboard idle timeout (1 hour).
pub const MAX_IDLE_TIMEOUT_SEC: u32 = 3_600;

/// Evaluates a validated piecewise-linear lux-to-brightness curve using exact
/// integer arithmetic (zero floats, zero NaN/Inf).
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Keyboard,
    Display,
}

/// How manual brightness adjustments interact with an enabled auto mode.
///
/// Choosing the default mode is an open product call (see README).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManualAdjustmentMode {
    /// Manual adjustments temporarily override auto-brightness until cleared
    /// explicitly or until ambient light undergoes a major regime shift.
    TemporaryOverride,
    /// Manual adjustments shift a lasting signed bias (`offset_bps`) on top of
    /// the ambient-light curve so auto-brightness continues adapting around the
    /// user's preferred brightness.
    LastingBias,
}

/// Ambient light sensor sample delivered by the session host (e.g. from
/// `net.hadess.SensorProxy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlsReading {
    /// Valid calibrated illuminance in millilux (`1 lux = 1000 mlux`).
    LuxMlux(u64),
    /// Sensor is present but uncalibrated / returning `ENODATA` (for example
    /// before `apple/aop-als-cal.bin` is staged).
    NoData,
    /// No ambient light sensor available on this machine.
    Unavailable,
    /// Transient sensor read failure.
    TransientError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlsStatus {
    Calibrated { raw_mlux: u64, smoothed_mlux: u64 },
    NoData,
    Unavailable,
    TransientError,
}

impl AlsStatus {
    pub fn is_calibrated(&self) -> bool {
        matches!(self, AlsStatus::Calibrated { .. })
    }

    pub fn smoothed_mlux(&self) -> Option<u64> {
        match self {
            AlsStatus::Calibrated { smoothed_mlux, .. } => Some(*smoothed_mlux),
            _ => None,
        }
    }
}

/// Hardware device capabilities probed at session startup (read-only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HardwareCapabilities {
    pub kbd_max_brightness: Option<u32>,
    pub kbd_initial_raw: Option<u32>,
    pub panel_max_brightness: Option<u32>,
    pub panel_initial_raw: Option<u32>,
    pub als_present: bool,
}

/// Per-user runtime preferences (strictly separated from `HardwareProfile`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserPreferences {
    pub keyboard_auto_enabled: bool,
    pub display_auto_enabled: bool,
    /// Idle dimming timeout for keyboard backlight in seconds (`0` disables).
    pub keyboard_idle_timeout_sec: u32,
    pub keyboard_manual_level_bps: u16,
    pub display_manual_level_bps: u16,
    pub keyboard_offset_bps: i32,
    pub display_offset_bps: i32,
    pub manual_adjustment_mode: ManualAdjustmentMode,
}

impl UserPreferences {
    pub fn default_for_profile(
        profile: &HardwareProfile,
        caps: &HardwareCapabilities,
    ) -> Self {
        let kbd_manual = match (caps.kbd_initial_raw, caps.kbd_max_brightness) {
            (Some(raw), Some(max)) if max > 0 => raw_to_bps(raw, max),
            _ => 5_000,
        };
        let disp_manual = match (caps.panel_initial_raw, caps.panel_max_brightness) {
            (Some(raw), Some(max)) if max > 0 => raw_to_bps(raw, max),
            _ => 5_000,
        };
        Self {
            keyboard_auto_enabled: profile.keyboard.is_some(),
            display_auto_enabled: profile
                .display
                .as_ref()
                .map(|d| d.enabled_by_default)
                .unwrap_or(false),
            keyboard_idle_timeout_sec: profile
                .keyboard
                .as_ref()
                .map(|k| k.default_idle_timeout_sec)
                .unwrap_or(30),
            keyboard_manual_level_bps: kbd_manual,
            display_manual_level_bps: disp_manual,
            keyboard_offset_bps: 0,
            display_offset_bps: 0,
            manual_adjustment_mode: ManualAdjustmentMode::TemporaryOverride,
        }
    }

    pub fn sanitized(mut self) -> Self {
        self.keyboard_idle_timeout_sec = self.keyboard_idle_timeout_sec.min(MAX_IDLE_TIMEOUT_SEC);
        self.keyboard_manual_level_bps = self.keyboard_manual_level_bps.min(BPS_MAX);
        self.display_manual_level_bps = self.display_manual_level_bps.min(BPS_MAX);
        let bound = i32::from(BPS_MAX);
        self.keyboard_offset_bps = self.keyboard_offset_bps.clamp(-bound, bound);
        self.display_offset_bps = self.display_offset_bps.clamp(-bound, bound);
        self
    }
}

/// Settings-facing status for one channel (keyboard or display).
///
/// Separates hardware availability, automatic-mode capability, effective live
/// brightness, user manual level, and lasting curve bias offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelStatus {
    pub available: bool,
    pub auto_capable: bool,
    pub auto_enabled: bool,
    pub effective_level_bps: u16,
    pub target_level_bps: u16,
    pub manual_level_bps: u16,
    pub offset_bps: i32,
    pub override_active: bool,
    pub hardware_raw: u32,
    pub hardware_max: u32,
}

/// Complete immutable snapshot exposed to Settings and session UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceStatus {
    pub keyboard: ChannelStatus,
    pub display: ChannelStatus,
    pub als_status: AlsStatus,
    pub keyboard_idle: bool,
    pub keyboard_bright_suppressed: bool,
    pub manual_adjustment_mode: ManualAdjustmentMode,
}

impl ServiceStatus {
    pub fn keyboard_available(&self) -> bool {
        self.keyboard.available
    }
    pub fn keyboard_auto_capable(&self) -> bool {
        self.keyboard.auto_capable
    }
    pub fn display_available(&self) -> bool {
        self.display.available
    }
    pub fn display_auto_capable(&self) -> bool {
        self.display.auto_capable
    }
}

/// Edge-triggered diagnostic notices (never spammed on repeated polls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineNotice {
    AlsNoDataEntered,
    AlsRecovered,
    AlsUnavailable,
    AlsTransientError,
}

/// Hardware write matching `org.freedesktop.login1.Session.SetBrightness`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrightnessWrite {
    pub subsystem: &'static str,
    pub device_name: String,
    pub raw_brightness: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickOutcome {
    pub writes: Vec<BrightnessWrite>,
    pub notices: Vec<EngineNotice>,
    pub next_tick_in_ms: u64,
}

/// Zero-privilege sink implemented by the session daemon (logind `SetBrightness`).
pub trait SessionBrightnessSink {
    fn set_brightness(
        &mut self,
        subsystem: &str,
        name: &str,
        brightness: u32,
    ) -> Result<(), String>;
    fn on_notice(&mut self, notice: EngineNotice);
}

#[derive(Debug, Clone)]
struct ChannelRuntime {
    subsystem: &'static str,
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
    override_active: bool,
    override_anchor_mlux: Option<u64>,
}

impl ChannelRuntime {
    fn new(
        subsystem: &'static str,
        device_name: Option<String>,
        max_brightness: Option<u32>,
        initial_raw: Option<u32>,
        fallback_bps: u16,
        start_ms: u64,
    ) -> Self {
        let max_b = max_brightness.unwrap_or(0);
        let available = device_name.is_some() && max_b > 0;
        let (init_bps, written_raw) = if available {
            match initial_raw {
                Some(raw) => {
                    let clamped = raw.min(max_b);
                    (raw_to_bps(clamped, max_b), Some(clamped))
                }
                None => (fallback_bps.min(BPS_MAX), None),
            }
        } else {
            (0, None)
        };
        Self {
            subsystem,
            device_name,
            max_brightness: max_b,
            current_bps: init_bps,
            fade_start_bps: init_bps,
            fade_target_bps: init_bps,
            fade_start_ms: start_ms,
            fade_duration_ms: 0,
            last_written_raw: written_raw,
            als_anchor_mlux: None,
            last_auto_update_ms: None,
            override_active: false,
            override_anchor_mlux: None,
        }
    }

    fn is_available(&self) -> bool {
        self.device_name.is_some() && self.max_brightness > 0
    }

    fn is_fading(&self) -> bool {
        self.current_bps != self.fade_target_bps
    }

    fn set_target(&mut self, target_bps: u16, duration_ms: u64, now_ms: u64) {
        let target = target_bps.min(BPS_MAX);
        if target == self.fade_target_bps {
            if duration_ms == 0 && self.current_bps != target {
                self.current_bps = target;
                self.fade_start_bps = target;
                self.fade_start_ms = now_ms;
                self.fade_duration_ms = 0;
            }
            return;
        }
        self.fade_start_bps = self.current_bps;
        self.fade_target_bps = target;
        self.fade_start_ms = now_ms;
        self.fade_duration_ms = duration_ms;
        if duration_ms == 0 {
            self.current_bps = target;
        }
    }

    fn advance_fade(&mut self, now_ms: u64) -> Option<BrightnessWrite> {
        if !self.is_available() {
            return None;
        }
        let elapsed = now_ms.saturating_sub(self.fade_start_ms);
        self.current_bps = interpolate_fade_bps(
            self.fade_start_bps,
            self.fade_target_bps,
            elapsed,
            self.fade_duration_ms,
        );
        let raw = bps_to_raw(self.current_bps, self.max_brightness);
        if self.last_written_raw != Some(raw) {
            self.last_written_raw = Some(raw);
            return self.device_name.as_ref().map(|name| BrightnessWrite {
                subsystem: self.subsystem,
                device_name: name.clone(),
                raw_brightness: raw,
            });
        }
        None
    }

    fn hardware_raw(&self) -> u32 {
        self.last_written_raw
            .unwrap_or_else(|| bps_to_raw(self.current_bps, self.max_brightness))
    }
}

pub struct AutoBrightnessEngine {
    profile: HardwareProfile,
    prefs: UserPreferences,
    kbd: ChannelRuntime,
    disp: ChannelRuntime,
    als_status: AlsStatus,
    als_notice_state: Option<AlsNoticeKind>,
    last_activity_ms: u64,
    compositor_idle: bool,
    keyboard_idle: bool,
    kbd_bright_suppressed: bool,
    pending_notices: Vec<EngineNotice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AlsNoticeKind {
    Calibrated,
    NoData,
    Unavailable,
    TransientError,
}

impl AutoBrightnessEngine {
    pub fn new(
        profile: HardwareProfile,
        prefs: UserPreferences,
        caps: HardwareCapabilities,
        start_ms: u64,
    ) -> Result<Self, String> {
        profile.validate()?;
        let prefs = prefs.sanitized();
        let kbd = ChannelRuntime::new(
            "leds",
            profile.devices.kbd_led_name.clone(),
            caps.kbd_max_brightness,
            caps.kbd_initial_raw,
            prefs.keyboard_manual_level_bps,
            start_ms,
        );
        let disp = ChannelRuntime::new(
            "backlight",
            profile.devices.panel_backlight_name.clone(),
            caps.panel_max_brightness,
            caps.panel_initial_raw,
            prefs.display_manual_level_bps,
            start_ms,
        );
        let als_status = if caps.als_present {
            AlsStatus::NoData
        } else {
            AlsStatus::Unavailable
        };
        Ok(Self {
            profile,
            prefs,
            kbd,
            disp,
            als_status,
            als_notice_state: None,
            last_activity_ms: start_ms,
            compositor_idle: false,
            keyboard_idle: false,
            kbd_bright_suppressed: false,
            pending_notices: Vec::new(),
        })
    }

    pub fn profile(&self) -> &HardwareProfile {
        &self.profile
    }

    pub fn preferences(&self) -> &UserPreferences {
        &self.prefs
    }

    /// Record discrete user input activity (wakes keyboard backlight smoothly).
    pub fn record_activity(&mut self, now_ms: u64) {
        self.last_activity_ms = now_ms;
        self.compositor_idle = false;
        if self.keyboard_idle {
            self.keyboard_idle = false;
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

    /// Integrate directly with Wayland compositor idle notifications
    /// (`ext-idle-notify-v1` `idled` / `resumed`).
    pub fn set_compositor_idle(&mut self, idle: bool, now_ms: u64) {
        if idle {
            self.compositor_idle = true;
            if !self.keyboard_idle {
                self.keyboard_idle = true;
                let fade_out = self
                    .profile
                    .keyboard
                    .as_ref()
                    .map(|k| k.fade_out_ms)
                    .unwrap_or(0);
                self.kbd.set_target(0, fade_out, now_ms);
            }
        } else {
            self.record_activity(now_ms);
        }
    }

    /// Enable or disable automatic brightness for a channel.
    pub fn set_auto_enabled(&mut self, channel: Channel, enabled: bool, now_ms: u64) {
        match channel {
            Channel::Keyboard => {
                self.prefs.keyboard_auto_enabled = enabled;
                self.kbd.override_active = false;
                self.kbd.override_anchor_mlux = None;
                if !self.keyboard_idle {
                    let ramp = self.profile.keyboard.as_ref().map(|k| k.ramp_ms).unwrap_or(0);
                    let target = self.compute_keyboard_awake_target();
                    self.kbd.set_target(target, ramp, now_ms);
                }
            }
            Channel::Display => {
                self.prefs.display_auto_enabled = enabled;
                self.disp.override_active = false;
                self.disp.override_anchor_mlux = None;
                let fade = self.profile.display.as_ref().map(|d| d.fade_ms).unwrap_or(0);
                let target = self.compute_display_target();
                self.disp.set_target(target, fade, now_ms);
            }
        }
    }

    /// Set the user's keyboard idle dimming timeout in seconds (`0` disables).
    pub fn set_keyboard_idle_timeout_sec(&mut self, timeout_sec: u32, now_ms: u64) {
        self.prefs.keyboard_idle_timeout_sec = timeout_sec.min(MAX_IDLE_TIMEOUT_SEC);
        if self.prefs.keyboard_idle_timeout_sec == 0 && !self.compositor_idle && self.keyboard_idle {
            self.keyboard_idle = false;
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

    /// Select how manual brightness adjustments behave while auto mode is active.
    pub fn set_manual_adjustment_mode(&mut self, mode: ManualAdjustmentMode, now_ms: u64) {
        self.prefs.manual_adjustment_mode = mode;
        if mode == ManualAdjustmentMode::LastingBias {
            self.kbd.override_active = false;
            self.kbd.override_anchor_mlux = None;
            self.disp.override_active = false;
            self.disp.override_anchor_mlux = None;
            if !self.keyboard_idle {
                let ramp = self.profile.keyboard.as_ref().map(|k| k.ramp_ms).unwrap_or(0);
                let target = self.compute_keyboard_awake_target();
                self.kbd.set_target(target, ramp, now_ms);
            }
            let fade = self.profile.display.as_ref().map(|d| d.fade_ms).unwrap_or(0);
            let target = self.compute_display_target();
            self.disp.set_target(target, fade, now_ms);
        }
    }

    /// Explicitly clear an active temporary manual override so auto resumes.
    pub fn clear_override(&mut self, channel: Channel, now_ms: u64) {
        match channel {
            Channel::Keyboard => {
                self.kbd.override_active = false;
                self.kbd.override_anchor_mlux = None;
                if !self.keyboard_idle {
                    let ramp = self.profile.keyboard.as_ref().map(|k| k.ramp_ms).unwrap_or(0);
                    let target = self.compute_keyboard_awake_target();
                    self.kbd.set_target(target, ramp, now_ms);
                }
            }
            Channel::Display => {
                self.disp.override_active = false;
                self.disp.override_anchor_mlux = None;
                let fade = self.profile.display.as_ref().map(|d| d.fade_ms).unwrap_or(0);
                let target = self.compute_display_target();
                self.disp.set_target(target, fade, now_ms);
            }
        }
    }

    /// Directly set the lasting curve bias offset (`-10_000..=10_000` bps).
    pub fn set_offset(&mut self, channel: Channel, offset_bps: i32, now_ms: u64) {
        let clamped = offset_bps.clamp(-i32::from(BPS_MAX), i32::from(BPS_MAX));
        match channel {
            Channel::Keyboard => {
                self.prefs.keyboard_offset_bps = clamped;
                if !self.keyboard_idle {
                    let target = self.compute_keyboard_awake_target();
                    self.kbd.set_target(target, 0, now_ms);
                }
            }
            Channel::Display => {
                self.prefs.display_offset_bps = clamped;
                let target = self.compute_display_target();
                self.disp.set_target(target, 0, now_ms);
            }
        }
    }

    /// User sets an explicit brightness level (e.g. Settings slider or brightness key).
    ///
    /// Behavior depends on `auto_enabled`, `auto_capable`, and `manual_adjustment_mode`:
    /// - If auto is not actively driving the channel (disabled or ALS uncalibrated):
    ///   updates `manual_level_bps` directly.
    /// - If auto is active and mode is `TemporaryOverride`: updates `manual_level_bps`
    ///   and activates a temporary override until cleared or major lux shift.
    /// - If auto is active and mode is `LastingBias`: adjusts `offset_bps` relative
    ///   to the current ALS curve value while preserving `manual_level_bps`.
    pub fn set_manual_level(&mut self, channel: Channel, level_bps: u16, now_ms: u64) {
        let level = level_bps.min(BPS_MAX);
        match channel {
            Channel::Keyboard => {
                self.last_activity_ms = now_ms;
                self.compositor_idle = false;
                self.keyboard_idle = false;
                let auto_active =
                    self.prefs.keyboard_auto_enabled && self.keyboard_auto_capable();
                if auto_active {
                    match self.prefs.manual_adjustment_mode {
                        ManualAdjustmentMode::TemporaryOverride => {
                            self.prefs.keyboard_manual_level_bps = level;
                            self.kbd.override_active = true;
                            self.kbd.override_anchor_mlux = self.als_status.smoothed_mlux();
                            self.kbd.set_target(level, 0, now_ms);
                        }
                        ManualAdjustmentMode::LastingBias => {
                            let base = self.keyboard_base_curve_bps();
                            let bias = (i32::from(level) - i32::from(base))
                                .clamp(-i32::from(BPS_MAX), i32::from(BPS_MAX));
                            self.prefs.keyboard_offset_bps = bias;
                            let target = self.compute_keyboard_awake_target();
                            self.kbd.set_target(target, 0, now_ms);
                        }
                    }
                } else {
                    self.prefs.keyboard_manual_level_bps = level;
                    self.kbd.override_active = false;
                    self.kbd.override_anchor_mlux = None;
                    self.kbd.set_target(level, 0, now_ms);
                }
            }
            Channel::Display => {
                let auto_active =
                    self.prefs.display_auto_enabled && self.display_auto_capable();
                if auto_active {
                    match self.prefs.manual_adjustment_mode {
                        ManualAdjustmentMode::TemporaryOverride => {
                            self.prefs.display_manual_level_bps = level;
                            self.disp.override_active = true;
                            self.disp.override_anchor_mlux = self.als_status.smoothed_mlux();
                            self.disp.set_target(level, 0, now_ms);
                        }
                        ManualAdjustmentMode::LastingBias => {
                            let base = self.display_base_curve_bps();
                            let bias = (i32::from(level) - i32::from(base))
                                .clamp(-i32::from(BPS_MAX), i32::from(BPS_MAX));
                            self.prefs.display_offset_bps = bias;
                            let target = self.compute_display_target();
                            self.disp.set_target(target, 0, now_ms);
                        }
                    }
                } else {
                    self.prefs.display_manual_level_bps = level;
                    self.disp.override_active = false;
                    self.disp.override_anchor_mlux = None;
                    self.disp.set_target(level, 0, now_ms);
                }
            }
        }
    }

    /// Relative brightness step (e.g. hardware brightness up/down keys).
    pub fn adjust_level(&mut self, channel: Channel, delta_bps: i32, now_ms: u64) {
        let current = match channel {
            Channel::Keyboard => {
                if self.keyboard_idle {
                    self.compute_keyboard_awake_target()
                } else {
                    self.kbd.fade_target_bps
                }
            }
            Channel::Display => self.disp.fade_target_bps,
        };
        let next = (i32::from(current) + delta_bps).clamp(0, i32::from(BPS_MAX)) as u16;
        self.set_manual_level(channel, next, now_ms);
    }

    /// Advance the state machine to `now_ms`, optionally feeding a new ALS reading.
    pub fn tick(&mut self, now_ms: u64, als_reading: Option<AlsReading>) -> TickOutcome {
        if let Some(reading) = als_reading {
            self.ingest_als(reading, now_ms);
        }

        // Update keyboard idle dimming timer.
        if self.prefs.keyboard_idle_timeout_sec > 0 && !self.keyboard_idle {
            let timeout_ms = u64::from(self.prefs.keyboard_idle_timeout_sec) * 1_000;
            if now_ms.saturating_sub(self.last_activity_ms) >= timeout_ms {
                self.keyboard_idle = true;
                let fade_out = self
                    .profile
                    .keyboard
                    .as_ref()
                    .map(|k| k.fade_out_ms)
                    .unwrap_or(0);
                self.kbd.set_target(0, fade_out, now_ms);
            }
        }

        let mut writes = Vec::new();
        if let Some(w) = self.kbd.advance_fade(now_ms) {
            writes.push(w);
        }
        if let Some(w) = self.disp.advance_fade(now_ms) {
            writes.push(w);
        }

        let notices = std::mem::take(&mut self.pending_notices);
        let next_tick_in_ms = self.next_tick_delay_ms(now_ms);
        TickOutcome {
            writes,
            notices,
            next_tick_in_ms,
        }
    }

    /// Convenience helper for a session daemon: ticks the engine and dispatches
    /// writes and edge-triggered notices to `SessionBrightnessSink`.
    pub fn apply_tick<S: SessionBrightnessSink>(
        &mut self,
        now_ms: u64,
        als_reading: Option<AlsReading>,
        sink: &mut S,
    ) -> Result<u64, String> {
        let outcome = self.tick(now_ms, als_reading);
        for notice in outcome.notices {
            sink.on_notice(notice);
        }
        for write in outcome.writes {
            sink.set_brightness(write.subsystem, &write.device_name, write.raw_brightness)?;
        }
        Ok(outcome.next_tick_in_ms)
    }

    /// Current Settings-facing status snapshot.
    pub fn status(&self) -> ServiceStatus {
        ServiceStatus {
            keyboard: ChannelStatus {
                available: self.kbd.is_available(),
                auto_capable: self.keyboard_auto_capable(),
                auto_enabled: self.prefs.keyboard_auto_enabled,
                effective_level_bps: self.kbd.current_bps,
                target_level_bps: self.kbd.fade_target_bps,
                manual_level_bps: self.prefs.keyboard_manual_level_bps,
                offset_bps: self.prefs.keyboard_offset_bps,
                override_active: self.kbd.override_active,
                hardware_raw: self.kbd.hardware_raw(),
                hardware_max: self.kbd.max_brightness,
            },
            display: ChannelStatus {
                available: self.disp.is_available(),
                auto_capable: self.display_auto_capable(),
                auto_enabled: self.prefs.display_auto_enabled,
                effective_level_bps: self.disp.current_bps,
                target_level_bps: self.disp.fade_target_bps,
                manual_level_bps: self.prefs.display_manual_level_bps,
                offset_bps: self.prefs.display_offset_bps,
                override_active: self.disp.override_active,
                hardware_raw: self.disp.hardware_raw(),
                hardware_max: self.disp.max_brightness,
            },
            als_status: self.als_status,
            keyboard_idle: self.keyboard_idle,
            keyboard_bright_suppressed: self.kbd_bright_suppressed,
            manual_adjustment_mode: self.prefs.manual_adjustment_mode,
        }
    }

    fn keyboard_auto_capable(&self) -> bool {
        self.kbd.is_available()
            && self.profile.keyboard.is_some()
            && self.als_status.is_calibrated()
    }

    fn display_auto_capable(&self) -> bool {
        self.disp.is_available()
            && self.profile.display.is_some()
            && self.als_status.is_calibrated()
    }

    fn emit_als_notice(&mut self, next: AlsNoticeKind) {
        if self.als_notice_state == Some(next) {
            return;
        }
        let prev = self.als_notice_state;
        self.als_notice_state = Some(next);
        match next {
            AlsNoticeKind::NoData => self.pending_notices.push(EngineNotice::AlsNoDataEntered),
            AlsNoticeKind::Unavailable => self.pending_notices.push(EngineNotice::AlsUnavailable),
            AlsNoticeKind::TransientError => {
                self.pending_notices.push(EngineNotice::AlsTransientError)
            }
            AlsNoticeKind::Calibrated => {
                if matches!(
                    prev,
                    Some(AlsNoticeKind::NoData | AlsNoticeKind::TransientError | AlsNoticeKind::Unavailable)
                ) {
                    self.pending_notices.push(EngineNotice::AlsRecovered);
                }
            }
        }
    }

    fn ingest_als(&mut self, reading: AlsReading, now_ms: u64) {
        match reading {
            AlsReading::NoData => {
                self.als_status = AlsStatus::NoData;
                self.emit_als_notice(AlsNoticeKind::NoData);
                self.apply_als_fallback(now_ms);
            }
            AlsReading::Unavailable => {
                self.als_status = AlsStatus::Unavailable;
                self.emit_als_notice(AlsNoticeKind::Unavailable);
                self.apply_als_fallback(now_ms);
            }
            AlsReading::TransientError => {
                self.als_status = AlsStatus::TransientError;
                self.emit_als_notice(AlsNoticeKind::TransientError);
                self.apply_als_fallback(now_ms);
            }
            AlsReading::LuxMlux(raw_mlux) => {
                let prev_smoothed = self.als_status.smoothed_mlux();
                let smoothed = smooth_ema_mlux(
                    prev_smoothed,
                    raw_mlux,
                    self.profile.sampling.als_smoothing_num,
                    self.profile.sampling.als_smoothing_den,
                );
                self.als_status = AlsStatus::Calibrated {
                    raw_mlux,
                    smoothed_mlux: smoothed,
                };
                self.emit_als_notice(AlsNoticeKind::Calibrated);
                self.update_keyboard_from_als(smoothed, now_ms);
                self.update_display_from_als(smoothed, now_ms);
            }
        }
    }

    fn apply_als_fallback(&mut self, now_ms: u64) {
        // When ALS has ENODATA / is unavailable, keep manual keyboard backlight
        // functional (preserving idle dimming) and leave display untouched.
        if !self.keyboard_idle {
            let ramp = self.profile.keyboard.as_ref().map(|k| k.ramp_ms).unwrap_or(0);
            self.kbd
                .set_target(self.prefs.keyboard_manual_level_bps, ramp, now_ms);
        }
    }

    fn update_keyboard_from_als(&mut self, smoothed_mlux: u64, now_ms: u64) {
        let Some(kbd_cfg) = self.profile.keyboard.clone() else {
            return;
        };

        // Check whether a temporary override should clear due to a major ambient shift.
        if self.kbd.override_active {
            if let Some(ov_anchor) = self.kbd.override_anchor_mlux {
                if exceeds_lux_hysteresis(
                    ov_anchor,
                    smoothed_mlux,
                    OVERRIDE_RESET_LUX_PCT,
                    OVERRIDE_RESET_MIN_MLUX,
                ) {
                    self.kbd.override_active = false;
                    self.kbd.override_anchor_mlux = None;
                    self.kbd.als_anchor_mlux = None;
                }
            }
        }

        // Bright-room hysteresis cutoff.
        let prev_suppressed = self.kbd_bright_suppressed;
        if self.kbd_bright_suppressed {
            if smoothed_mlux <= kbd_cfg.bright_on_mlux {
                self.kbd_bright_suppressed = false;
            }
        } else if smoothed_mlux >= kbd_cfg.bright_off_mlux {
            self.kbd_bright_suppressed = true;
        }
        let bright_flipped = prev_suppressed != self.kbd_bright_suppressed;

        let should_update = match (self.kbd.als_anchor_mlux, self.kbd.last_auto_update_ms) {
            (None, _) => true,
            _ if bright_flipped => true,
            (Some(anchor), Some(last_ms)) => {
                now_ms.saturating_sub(last_ms) >= self.profile.sampling.min_change_interval_ms
                    && exceeds_lux_hysteresis(
                        anchor,
                        smoothed_mlux,
                        self.profile.sampling.lux_hysteresis_pct,
                        self.profile.sampling.lux_hysteresis_min_mlux,
                    )
            }
            (Some(anchor), None) => exceeds_lux_hysteresis(
                anchor,
                smoothed_mlux,
                self.profile.sampling.lux_hysteresis_pct,
                self.profile.sampling.lux_hysteresis_min_mlux,
            ),
        };

        if should_update {
            self.kbd.als_anchor_mlux = Some(smoothed_mlux);
            self.kbd.last_auto_update_ms = Some(now_ms);
            if !self.keyboard_idle && self.prefs.keyboard_auto_enabled && !self.kbd.override_active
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
            if let Some(ov_anchor) = self.disp.override_anchor_mlux {
                if exceeds_lux_hysteresis(
                    ov_anchor,
                    smoothed_mlux,
                    OVERRIDE_RESET_LUX_PCT,
                    OVERRIDE_RESET_MIN_MLUX,
                ) {
                    self.disp.override_active = false;
                    self.disp.override_anchor_mlux = None;
                    self.disp.als_anchor_mlux = None;
                }
            }
        }

        let should_update = match (self.disp.als_anchor_mlux, self.disp.last_auto_update_ms) {
            (None, _) => true,
            (Some(anchor), Some(last_ms)) => {
                now_ms.saturating_sub(last_ms) >= disp_cfg.min_change_interval_ms
                    && exceeds_lux_hysteresis(
                        anchor,
                        smoothed_mlux,
                        disp_cfg.lux_hysteresis_pct,
                        disp_cfg.lux_hysteresis_min_mlux,
                    )
            }
            (Some(anchor), None) => exceeds_lux_hysteresis(
                anchor,
                smoothed_mlux,
                disp_cfg.lux_hysteresis_pct,
                disp_cfg.lux_hysteresis_min_mlux,
            ),
        };

        if should_update {
            self.disp.als_anchor_mlux = Some(smoothed_mlux);
            self.disp.last_auto_update_ms = Some(now_ms);
            if self.prefs.display_auto_enabled && !self.disp.override_active {
                let target = self.compute_display_auto_target(&disp_cfg, smoothed_mlux);
                self.disp.set_target(target, disp_cfg.fade_ms, now_ms);
            }
        }
    }

    fn keyboard_base_curve_bps(&self) -> u16 {
        let Some(ref kbd_cfg) = self.profile.keyboard else {
            return 0;
        };
        if self.kbd_bright_suppressed {
            return 0;
        }
        let lux = self
            .kbd
            .als_anchor_mlux
            .or_else(|| self.als_status.smoothed_mlux())
            .unwrap_or(0);
        evaluate_curve_bps(&kbd_cfg.curve, lux)
    }

    fn display_base_curve_bps(&self) -> u16 {
        let Some(ref disp_cfg) = self.profile.display else {
            return self.prefs.display_manual_level_bps;
        };
        let lux = self
            .disp
            .als_anchor_mlux
            .or_else(|| self.als_status.smoothed_mlux())
            .unwrap_or(0);
        evaluate_curve_bps(&disp_cfg.curve, lux)
    }

    fn compute_keyboard_auto_target(&self, cfg: &KeyboardCurveConfig, lux_mlux: u64) -> u16 {
        if self.kbd_bright_suppressed {
            return 0;
        }
        let base = evaluate_curve_bps(&cfg.curve, lux_mlux);
        let adjusted = match self.prefs.manual_adjustment_mode {
            ManualAdjustmentMode::LastingBias => {
                (i32::from(base) + self.prefs.keyboard_offset_bps)
                    .clamp(0, i32::from(BPS_MAX)) as u16
            }
            ManualAdjustmentMode::TemporaryOverride => base,
        };
        if adjusted > 0 && adjusted < cfg.min_visible_bps {
            cfg.min_visible_bps
        } else {
            adjusted
        }
    }

    fn compute_display_auto_target(&self, cfg: &DisplayCurveConfig, lux_mlux: u64) -> u16 {
        let base = evaluate_curve_bps(&cfg.curve, lux_mlux);
        let adjusted = match self.prefs.manual_adjustment_mode {
            ManualAdjustmentMode::LastingBias => (i32::from(base) + self.prefs.display_offset_bps)
                .clamp(
                    i32::from(cfg.min_brightness_bps),
                    i32::from(cfg.max_brightness_bps),
                ) as u16,
            ManualAdjustmentMode::TemporaryOverride => {
                base.clamp(cfg.min_brightness_bps, cfg.max_brightness_bps)
            }
        };
        adjusted
    }

    fn compute_keyboard_awake_target(&self) -> u16 {
        if self.prefs.keyboard_auto_enabled
            && self.keyboard_auto_capable()
            && !self.kbd.override_active
        {
            if let Some(ref cfg) = self.profile.keyboard {
                let lux = self
                    .kbd
                    .als_anchor_mlux
                    .or_else(|| self.als_status.smoothed_mlux())
                    .unwrap_or(0);
                return self.compute_keyboard_auto_target(cfg, lux);
            }
        }
        self.prefs.keyboard_manual_level_bps.min(BPS_MAX)
    }

    fn compute_display_target(&self) -> u16 {
        if self.prefs.display_auto_enabled
            && self.display_auto_capable()
            && !self.disp.override_active
        {
            if let Some(ref cfg) = self.profile.display {
                let lux = self
                    .disp
                    .als_anchor_mlux
                    .or_else(|| self.als_status.smoothed_mlux())
                    .unwrap_or(0);
                return self.compute_display_auto_target(cfg, lux);
            }
        }
        self.prefs.display_manual_level_bps.min(BPS_MAX)
    }

    fn next_tick_delay_ms(&self, now_ms: u64) -> u64 {
        if self.kbd.is_fading() || self.disp.is_fading() {
            return FADE_STEP_MS;
        }
        let mut delay = self.profile.sampling.poll_interval_ms;
        if self.prefs.keyboard_idle_timeout_sec > 0 && !self.keyboard_idle {
            let timeout_ms = u64::from(self.prefs.keyboard_idle_timeout_sec) * 1_000;
            let elapsed = now_ms.saturating_sub(self.last_activity_ms);
            let rem = timeout_ms.saturating_sub(elapsed).max(1);
            delay = delay.min(rem);
        }
        delay
    }
}
