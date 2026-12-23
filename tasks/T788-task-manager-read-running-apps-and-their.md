---
id: T788
title: Task Manager — Read running apps and their CPU and memory use
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T12:13Z
parent: T506
---

## Goal

T506 needs a read-only Kit source for apps in the current session. OS confirmed the session can read app.slice. Use desktop IDs for names and icons. One app may have several units.

Check cpu.stat usage_usec over elapsed time and memory.stat anon, kernel and shmem. Agree on the CPU basis and handling of unavailable or reset counters.

## Done when

- [ ] Show a two-unit app, one remaining unit, exit and restart with the same ID. Avoid process command lines and other sessions.
- [ ] Report limits and cost to Apps. Expose no actions or additional permissions. Leave packaging to the owner’s choice.

## Log

- 2026-12-23T12:13Z assigned: t656-app-package
- 2026-12-23T12:13Z started
- 2026-12-23T12:13Z Started with the design, no code yet.
  - Asked the apps coordinator for the OS side's list of files and for what the list must show.
