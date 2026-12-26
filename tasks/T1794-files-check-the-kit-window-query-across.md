---
id: T1794
title: Files — Check the Kit window query across startup and a delayed restore
status: queued
owner: Files window agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:20Z
parent: T1678
---

## Goal

The public JavaScript call for T1771 is now committed on the Kit branch. T1792 used a simulation. Compare the actual exported function with Files on generated records, including what happens between the reply and the continuation that reads it.

Keep manual recovery open in Q540. Use a generated host and temporary database only. Leave all real records alone.

## Done when

- [ ] Exercise the exported call with a held restore, unknown answer, a newly mentioned or rendered window and a local restore that begins while the answer is pending. Confirm that a stale reply cannot affect a replacement or a new session.
- [ ] Compare the application’s own remaining duties with the Kit example. Give a repeatable replay with exact revisions and the boundary of the simulated host. No expiry or cleanup policy.
