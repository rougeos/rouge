---
id: T1332
title: Store — Check a grouped update across multiple windows and interrupted replies
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T851
---

## Goal

The service accepts UpdateAll. Its shared runtime job may succeed while individual updates fail. T1256 compared readings and T1273 covers a single selected app. Use the combined Store and Kit on generated replies to test what an Updates page can safely start and report.

Follow a second press in a different window, an automatic update already running, a lost reply, cancellation and an unrelated job. Preserve the app page and local progress when changing pages. No interface design or real job.

## Done when

- [ ] Compare the current action and job controllers against a private example with the real Kit spelling and request shape. Count requests, watches, stale results and inventory refreshes. Record the smallest change needed and any unknowns.
- [ ] Replay a quiet success, partial failure, absence and reconnect with both reply orders. Verify no automatic repeat or mistaken cancellation. Separate implementation and product decisions.

## Log

- 2026-12-24T08:13Z started
- 2026-12-24T08:14Z The shared Store source already decodes updateAll, shared work and individual failures. Current actions target selected apps and their Cancel is specific to Install.
  - An explicit UpdateAll during an automatic sweep can claim the same job and its parts for the person. Testing that case separately from passively following the current sweep.
