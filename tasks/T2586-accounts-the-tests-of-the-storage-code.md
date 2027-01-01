---
id: T2586
title: Accounts: the tests of the storage code are in a file of their own
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T23:17Z
---

## Goal

The largest file of the base system, os/accounts/src/space.rs, has 9,102 lines, and more than half of them are its tests. They move out word for word, as the other services have it.

It starts when no open branch changes that file (T1389's review).

## Done when

- [x] The same tests by name and number before and after, and the account tests are green

## Log

- 2026-12-29T13:14Z started
- 2026-12-29T13:14Z An agent moves the tests into a file of their own, and repairs T2494's last case after it, since both change the same file.
- 2026-12-29T13:15Z started
- 2026-12-29T14:16Z The storage code's tests are in two files of their own, the same 626 names before and after. One other test that reads the source folder needed a line. On a work branch.
- 2026-12-29T16:17Z The storage tests are in files of their own: the same 626 names before and after, 530 unit tests pass. Read and in image 29.
- 2026-12-29T17:25Z In image 29. Its first build is ending; the full run comes right after.
- 2026-12-29T19:05Z In image 29, whose full run began at 18:34Z; it goes on with that run's result.
- 2026-12-29T21:36Z blocked: Built and read; in image 29, whose full run is going. Closed or tried further once it is on main.
- 2026-12-29T23:17Z checked: The same tests by name and number before and after, and the account tests are green
- 2026-12-29T23:17Z done

## Result

On main with image 29: the storage code's tests are in files of their own, the same 626 names before and after, and the account tests are green.
