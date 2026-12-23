---
id: T938
title: Files — Keep useful list thumbnails after browsing large icons
status: queued
owner: Files thumbnail agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:24Z
parent: T524
---

## Goal

A large grid thumbnail took the space of 36 list thumbnails in T934. Find out what people would pay in repeated work after switching views. Measure a bounded cache of generated entries under pressure before choosing a policy.

Reuse the T934 image helper and Kit T768 where feasible. Use scratch storage and generated images only. Keep access and freshness checks intact.

## Done when

- [ ] Reuse a generated set of mixed images. Compare recent-use eviction with protected list space and separate size limits. Include repeated scrolling through a large grid followed by returning to a list.
- [ ] Measure retained entries, allocated space and time to the first rows across fresh processes. Compare raw bytes and lossless compression off the main thread. Record the limits of the trial.
- [ ] Recommend a starting limit and how the two views should share it. Return the evidence for the owner decision. Leave real persistence disabled.
