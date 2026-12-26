---
id: T1761
title: Store — Check local catalog changes with the installed service
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:25Z
parent: T1728
---

## Goal

Use a disposable TEST system and generated local sources to check what the Store can learn from T1707. A catalog refresh should be distinguishable from a source replacement, including after a reconnect. This is separate from the T508 preview.

Use only the test account and generated files. Prepare the observer offline first.

## Done when

- [ ] Compare Watch and List through a refresh and source changes. Check a stable second source and reconnect. Record whether any saved listing or icon could be reused incorrectly.
- [ ] Identify the system and reader versions, distinguish offline controls from installed results, capture read counts and timing, and leave a reproducible replay after shutdown.

## Log

- 2026-12-26T19:24Z Confirmed the published arm64 TEST artifact 17930097292 at 566507e5a in run 51989069045. The image job passed. OS identified four failures in desktop test expectations on x86_64. All app service checks passed there. Prepare the private disk without booting it.
- 2026-12-26T19:25Z started
