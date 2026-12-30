---
id: T2793
title: Desktop: a window that was moved just before a restart comes back where it was then
status: in-progress
owner: Kit agent (window place)
area: kit
created: 2026-12-30
updated: 2026-12-30T15:30Z
parent: T780
---

## Goal

Seen on the test computer with image 31, in a real restart (T2608's visit).

Two Files windows and Settings came back with the session. The Files windows were at the same places. Settings was at 854,461 when the computer was restarted, and came back at 854,397: 64 points higher, which was its place from the opening before.

## Done when

- [ ] A window that a person moved or resized comes back at its last place after a restart, also when the restart follows at once
- [ ] The cause is named: the place was not kept in time, or another place was put over it
- [ ] A check covers it, red without the repair, on both processors

## Log

- 2026-12-30T14:39Z assigned: Kit agent (window place)
- 2026-12-30T14:42Z started
- 2026-12-30T14:42Z Read in the code: a window that the person moved keeps its new place, also when the end follows at once. A window that the desktop steps aside as it opens, so as not to bury a title bar (T2589), is kept at its old place on purpose, and at a restart is put there again: two Files windows give a step of 64 points, the difference seen. A check for both is pushed; run without the repair next.
- 2026-12-30T15:30Z Check seen red without the repair on arm64 (run 52780125575): a window that had stepped two down (700,364) came back 64 points higher, told end and not told. Moved windows, at once and after a wait, already came back where they were. Repair next.
