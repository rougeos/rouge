---
id: T1134
title: Files — Let a window rest while it waits for a missing folder
status: in-progress
owner: Files browser agent
area: apps
created: 2026-12-24
updated: 2026-12-24T00:29Z
parent: T866
---

## Goal

In Kit T1086 a Files window showing a missing Home sent another redraw every two seconds. A quiet window can release idle memory after fifteen seconds. Keep looking for the folder and notify the window when its contents or the error actually change.

## Done when

- [ ] Reproduce repeated notifications using a generated folder with a listener. Check the initial error, repeated failure, a changed error and recovery.
- [ ] Keep retries and completion of pending reads working for all listeners. Preserve the behaviour of successful refreshes and watcher cleanup.
- [ ] Read focused results and the shared Kit run on both Linux targets. Check an idle window and recovery before closing.

## Log

- 2026-12-24T00:28Z started: Reviewing FolderCache retries after Kit saw a batch every two seconds on arm64 in run 51472183866.
- 2026-12-24T00:29Z Using the requested joint branch base ad8b82a56. The branch advanced to 7da40353c with no Files changes. Checking live retries, stale readers and all cache consumers.
