---
id: T2258
title: Files — Preserve completed copy results when quitting with Finish
status: queued
owner: apps-transfer-finish
area: apps
created: 2026-12-28
updated: 2026-12-28T00:32Z
parent: T856
---

## Goal

When a person chooses Finish before quitting, wait for the result saves that Files already scheduled for completed transfers. A brief database lock should not erase the answer. Carry the T2256 correction on top of T2249.

Stay within the current retry limit. Do not retry the transfer, wait on a new timer or change the behavior of Stop, external shutdown or the transfer window.

## Done when

- [ ] Cover the early Quit on the original queue and the corrected case with two outstanding answers, a second refusal and a change of mind. Keep the host informed until the last scheduled write returns.
- [ ] Check the Files types and targeted queue and store suites, then review the branch with Kit for both Linux architectures. Confirm the files on main after landing.
