---
id: T201
title: Behaviour shard 1: a 300 s guard with 5 s of margin fails main
status: done
owner: coordinator
area: kit
created: 2026-12-18
updated: 2026-12-27T21:44Z
---

## Goal

Main's run 50361012610 (on stage 13 of T161) failed with nothing failing: the first behaviour shard's first run (the components' main, menus and tables parts in one process) was stopped by its own 300 s guard after 230 of its checks.

Read from two passing runs of the same day: that run takes 295 s on a runner (builds end to its '0 failures': 18:47:06 to 18:52:01 and 18:26:59 to 18:31:54), so the guard had 5 s of margin and any slower runner fails the whole run.

The guard is there to stop a hang, not to budget the checks. Raise it, and say where the 295 s go so the weekly performance review can cut them.

## Done when

- [x] The guard is raised; a run on main passes with it
- [ ] The time of that run is in the performance review's list, with what it is spent on

## Log

- 2026-12-18T19:02Z started
- 2026-12-18T19:02Z The guard raised from 300 s to 900 s on main as bfef74d2, committed by the coordinator directly (one line, test tooling; main's own run is its proof).
  - The other guards read from the same failed log: the prototypes' run took 183 s of its 300.
- 2026-12-18T19:42Z checked: The guard is raised; a run on main passes with it
- 2026-12-18T19:42Z Main's run 50367476540 (on 6c78c4d1, with the guard at 900 s) passed, both architectures. Left for the weekly performance review: where the 295 s of that run go.
- 2026-12-22T02:06Z blocked: the coordinator: no agent is at work on it. Only its last item is open; the shards were re-cut since (T359), so it is to be closed or re-measured at the next performance review
- 2026-12-27T21:44Z done

## Result

The guard is raised and main passes. The time question of item 2 is overtaken: the framework's checks are cut into ten shards of equal length now, with every step's time printed (T2140).
