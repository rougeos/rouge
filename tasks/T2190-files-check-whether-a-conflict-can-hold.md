---
id: T2190
title: Files — Check whether a conflict can hold Quit with no visible action
status: queued
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T20:21Z
parent: T856
---

## Goal

When a name conflict arrives during a database lock, the queue can count it as unfinished while the saved reading can show only an uncertain claim. Find out whether someone choosing Finish can still resolve the conflict once the lock clears.

Use the current queue, recording producers and generated data. Compare normal completion, a failed transfer and a name conflict. If a conflict is hidden, try a narrow recovery of the observed result without starting the operation again. Keep the T797 design and shutdown policy open.

## Done when

- [ ] Trace the same transfer from both readers and the Quit callback through the lock and its release. Show which actions the person can actually reach and what persists on reopen.
- [ ] If the conflict becomes unreachable, demonstrate a bounded way to recover its choice or explain what blocks it. Count producer calls and separate a deliberate choice from automatic replay.
