---
id: T274
title: Scheduler tuning: the compositor and our interface first, and a game mode
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T02:22Z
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
