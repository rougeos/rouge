# rouge-auto-brightness

Hardware-agnostic keyboard backlight and ambient-light auto-brightness state machine, declarative TOML profile parser, and Apple Silicon hardware curves for Rouge (task T601).

## Session-Owned Architecture

Auto-brightness runs **unprivileged inside the user's session** (placed by `kit-coordinator`), with no dedicated system daemon, no new system UID, no custom system D-Bus service, and zero `/dev/input` access:

- **Brightness writes**: calls `org.freedesktop.login1.Session.SetBrightness("leds", kbd_led_name, raw)` and `SetBrightness("backlight", panel_backlight_name, raw)`. The active session owner already holds permission to adjust seat backlights through `systemd-logind` with zero elevated privileges.
- **Ambient light readings**: consumes illuminance from `net.hadess.SensorProxy` (`iio-sensor-proxy`), already active in the Rouge base image. When the underlying IIO sensor returns `ENODATA` (for example before `apple/aop-als-cal.bin` is staged) or `HasAmbientLight=false`, the state machine enters `AlsStatus::NoData` / `Unavailable` cleanly, emits a single edge-triggered notice (zero log spam), marks `auto_capable = false`, and keeps manual keyboard and display brightness fully functional.
- **Keyboard idle dimming & wake**: driven by Wayland compositor idle notifications (`ext-idle-notify-v1`, via `set_compositor_idle` / `record_activity`) rather than opening `/dev/input/event*`.

## Separation of Concerns (Hardware Profiles vs User Preferences)

Per `apps-coordinator` alignment:

1. **Hardware profiles (`profiles/*.toml`)** hold only machine-specific calibration and ergonomics: Device Tree / DMI `compatibles`, sysfs device names (`kbd_led_name`, `panel_backlight_name`, `als_iio_name`), ALS smoothing/hysteresis/rate-limit parameters, keyboard bright-room hysteresis cutoffs, fade timings, and piecewise-linear lux-to-brightness curves.
   - `profiles/j313.toml` ships the initial M1 MacBook Air (`apple,j313`) profile referencing `kbd_backlight`, `apple-panel-bl`, and `aop-sensors-als`.
2. **Per-user preferences (`UserPreferences`)** live in user state, never in hardware profiles: `keyboard_auto_enabled`, `display_auto_enabled`, `keyboard_idle_timeout_sec`, `keyboard_manual_level_bps`, `display_manual_level_bps`, `keyboard_offset_bps`, `display_offset_bps`, and `manual_adjustment_mode`.
3. **Settings-facing status (`ServiceStatus` / `ChannelStatus`)** exposes:
   - Availability (`available`) and automatic-mode capability (`auto_capable`) separately for keyboard and display.
   - `effective_level_bps` (live smoothed/faded level) separately from `manual_level_bps` and `offset_bps`.

## Safety & Implementation Invariants

- **Zero external crate dependencies** (`[dependencies]` empty in `Cargo.toml`), pure MIT license, zero `unsafe` code, zero subprocesses.
- **Zero floating-point arithmetic**: lux values use exact integer millilux (`u64`, `1 lux = 1000 mlux`) and brightness levels use exact integer basis points (`u16`, `0..=10_000` for `0.00%..=100.00%`). No `NaN`, `Inf`, or subnormal drift is possible.
- **Fail-closed profile loading**: bounded reads (`<= 64 KiB`, `symlink_metadata` + `O_NOFOLLOW`), strict TOML subset rejecting duplicate keys, duplicate table headers, unknown fields, scientific notation, and path traversal in device names; machine matching rejects ambiguous multi-profile claims.
- **Anti-flicker**: integer EMA smoothing, configurable lux hysteresis deadband (`max(pct, min_lux)`), rate-limiting (`min_change_interval_ms`), dedicated keyboard bright-room hysteresis (`bright_on_lux < bright_off_lux`), and time-based smooth fade ramps (40 Hz `FADE_STEP_MS = 25 ms`) emitting hardware writes only when the integer raw value changes.

## Profile Schema (`profiles/*.toml`)

- Top-level: `id`, `model_name`, `compatibles = [...]`
- `[devices]`: optional `kbd_led_name`, `panel_backlight_name`, `als_iio_name` (at least one backlight required)
- `[sampling]`: `poll_interval_ms`, `als_smoothing_num`, `als_smoothing_den`, `lux_hysteresis_pct`, `lux_hysteresis_min_lux`, `min_change_interval_ms`
- `[keyboard]` (optional): `bright_off_lux`, `bright_on_lux`, `default_idle_timeout_sec`, `fade_in_ms`, `fade_out_ms`, `ramp_ms`, `min_visible_pct`, and `[[keyboard.curve]]` (`lux`, `brightness_pct`, 2..=32 points, strictly ascending `lux`)
- `[display]` (optional): `enabled_by_default`, `fade_ms`, `min_brightness_pct` (`>= 1.0%`), `max_brightness_pct`, `lux_hysteresis_pct`, `lux_hysteresis_min_lux`, `min_change_interval_ms`, and `[[display.curve]]` (`lux`, `brightness_pct`, 2..=32 points, strictly ascending `lux`, monotonically non-decreasing `brightness_pct`)

## Open Product & Integration Points

1. **Default manual adjustment behavior** (owner / `apps-coordinator` call): both `ManualAdjustmentMode::TemporaryOverride` (manual key/slider overrides auto until cleared or major ambient shift) and `ManualAdjustmentMode::LastingBias` (manual adjustment records a lasting signed offset on top of the ALS curve) are implemented and tested; choosing which mode is the default UX remains an open product choice.
2. **ALS calibration firmware (`apple/aop-als-cal.bin`)**: on Apple Silicon Macs, `aop-sensors-als` returns `ENODATA` until `apple/aop-als-cal.bin` is staged by `fwextract`. Adding it to `fwextract`'s allowlist is tracked separately under T601 with `os-coordinator` review.
3. **Session host wiring (`kit-coordinator`)**: connecting this crate inside the user session to `org.freedesktop.login1.Session.SetBrightness`, `net.hadess.SensorProxy`, compositor idle notifications, and Settings persistence.
