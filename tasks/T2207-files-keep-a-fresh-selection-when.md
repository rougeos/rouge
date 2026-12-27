---
id: T2207
title: Files — Keep a fresh selection when another window releases earlier holds
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:42Z
parent: T2031
---

## Goal

In T2206 a delayed release across the volume could discard a new selection in another window. Try the two orders with Kit’s holdEntries and releaseHeld in one process on disposable Linux files.

Compare delayed cleanup with waiting for active calls to answer and the earlier cleanup to finish before taking fresh holds. Keep storage policy and the app unchanged.

## Done when

- [ ] Check two windows on the same mount, a hold being acquired and a late or repeated cleanup. Distinguish simulated timing from native results.
- [ ] Show whether the new selection still works, account for released items and leave the steps to reproduce the result. Identify any gaps that need a service or a real disk.
