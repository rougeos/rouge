---
id: T067
title: Menu entries: one frame differs after opening, in the full conformance run
status: in-progress
owner: components agent
area: kit
created: 2026-12-17
updated: 2026-12-17T05:59Z
---

## Goal

In the full conformance run on every tree that carries the sidebar batch (three runs of three, on 2026-12-16), first-frame.entries fails on two canvas entries, "Menu: submenu" and "Menu: row height (compare)": one sample at the first frame differs from the settled picture by at most 15 levels in a box of 150 by 28 points at (599,463), the size and place of one menu row, which reads as a row's highlight arriving or leaving one frame late. On main without the batch it passes (two full runs), and on the batch's tree it passes when the check is run alone on the Menu entries, with the pointer parked in a corner or resting on that box. So it depends on what ran before in the full run (keyboard use and so the keyboard-only focus state, the pointer, the entry shown before). Find what state makes it happen, whether a person can see it (a menu opening with a row lit one frame late is a frame-perfect defect), fix the cause, and make the check deterministic (it should set the state it depends on).

## Done when

- [ ] The state that makes it happen, reproduced outside the full run.
- [ ] Fixed at its cause; first-frame.entries passes in the full conformance run three times in a row.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T05:59Z started
