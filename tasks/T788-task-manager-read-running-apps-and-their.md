---
id: T788
title: Task Manager — Read running apps and their CPU and memory use
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T12:42Z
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
- 2026-12-23T12:19Z The design is with the two coordinators; no code yet.
  - Proposed: one value with each running app's id, CPU and memory, read in the app's own process, only while watched.
  - Measured with 40 units and one reading a second, on a loaded Linux arm64 machine: 2.7 ms of processor time a reading with the files kept open, 10.5 ms when opened each time.
  - Open: where an app's name and icon come from. Nothing on main gives them from an id.
  - A sandboxed app cannot read these files, so the answer in T787 matters here.
- 2026-12-23T12:20Z Names and icons come from T773's list of installed apps, joined by id. No second lookup.
  - Agreed with the apps coordinator: the source gives ids and numbers only, and a figure with no baseline is unknown.
  - The reading takes one unit at a time with a turn of the loop between, so it never holds the app's drawing.
- 2026-12-23T12:23Z The shape is accepted; the code starts on its own branch from main.
- 2026-12-23T12:42Z The source is written, with its tests; not pushed yet.
  - Checked over real units on Linux: the processor time agrees with the service manager's own count, and a file kept open stops answering when its unit ends (that was an assumption until now).
  - A finding: the kernel says 0 bytes for a small app that has just started. The source gives that as not known.
  - Left: the longest hold of the app's own thread over 40 units, waiting for the shared machine.
