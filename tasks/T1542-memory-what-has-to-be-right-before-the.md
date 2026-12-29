---
id: T1542
title: Memory: what has to be right before the guard may pause an app
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-29T10:36Z
parent: T1308
---

## Goal

The memory guard is built with pausing switched off: it watches and logs. Before it may pause a person's apps, what the trials showed is put right.

- On a healthy computer that moves memory in and out of the compressed swap, it takes up to about 1 GB too much off the room it believes is left. A cure is measured, not built: count the compressed size, and count only while little is read back. It leaves about 16 MB of that error with three programs in turn, and changes nothing for a runaway program.
- In 2 of 9 runs with swap on disk, systemd's own limit ended a program before the guard paused anything. Why is not known.
- With swap on disk the rule has to count what is free there, with a margin of more than the 10 % at which systemd's limit acts.

## Done when

- [ ] The cure for the estimate is built, with its unit test from the recorded series
- [ ] Why the guard was late in those runs is known, and it is first in repeated runs, on compressed swap and on swap on disk; the longest silences came in the runs where it paused late or never
- [ ] What the computer does while an app is paused is seen on the test PC, with the desktop's dialog (T1485)
- [ ] The owner has seen the dialog and the two defaults, and says that pausing may be switched on

## Log

- 2026-12-25T11:22Z reworded item 2 of 'Done when'; it was: Why the guard was late in those runs is known, and it is first in repeated runs
- 2026-12-25T11:22Z From T1520, which is closed: what this task takes over.
  - A person who signs in or unlocks while the memory is full waits for the password check: at worst 18 s with swap on disk and 8 s with compressed swap, against 0.8 s usually. The kernel makes the check free memory itself before it gets any.
  - The session's own programs are protected already, and kept answering in all six runs.
  - A candidate: a ceiling on the memory of all apps together (6.4 of 8 GB was tried), so that the app that fills the memory frees it. Worst 2 s on disk and 4 s compressed, once each; the figures swing too much to call that proof. It needs repeats, a rule for its size on other computers, and a look at what it does to the guard's own estimate.
  - Order: first the guard in time, then the ceiling if the check is still slow.
- 2026-12-29T10:36Z started
