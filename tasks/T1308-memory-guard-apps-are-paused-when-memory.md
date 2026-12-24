---
id: T1308
title: Memory guard: apps are paused when memory runs out, and the person chooses
status: in-progress
owner: t1308-guard
area: os
created: 2026-12-24
updated: 2026-12-24T08:50Z
parent: T114
---

## Goal

When memory runs out, apps are paused and the person chooses what to quit. Nothing is ended without an answer (D173, D197).

The guard is decided and described in spec 32 section 2.2, and was never a task. Until it exists systemd-oomd ends an app, which is what the owner chose against.

It pauses early enough that the compressed memory still has room: for the dialog, and for one password check (512 MB), so that a locked screen can be opened while apps are paused.

It gives the desktop the list of what is paused, and two orders: end this one, go on.

## Done when

- [ ] A program that takes all memory is paused, not ended, and the desktop goes on drawing
- [ ] While apps are paused a locked person is let in
- [ ] Agents and dev environments are paused and listed by name with the apps
- [ ] The limits come from a measurement on machines of 8, 16 and 32 GB, and are in spec 32
- [ ] The old settings that end an app stay only behind the guard, as the last step before the kernel's own

## Log

- 2026-12-24T08:24Z assigned: t1308-guard
- 2026-12-24T08:24Z started
- 2026-12-24T08:25Z Reading done. Waiting for a VM turn: T1313 and T1317 are making theirs. Writing the trial scripts meanwhile.
- 2026-12-24T08:29Z Trial scripts written (guard prototype, fast filler, compositor latency meter). Image: T1313's kept aarch64 one (main 4f9997b2), APFS clone. Still waiting for the VM turn.
- 2026-12-24T08:50Z VM disk made (main 4f9997b2, kernel 7.4.0). Waiting for another agent's VM to end before starting mine.
