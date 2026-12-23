---
id: T930
title: Files — Queue a whole copy selection before starting the first file
status: queued
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:08Z
parent: T797
---

## Goal

One copy can publish its result before Files has checked the rest of a selection. That changes the destination listing and can prevent the other files from entering the queue.

Check the ordered rows together, then submit one job per file before the first dispatch. Respect an explicit cancellation during preparation.

This covers regular files in existing folders. Once work starts, each job can succeed, fail, be canceled or require a choice independently. Leave moves and the storage of interrupted work unchanged.

## Done when

- [ ] Reproduce the T927 race with delayed replies. Prepare one ordered selection against both displayed folders before scheduling. Never silently discard an entry or submit a partial group when a check fails.
- [ ] Keep two active slots, per-file conflicts, cancellation and original source and parent checks at dispatch. Verify byte names, repeated rows, destination changes during preparation, current Quit behavior and a listener reading a snapshot.
- [ ] Measure preparation with 1, 16 and 256 regular files. Check the actual Files producer in generated folders on both Linux targets and review before landing. Keep visual interaction with T797.
