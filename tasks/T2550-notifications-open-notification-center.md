---
id: T2550
title: Notifications: open Notification Center with two-finger swipe from right trackpad edge
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:39Z
---

## Goal

Owner feedback (2026-12-28): 'Random feedback: notification center should also be open by two finger swipe from trackpad edge. Like on mac.'

Match macOS trackpad behavior:
- A two-finger swipe inward from the right edge of the trackpad opens Notification Center (and tracks the gesture smoothly, or snaps open/closed across the threshold).
- A two-finger swipe back toward the right edge dismisses Notification Center when open.
- Handle RTL locales cleanly if mirrored, and avoid colliding with horizontal scrolling inside active app content when the gesture does not start near the right edge.

## Done when

- [x] Two-finger swipe inward from the right trackpad edge opens Notification Center (and swiping back out closes it)
- [x] Normal two-finger horizontal scrolling away from the right edge inside apps is unaffected
- [x] Covered by compositor gesture/input tests

## Log

- 2026-12-29T05:53Z assigned: t2550-edge-swipe
- 2026-12-29T05:58Z started
- 2026-12-29T05:58Z Built on kit/t2550-edge-swipe (6fc7f6714c): src/edge_swipe.rs. The kernel idea holds (EVIOCGMTSLOTS on libinput's fd, read once at a scroll's first event). Hosted jobs running on both processors.
- 2026-12-29T06:41Z Hosted, arm64 and x86_64, branch kit/t2550-edge-swipe (a92e9274ec): units 706 passed, clippy clean; edge_swipe step 25 PASS 0 FAIL; neighbor steps 339 PASS; faults (edge left out, app gets the scroll, opens at lock) each seen red; behavior part column 37 PASS 0 FAIL, open and close by two fingers included. A real trackpad is not tried yet.
- 2026-12-29T06:42Z Joined into kit/joint-70. Two fingers in from the right edge open Notification Center after 1 cm, two back to the right close it. Green on both processors: 25 lines of its own, 339 of its neighbors, and the column's part with the real shell; three faults seen red.
  - Not tried yet: a real touchpad. How near the edge the fingers begin (8 mm) and how far they go (10 mm) are settled there.
  - It leaves a full-screen window, a game, the locked screen and an open menu alone, and a resting thumb turns it off.
- 2026-12-29T06:42Z assigned: kit-coordinator
- 2026-12-30T05:39Z checked: Two-finger swipe inward from the right trackpad edge opens Notification Center (and swiping back out closes it)
- 2026-12-30T05:39Z checked: Normal two-finger horizontal scrolling away from the right edge inside apps is unaffected
- 2026-12-30T05:39Z checked: Covered by compositor gesture/input tests
- 2026-12-30T05:39Z done

## Result

Two fingers from the right edge of the touchpad open the notifications, and back out close them; scrolling in apps is untouched. On main; read by the coordinator in main's own green runs 52678060022 (kit) and 52671021395 (desktop), both processor types.
