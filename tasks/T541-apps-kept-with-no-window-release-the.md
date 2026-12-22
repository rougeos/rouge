---
id: T541
title: Apps kept with no window: release the closed window's host and tree
status: in-progress
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:46Z
---

## Goal

Found while fixing a check of T486 (an app may outlive its last window): when an app that stays running closes its last window, the renderer keeps that window's host and its last tree.

Measured in T486's step 1: 34.1 MB with the window open, 33.6 MB kept, so the close frees about 0.5 MB.

An app that is kept for hours with no window (Files, by design) should hold what it needs to open its next window fast, and not the whole tree of the last one. What is kept on purpose, and what is only not yet freed, is the first thing to find out.

## Done when

- [ ] What the renderer and the framework keep after the last window closes, by size, read with the memory tools we have
- [ ] What is released, and what the next window's opening time then costs, measured both ways
- [ ] The lifetime check's memory bound lowered to what is measured, with its argument

## Log

- 2026-12-22T16:59Z Found while proving T486's first step (2026-12-22): asked for idle, a window the app has closed times out in 3 of 5 rounds at 4 CPUs, never at 2 CPUs, and not when the app's last batch is delayed 300 ms after the close. The agent's reading, not proven: a batch that lands while the window is being torn down leaves its host marked as having work that no frame will ever do. To measure with this task: whether a kept app in that state is at rest (no CPU, no frames).
- 2026-12-22T17:44Z From T486's proof (2026-12-22, six rounds at 4 CPUs with the old check): a kept app whose closed window does not answer idle (1 round in 6: timed out after 5 s) is at rest all the same: under 10 ms of CPU in the 3 s after the close and in the 3 s after the wait, and its frame counter does not move over 6 s. So the fault is in the idle answer for a window the app has closed, not in the app.
- 2026-12-22T17:46Z Raised to now, 2026-12-22: the apps side measured the Files app kept with no window (1,000 files, two watches): 36.2 MB of private memory before its first window, 50.8 MB after one open and close, 163.3 MB after thirty. About 4 MB a cycle, without bound.
  - A lead from the Files agent, confirmed by the coordinator reading the reconciler on main: every host node is put in the reconciler's map of nodes when created, and only the root of a removed subtree is taken out of it (removeChild and removeChildFromContainer forget the child alone); the node's props, with their handlers and records, stay reachable for every descendant. React calls detachDeletedInstance for each host node of a deleted subtree, which today only releases image bytes.
  - So this is not only the kept app: any subtree removed in any app leaves its descendants behind. How much of the 4 MB a cycle is this, and how much the renderer's own kept host, is to measure.
- 2026-12-22T17:46Z assigned: performance agent
- 2026-12-22T17:46Z started
- 2026-12-22T17:46Z started
