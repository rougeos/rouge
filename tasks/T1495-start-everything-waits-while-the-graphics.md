---
id: T1495
title: Start: everything waits while the graphics driver wakes the card
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T20:38Z
parent: T1342
---

## Goal

On a computer with an Nvidia card there is a stretch in the middle of every start in which everything stands still: the bus, the login service, the network and the machine's area.

What is known (T1342, tried on the test PC on 2026-12-24):
- The graphics driver wakes the card in the background. Until that has ended, the kernel lets no other module finish loading: that is its rule for work in the background at the start.
- A small module that is loaded meanwhile waits until the driver is done. With the kernel's own switch for it (module.async_probe) it loads in 6 ms.
- Programs, files, mounts and the disk are not held up. So whatever waits, waits for a module.

Not known yet: which module the service manager itself waits for, since the bus waits as well and loads none.

## Done when

- [ ] A record of a real start on the test PC says who waits for which module
- [ ] The start on the test PC is shorter by that stretch, read in three starts before and three after
- [ ] The change is the smallest that does it: the few modules named, or the kernel's switch for all, with the reason written where it is set

## Log

- 2026-12-24T19:54Z The recorder is written and tried on the test PC, on branch base/start-second (not pushed yet: it waits until main has saved the new kernel).
  - The journal of today's start already narrows it: the service manager itself stands still, between the end of one unit and its message to the audit system. So everything that needs it waits as well, the bus and the login service first.
  - A module's own load is not held by the service manager, so it must want something that a program waiting for a module holds. The record will name it.
- 2026-12-24T19:54Z reworded the title; it was: Start: a stretch in which everything waits for the graphics driver
- 2026-12-24T19:54Z reworded the goal; it was:
  - On a computer with an Nvidia card, everything stands still for a while in the middle of every start: the bus, the login service, the network and the machine's area.
  - What is known (T1342, tried on the test PC on 2026-12-24):
  - The graphics driver wakes the card in the background. Until that has ended, the kernel lets no other module finish loading: that is its rule for work in the background at the start.
  - A small module that is loaded meanwhile waits until the driver is done. With the kernel's own switch for it (module.async_probe) it loads in 6 ms.
  - Programs, files, mounts and the disk are not held up. So whatever waits, waits for a module.
  - Not known yet: which module the service manager itself waits for, since the bus waits as well and loads none.
- 2026-12-24T19:54Z reworded item 2 of 'Done when'; it was: The start on the test PC is shorter by that stretch, read in three starts before and three after
- 2026-12-24T20:38Z started
- 2026-12-24T20:38Z The recorder is on base/start-second, and run 51663091605 makes the test PC's image from it (started by hand, without the long tests). Then: three starts as they are and three with the kernel's switch, each recorded, and the smallest change that ends the wait.
