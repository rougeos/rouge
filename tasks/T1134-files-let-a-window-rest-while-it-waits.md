---
id: T1134
title: Files — Let a window rest while it waits for a missing folder
status: in-progress
owner: Files browser agent
area: apps
created: 2026-12-24
updated: 2026-12-24T00:31Z
parent: T866
---

## Goal

In Kit T1086 a Files window showing a missing Home sent another redraw every two seconds. A quiet window can release idle memory after fifteen seconds. Keep looking for the folder and notify the window when its contents or the error actually change.

## Done when

- [x] Reproduce repeated notifications using a generated folder with a listener. Check the initial error, repeated failure, a changed error and recovery.
- [ ] Keep retries and completion of pending reads working for all listeners. Preserve the behaviour of successful refreshes and watcher cleanup.
- [ ] Read focused results and the shared Kit run on both Linux targets. Check an idle window and recovery before closing.

## Log

- 2026-12-24T00:28Z started: Reviewing FolderCache retries after Kit saw a batch every two seconds on arm64 in run 51472183866.
- 2026-12-24T00:29Z Using the requested joint branch base ad8b82a56. The branch advanced to 7da40353c with no Files changes. Checking live retries, stale readers and all cache consumers.
- 2026-12-24T00:30Z A real listener on a generated, missing Home received ENOENT at 1, 2,004 and 4,006 ms. A file in its place gave ENOTDIR at 6,008 ms. A directory with an item recovered at 8,009 ms.
  - The catch path creates a fresh empty snapshot on each failure. The browser and columns use useSyncExternalStore, while dialogs check snapshot identity. Reuse only the previous failure with the same code and preserve the waiting-reader signal.
- 2026-12-24T00:30Z checked: Reproduce repeated notifications using a generated folder with a listener. Check the initial error, repeated failure, a changed error and recovery.
- 2026-12-24T00:31Z Both new checks failed against ad8b82a56. The retry emitted a second notification and a waiting reader received a different snapshot object.
  - Both pass after reusing the previous snapshot for the same error code. All pending resolution, waiting-reader notification, watch cleanup and retry scheduling still run.
