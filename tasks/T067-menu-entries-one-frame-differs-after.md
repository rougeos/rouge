---
id: T067
title: Menu entries: one frame differs after opening, in the full conformance run
status: in-progress
owner: components agent
area: kit
created: 2026-12-17
updated: 2026-12-17T06:05Z
---

## Goal

In the full conformance run on every tree that carries the sidebar batch (three runs of three, on 2026-12-16), first-frame.entries fails on two canvas entries, "Menu: submenu" and "Menu: row height (compare)": one sample at the first frame differs from the settled picture by at most 15 levels in a box of 150 by 28 points at (599,463), the size and place of one menu row, which reads as a row's highlight arriving or leaving one frame late. On main without the batch it passes (two full runs), and on the batch's tree it passes when the check is run alone on the Menu entries, with the pointer parked in a corner or resting on that box. So it depends on what ran before in the full run (keyboard use and so the keyboard-only focus state, the pointer, the entry shown before). Find what state makes it happen, whether a person can see it (a menu opening with a row lit one frame late is a frame-perfect defect), fix the cause, and make the check deterministic (it should set the state it depends on).

## Done when

- [ ] The state that makes it happen, reproduced outside the full run.
- [ ] Fixed at its cause; first-frame.entries passes in the full conformance run three times in a row.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T05:59Z started
- 2026-12-17T06:05Z Found the state: where the pointer rests, not the keyboard. The full run leaves the pointer over the window; 'Menu: submenu' opens its submenu under it, and the row there lit through hover one frame after the menu's first frame. A person sees it: a submenu (or a menu opened from the keyboard) opening under a resting pointer lit the row under it a frame late, and lit it at all without any move, which AppKit does not do. Reproduced outside the full run by resting the pointer there: 1 bad sample, box 150x28, max 15 levels, 3 of 3. Fix in menus.tsx: a menu lights a row under the pointer only after the pointer has moved over it; the first move lights the row it is over. The check: first_frame.run parks the pointer outside the window first, and a new check, first-frame.menu-under-pointer, shows the submenu entry with the pointer resting on its submenu's first row and requires the settled picture from the first frame, no row lit, then the row lit after a move. It fails 3 of 3 without the fix and passes 3 of 3 with it.
