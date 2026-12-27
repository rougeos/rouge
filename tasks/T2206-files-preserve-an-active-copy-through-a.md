---
id: T2206
title: Files — Preserve an active copy through a partial disk eject
status: queued
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T21:33Z
parent: T2031
---

## Goal

The T2203 comparison retired old folder visits on a busy result even if Files missed the closing event. An active writer may be the reason that volume is still open. Use the T2041 copy trial to check which holds can be released and where the finished copy is reported.

Use generated operations, the OS example states and a recording copy. No actual disk, service or user file operations. Keep design and shutdown choices open.

## Done when

- [ ] Compare an observed closing and a missed closing during a copy. Retire idle readers, preserve the running copy and release each hold once. Check the second volume and a fresh visit to the surviving opening.
- [ ] Count dispatches and destination refreshes for completion, error and a new opening at the same path. Check that stale callbacks cannot redirect a refresh or authorize a repeat. Leave a replay and identify what needs a real disk.
