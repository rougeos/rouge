# rouge-power (`com.rougeos.Power`)

Hardware-agnostic, unprivileged per-user power and brightness session service for Rouge (Stage 1: display backlight and keyboard backlight; future stages: screen-off, lock, sleep, and wake-without-activity re-sleep).

## Scope and Policy (`D300`)

- **Single writer for lights**: runs as the signed-in user, started by `rouge-compositor` from `/usr/share/rouge/shell.d/rouge-power.shell` so it receives `ext_idle_notifier_v1` v2 directly. A single-instance `flock` lock file (`$XDG_RUNTIME_DIR/rouge-power/lock`, `0600`) ensures only one instance binds and removes the Varlink socket; a second instance waits up to 2 s and exits non-zero without touching the running socket.
- **Event-only main loop**: owns `PowerEngine` and never blocks on D-Bus or disk I/O. Startup binds the Varlink socket immediately without waiting on `login1`, `SensorProxy`, or Wayland:
  - **`login1` writer task (`src/logind.rs`)**: owns the `org.freedesktop.login1` D-Bus connection, receives desired targets via a `watch` slot (coalescing rapid steps), reports write outcomes (`Written`, `EnteredInactive`, `Failed`) over `mpsc`, and watches `NameOwnerChanged` to survive missing-at-startup or restarting `login1`.
  - **Saver thread (`src/state.rs`)**: runs one save at a time on a plain `std::thread` (never `spawn_blocking`), knowing only the newest desired `PersistedState`. `SetPreferences` applies in memory immediately and makes saving due now, replying once the save finishes while keys and events keep flowing. Brightness steps apply immediately and debounce-save after 1 s (unless already due sooner).
  - **Wayland idle thread (`src/wayland.rs`)**: spawned on a plain `std::thread` only when a keyboard backlight exists, receiving timeout changes via `watch` and emitting `Resumed` on disconnect so the keyboard never stays stuck dark.
  - **Bounded shutdown**: `runtime.shutdown_timeout(2s)` guarantees a hung disk or compositor never hangs exit forever.
- **Zero privileges, zero `/sys` writes**: discovers `/sys/class/backlight/*` (ranked by `type`: `firmware` < `platform` < `raw` < other/missing, tie-broken alphabetically) and `/sys/class/leds/*kbd_backlight` read-only (`max_brightness` and initial `brightness`), and performs all hardware writes exclusively through `org.freedesktop.login1.Session.SetBrightness`.
- **Per-maker hardware profiles stay separate**: loads declarative strict whole-number JSON profiles (`*.json`, parsed via `serde_json` with `deny_unknown_fields`, duplicate-key rejection, and monotonic curve validation) from `/usr/share/rouge/variants/*/power` and `/usr/share/rouge/power/profiles`, skipping any single bad file with one log line at runtime while build tests validate every shipped profile strictly.
- **Display minimum floor**: display brightness never goes below `profile.display.min_brightness_bps` (or generic `500 bps` = 5% when no profile display section exists), and `display_bps_to_raw` rounds up at the floor so raw hardware brightness is always `>= 1` and `>= ceil(floor_bps * max_brightness / 10_000)`. If sysfs starts at `0` or under floor, the floor is written immediately at startup rather than held. Keyboard backlight may still reach `0`.
- **One automatic-brightness switch (`auto_brightness`, default `true`)**: governs both display and keyboard together when the ambient light sensor gives readings (`auto_capable == true`). On startup with `auto_brightness == true` and a display curve (and panel at or above floor), the display holds its initial sysfs level until the first reading, `NoData`/`Unavailable`, or 3 s. Turning `auto_brightness` off keeps lights at their current levels (updating remembered manual levels) and clears ALS history so later re-enabling starts fresh.
- **Remembered keyboard and display levels per user**: with automatic on, a pressed key (including before the first ALS reading or while the sensor is away) holds until ambient light shifts significantly (`>= 50%` and `>= 15 lux`), and the level kept in that person's state file is the one they last set by hand.
- **Pure integer-math state machine (`src/engine.rs`)**: zero floating-point arithmetic, basis points `0..=10000`, integer millilux EMA smoothing, hysteresis deadband, rate limiting (`>= 1200 ms`, retaining pending readings for one deadline), bright-room keyboard cutoff, and on-demand 25 ms fade timers that disarm completely when steady.
- **Strict precedence**:
  1. `Session.Active == false` -> zero hardware writes; waits silently with zero retries until foregrounded, then applies targets once.
  2. `LidClosed == true` -> forces keyboard backlight to `0`; restores on open.
  3. Keyboard input-idle (`ext_idle_notifier_v1` v2 `get_input_idle_notification`, default `30 s`) -> smooth fades keyboard backlight to `0`; first input fades back up immediately.
  4. Manual brightness key or Settings slider -> wins immediately over ALS and holds until ambient light shifts significantly (`>= 50%` and `>= 15 lux`).
  5. Ambient light curve -> applies smoothed lux curve when `auto_brightness && auto_capable`.
- **Non-blocking ambient light sensor (`net.hadess.SensorProxy`)**: never calls `ClaimLight` while `auto_brightness == false`, no light has a curve, or `HasAmbientLight == false`. Keeps the claim alive as long as `SensorProxy` stays on the bus: after 3 s with no reading `> 0`, emits `NoData` once (restoring manual level) and keeps listening; the first reading `> 0` starts automatic, and later `0` lux readings apply normally. On shutdown, the claim is released automatically by `iio-sensor-proxy` when the D-Bus connection closes (no explicit `ReleaseLight` call).

## Varlink Interface (`com.rougeos.Power`)

Formal Varlink IDL: [`com.rougeos.Power.varlink`](com.rougeos.Power.varlink).
Socket: `$XDG_RUNTIME_DIR/rouge-power/power` (directory `0700`, lock `0600`, socket `0600`).

- `com.rougeos.Power.GetState() -> { display, keyboard, prefs, auto_brightness_capable }`
  - `display`, `keyboard`: `{ available, auto_capable, auto_enabled, effective_bps, manual_bps, dimmed, sensor_state }`
  - `prefs`: `{ auto_brightness, keyboard_idle_timeout_sec }`
  - `auto_brightness_capable`: `bool | null` — `false` immediately when no available light has a profile curve, `null` until `net.hadess.SensorProxy` answers `HasAmbientLight` (read-only even when `auto_brightness == false`, with zero `ClaimLight`), and `true`/`false` once sensor presence is known (kept across `SensorProxy` restarts so Settings never flickers).
- `com.rougeos.Power.SetBrightness({ target: "display" | "keyboard", level_bps: 0..=10000 }) -> { effective_bps }`
- `com.rougeos.Power.StepBrightness({ target: "display" | "keyboard", delta_bps: -10000..=10000 }) -> { effective_bps }`
- `com.rougeos.Power.SetPreferences({ auto_brightness?: bool, keyboard_idle_timeout_sec?: 0..=3600 }) -> { prefs }`
- `com.rougeos.Power.Subscribe()` (`more: true`): coalescing, rate-limited stream of state snapshots (`>= 100 ms` minimum spacing so 40 Hz fade steps do not flood subscribers).

## Persistence

User preferences (`auto_brightness`, `keyboard_idle_timeout_sec`) and remembered manual brightness levels (`display_manual_bps`, `keyboard_manual_bps`) are persisted strictly in `$XDG_STATE_HOME/rouge-power/state.json` via `rouge_peer::state::{load, save}` (max 4 KiB, versioned schema, atomic write+fsync+rename):

- `SetPreferences` applies in memory immediately and replies once the save finishes (due immediately) without blocking the main loop; on `SaveError::NotSaved`, the caller receives `com.rougeos.Power.Failed` and the preference change holds in memory until sign-out.
- `SetBrightness` and `StepBrightness` apply and reply immediately without blocking on disk `fsync`, debounce-saving on the dedicated saver `std::thread` after 1 s of rest (at most one save in flight) and flushing before clean shutdown (`SIGTERM`/`SIGINT`).

## Threat List (`os/docs/service.md`)

- **Who can reach each socket.** `$XDG_RUNTIME_DIR/rouge-power/power` lives inside the user's runtime directory (parent folder `0700`, lock `0600`, socket `0600`), reachable only by processes running as the same user (and root). A Flatpak app does not see the socket by default; if granted access, `rouge_peer::caller` identifies it as `Sandbox::Flatpak` and refuses it before reading any byte (`com.rougeos.Power.NotAllowed`).
- **What the service can do that its caller cannot.** `rouge-power` runs as the unprivileged signed-in user with no capabilities and no set-uid bit. It holds `ext_idle_notifier_v1` v2 access granted only to compositor shell pieces via `WAYLAND_SOCKET` (used solely to dim/restore the keyboard backlight; callers only observe `dimmed: bool`), and acts as the single writer to `org.freedesktop.login1.Session.SetBrightness` and `$XDG_STATE_HOME/rouge-power/state.json`.
- **What it reads that the caller controls.**
  - On the Varlink socket: at most one NUL-terminated JSON message per connection, bounded to 4096 bytes and a single 5 s total read deadline. Parsed directly into strict object-only types (`deny_unknown_fields`, duplicate-key rejection, range validation). No reply ever echoes caller-supplied text.
  - Through `rouge-peer`: kernel credentials (`SO_PEERCRED`), pidfd (`SO_PEERPIDFD`), and `/proc/PID/cgroup` verified twice against the pidfd.
  - Never opens any path supplied by a caller. Read-only hardware profile JSON files (`*.json`, `<= 64 KiB`, `O_NOFOLLOW`, symlink rejection) come strictly from image-owned `/usr/share/rouge/variants/*/power` and `/usr/share/rouge/power/profiles`.
  - System-bus D-Bus signals (`PropertiesChanged` from `org.freedesktop.login1` and `net.hadess.SensorProxy`) are filtered both by `sender=` match rules and by verifying `msg.header().sender()` against the unique owner tracked via `GetNameOwner` + `NameOwnerChanged`.
  - Ambient illuminance readings reject NaN, negative, infinite, and `> 1_000_000` lux values at the wire boundary.
- **Who gets what.** Only unsandboxed processes of the same user (`caller.uid() == geteuid() && caller.is_user_unsandboxed()`) may call any method. Every Flatpak sandbox, every other user, and every process whose identity cannot be proven receives a best-effort non-blocking `com.rougeos.Power.NotAllowed` frame and is disconnected immediately.
- **When it cannot tell.**
  - Caller identity lookup failure: best-effort non-blocking `com.rougeos.Power.NotAllowed`, connection closed, logged sparingly (1 in 100).
  - Corrupt, unknown-version, unknown-field, symlinked, or oversized `state.json`: moved atomically to `state.json.unreadable` (without following symlinks) with one log line to stderr, then starts cleanly with default state. On `PermissionDenied`, read-only filesystem, I/O errors, or rename failure: leaves `state.json` untouched, logs once, and runs in memory with disk saves disabled (`read_only_memory_mode = true`).
  - `SaveError::NotSaved`: leaves prior on-disk state intact (keeping newer pending edits dirty) and answers `SetPreferences` waiters with `com.rougeos.Power.Failed`; the preference change holds in memory until sign-out.
  - `SaveError::Unsure`: marks the state store permanently broken, flushes `com.rougeos.Power.Failed` to all waiting callers before exiting, removes the socket, and exits non-zero so the compositor restarts it cleanly from disk. An `Unsure` final flush on shutdown also exits non-zero.
  - Missing or slow `net.hadess.SensorProxy`: emits `NoData` after 3 s with one log line while keeping the claim alive so a later reading `> 0` starts automatic seamlessly.
  - Missing `WAYLAND_DISPLAY` / `ext_idle_notifier_v1` v2 or missing `org.freedesktop.login1`: logs once and degrades cleanly without crashing (`login1` writer watches `NameOwnerChanged` and retries attach on the next desired target if initial attach failed). If an established system D-Bus connection drops mid-run, exits non-zero so the compositor restarts the service cleanly.
  - Failed `Session.SetBrightness` write: logs once and leaves `last_written_raw` unchanged with no retry timer; if no other event arrives, the light stays as-is until the next event (accepted trade-off for zero periodic wakeups).
- **Limits.** Bounded connection slots via `rouge_peer::Slots` (`16` concurrent connections per user), bounded subscribers (`8` concurrent `Subscribe` streams via semaphore, with immediate EOF disconnect detection releasing permits and slots), 4096-byte message cap, 5 s total read/write deadlines, single-threaded Tokio `current_thread` runtime with zero periodic wakeups at rest, `runtime.shutdown_timeout(2s)`, and `#![forbid(unsafe_code)]` across the entire crate.
