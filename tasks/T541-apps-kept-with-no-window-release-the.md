---
id: T541
title: Apps kept with no window: release the closed window's host and tree
status: in-progress
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:58Z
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
- 2026-12-22T17:50Z The apps side's control run, 2026-12-22 (the test's inspection turned off, to rule the instrumentation out): the same growth, 51.0 MB of private memory after the first close and 160.3 MB after the thirty-first, unchanged after 4 s at rest. So the inspection is not the cause.
  - The same run read the JavaScript heap: 12.9 MB before the first reopen, 23.1 MB before the thirtieth. So of about 109 MB of growth, about 10 MB is in JavaScript (the reconciler's map is there) and about 99 MB is native: the core's tree, the renderer's kept host, or what they hold (text, images, layers). The coordinator's reading: the reconciler's leak is real and the smaller part; the native side is where the measurement goes first.
- 2026-12-22T17:54Z Branch kit/t541-release-tree, head ce2368af ([skip ci]); measuring job 20261222-175355-913d submitted.
  - The lead holds, in the reconciler we pin (react-reconciler 0.34): after the commit, React visits each fiber of a deleted subtree and calls detachDeletedInstance for every host component in it, the root included. It is reached only through a parent's deletions, never for a node still mounted. removeChild sees the root alone. So the fix is to forget each node in detachDeletedInstance (commit 8b0d36f6).
  - A message for an id that is gone: the handler's lookup returns at once. The one exception is 'rows', which is answered so that a frame waiting for rows does not hang. Nothing else reads the map.
  - The core's tree deletes a removed subtree recursively, with its inputs, rows, lists and arrangements. Reading it shows no table that keeps the removed nodes.
  - New counters: stats.nodes (the reconciler's map), and an inspect op 'memory' with the core's tables, the backend's editors, and glibc's bytes in use against those it holds free. The lifetime app takes LIFETIME_ROWS (that many buttons, each with a handler) and a 'memory' command (JS heap after a forced collection, the map's count, live HostNodes).
  - The check, kit/packages/react/test/forget.test.mjs, is part of npm test: after a subtree's removal, the map's count is back to its value before the subtree, exactly, and so is the count of live HostNodes.
  - The job measures, at 4 CPUs, thirty cycles with 1,000 buttons, before and after the fix: private memory by mapping, the JS heap, the map, the core's tables and malloc's in-use bytes.
- 2026-12-22T17:58Z Waiting: job 20261222-175355-913d is fourth in the remote machine's line for a slot (submitted 17:53Z). Meanwhile I'm reading the renderer's close path: release_gpu_when_closed destroys the window and its GPU device on close, and an open recreates them.
