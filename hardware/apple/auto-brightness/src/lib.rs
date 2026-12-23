// SPDX-License-Identifier: MIT
//! `rouge-auto-brightness` — Hardware-agnostic keyboard backlight and
//! ambient-light auto-brightness state machine and declarative profile parser.
//!
//! Pure MIT, zero external crate dependencies, zero floating-point arithmetic.
//! Designed to run unprivileged inside the user's session, driving
//! `org.freedesktop.login1.Session.SetBrightness`, consuming illuminance from
//! `net.hadess.SensorProxy` (`iio-sensor-proxy`), and observing activity/idle
//! via compositor idle notifications.

pub mod engine;
pub mod profiles;
pub mod toml;

pub use engine::{
    bps_to_raw, evaluate_curve_bps, exceeds_lux_hysteresis, interpolate_fade_bps, raw_to_bps,
    smooth_ema_mlux, AlsReading, AlsStatus, AutoBrightnessEngine, BrightnessWrite, Channel,
    ChannelStatus, EngineNotice, HardwareCapabilities, ManualAdjustmentMode, ServiceStatus,
    SessionBrightnessSink, TickOutcome, UserPreferences, FADE_STEP_MS, MAX_IDLE_TIMEOUT_SEC,
    OVERRIDE_RESET_LUX_PCT, OVERRIDE_RESET_MIN_MLUX,
};
pub use profiles::{
    collect_default_profile_dirs, default_profile_dirs, load_profiles_from_dirs, match_profile,
    parse_dt_compatible_bytes, read_machine_ids_from, read_regular_file_bounded,
    read_system_machine_ids, validate_sysfs_name, CurvePoint, DeviceNames, DisplayCurveConfig,
    HardwareProfile, KeyboardCurveConfig, SamplingConfig, BPS_MAX, DEFAULT_PROFILES_DIR,
    DEFAULT_VARIANTS_ROOT, MAX_CURVE_POINTS, MAX_DMI_BYTES, MAX_DT_BYTES, MAX_PROFILE_BYTES,
    MAX_SYSFS_NAME_LEN, MLUX_PER_LUX,
};
pub use toml::{parse_fixed_u64, ParseError, TomlTable, TomlValue, MAX_TOML_BYTES};
