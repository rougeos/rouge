---
id: T955
title: Files — Share unchanged transfer rows across views
status: queued
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:06Z
parent: T797
---

## Goal

With 1,000 short operations and four views, rebuilding every row on each change took 506 ms over the batch in T953. An active copy should not force Files to rebuild hundreds of unchanged results.

Compare reusing stable rows with sharing a single read for one update. Keep the simplest measured improvement. Preserve synchronous notifications, the current time for speed readings and the exact outcome used by each action.

## Done when

- [ ] Replay T953 with the same counts, progress and readers. Separate the gain over one reader from that over four. A read when the clock advances must still show a stalled writer.
- [ ] Test an action taken inside a notification, including cancellation, conflict, stale actions, Quit and a result removed while other views remain open. Previous rows stay unchanged. Keep public results separate from private file identities.
- [ ] Review the change, recheck the queue, speeds and producers, and wait for both Linux targets before landing.
