---
id: T1914
title: Files — Exercise selection recovery after the first folder read fails
status: queued
owner: Files restore test agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:18Z
parent: T1906
---

## Goal

Cover T1906 with a deterministic regression through the real Files restore and folder cache logic. Check restoration of the same item and rejection of a replacement. Supersede recovery with a newer action, including closing during the wait.

Keep the tests in the existing Files suites. Production changes have a separate owner.

## Done when

- [ ] The original code fails on a temporary error with the original folder returned. A new item with the same name stays unselected.
- [ ] Check independent cancellation cases, including late results, with a focused replay. Report the exact checks that ran and those still waiting for the shared run.
