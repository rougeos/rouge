---
id: T274
title: Scheduler tuning: the compositor and our interface first, and a game mode
status: in-progress
owner: t274-smooth
area: os
created: 2026-12-21
updated: 2026-12-25T22:45Z
---

## Goal

Scheduler tuning so that the compositor and our own interface (the shell, the quick launcher and the like) stay responsive at all times, whatever else the machine is doing,

and a design for a game mode (D182, the owner, 2026-12-21: 'always give priority to the compositor and our UI (quickl launcher, and so on) so that they feel responsive at all times. We might also need some sort of game mode.').

Later work, after the bricks.

Today the image only weights the session's own services ten to one over apps for processor time (session.slice 1000, app.slice 100), which shares the processor under load but bounds no delay.

## Done when

- [ ] Measured on the lab desktop, under a processor-bound load, memory pressure and heavy disk writes: the compositor's missed frames, the delay from input to picture, and the time for the launcher to open
- [ ] A proposal from those measurements: which levers (weights, a low-latency or real-time class for the compositor's frame thread, the kernel scheduler's settings or a loadable policy, I/O and memory protection) and what each costs
- [ ] What a game mode is, with the desktop's coordinator (Q212), put to the owner

## Log

- 2026-12-25T22:39Z assigned: t274-smooth
- 2026-12-25T22:39Z started
- 2026-12-25T22:39Z Started now instead of after the bricks. The Mac coordinator passed on today, as the owner's words: consistent 120 Hz with headroom, also on an M1 with a 5K display, with work on every layer of the render stack.
  - The base's layer is who gets the processor, the disk and the memory, and how late the compositor's thread runs once it is woken.
  - Seen on the test PC today: that thread has the same ordinary priority as an app's. The ten-to-one weight shares the processor out; it does not bound a wait.
  - First a script that measures, run on the test PC by the coordinator. Then a proposal from its figures. Nothing in the image changes before that.
- 2026-12-25T22:39Z Stage 1 started: a measuring script (lab/smooth.sh), rehearsed in a VM here. Worktree on base/smooth.
- 2026-12-25T22:45Z lab/smooth.sh runs in the VM: cpu load, slice and real-time levers in force, all put back.
  - Kernel lockdown refuses the preempt switch at run time.
  - Added: one line per row for programs, wake-to-run median, 99th, longest, and the 0.5 ms verdict.
