---
id: T3194
title: Touchpad, stage 5: read one touchpad directly in desktop/touchpad (D222)
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:27Z
parent: T271
---

## Goal

Build Stage 5 of our own touchpad pipeline (desktop/touchpad/ + compositor device registry) per desktop/compositor/docs/proposals/touchpad.md (D222), replacing libinput on our primary touchpad class while keeping all other devices on libinput's path backend.

The owner, 2027-01-01 (after noting that two-finger panning in Bleed on Rouge feels locked to one axis when trying to pan diagonally due to libinput's hardcoded direction-lock hysteresis): "Let's start stage 5."

Scope (per desktop/compositor/docs/proposals/touchpad.md sections 6 and 10.2):
1. Device registry & per-device ownership (section 6.1):
   - Switch libinput to its path backend so one touchpad class is opened exclusively by desktop/touchpad/ while keyboards, mice, external trackpads, and other devices stay on libinput.
   - Support an instant fallback switch back to libinput per device (and automatic fallback on reader fault), plus clean contact/gesture teardown on VT switch, sleep, and wake.
2. Pure-function touchpad pipeline in desktop/touchpad/ (section 6.3, stages 1-9):
   - Type B multitouch contacts, palm and thumb rejection, physical clicks, tap-to-click / tap-and-drag, pointer motion and acceleration, disable-while-typing, and lid state.
   - Two-finger scrolling fed straight into the existing compositor scroll/glide engine (src/scroll.rs) with seamless 2D/diagonal panning (no sticky 5 mm single-axis lock as in libinput) and immediate glide stop on the first two-finger contact frame.
   - Two-finger pinch and three-/four-finger swipe parity so existing zoom and desktop-switching gestures (T629, T1025) do not regress, plus edge swipe compatibility.
   - Respect existing touchpad settings (tap_to_click, tap_and_drag, natural_scrolling, disable_while_typing) and in-session trace recording.
3. Verification:
   - Automated trace-replay regression tests (comparing clicks, taps, pointer paths, and 2D/diagonal panning traces against libinput baselines on both architectures).
   - Hands-on feel check by the owner on the M1 Air (including diagonal canvas panning in Bleed, palm rejection, tapping, and glide stop).

Privacy / D193 note: keep device matching and tuning generic by Linux input capabilities in this public repository; no Apple hardware observation notes.

## Done when

- [ ] Compositor device registry switches libinput to path backend, routes one touchpad class to desktop/touchpad/, and supports clean fallback + sleep/wake/VT teardown
- [ ] desktop/touchpad/ implements contacts, palm/thumb rejection, clicks, taps, pointer motion/acceleration, smooth 2D/diagonal two-finger scroll (no sticky axis lock) with instant touch-stop, pinch/swipe parity, and disable-while-typing
- [ ] Automated trace-replay and compositor checks pass on both x86_64 and aarch64
- [ ] Verified by the owner on real hardware (including smooth diagonal panning in Bleed)

## Log

- 2027-01-02T07:22Z started
- 2027-01-02T07:26Z Owner 2027-01-01: "I don't think we should keep external pads on libinput, it's going to be the same problem."
  - Updated scope for T3194 / T3195 / T3198: do NOT restrict desktop/touchpad/ to built-in laptop pads only. Route ANY touchpad (internal or external, including hot-plugged USB/Bluetooth trackpads) that advertises the required generic Linux Type B multitouch capabilities (tracking IDs, X/Y position with physical resolution, button/clickpad) to our pipeline, falling back to libinput only for pads that lack those capabilities, fault, or are explicitly toggled to the standard driver.
- 2027-01-02T07:27Z The owner widened the scope: "I don't think we should keep external pads on libinput, it's going to be the same problem."
  - Every touchpad that reports its contacts and their place in millimeters is read by our library, built in or external (D284)
  - The stock library keeps the others, and takes one back after a fault or by choice
  - The trial is on a laptop's touchpad and an external one; off for everybody until then
