---
id: T011
title: Focus rings from the keyboard only; a sidebar rings its row
status: in-progress
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T00:11Z
---

## Goal

The owner: "don't have a focus ring on the whole sidebar, only on a row. Also: focus rings should never appear on click (except for text inputs), they should only appear through keyboard selection."

## Done when

- [ ] An audit of every focusable component on drawn frames: no ring from a pointer press.
- [ ] The sidebar's ring is on the keyboard's row.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:48Z started
- 2026-12-17T00:11Z Cause of rings after a click found: focus the app moves (a list a click selects in, a dialog's field) always asked for a ring in the backend; now it shows one only when the keyboard was the last input. New style variant group-focus-visible: (core state group_focus_visible, ring only, both compilers): a row draws its list's keyboard ring (Rune focus_ring_for); sidebar, list and table ring the keyboard's row, list and table keep the old placement as an option for a compare entry. New drawn-frame checks (rings.py) on every control and the prototypes. Checks running.
