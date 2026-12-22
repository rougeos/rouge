---
id: T522
title: Every app of ours holds about 50 MB less with the allocator's pools limited to two: measure, then set it for all
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T14:45Z
---

## Goal

Found while building T486's first step. The C library's allocator keeps a pool of memory for each of a process's threads. In an app of ours that was 78 MB of a windowless process's 88 MB of private memory; with the pools limited to two (MALLOC_ARENA_MAX=2) the same process held 33 to 36 MB, and its frames were as quick (T486's figures, kit/docs/proposals/app-lifetime.md, section 2).

T486 sets the limit only for an app that runs without a window. The agent's finding: every app of ours would hold about 50 MB less private memory with it.

That is 50 MB an app on every machine, for one setting, so it is measured before anything else that only improves a brick.

To settle first, by measurement: the saving for an ordinary app with its window open (the canvas, Messages, the Tasks app), on the CPU painter and on a GPU; that frame times, scroll and start time do not move (the bench and the behaviour suite's timed checks); and where the setting goes: the launcher's one new start costs about 14 ms of a cold start, a unit file or the session's environment costs nothing.

## Done when

- [ ] Measured: private memory with and without the limit for three ordinary apps, window open, with frame and start times beside them
- [ ] If it holds: set for every app of ours where it costs no start time (the session's environment or the app's unit, agreed with the base system's coordinator), with a memory bound in a check
- [ ] kit/docs/changes.md says so; read on a run; on main
