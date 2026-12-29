// SPDX-License-Identifier: GPL-3.0-only
//! Finalized Stage 1 brightness and dimming policy (`D300`, `T601`).
//!
//! Owner decision (`D300`, 2026-12-24):
//! - One automatic-brightness switch (`auto_brightness`) governs both display
//!   and keyboard together, ON by default (`true`) when the ambient light
//!   sensor gives readings.
//! - Pressing a brightness key (or moving a slider) while automatic brightness
//!   is on holds the chosen level until ambient light shifts significantly
//!   (`>= 50%` relative shift and `>= 15 lux`), then automatic gently resumes.
//! - Each person's last manual keyboard (and display) level is remembered in
//!   their own state file (`$XDG_STATE_HOME/rouge-power/state.json`) and used
//!   when automatic brightness is off or on a machine without a working sensor.
//!   On first sign-in with no saved state, the initial manual level starts from
//!   the hardware's current read-only sysfs level, or `50%` (`5000 bps`) if
//!   unavailable.
//! - Keyboard backlight dims to off after 30 seconds of no input and wakes
//!   immediately on the first key or touch, whether automatic brightness is on
//!   or off.
//!
//! By design, neither `manual_mode` nor `offset_bps` is exposed in Varlink or
//! persisted in `state.json`. Only this single finalized policy lives here.

use serde::{Deserialize, Serialize};

use crate::engine::{exceeds_lux_hysteresis, raw_to_bps};
use crate::profiles::BPS_MAX;

/// Maximum user-configured keyboard idle timeout (1 hour).
pub const MAX_IDLE_TIMEOUT_SEC: u32 = 3_600;

/// Finalized Stage 1 defaults (`D300`).
pub const DEFAULT_AUTO_BRIGHTNESS: bool = true;
pub const DEFAULT_KEYBOARD_IDLE_TIMEOUT_SEC: u32 = 30;
pub const DEFAULT_MANUAL_BPS: u16 = 5_000;

/// Ambient illuminance shift required to clear a temporary manual override
/// (`D300`: at least `max(50% of anchor, 15 lux)`).
pub const OVERRIDE_RESET_LUX_PCT: u16 = 50;
pub const OVERRIDE_RESET_MIN_MLUX: u64 = 15_000;

/// Per-user Stage 1 preferences exposed over Varlink and persisted in `state.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub auto_brightness: bool,
    pub keyboard_idle_timeout_sec: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            auto_brightness: DEFAULT_AUTO_BRIGHTNESS,
            keyboard_idle_timeout_sec: DEFAULT_KEYBOARD_IDLE_TIMEOUT_SEC,
        }
    }
}

impl Preferences {
    pub fn sanitized(mut self) -> Self {
        self.keyboard_idle_timeout_sec = self.keyboard_idle_timeout_sec.min(MAX_IDLE_TIMEOUT_SEC);
        self
    }
}

/// Choose the first-sign-in manual brightness level in basis points from
/// read-only sysfs state, falling back to `DEFAULT_MANUAL_BPS` (`50%`) when
/// unavailable.
pub fn initial_manual_bps(initial_raw: Option<u32>, max_brightness: Option<u32>) -> u16 {
    match (initial_raw, max_brightness) {
        (Some(raw), Some(max)) if max > 0 => raw_to_bps(raw, max).min(BPS_MAX),
        _ => DEFAULT_MANUAL_BPS,
    }
}

/// Whether a temporary manual override anchored at `anchor_mlux` should clear
/// automatically at the new smoothed illuminance `current_mlux`.
pub fn should_clear_manual_override(anchor_mlux: u64, current_mlux: u64) -> bool {
    exceeds_lux_hysteresis(
        anchor_mlux,
        current_mlux,
        OVERRIDE_RESET_LUX_PCT,
        OVERRIDE_RESET_MIN_MLUX,
    )
}
