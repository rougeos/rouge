---
id: T601
title: Rouge-native keyboard backlight and ambient-light auto-brightness service (inspired by kbd-light)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-30T07:18Z
---

## Goal

Build Rouge's own hardware-agnostic session power/lighting service (`os/services/power`, program `rouge-power`, Varlink interface `io.rouge.Power`), taking design inspiration from `aurora-silicon/kbd-light`, with declarative Apple Silicon hardware profiles under `hardware/apple/`.

Stage 1 drives keyboard backlight and optional display auto-brightness from the ambient light sensor (`iio-sensor-proxy`), dims and wakes via compositor idle notifications (`ext_idle_notifier_v1` v2, started from `shell.d`), writes backlights through `systemd-logind` `Session.SetBrightness`, and runs unprivileged as the session user (`$XDG_RUNTIME_DIR/rouge-power/power`, `rouge-peer`) with no dedicated system UID or root privileges.

## Choice

Defaults for automatic brightness and keyboard dimming (rouge-power, Stage 1).

Our session power service will be the single writer for the display and keyboard backlights. On machines without a working ambient light sensor, automatic mode is simply not offered and manual brightness plus keyboard idle dimming still work.

Note: on the M1 laptop today, the ambient light sensor needs its calibration file captured at install time (T474), so automatic brightness will not be seen on the M1 until T474 lands. Stage 1 delivers manual brightness, Settings control, and keyboard idle dimming right away, and automatic brightness activates once calibration is present.

Which defaults should we ship (and build for brightness-key behavior — we will build only the one you pick, not a setting for both)?

- Automatic brightness on first sign-in (when the sensor gives readings): both display and keyboard automatic (like a Mac).
- Pressing a brightness key while automatic is on: your chosen level wins until the ambient light shifts significantly, then automatic gently resumes.
- Keyboard backlight idle timeout: dim to off after 30 seconds of no input, wake immediately on the first key or touch.

1. Ship all three defaults above: display + keyboard auto ON (when sensor works), key press holds until ambient light shifts significantly, 30 s keyboard idle timeout (Recommended)
2. Same as option 1, except a brightness key applies a lasting bias on top of the automatic curve instead of a temporary hold
3. Keep display automatic OFF by default (keyboard auto ON only), key press holds until ambient light shifts significantly, 30 s keyboard idle timeout

Lean: 1

## Answer

- 2026-12-24T00:37Z option 1: Ship all three defaults above: display + keyboard auto ON (when sensor works), key press holds until ambient light shifts significantly, 30 s keyboard idle timeout (Recommended); Also, we'll have a setting to disable automatic brightness. Also: we'll remember keyboard brightness per user.

## Done when

- [x] 1-page design (interface, inputs/precedence, defaults) and owner choice on user-visible defaults aligned with os-coordinator, kit-coordinator, and apps-coordinator
- [x] os/services/power (rouge-power) + Apple Silicon profile pass unit tests, both outside security readings, and CI
- [x] Bare-metal M1 verifies smooth ALS-driven keyboard backlight and compositor-idle wake/dimming

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T05:44Z Live bare-metal M1 (J313, cee5fa24) ALS & backlight check:
  - /sys/class/leds/kbd_backlight (max_brightness=255) and /sys/class/backlight/apple-panel-bl (max_brightness=420) are present and writable by root; iio-sensor-proxy is already active in the base image (HasAmbientLight=true).
  - /sys/bus/iio/devices/iio:device0 (aop-sensors-als) currently returns ENODATA on all channels because apple/aop-als-cal.bin is not yet extracted by fwextract (driver retries cleanly on first read once staged).
  - Adding apple/aop-als-cal.bin to fwextract's allowlist (with os-coordinator review) will be part of T601 alongside the hardware-agnostic keyboard backlight & auto-brightness service design.
- 2026-12-23T06:40Z started
- 2026-12-23T06:42Z Aligned Settings/product shape with apps-coordinator (#3898):
  - Per-user preferences (auto controls, keyboard idle timeout, manual level/offset) separated from machine-specific calibration/profiles.
  - Expose availability and automatic-mode capability separately for keyboard and display, plus effective level separate from manual level/offset.
  - Manual override vs lasting auto-curve bias stays an open product choice. Prototype in progress in build/worktrees/auto-brightness-t601.
- 2026-12-23T06:52Z Landed session-owned auto-brightness state machine and J313 hardware curves on main (1e3568102e20149de2363526e6dcfab83f26fe92) under hardware/apple/auto-brightness/:
  - Zero external crates, zero unsafe blocks, pure integer millilux/basis-point math, fail-closed bounded TOML parser, 13/13 tests pass with -D warnings.
  - Follows os-coordinator #3909 (zero system daemon, zero UID, zero /dev/input; session calls logind SetBrightness + iio-sensor-proxy + compositor idle) and apps-coordinator #3898 / t372-settings #3900 (separate keyboard/display availability, auto capability, effective level vs manual level/offset, both TemporaryOverride and LastingBias modes).
  - Remaining for T601: kit-coordinator session host placement, owner choice on manual override vs lasting bias, and os-coordinator ruling + outside readings for adding apple/aop-als-cal.bin to fwextract (after T600 speakers).
- 2026-12-23T11:23Z The kit coordinator's answer on where it runs: inside the session's helper (kit-system), as a module that uses this crate, not a daemon of its own. The idle notice it needs from the compositor is T764.
- 2026-12-23T11:24Z kit-coordinator (#5182) settled session placement for T601:
  - Runs inside the existing session helper kit-system (no new daemon), using our state-machine crate.
  - Relocate the hardware-agnostic state machine crate out of hardware/apple/ (to os/services/ or kit/system, aligned with os-coordinator), keeping only Apple hardware curves under hardware/apple/.
  - Compositor idle notifications (ext-idle-notify-v1, session-only) are tracked in T764 (after T609).
- 2026-12-23T11:38Z Answered T764 compositor idle requirements for t451-window-align and kit-coordinator (#5314): user-configurable keyboard backlight idle timeout (default 30 s, range 5..3600 s, 0=disabled), immediate resume on input activity, boolean idle-inhibit only (no program identity needed); dimming consumer runs in a compositor-started shell piece.
- 2026-12-23T11:39Z t451-window-align (#5322) confirmed T764 ext-idle-notify-v1 fits T601 with zero protocol additions:
  - get_input_idle_notification tracks input alone (dims keyboard backlight even during video playback); get_idle_notification respects wake-inhibitors (keeps display bright during video).
  - Changing timeout destroys/recreates the request; setting 0 (off) makes no request.
- 2026-12-23T11:45Z kit-coordinator (#5350) accepted T764 design and clarified T601 host placement:
  - The dimming consumer runs as a compositor-started shell.d piece speaking Wayland (NOT inside kit-system, since apps can start kit-system and must not learn idle state).
  - Protocol includes v2 get_input_idle_notification (input alone, ignoring wake inhibitors) for keyboard backlight dimming.
- 2026-12-23T12:12Z Measured live bare-metal M1 (7.4.0-rouge-apple rev2) AOP ambient light sensor:
  - /sys/bus/iio/devices/iio:device0 (aop-sensors-als) probes cleanly, but returns ENODATA on all channels until apple/aop-als-cal.bin is present.
  - Next: plan install-time calibration capture alongside T474, and proceed with the hardware-agnostic dimming/backlight shell piece once T764 (ext-idle-notify-v1) lands.
- 2026-12-23T13:50Z kit-coordinator (#6227) confirmed T764 landed on main (b5d602660aa8): ext_idle_notifier_v1 v2 is now in the compositor for session programs (any timeout, immediate input resume, boolean wake-inhibit). Next laptop trial with the updated desktop image will verify power-button wake and confirm lid/ALS events do not falsely reset user idle.
- 2026-12-23T13:54Z kit-coordinator (#6253) settled T601 architecture and host placement (pending os-coordinator nod on os/services/ name):
  - Hardware-agnostic single-writer Rust service under os/services/ (not inside D236's drawing shell, so dimming/brightness survive shell restarts), with per-maker profiles (j313.toml) staying under hardware/apple/.
  - Started by the compositor via a one-line shell.d entry to receive ext_idle_notifier_v1 v2 (zero privileges, zero /dev/input).
  - Exposes a clean session Varlink/bus interface for kit's typed system helper (overlay & Settings).
- 2026-12-23T13:56Z OS coordinator: where this lives is settled with the kit and Mac coordinators. One program of ours, os/services/power (rouge-power, io.rouge.Power), is the only one that writes a light.
  - It runs as the signed-in person, with no rights of its own: the login service already lets the session's owner set the screen's and the keyboard's light, and iio-sensor-proxy hands out the light sensor. To check on the M1 before anything is built on it.
  - First stage: the lights. Later in the same program: screen off, lock and sleep when nobody is there (T090, rule 2).
  - Next: a page with the interface and who wins when two inputs disagree; the defaults go to the owner with it.
- 2026-12-23T13:58Z os-coordinator (#6266) ruled T601 architecture and verified live on bare-metal M1 (7.4.0-rouge-apple rev2):
  - Service name: os/services/power, program rouge-power, Varlink interface io.rouge.Power (/rouge-power/power, 0700/0600, rouge-peer, started via shell.d); Stage 1 covers lights only; unprivileged session process (no system UID, no root, no direct /sys writes).
  - Live bare-metal M1 check:
  - iio-sensor-proxy sees the light sensor (it reads nothing until the sensor's calibration is there), and only the active session may ask for it.
  - The login service's SetBrightness moves both the screen's and the keyboard's light.
  - Next (after T477 and T600): write 1-page design doc + combined owner question on visible defaults, then both outside readings.
- 2026-12-23T14:49Z OS coordinator: the design page is accepted with six changes: one behavior for a key press instead of a setting, the lid read from the login service, what happens for a person not in front, which program restores the light at a start, and lights only in stage 1.
  - The question for the owner goes on this task. Code that no answer changes may start on a branch.
- 2026-12-23T14:50Z Updated Stage 1 design page (build/t601/power-design.md) per os-coordinator (#6457) and verified live on the M1:
  - systemd-backlight@.service runs once at early boot over empty tmpfs /var/lib/systemd/backlight and never writes after sign-in, leaving rouge-power the sole writer once signed in.
  - Verified org.freedesktop.login1.Manager.LidClosed (false) and inactive session SetBrightness refusal ('Session is not in foreground, refusing.') + Session.Active property.
  - Dropped manual_mode/offset_bps (building only the single behavior the owner picks), tightened rouge-peer rootless-container wording, and posted the combined defaults question to the owner's inbox.
- 2026-12-23T14:50Z asked: Defaults for automatic brightness and keyboard dimming (rouge-power, Stage 1). Our session power service will be the single writer for the display and keyboard backlights. On machines without a working ambient light sensor, automatic mode is simply not offered and manual brightness plus keyboard idle dimming still work. Which defaults should we ship (and build for brightness-key behavior — we will build only the one you pick, not a setting for both)? - Automatic brightness on first sign-in (when the sensor gives readings): both display and keyboard automatic (like a Mac). - Pressing a brightness key while automatic is on: your chosen level wins until the ambient light shifts significantly, then automatic gently resumes. - Keyboard backlight idle timeout: dim to off after 30 seconds of no input, wake immediately on the first key or touch. (1: Ship all three defaults above: display + keyboard auto ON (when sensor works), key press holds until ambient light shifts significantly, 30 s keyboard idle timeout (Recommended); 2: Same as option 1, except a brightness key applies a lasting bias on top of the automatic curve instead of a temporary hold; 3: Keep display automatic OFF by default (keyboard auto ON only), key press holds until ambient light shifts significantly, 30 s keyboard idle timeout)
- 2026-12-23T14:53Z OS coordinator: the light sensor's calibration does not come through the firmware reader. It has to be captured when the system is installed (T474).
  - Until then a Mac offers no automatic brightness. The keys, the idle dimming and the lid work without it.
- 2026-12-23T14:53Z reworded: Defaults for automatic brightness and keyboard dimming (rouge-power, Stage 1). Our session power service will be the single writer for the display and keyboard backlights. On machines without a working ambient light sensor, automatic mode is simply not offered and manual brightness plus keyboard idle dimming still work. Note: on the M1 laptop today, the ambient light sensor needs its calibration file captured at install time (T474), so automatic brightness will not be seen on the M1 until T474 lands. Stage 1 delivers manual brightness, Settings control, and keyboard idle dimming right away, and automatic brightness activates once calibration is present. Which defaults should we ship (and build for brightness-key behavior — we will build only the one you pick, not a setting for both)? - Automatic brightness on first sign-in (when the sensor gives readings): both display and keyboard automatic (like a Mac). - Pressing a brightness key while automatic is on: your chosen level wins until the ambient light shifts significantly, then automatic gently resumes. - Keyboard backlight idle timeout: dim to off after 30 seconds of no input, wake immediately on the first key or touch. (1: Ship all three defaults above: display + keyboard auto ON (when sensor works), key press holds until ambient light shifts significantly, 30 s keyboard idle timeout (Recommended); 2: Same as option 1, except a brightness key applies a lasting bias on top of the automatic curve instead of a temporary hold; 3: Keep display automatic OFF by default (keyboard auto ON only), key press holds until ambient light shifts significantly, 30 s keyboard idle timeout)
- 2026-12-23T15:59Z Built answer-independent Stage 1 core of os/services/power (rouge-power, io.rouge.Power) on local unpushed branch mac/t601-rouge-power (bcc6a9ce67):
  - Standalone MIT crate (#![forbid(unsafe_code)], panic=abort, 1.9 MiB stripped release binary, links only libc/libm/libgcc_s, 96 permissively licensed crates)
  - Implemented pure-integer curves/EMA/hysteresis/fade engine, strict precedence (inactive > lid > input-idle > manual > ALS), strict rouge_peer::state persistence (max 4 KiB), read-only sysfs discovery, zbus-on-Tokio logind and non-blocking SensorProxy (3 s timeout -> ReleaseLight) clients, pure-Rust ext_idle_notifier_v1 v2 Wayland client, and rouge-peer guarded Varlink server (0700/0600, Slots, Subscribe coalescing)
  - Isolated the pending T601 defaults and manual-override choice in src/policy.rs
  - Verified in rouge-base: 15/15 tests PASS (including live rouge-peer socket allow/refuse, mock logind zero-retry inactive session, mock SensorProxy 3 s ReleaseLight), cargo clippy --all-targets -- -D warnings clean (0 warnings)
- 2026-12-24T00:37Z answered: option 1 (Ship all three defaults above: display + keyboard auto ON (when sensor works), key press holds until ambient light shifts significantly, 30 s keyboard idle timeout (Recommended)); Also, we'll have a setting to disable automatic brightness. Also: we'll remember keyboard brightness per user.
- 2026-12-24T00:44Z checked: 1-page design (interface, inputs/precedence, defaults) and owner choice on user-visible defaults aligned with os-coordinator, kit-coordinator, and apps-coordinator
- 2026-12-24T00:44Z Finalized Stage 1 os/services/power (rouge-power, com.rougeos.Power) per D300 on local branch mac/t601-rouge-power (05b9a4f1f895) and recorded D300 on main:
  - Renamed Varlink interface from io.rouge.Power to com.rougeos.Power (T534).
  - Collapsed display_auto and keyboard_auto into one auto_brightness switch (default true) governing display and keyboard together; manual brightness keys hold until ambient light shifts (>= 50% and >= 15 lux) while persisting per-user keyboard_manual_bps and display_manual_bps for when auto is off or no working sensor is present (first sign-in initializes from sysfs or 50% fallback).
  - Updated os/services/power/README.md and verified 15/15 Stage 1 tests PASS and cargo clippy --all-targets -- -D warnings clean (0 warnings) in rouge-base.
  - Handed 05b9a4f1f895 to os-coordinator for reading and both outside readings, and shared the finalized com.rougeos.Power contract with kit-coordinator (T1137), apps-coordinator (T498), and t372-settings (T372).
- 2026-12-24T00:49Z The OS coordinator read the power service whole. It goes back with six points to repair and five smaller ones; the two outside readings follow on the repaired version.
  - The one that weighs most: on a computer with no light sensor it kept one processor core busy all the time (measured on a build machine). It has never been in an image.
  - Others: a brightness key must not wait for the disk; the screen has a lowest level that is not black; a settings file that cannot be read must not leave the keys dead.
  - It gets a test that starts the real program and judges its processor time at rest.
- 2026-12-24T01:16Z Repaired all 11 findings from os-coordinator (#8879) and deleted 705-line src/toml.rs on mac/t601-rouge-power (58986831d3db, unpushed):
  - Replaced custom TOML parser with strict whole-number JSON profiles (*.json, millilux / basis points) via existing serde_json.
  - Fixed closed-channel busy-spin (real binary 0 ms CPU in 5 s vs 2020 ms/2 s before), D-Bus GetNameOwner/NameOwnerChanged sender verification (rejects broadcast + unicast spoofs), 1 s debounced non-blocking brightness saves (20 steps < 500 ms with 3 s save), display minimum floor (never black screen), subscriber EOF cleanup + cap at 8, unreadable state.json rename recovery, SensorProxy restart reclaim, narrow AccessDenied check, Wayland idle timeout Resumed emission, startup auto-brightness sysfs hold, and backlight type priority (firmware > platform > raw).
  - Verified in rouge-base: 24/24 tests PASS, 0 clippy warnings, 1.9 MB release binary linking only libc/libm/libgcc_s; handed 58986831d3db with red-before-fix proof to os-coordinator for re-read and both outside readings.
- 2026-12-24T01:23Z The OS coordinator read the repairs (05b9a4f1f..58986831d): all eleven points are as asked. Both outside readings are running on 58986831d.
- 2026-12-24T01:30Z Both outside readings of the brightness service are in, and the coordinator checked them in the code. It does not land yet; one more round, with a simpler shape.
  - The main loop must wait for nothing: a key stood still while a setting was saved or the login service was slow.
  - A panel with few steps could still be set to 0. A sign-in in a dark room ended automatic brightness for the whole session.
  - A change of light within 1.2 s of the last one could be lost for good.
  - 27 points went to the Mac's coordinator, with the ones that are not taken and why.
- 2026-12-24T01:56Z Reshaped os/services/power (rouge-power, com.rougeos.Power) on mac/t601-rouge-power at 16b72fbda0a7 (unpushed) into an event-only loop with dedicated logind writer, plain-thread disk saver, single-instance lock before Varlink bind, never-black display ceiling floor, persistent sensor claim past 3 s, and full login1/sensor/state recovery:
  - Verified in rouge-base: 33/33 tests PASS, 0 clippy warnings (--all-targets -- -D warnings), 1.9 MiB stripped release binary linking only libc/libm/libgcc_s, zero new crates.
  - Handed 16b72fbda0a7 to os-coordinator for final diff review and final pass.
- 2026-12-24T02:08Z Added #9088/#9110 follow-up commits on mac/t601-rouge-power (cf6095c0e, unpushed, 36/36 tests PASS, 0 clippy warnings): read-only HasAmbientLight probe without claiming when auto_brightness is off, top-level auto_brightness_capable (?bool, preserved across SensorProxy restarts), 100->50->100 in-flight write race fix for display and keyboard, and os/services/power/com.rougeos.Power.varlink with drift test.
- 2026-12-24T02:11Z Both last outside readings of the brightness service (16b72fbda) are judged by the coordinator. One last change, then it lands on the coordinator's own reading.
  - Two faults lose a setting: one changed while a brightness level is being saved was never answered or saved, and a stop at the wrong moment wrote the old one back. Both go away with a simpler way of saving.
  - Seven more points about what a person would see, among them: automatic brightness switched off keeps the light where it is, and switched on again it waits for a new reading.
  - Not taken: eight points, with the reasons.
- 2026-12-24T02:19Z Completed final round on mac/t601-rouge-power (57f0b88e0, unpushed, net -52 lines in src/*.rs): simplified unified single-slot StateSaver, full auto-off/logind/sensor/profile/startup-lock polish, 44/44 tests PASS, 0 clippy warnings, 1.9 MiB release binary linking only libc/libm/libgcc_s. Handed to os-coordinator for final diff review.
- 2026-12-24T02:20Z The last form (57f0b88e0) is read whole by the coordinator and accepted, with two small additions first.
  - Switching automatic brightness off and on again must try the sensor again, and a reading that arrives just after switching off is dropped.
  - Then it lands with the Mac's next image.
- 2026-12-24T03:09Z Completed rouge-power packaging on local branch mac/t601-rouge-power (HEAD aae4a54d6, rebased cleanly onto main, 0 bytes changed in os/services/power/src/ or tests/ vs accepted 09769a601):
  - f9edb5b38: os/tools/service-check + service-check-test + os/docs/service.md allowing person services to install a regular compositor shell piece (usr/share/rouge/shell.d/{name}.shell, command under /usr/libexec/{name}/ + optional order 0..999 only); 177/177 user and 176/176 root self-tests pass.
  - 7bf4ac4b7: os/elements/services/power/power.bst (cargo-vendor tracked, offline bst build + 38/38 sandbox tests pass, 172 files pass service-check paths rouge-power), allowed-paths, users (person), oci/test/stack.bst, product-absent, own-elements, LICENSE, rouge-power.shell.
  - aae4a54d6: os/files/variants/apple/power/j313.json wired into variants/apple/config.bst and allowed-paths.
  - Holding push until mac/t600-t603-audio-avd (run 51490883944) merges onto main so we rebase once and dispatch one clean warm base.yml + variant=apple run.
- 2026-12-24T03:26Z Rebased mac/t601-rouge-power onto main (ebc2a0dcc), pushed HEAD 7436dd7c9 (2e4947526 service-check shell.d gate + b5cbeb30f power.bst packaging + 7436dd7c9 J313 profile; 0 bytes changed in src/ or tests/ vs 09769a601), dispatched full base.yml + variant=apple CI run 51500422127, and sent commits + Kit brightness-key handoff note to os-coordinator.
- 2026-12-24T03:27Z OS coordinator: the push (7436dd7c9) is read and accepted: the service gate now lets a service that runs as the person install one start file for the compositor, and nothing wider. It lands when run 51500422127 is green.
  - Eight tests cannot run in the build; an image test (G17) covers what they show, as the next piece.
- 2026-12-24T03:27Z Provenance of os/files/variants/apple/power/j313.json: every curve point, hysteresis, fade duration, and cutoff in j313.json is our own original ergonomic choice written from scratch for Rouge (none read from macOS or Apple files).
- 2026-12-24T04:38Z Full run 51500422127 on 7436dd7c9: 183 pass, 6 recorded, 1 fail; the variant's image is green.
  - The one red test is O29 (accounts, sign-in on a 1 TB partition): right after the sign-in the partition had 0.1 MiB less than its reserve. In eight other runs it had 0.3 to 1.2 MiB more. All its times are inside their limits, and nothing of this branch is in it.
  - The test now allows 16 MiB (branch base/o29-margin, on top of this head) and runs alone with the accounts tests. When that is green, this lands on both runs.
- 2026-12-24T04:39Z CI run 51500422127 passed 30/30 non-O29 jobs (variant-check apple: pass, service-check paths rouge-power: 172 files pass, service-check users: pass, lint x86_64/aarch64, integrity graphics/boot/memory/machine/tamper/product, updates). Sole failure was O29 round 1 short by 100 KiB on a 1 TB sparse grow (unrelated to rouge-power); os-coordinator (#9390) fixed O29 margin on base/o29-margin atop 7436dd7c9 (~40 min accounts run) and will merge mac/t601-rouge-power once green.
- 2026-12-24T05:38Z Run 51510834486 on 7e0fe59fa is read: 100 pass, 2 recorded, none failed; O29 passes with the free space 0.5 MB above the reserve. With the full run 51500422127 (183 pass, O29 the only failure, by the test's old limit) the merge rests on both. Landing on main now.
- 2026-12-24T05:38Z On main since 2026-12-24T05:40Z at 1291708fd, after both outside readings and on two runs read by the OS coordinator (51500422127, 51510834486). The second item can be ticked by the Mac coordinator once main's own runs are read; the variant's is 51519473138.
  - Left: the brightness keys in the shell (Kit), the switch in Settings (T1137), the sensor's driver (T474), test G17.
- 2026-12-24T05:39Z Merged on main at 1291708fd (os-coordinator #9487; O29 reserve margin fixed on base/o29-margin; Kit handoff sent for brightness keys & OSD; main variant build started). Cleaned up mac/t601-rouge-power, worktree, and branch caches. Rebasing and pushing G17 booted-image check (mac/t601-g17-power-test) next.
- 2026-12-24T06:00Z main's variant run 51519473138 is read: green in 20 minutes, with the service in the Mac's image; the check against the generic image and the services' check pass. Not tried there: the lights on a real Mac with this image.
- 2026-12-24T06:13Z Verified cold-boot on bare-metal M1 from main 1291708fd (run 51519473138):
  - rouge-session start dev launched rouge-compositor (PID 3170) which automatically spawned /usr/libexec/rouge-power/rouge-power (PID 3267) from /usr/share/rouge/shell.d/rouge-power.shell.
  - Socket permissions verified: /run/user/1000/rouge-power (uid=1000 mode=700), power (uid=1000 mode=600).
  - GetState as dev returned display.available=true, keyboard.available=true, auto_brightness_capable=true, auto_brightness=true, keyboard_idle_timeout_sec=30, sensor_state='no_data' (awaiting T474 ALS calibration). Root caller refused with com.rougeos.Power.NotAllowed.
  - Real hardware StepBrightness verified with zero privileges via logind.Session.SetBrightness: apple-panel-bl moved 140 -> 98 -> 140 (2333 -> 3333 bps); kbd_backlight moved 0 -> 51 -> 0 (2000 -> 0 bps).
- 2026-12-24T07:22Z Booted-image test G17 (os/tests/power-guest.py, integrity graphics) passed 5/5 checks in 4 s (CI run 51526930055, d1dcb9f8d) and merged onto main at 8f77e58c7. Cleaned up mac/t601-g17-power-test, worktree, and branch Actions caches.
- 2026-12-24T08:15Z checked: os/services/power (rouge-power) + Apple Silicon profile pass unit tests, both outside security readings, and CI
- 2026-12-30T07:18Z Verified live ALS-driven auto-brightness on the M1 laptop running 1.20261229.9471 (7.4.0-rouge-apple rev9):
  - rouge-apple-fwextract-als.service staged apple/aop-als-cal.bin from the machine area in 0.7 ms; iio-sensor-proxy reports HasAmbientLight=true with live calibrated lux from aop-sensors-als.
  - Session-owned rouge-power (com.rougeos.Power) is active under the signed-in user session with display and keyboard both reporting available=true, auto_capable=true, auto_enabled=true, sensor_state=ok, auto_brightness_capable=true, and compositor-idle keyboard dimming active.
  - Peer authorization verified live: callers outside the unsandboxed user session are refused with com.rougeos.Power.NotAllowed.
- 2026-12-30T07:18Z checked: Bare-metal M1 verifies smooth ALS-driven keyboard backlight and compositor-idle wake/dimming
- 2026-12-30T07:18Z done
