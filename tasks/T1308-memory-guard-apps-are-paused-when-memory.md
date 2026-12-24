---
id: T1308
title: Memory guard: apps are paused when memory runs out, and the person chooses
status: in-progress
owner: t1308-guard
area: os
created: 2026-12-24
updated: 2026-12-24T10:22Z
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
- 2026-12-24T08:59Z Still waiting for the VM turn (T1317's VM up, T1313/T1238 and T1321 runs around it).
- 2026-12-24T09:11Z My VM is up (4 GiB, 4 processors). Trials start.
- 2026-12-24T09:25Z 4 GiB, observe: a heavy load of 1.4x memory beside the desktop already makes oomd end a healthy app today. Candidate rule: room (free + what zram can still take) under 1 GiB, or full stall over 25% for 20 s. Now running with the freeze.
- 2026-12-24T09:34Z Freeze works (5-90 ms, password check 4.6-5.0 s passes, latency under 80 ms). Found: after the pause, oomd's 90% swap rule still ends a paused app during the password check. Testing with the rule moved later.
- 2026-12-24T09:39Z Serious: after app.slice stayed frozen with a service launch into it, the user manager stopped answering and the session ended. Checking this on purpose next.
- 2026-12-24T09:52Z Confirmed: with app.slice frozen, one service start there leaves the person's manager stuck in clone (state D) until thawed. The guard cannot freeze the slice as a whole.
- 2026-12-24T09:59Z Freeze per unit through the manager is safe (stop/restart/reload on it are refused, no hang); by file write they hang the manager. Restarting the VM at 8 GiB for the second round.
- 2026-12-24T10:10Z 8 GiB: the stall rule alone pauses a healthy load and pauses early; tightened to 'stall only when room is under 2 GiB'. After a pause little memory is free, one password check took 36 s; now trying the guard pushing paused apps' memory out itself (memory.reclaim).
- 2026-12-24T10:22Z 8 GiB round done. A frozen window is disconnected by the compositor after a few hundred pointer moves (app lost on thaw). Waiting for T1321's VM to end for a last 4 GiB round of the full design.
