---
id: T233
title: Accounts: root tests lose their device node on the build machine
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-29T19:05Z
---

## Goal

The account service's root tests pass every time on the build machine, or say plainly when the machine and not the code is at fault

## Done when

- [ ] The device node the tests make by hand for a mapped device (it vanished between being made and being used in 3 of 8 full passes on 2026-12-19, on main's code as on a branch; the build machine has no udev and not our kernel) is made in a way that holds,
  - or the tests wait for it and name the fault when it is the machine's

## Log

- 2026-12-29T19:01Z started
- 2026-12-29T19:01Z Started: reproducing the lost device node of the root tests.
- 2026-12-29T19:05Z Reproduced on the build machine with mappings of our own: device nodes there are made and removed by the virtual machine host a few ms late, so a late removal takes the node of the next mapping (159 of 200 tries). A real system's kernel makes them at once.
