---
id: T233
title: Accounts: root tests lose their device node on the build machine
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T02:16Z
---

## Goal

The account service's root tests pass every time on the build machine, or say plainly when the machine and not the code is at fault

## Done when

- [ ] The device node the tests make by hand for a mapped device (it vanished between being made and being used in 3 of 8 full passes on 2026-12-19, on main's code as on a branch; the build machine has no udev and not our kernel) is made in a way that holds,
  - or the tests wait for it and name the fault when it is the machine's
