---
id: T1648
title: Files — Check whether edits reach the detail pane on a busy Mac
status: in-progress
owner: Files review agent
area: apps
created: 2026-12-26
updated: 2026-12-26T12:54Z
parent: T1625
---

## Goal

Kit saw two timeouts in five runs of the entry details test on a busy Mac. A quiet run passed. Identify which event the test misses and whether a person can be left looking at an old size or date.

## Done when

- [ ] Separate invalidation, reread and modification time in the failure report. Measure the event order and test an edit while the previous read is still pending.
- [ ] Demonstrate the cause or record the remaining uncertainty. Preserve coverage of the stale read and the departed reader without extending a timeout on speculation.

## Log

- 2026-12-26T12:51Z started: Comparing watcher delivery, invalidation and the final reading on generated private files. The Files tree on current origin/main matches the reported revision.
- 2026-12-26T12:54Z The reported stack is at the invalidation wait on line 621. The old read is still held there, so a newer value cannot clear that signal between polls. Real runs have delivered all edits so far. Controlled timing separated an early invalidation discarded by the test from a silent watch that left the old size visible through two unchanged directory checks.
