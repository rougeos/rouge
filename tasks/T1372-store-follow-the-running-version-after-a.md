---
id: T1372
title: Store — Follow the running version after a staged update and a normal restart
status: queued
owner: Store agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:45Z
parent: T851
---

## Goal

After an update completes, the old build can still be running. Close the last copy and reopen the new one while the Store page stays visible. T1273 verified the result of a new inventory. Check what prompts that reading if Watch has the same jobs throughout.

Use generated service and desktop inputs with the current mounted controllers. Compare the local inventory with page state on exit, restart, focus and re-entry. Exercise a second running copy. Keep the network, real installs and live session untouched.

## Done when

- [ ] Trace running builds and the restart indication separately from the completed job. Check what List, Access and Look calls occur, with and without the page selected.
- [ ] Give the smallest repeatable example and the least additional local work needed if the page stays stale. Identify any Kit need without choosing a new polling policy or changing the design.
