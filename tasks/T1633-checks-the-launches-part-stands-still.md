---
id: T1633
title: Checks: the launches part stands still now and then, as it starts a second copy
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T01:16Z
---

## Goal

The behaviour part `launches` ran into its 240 seconds twice, on 2026-12-24 (run 51675901905) and on 2026-12-26 on main (run 51943043124), both on arm64, both at the same place. It stops the app that owns the name (`launches.copies.owner-hangs`) and starts a second copy.

What the kept lists show, the same both times:

- the second copy had run and ended, and waits to be read as ended;
- the check's main thread stands in Python's own start of a program, reading the pipe that tells whether the start worked;
- no process in the list holds the other end of that pipe.

So the app is not what stands still. The checks after this one are not run then, and the job is red.

## Done when

- [ ] What holds the read is known, or shown to be outside our code by a small program that does the same
- [ ] The part passes 100 times in a row on a hosted runner, or gives a line of its own at once in place of using up its time

## Log

- 2026-12-27T01:16Z Seen again on x86_64 in main's run 52032951670, at the same place: after the check of the rate of all copies, as the next one starts a program. The job is repeated.
