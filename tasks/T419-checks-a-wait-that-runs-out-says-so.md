---
id: T419
title: Checks: a wait that runs out says so
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T04:58Z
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
