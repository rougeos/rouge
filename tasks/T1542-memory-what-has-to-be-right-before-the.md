---
id: T1542
title: Memory: what has to be right before the guard may pause an app
status: queued
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-25T09:42Z
parent: T1308
---

## Goal

The memory guard is built with pausing switched off: it watches and logs. Before it may pause a person's apps, what the trials showed is put right.

- On a healthy computer that moves memory in and out of the compressed swap, it takes up to about 1 GB too much off the room it believes is left. A cure is measured, not built: count the compressed size, and count only while little is read back. It leaves about 16 MB of that error with three programs in turn, and changes nothing for a runaway program.
- In 2 of 9 runs with swap on disk, systemd's own limit ended a program before the guard paused anything. Why is not known.
- With swap on disk the rule has to count what is free there, with a margin of more than the 10 % at which systemd's limit acts.

## Done when

- [ ] The cure for the estimate is built, with its unit test from the recorded series
- [ ] Why the guard was late in those runs is known, and it is first in repeated runs
- [ ] What the computer does while an app is paused is seen on the test PC, with the desktop's dialog (T1485)
- [ ] The owner has seen the dialog and the two defaults, and says that pausing may be switched on
