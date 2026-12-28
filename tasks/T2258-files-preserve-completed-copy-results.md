---
id: T2258
title: Files — Preserve completed copy results when quitting with Finish
status: in-progress
owner: apps-transfer-finish
area: apps
created: 2026-12-28
updated: 2026-12-28T00:36Z
parent: T856
---

## Goal

When a person chooses Finish before quitting, wait for the result saves that Files already scheduled for completed transfers. A brief database lock should not erase the answer. Carry the T2256 correction on top of T2249.

Stay within the current retry limit. Do not retry the transfer, wait on a new timer or change the behavior of Stop, external shutdown or the transfer window.

## Done when

- [ ] Cover the early Quit on the original queue and the corrected case with two outstanding answers, a second refusal and a change of mind. Keep the host informed until the last scheduled write returns.
- [ ] Check the Files types and targeted queue and store suites, then review the branch with Kit for both Linux architectures. Confirm the files on main after landing.

## Log

- 2026-12-28T00:34Z started: Preparing the reviewed T2256 queue correction against the signed T2249 revision with focused SQLite checks for Finish, a sustained lock and Cancel Finish.
- 2026-12-28T00:34Z Pressure rose before checkout. Deferring the sparse worktree and local runs while preparing the test cases privately.
- 2026-12-28T00:36Z Prepared the two additional cases with the existing blocked-answer fixture. They check one quit after the second write refusal and no quit when Finish is canceled while its result still needs saving. The guarded replay will run all three against the original queue first.
- 2026-12-28T00:36Z Kit confirmed that the current joint run already includes T2249. The Finish correction can follow in the next combined run after local review.
