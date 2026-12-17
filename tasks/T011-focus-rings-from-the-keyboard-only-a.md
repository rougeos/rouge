---
id: T011
title: Focus rings from the keyboard only; a sidebar rings its row
status: in-progress
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T00:41Z
---

## Goal

The owner: "don't have a focus ring on the whole sidebar, only on a row. Also: focus rings should never appear on click (except for text inputs), they should only appear through keyboard selection."

## Done when

- [x] An audit of every focusable component on drawn frames: no ring from a pointer press.
- [x] The sidebar's ring is on the keyboard's row.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:48Z started
- 2026-12-17T00:11Z Cause of rings after a click found: focus the app moves (a list a click selects in, a dialog's field) always asked for a ring in the backend; now it shows one only when the keyboard was the last input. New style variant group-focus-visible: (core state group_focus_visible, ring only, both compilers): a row draws its list's keyboard ring (Rune focus_ring_for); sidebar, list and table ring the keyboard's row, list and table keep the old placement as an option for a compare entry. New drawn-frame checks (rings.py) on every control and the prototypes. Checks running.
- 2026-12-17T00:40Z Committed locally as 2a96d00 on ee882ab. Ran: type check, components unit tests (15), style package tests, style conformance (578 lines equal), cargo test for kit-core, kit-style-resolve and kit-backend-rune, behaviour with KIT_ONLY=main,desktop,tables,prototypes (233 pass, 0 fail), snapshots of every component and prototype entry at scales 1 and 2 (0 failed, checks pass). The new ring checks fail 9 times on the old code (sidebar, list, table, Files sidebar and Messages list rang on a click; no ring on the keyboard's row). Not covered: window deactivate and reactivate (no way to drive it headless); a dialog opened by a click and closed with Escape hands focus back without a ring (the renderer counts Tab and arrows as the keyboard, not Escape).
- 2026-12-17T00:40Z checked: An audit of every focusable component on drawn frames: no ring from a pointer press.
- 2026-12-17T00:40Z checked: The sidebar's ring is on the keyboard's row.
- 2026-12-17T00:41Z agent delivered 2a96d00: rings from the keyboard only (the backend asked for a ring whenever the app moved focus), the sidebar never rings itself and its row does, lists and tables ring the cursor's row by default with a compare entry; merged by the orchestrator onto the queue behind the motion, switch and always-bounce landings
