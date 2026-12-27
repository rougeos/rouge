---
id: T2250
title: Files — Check a queued copy that misses its turn during a lock
status: queued
owner: apps-transfer-claim
area: apps
created: 2026-12-27
updated: 2026-12-27T23:50Z
parent: T856
---

## Goal

In T2247 a third transfer stayed pending when another writer prevented the queue from claiming it. Find out if a live window can recover it by itself, and how to distinguish an unstarted request from a transfer whose result is uncertain.

Use only a disposable database and recording producers. Keep this separate from saving the answer of a transfer that already ran.

## Done when

- [ ] Reproduce the missed claim with both slots in use. Read the two windows before and after release and after reopening. Check if ordinary queue activity, Finish or Stop releases the request.
- [ ] If it stalls, try a bounded correction privately. Prove the producer can run only after a matching live claim and never after a stale, canceled or restored request. State what requires a product choice.
