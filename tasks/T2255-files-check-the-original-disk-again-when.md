---
id: T2255
title: Files — Check the original disk again when a waiting copy gets its turn
status: queued
owner: apps-transfer-claim
area: apps
created: 2026-12-28
updated: 2026-12-28T00:15Z
parent: T2031
---

## Goal

A copy may have to wait a second time before it starts when the queue cannot write to its database (T2250). During that pause an external drive can close, return under the same name or become read-only. Check what happens to the waiting copy and its neighbors.

Use the real queue with a disposable database and simulated disks. Reuse the original access checks from T2039 and T2138 where possible. Keep the experiment private. Do not touch real drives or change the window under review.

## Done when

- [ ] Compare an uninterrupted request with a changed source or destination during the delay. Include a destination that becomes read-only and the same path on another drive.
- [ ] Count which attempts reach the producer, including an unaffected queued transfer. Check the saved history after reopening. Distinguish what needs the real Kit handoff.
