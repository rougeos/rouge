---
id: T1988
title: Our services: a log line that nobody reads never ends a program
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T06:53Z
parent: T1888
---

## Goal

A program of ours goes on when nobody reads its log.

Found on 2026-12-27 by the new crash check (T1888): the power service was cut off in two of four test runs. The desktop, which reads its log lines, had ended. The next line could not be written, and our Rust programs are built so that this ends them on the spot.

The power service is repaired with T1888. The same is in twelve more programs, the account service among them. There the system keeps the log open, so it is rare; but a log line must never be able to end a program in the middle of its work.

## Done when

- [ ] Each of our programs that is built to stop at an internal error drops a line it cannot write, and goes on
- [ ] A test for the account service and the apps service: their log's reader goes away in the middle of a change, and the change is finished
- [ ] A check refuses a new program of ours without it
