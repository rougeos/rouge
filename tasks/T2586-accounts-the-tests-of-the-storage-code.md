---
id: T2586
title: Accounts: the tests of the storage code are in a file of their own
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T13:15Z
---

## Goal

The largest file of the base system, os/accounts/src/space.rs, has 9,102 lines, and more than half of them are its tests. They move out word for word, as the other services have it.

It starts when no open branch changes that file (T1389's review).

## Done when

- [ ] The same tests by name and number before and after, and the account tests are green

## Log

- 2026-12-29T13:14Z started
- 2026-12-29T13:14Z An agent moves the tests into a file of their own, and repairs T2494's last case after it, since both change the same file.
- 2026-12-29T13:15Z started
