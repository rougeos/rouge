---
id: T2796
title: Web engine: pages come back when the engine stops answering
status: in-progress
owner: apps-t2796
area: kit
created: 2026-12-30
updated: 2026-12-30T17:16Z
---

## Goal

Today an engine that has stopped answering leaves its pages still: they are told as silent after five seconds and stay so until the app is restarted. An engine that ends by itself is started again; one that hangs is not.

Seen in a trial, not in daily use.

## Done when

- [ ] When the engine stops answering for good, its pages say so and can be loaded again without restarting the app
- [ ] A page that only takes long is not ended for it
- [ ] A check covers it on both processors

## Log

- 2026-12-30T17:16Z started: Apps is carrying this for Kit on kit/t2796-web-recovery. Compare an unresponsive engine with an engine serving a slow page. Verify recovery on both processors. Kit reviews and lands.
