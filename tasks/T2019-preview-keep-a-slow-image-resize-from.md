---
id: T2019
title: Preview — Keep a slow image resize from delaying a second document
status: in-progress
owner: Preview reader agent
area: apps
created: 2026-12-27
updated: 2026-12-27T09:37Z
parent: T103
---

## Goal

Preview can read two pictures at once. A resize waits for an earlier read of the same document to stop. Check whether that wait also takes the second place and delays another document.

Use generated documents and delayed reads. Preserve the limit of two simultaneous reads and keep a window’s own reads in order. Leave the design preview alone.

## Done when

- [ ] Run the existing window controller with a held read, one or more resize requests and an independent reader. Measure which requests start, which files close and which images are released.
- [ ] If the second reader is delayed, compare a small change with the original. Check both close orders, cancellation and repeated requests without opening a window.
- [ ] Review the comparison and identify which cases the deployed launcher can reach. Route a demonstrated correction through Kit’s checks.

## Log

- 2026-12-27T09:37Z started: Trace the window controller with a held read, a fitted resize and a second document. Measure starts and releases with the existing generated fixtures.
