---
id: T522
title: Every app of ours holds about 50 MB less with the allocator's pools limited to two: measure, then set it for all
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-22
updated: 2026-12-23T20:02Z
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

## Log

- 2026-12-23T19:48Z assigned: t102-quick-look
- 2026-12-23T19:48Z started
- 2026-12-23T19:51Z The bench is written: kit/tests/bench/pools.py at 6b4a0cf4c on kit/t522-pools. A short trial of it runs (gh-51423579159, arm64)
  - Messages, the Tasks app and Files with their window open, and a small app that decodes pictures beside a list; with and without the limit, in turns
  - Told of each: private memory open and after scrolling, how much of it is in the pools, the start, and the frames while a list glides, the longest ones too
  - Read, not measured: the image starts every app through a small shell script before Node, so the setting there would cost no start. The launcher can then take it out of the app's environment, so that no program the app starts inherits it
  - A kept app's 61 MB, seen once on x86_64, did not come back in the job that looked for it (gh-51420374047): about 30 MB each time, on the new code and its base
- 2026-12-23T19:59Z The bench runs all four apps (gh-51424255226, arm64, one round, so a sign and not a result): 32 to 41 MB less private memory with two pools, and the frames alike
  - A find: on arm64 each pool holds almost exactly 2 MB, the size of a huge page, with 21 to 23 pools an app. So the cost may be a huge page a pool, and x86_64 may save less. The bench now counts huge pages, and can turn them off to tell the two apart
  - The full runs are going, six rounds in turns: gh-51425256223 (arm64) and gh-51425269448 (x86_64)
- 2026-12-23T20:02Z The kept app's 61 MB on x86_64 is explained, and it is not the pools (T486's work): the kernel counts a mapped file as the process's own until it is on the disk, so a module built just before adds 32 MB
  - The full runs that are going may have it in their first rounds. The bench now writes the module to the disk first, and tells what it counts of it, from the next run on
