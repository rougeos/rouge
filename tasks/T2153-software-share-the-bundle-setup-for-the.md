---
id: T2153
title: Software — Share the bundle setup for the three controller tests
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T17:49Z
parent: T2112
---

## Goal

The importer trials T2142 and T2148 used the index tests. Now remove only the repeated bundle and scratch setup in the three direct Software suites. Preserve each entry’s exports, mocks, isolation and generated data. Keep production code and the native reader unchanged.

Use an existing test helper where it fits. Leave a test-only patch for review, separate from the importer and the Kit changes.

## Done when

- [ ] Run each of the access, index and jobs suites separately and all three together before and after. Compare named tests, failures and skips. Check scratch cleanup and separate module state.
- [ ] Report the size and scope of the change, any conflict with T2148 and whether the patch can join a grouped Kit run. No production change.

## Log

- 2026-12-27T17:49Z started
