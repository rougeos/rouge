---
id: T1842
title: Files — Find why a visible folder link can stay disabled after refresh
status: queued
owner: Files navigation agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:29Z
parent: T1841
---

## Goal

One T1841 Mac replay timed out at navigation.test.mjs line 1132. A folder link reported as visible once stayed disabled after an unchanged refresh. The same test then passed alone three times each with the original and revised launcher.

Trace listing, watch and visible range events using generated folders in a private archive. Find out if the person could see a disabled link in the chooser or if the test has an extra watcher event. Leave launcher and preview changes separate.

## Done when

- [ ] Compare the parent and revised code in the affected area. Try a controlled late watch event as well as the manual invalidation. Distinguish a changed snapshot, a missed check and a stale link.
- [ ] Report the smallest failing order or what is still unknown. If reproducible, propose a private correction and demonstrate that it still catches a real missed check. Do not lengthen waits or drop coverage.
