---
id: T2793
title: Desktop: a window that was moved just before a restart comes back where it was then
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
parent: T780
---

## Goal

Seen on the test computer with image 31, in a real restart (T2608's visit).

Two Files windows and Settings came back with the session. The Files windows were at the same places. Settings was at 854,461 when the computer was restarted, and came back at 854,397: 64 points higher, which was its place from the opening before.

## Done when

- [ ] A window that a person moved or resized comes back at its last place after a restart, also when the restart follows at once
- [x] The cause is named: the place was not kept in time, or another place was put over it
- [x] A check covers it, red without the repair, on both processors

## Log

- 2026-12-30T14:39Z assigned: Kit agent (window place)
- 2026-12-30T14:42Z started
- 2026-12-30T14:42Z Read in the code: a window that the person moved keeps its new place, also when the end follows at once. A window that the desktop steps aside as it opens, so as not to bury a title bar (T2589), is kept at its old place on purpose, and at a restart is put there again: two Files windows give a step of 64 points, the difference seen. A check for both is pushed; run without the repair next.
- 2026-12-30T15:30Z Check seen red without the repair on arm64 (run 52780125575): a window that had stepped two down (700,364) came back 64 points higher, told end and not told. Moved windows, at once and after a wait, already came back where they were. Repair next.
- 2026-12-30T18:57Z Repair pushed on kit/t2793-window-place, head 7583288c59: a restart's record keeps where each window stands, so one that had stepped aside comes back to the step; the place kept for opening it again stays without it.
  - Green on hosted arm64 (52781367466) and x86_64 (52781386823) at b0ef604a16, with the compositor's unit tests (792) and the restore, covered, closing and pointer lookup steps; the head adds only the new step's time.
  - Red without the repair on arm64 (52780125575) and x86_64 (52817308683).
  - Not checked: a resize just before the end (read in the code: it goes the same way as a move), and a real restart of a computer. The full desktop run has not been made.
- 2026-12-30T18:57Z checked: The cause is named: the place was not kept in time, or another place was put over it
- 2026-12-30T18:57Z checked: A check covers it, red without the repair, on both processors
- 2026-12-30T18:58Z assigned: kit-coordinator
- 2026-12-30T18:58Z Read and accepted; joined into the branch of the desktop's 82nd build. After that build: a real restart on the test computer, with a resized window too.
- 2026-12-30T21:51Z The check window places stopped once on x86_64: it asked for the guard while it was being written, when the compositor answers that it does not know. Repaired in the check alone (24bdc24fb2); the full desktop run is repeated.
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
