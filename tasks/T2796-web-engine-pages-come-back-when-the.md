---
id: T2796
title: Web engine: pages come back when the engine stops answering
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T14:47Z
---

## Goal

Today an engine that has stopped answering leaves its pages still: they are told as silent after five seconds and stay so until the app is restarted. An engine that ends by itself is started again; one that hangs is not.

Seen in a trial, not in daily use.

## Done when

- [ ] When the engine stops answering for good, its pages say so and can be loaded again without restarting the app
- [ ] A page that only takes long is not ended for it
- [ ] A check covers it on both processors
