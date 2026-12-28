---
id: T2256
title: Files — Let the pending result reach disk before Finish quits
status: queued
owner: apps-transfer-finish
area: apps
created: 2026-12-28
updated: 2026-12-28T00:27Z
parent: T856
---

## Goal

T2250 showed that accepting Quit after Finish could discard the pending result of another completed copy. Reproduce the race on T2249 alone. Try allowing the already scheduled write to complete before asking the host to exit.

Use a private queue change with a recording host and disposable database. Preserve Stop, Cancel Finish and closing from outside. Keep the proposed window and policy unchanged.

## Done when

- [ ] Compare a successful and a failed copy against brief and persistent contention. Check Finish, Cancel Finish, Stop and a refused Quit. Show whether an unrelated callback or a second copy can cause an early exit.
- [ ] Report the smallest viable correction, a limit on waiting and what survives reopening. Run the relevant queue regressions and count any replay. Keep real desktop shutdown separate.
