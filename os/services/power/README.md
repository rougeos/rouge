# rouge-power (`com.rougeos.Power`)

Hardware-agnostic, unprivileged per-user power and brightness session service for Rouge (Stage 1: display backlight and keyboard backlight; future stages: screen-off, lock, sleep, and wake-without-activity re-sleep).

## Scope and Policy (`D300`)

- **Single writer for lights**: runs as the signed-in user, started by `rouge-compositor` from `/usr/share/rouge/shell.d/power.shell` so it receives `ext_idle_notifier_v1` v2 directly.
- **Zero privileges, zero `/sys` writes**: discovers `/sys/class/backlight/*` (ranked by `type`: `firmware` < `platform` < `raw` < other/missing, tie-broken alphabetically) and `/sys/class/leds/*kbd_backlight` read-only (`max_brightness` and initial `brightness`), and performs all hardware writes exclusively through `org.freedesktop.login1.Session.SetBrightness`.
- **Per-maker hardware profiles stay separate**: loads declarative strict whole-number JSON profiles (`*.json`, parsed via `serde_json` with `deny_unknown_fields`, duplicate-key rejection, and monotonic curve validation) from `/usr/share/rouge/variants/*/power` and `/usr/share/rouge/power/profiles`, matching Device Tree `compatible` or DMI `product_name`, with a generic linear fallback on machines without a dedicated profile.
- **Display minimum floor**: display brightness never goes below `profile.display.min_brightness_bps` (or generic `500 bps` = 5% when no profile display section exists), whether from `SetBrightness`, `StepBrightness`, ALS curve, or a saved `state.json`. Keyboard backlight may still reach `0`.
- **One automatic-brightness switch (`auto_brightness`, default `true`)**: governs both display and keyboard together when the ambient light sensor gives readings (`auto_capable == true`). On startup with `auto_brightness == true`, the display holds its current sysfs level until the first calibrated ALS reading arrives or ALS reports unavailable/no_data (or 3 s elapses). With automatic off (or on a machine without a working sensor), brightness keys and the 30-second keyboard idle dimming keep working.
- **Remembered keyboard and display levels per user**: with automatic on, a pressed key holds until ambient light shifts significantly (`>= 50%` and `>= 15 lux`), and the level kept in that person's state file is the one they last set by hand — it is what they get with automatic off, or on a computer without a working light sensor. On first sign-in with no saved state, the initial manual level starts from the hardware's current sysfs level read at startup, or `50%` (`5000 bps`) if unavailable.
- **Pure integer-math state machine (`src/engine.rs`)**: zero floating-point arithmetic, basis points `0..=10000`, integer millilux EMA smoothing, hysteresis deadband, rate limiting (`>= 1200 ms`), bright-room keyboard cutoff, and on-demand 25 ms fade timers that disarm completely when steady (zero periodic wakeups at rest).
- **Strict precedence**:
  1. `Session.Active == false` -> zero hardware writes; waits silently with zero retries until foregrounded, then applies targets once.
  2. `LidClosed == true` -> forces keyboard backlight to `0`; restores on open.
  3. Keyboard input-idle (`ext_idle_notifier_v1` v2 `get_input_idle_notification`, default `30 s`) -> smooth fades keyboard backlight to `0`; first input fades back up immediately.
  4. Manual brightness key or Settings slider -> wins immediately over ALS and holds until ambient light shifts significantly (`>= 50%` and `>= 15 lux`).
  5. Ambient light curve -> applies smoothed lux curve when `auto_brightness && auto_capable`.
- **Non-blocking ambient light sensor (`net.hadess.SensorProxy`)**: never calls `ClaimLight` when `HasAmbientLight == false`; bounds `ClaimLight` + initial valid reading wait to 3 s, calling `ReleaseLight` immediately on timeout/error/no_data with one log line so manual keys and idle dimming stay responsive.

## Varlink Interface (`com.rougeos.Power`)

Socket: `$XDG_RUNTIME_DIR/rouge-power/power` (directory `0700`, socket `0600`).

- `com.rougeos.Power.GetState() -> { display, keyboard, prefs }`
  - `display`, `keyboard`: `{ available, auto_capable, auto_enabled, effective_bps, manual_bps, dimmed, sensor_state }`
  - `prefs`: `{ auto_brightness, keyboard_idle_timeout_sec }`
  - Settings checks `display.auto_capable || keyboard.auto_capable` to decide whether to show the Automatic brightness switch, reads `prefs.auto_brightness` for its confirmed state (treating connection/error failures separately from `false`), and reads `keyboard.available` to tailor its copy when no keyboard backlight exists.
- `com.rougeos.Power.SetBrightness({ target: "display" | "keyboard", level_bps: 0..=10000 }) -> { effective_bps }`
- `com.rougeos.Power.StepBrightness({ target: "display" | "keyboard", delta_bps: -10000..=10000 }) -> { effective_bps }`
- `com.rougeos.Power.SetPreferences({ auto_brightness?: bool, keyboard_idle_timeout_sec?: 0..=3600 }) -> { prefs }`
- `com.rougeos.Power.Subscribe()` (`more: true`): coalescing, rate-limited stream of state snapshots (`>= 100 ms` minimum spacing so 40 Hz fade steps do not flood subscribers).

## Persistence

User preferences (`auto_brightness`, `keyboard_idle_timeout_sec`) and remembered manual brightness levels (`display_manual_bps`, `keyboard_manual_bps`) are persisted strictly in `$XDG_STATE_HOME/rouge-power/state.json` via `rouge_peer::state::{load, save}` (max 4 KiB, versioned schema, atomic write+fsync+rename):

- `SetPreferences` is save-then-reply (memory updated only after save succeeds, cleanly serialized after any in-flight brightness save so disk never moves backward).
- `SetBrightness` and `StepBrightness` apply and reply immediately without blocking on disk `fsync`, flushing pending manual brightness levels on a background blocking thread after 1 s of rest (at most one save in flight) and synchronously before clean shutdown (`SIGTERM`/`SIGINT`).

## Threat List (`os/docs/service.md`)

- **Who can reach each socket.** `$XDG_RUNTIME_DIR/rouge-power/power` lives inside the user's runtime directory (parent folder `0700`, socket `0600`), reachable only by processes running as the same user (and root). A Flatpak app does not see the socket by default; if granted access to the runtime folder, `rouge_peer::caller` identifies it as a Flatpak sandbox (`Sandbox::Flatpak`) and refuses it immediately before reading any byte (`com.rougeos.Power.NotAllowed`). A rootless container sharing `$XDG_RUNTIME_DIR` runs as the person (`Sandbox::None`) and is treated as the person's own process per `rouge-peer`.
- **What the service can do that its caller cannot.** `rouge-power` runs as the unprivileged signed-in user with no capabilities and no set-uid bit. It holds `ext_idle_notifier_v1` v2 access granted only to compositor shell pieces via `WAYLAND_SOCKET` (which it uses solely to dim/restore the keyboard backlight and never exposes as raw idle duration over Varlink; callers only observe `dimmed: bool`), and acts as the single writer to `org.freedesktop.login1.Session.SetBrightness` and `$XDG_STATE_HOME/rouge-power/state.json`.
- **What it reads that the caller controls.**
  - On the Varlink socket: at most one NUL-terminated JSON message per connection, bounded to 4096 bytes and a single 5 s total read deadline. Parsed directly into strict object-only types (`deny_unknown_fields`, duplicate-key rejection, range validation, no generic `serde_json::Value` tree walking). No reply ever echoes caller-supplied text.
  - Through `rouge-peer`: the peer's kernel credentials (`SO_PEERCRED`), pidfd (`SO_PEERPIDFD`), and `/proc/PID/cgroup` verified twice against the pidfd.
  - Never opens any path supplied by a caller. Read-only hardware profile JSON files (`*.json`, `<= 64 KiB`, `O_NOFOLLOW`, symlink rejection) come strictly from image-owned `/usr/share/rouge/variants/*/power` and `/usr/share/rouge/power/profiles`.
  - System-bus D-Bus signals (`PropertiesChanged` from `org.freedesktop.login1` and `net.hadess.SensorProxy`) are filtered both by `sender=` match rules and by verifying `msg.header().sender()` against the unique owner tracked via `GetNameOwner` + `NameOwnerChanged`.
- **Who gets what.** Only unsandboxed processes of the same user (`caller.uid() == geteuid() && caller.is_user_unsandboxed()`) may call any method. Every Flatpak sandbox, every other user, and every process whose identity cannot be proven via pidfd+cgroup receives `com.rougeos.Power.NotAllowed` (sent non-blockingly without waiting on the peer) and is disconnected immediately.
- **When it cannot tell.**
  - Caller identity lookup failure: refused immediately (`com.rougeos.Power.NotAllowed`), connection closed, logged sparingly (1 in 100) to prevent journal flooding.
  - Corrupt, unknown-version, unknown-field, symlinked, or oversized `state.json`: moved atomically to `state.json.unreadable` (without following symlinks) with one log line to stderr, then starts cleanly with default state so brightness keys and idle dimming stay available.
  - `SaveError::NotSaved`: leaves prior in-memory and on-disk state intact and answers `com.rougeos.Power.Failed`.
  - `SaveError::Unsure`: marks the state store permanently broken (no further saves attempted), answers `com.rougeos.Power.Failed`, removes the socket, and exits non-zero so the compositor restarts it cleanly from disk.
  - Missing or slow `net.hadess.SensorProxy`: releases claim after 3 s with one log line and degrades to `sensor_state = "no_data"` / `"unavailable"` while keeping manual controls and idle dimming responsive.
  - Missing `WAYLAND_DISPLAY` / `ext_idle_notifier_v1` v2 or missing `org.freedesktop.login1`: logs once and degrades cleanly without crashing.
- **Limits.** Bounded connection slots via `rouge_peer::Slots` (`16` per UID, `32` total), bounded subscribers (`8` concurrent `Subscribe` streams via semaphore, with immediate EOF disconnect detection releasing permits and slots), 4096-byte message cap, 5 s total read/write deadlines, single-threaded Tokio `current_thread` runtime with zero periodic wakeups at rest, and `#![forbid(unsafe_code)]` across the entire crate.
