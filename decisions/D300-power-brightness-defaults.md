---
id: D300
title: Automatic brightness and keyboard backlight defaults
status: decided
date: 2026-12-24
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/22-sleep-and-power.md
  - specs/34-session.md
---

# D300 — Automatic brightness and keyboard backlight defaults

Automatic brightness is on by default for both the display and the keyboard whenever the ambient light sensor gives readings, controlled by one per-user setting in Settings to turn it off. Pressing a brightness key while automatic brightness is on holds the chosen level until ambient light shifts significantly, the keyboard backlight dims after 30 seconds of no input, and each person's last manual keyboard brightness level is remembered per user.

**Status** — Decided by the owner in T601 on 2026-12-24 UTC.

## Context

The session power service (`os/services/power`, `rouge-power`, Varlink `com.rougeos.Power`) is the single writer for display and keyboard backlights, running unprivileged as the signed-in user. On machines with a working ambient light sensor, the service can adapt both backlights to room light; on machines without a working sensor (including Apple Silicon Macs until install-time ambient-light calibration lands under T474), manual brightness keys and keyboard idle dimming still operate.

Before finishing Stage 1 of the service and wiring Settings and the desktop brightness keys, the user-visible defaults and the single behavior for pressing a brightness key while automatic brightness is active had to be settled.

## Options considered

T601 offered three choices for the Stage 1 defaults and key-press behavior (building only the chosen key-press rule, not a setting to switch between rules):

1. Display and keyboard automatic brightness both on by default when the sensor works; pressing a brightness key while automatic is on holds the chosen level until ambient light shifts significantly, then automatic gently resumes; 30-second keyboard idle timeout with immediate wake on input.
2. Same as option 1, except a brightness key applies a lasting bias on top of the automatic curve instead of a temporary hold.
3. Display automatic brightness off by default (keyboard automatic on only), temporary hold on key press, and 30-second keyboard idle timeout.

## Why this option was chosen

The owner chose option 1 and added two explicit requirements:

> Also, we'll have a setting to disable automatic brightness. Also: we'll remember keyboard brightness per user.

Option 1 matches familiar laptop behavior out of the box when a sensor is present, avoids a lasting hidden bias that confuses users as lighting changes, and keeps one automatic-brightness setting rather than separate display and keyboard toggles.

## Consequences

- **One switch in Settings.** Settings exposes a single "Automatic brightness" switch covering display and keyboard together, shown only when `rouge-power` reports that automatic brightness can work on the machine. Turning it off keeps brightness keys and the 30-second keyboard idle dimming active.
- **Remembered per-user manual levels.** Each user's preference and last manual keyboard (and display) level live in their own state folder (`$XDG_STATE_HOME/rouge-power/state.json`), surviving sign-out and restart. With automatic on, a key press holds until ambient light shifts significantly (`>= 50%` and `>= 15 lux`), while the level saved is the one last set by hand; that remembered level is used when automatic is off or on a computer without a working light sensor. On first sign-in with no saved state, the initial manual level starts from the hardware's current sysfs level read at startup, or 50% if unavailable.
- **No lasting-bias mode or separate split toggles.** Neither a lasting-bias mode nor separate display/keyboard automatic toggles are built or stored.
- **Apple Silicon sensor activation waits on T474.** On Apple Silicon laptops, automatic brightness activates once install-time ambient light sensor calibration is captured under T474; until then, manual brightness keys, per-user remembered levels, lid handling, and 30-second keyboard idle dimming work immediately.

This supersedes no earlier decision.

## Specification

See [Sleep and power](../specs/22-sleep-and-power.md), [A signed-in user's graphical session](../specs/34-session.md), and [os/services/power/README.md](../os/services/power/README.md).
