---
id: T2550
title: Notifications: open Notification Center with two-finger swipe from right trackpad edge
status: in-progress
owner: t2550-edge-swipe
area: kit
created: 2026-12-29
updated: 2026-12-29T05:58Z
---

## Goal

Owner feedback (2026-12-28): 'Random feedback: notification center should also be open by two finger swipe from trackpad edge. Like on mac.'

Match macOS trackpad behavior:
- A two-finger swipe inward from the right edge of the trackpad opens Notification Center (and tracks the gesture smoothly, or snaps open/closed across the threshold).
- A two-finger swipe back toward the right edge dismisses Notification Center when open.
- Handle RTL locales cleanly if mirrored, and avoid colliding with horizontal scrolling inside active app content when the gesture does not start near the right edge.

## Done when

- [ ] Two-finger swipe inward from the right trackpad edge opens Notification Center (and swiping back out closes it)
- [ ] Normal two-finger horizontal scrolling away from the right edge inside apps is unaffected
- [ ] Covered by compositor gesture/input tests

## Log

- 2026-12-29T05:53Z assigned: t2550-edge-swipe
- 2026-12-29T05:58Z started
- 2026-12-29T05:58Z Built on kit/t2550-edge-swipe (6fc7f6714c): src/edge_swipe.rs. The kernel idea holds (EVIOCGMTSLOTS on libinput's fd, read once at a scroll's first event). Hosted jobs running on both processors.
