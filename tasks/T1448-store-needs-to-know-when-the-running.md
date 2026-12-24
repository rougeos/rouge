---
id: T1448
title: Store needs to know when the running build changes
status: queued
owner: coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T12:39Z
parent: T1445
---

## Goal

In T1443 an installed update left version one open on version two. After normal exit a fresh List cleared Restart within 63 ms in two arm64 trials. Watch correctly kept the completed job’s original result. A Store page left open gets no new inventory reading. An exit reported before the list changes can also leave the page out of date.

## Done when

- [ ] Provide or identify an account-scoped change indication for current running builds once a new List can see the change. Preserve completed job history. Include the same number of processes after a replacement, where the commit changed.
- [ ] Show the smallest supported consumer example for Kit and Store. Check a normal exit, immediate relaunch and interrupted reading without assuming a failed request means the app stopped.
