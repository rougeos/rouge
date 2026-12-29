---
id: T2639
title: Tools: a virtual machine's test waits for memory, not for the slot of the builds
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:29Z
---

## Goal

A test in a virtual machine on the Mac must not keep the one slot for builds occupied while the build machine is idle.

Measured on 2026-12-29: four agents waited 30 minutes or more behind a slot that was held for a virtual machine, with the build machine at a load of 0.3 and 63 % of the Mac's memory free. The tool takes the slot itself for the length of a test, from the time when there were three.

- A test counts against the memory that all virtual machines have together, and waits until there is room for it.
- A machine started by hand sees the test's memory too, and is refused with its name, as today.
- Whoever waits longest is next, and the wait is said with what holds the room.
- The build of a disk goes on taking a slot: it is a build.

## Log

- 2026-12-29T18:19Z started
- 2026-12-29T18:26Z Pushed base/vm-room: a test takes a place in the virtual machines' 4096 MB, not a build slot; a start counts it and does not overtake a waiting test. Self-test and source checks pass (48, 0 failed). A real G1 passed in 179 s while another command held the heavy slot.
  - Until other worktrees have this, their starts do not count a running test's memory.
- 2026-12-29T18:29Z On main (35e228fa24). A real test ran while a build held the slot, and a start beside it was refused by name.
- 2026-12-29T18:29Z done
