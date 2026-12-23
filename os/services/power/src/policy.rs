// SPDX-License-Identifier: MIT
//! Isolated policy defaults and manual-key-while-auto behavior for `T601`.
//!
//! NOTE (pending owner decision on T601):
//! This module isolates the single open product decision for Stage 1:
//!   1. Default user preferences (`display_auto`, `keyboard_auto`,
//!      `keyboard_idle_timeout_sec`).
//!   2. Single behavior when the user presses a brightness key or moves a
//!      Settings slider while automatic brightness is active.
//!
//! Until `T601` is answered by the owner, this uses `T601` lean option 1:
//! - `display_auto = false`
//! - `keyboard_auto = true`
//! - `keyboard_idle_timeout_sec = 30`
//! - Manual adjustment while auto is active acts as a temporary override that
//!   clears automatically once ambient light undergoes a major shift
//!   (>= 50% relative shift and >= 15 lux).
//!
//! By design, neither `manual_mode` nor `offset_bps` is exposed in Varlink or
//! persisted in `state.json`. Only the single finalized policy lives here.

use serde::{Deserialize, Serialize};

use crate::engine::{exceeds_lux_hysteresis, raw_to_bps};
use crate::profiles::BPS_MAX;

/// Maximum user-configured keyboard idle timeout (1 hour).
pub const MAX_IDLE_TIMEOUT_SEC: u32 = 3_600;

/// Default preferences (T601 lean option 1; finalized when T601 is answered).
pub const DEFAULT_DISPLAY_AUTO: bool = false;
pub const DEFAULT_KEYBOARD_AUTO: bool = true;
pub const DEFAULT_KEYBOARD_IDLE_TIMEOUT_SEC: u32 = 30;
pub const DEFAULT_MANUAL_BPS: u16 = 5_000;

/// Ambient illuminance shift required to clear a temporary manual override
/// (T601 lean option 1: at least max(50% of anchor, 15 lux)).
pub const OVERRIDE_RESET_LUX_PCT: u16 = 50;
pub const OVERRIDE_RESET_MIN_MLUX: u64 = 15_000;

/// Per-user Stage 1 preferences exposed over Varlink and persisted in `state.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub display_auto: bool,
    pub keyboard_auto: bool,
    pub keyboard_idle_timeout_sec: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            display_auto: DEFAULT_DISPLAY_AUTO,
            keyboard_auto: DEFAULT_KEYBOARD_AUTO,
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

/// Choose the initial manual brightness level in basis points from read-only
/// sysfs state, falling back to `DEFAULT_MANUAL_BPS` when unavailable.
pub fn initial_manual_bps(initial_raw: Option<u32>, max_brightness: Option<u32>) -> u16 {
    match (initial_raw, max_brightness) {
        (Some(raw), Some(max)) if max > 0 => raw_to_bps(raw, max).min(BPS_MAX),
        _ => DEFAULT_MANUAL_BPS,
    }
}

/// Whether a temporary manual override anchored at `anchor_mlux` should clear
/// automatically at the new smoothed illuminance `current_mlux`.
///
/// Isolated here so finalizing `T601` touches this policy module alone.
pub fn should_clear_manual_override(anchor_mlux: u64, current_mlux: u64) -> bool {
    exceeds_lux_hysteresis(
        anchor_mlux,
        current_mlux,
        OVERRIDE_RESET_LUX_PCT,
        OVERRIDE_RESET_MIN_MLUX,
    )
}
