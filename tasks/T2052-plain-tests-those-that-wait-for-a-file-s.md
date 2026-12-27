---
id: T2052
title: Plain tests: those that wait for a file's change are red on a busy Mac
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T12:36Z
---

## Goal

The plain tests on the Mac are red now and then, in a different place each time. It is always a test that writes a file and waits for the program to notice. Alone, the same test passes. On the workflow's machines they are green.

Seen on 2026-12-27 on one tree: the reports' folder ("a report changed: not within 3000 ms"), a choice of the computer's kept late (60 s), and the network's state after its file went. In the repeat those passed, and the network's folder that comes and goes was red once.

It costs a second look at every landing. And if the system's word of a change can come this late, an app shows an old state for as long, so the wait itself is worth measuring.

## Done when

- [ ] The tests of the accounts', the network's and the computer's state files, of the standard folders and of the reports' folder pass ten times in a row on a Mac under load, and as fast as today on an idle one
- [ ] Each still fails when the change it waits for never comes, seen once for each
- [ ] What was slow is written down with a measurement: the system's word of a change, or our own pause before reading
