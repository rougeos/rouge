---
id: T419
title: Checks: a wait that runs out says so
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-22
updated: 2026-12-23T20:27Z
---

## Goal

A wait in a check or in the canvas's control server that runs out says so.

From the weekly performance review (T389): a wait that polls, gives up silently and goes on hid a regression for a day (T410: 33 s a run, green). The review lists five more of that shape: the scale change, settle, the sync's slow field, the wait for sockets, and three idle timeouts that are swallowed.

Each prints a line when it runs out, or fails where running out is always a fault, and the job's summary counts them.

## Done when

- [ ] Each wait listed in the review either fails or prints a counted line when it runs out; a run's summary shows the count, zero on main.
- [ ] A new wait of that shape has one helper to use, in the control server and in the tests' library, named in kit/docs/ci.md.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T20:21Z assigned: t298-bar-pictures
- 2026-12-23T20:21Z started
- 2026-12-23T20:27Z Built on kit/t419-waits-say-so (5d36b8d9d), a trial running on a hosted runner.
  - The slow second save of canvas-control.hot-update (3,040 ms on every run) has a cause: Vite's watcher drops a change of a file within 50 ms of the last one it reported, and never reports it. The control server waited its full 3 s for it. Now it tells Vite itself after 100 ms.
  - Fails when it runs out: the device scale (an error, as the window's size since T410), an app's sockets (wait_sockets).
  - Prints a WAIT line: commits that do not stop, a window not at rest, a save the watcher did not report, an update that did not reach the app; and nine places in the checks that dropped a failed idle.
  - One of the review's places is no longer of that shape: demo_checks.py judges its idle.
  - Left as it is, with its reason in a comment: the switching bench, which visits entries that move for ever.
  - The job summary and the shards' sum have a WAIT column and list the lines.
  - Tests: 7 of the server's helper and waits over stand-ins, 4 of the tests' helper and the summary, pass on the Mac.
