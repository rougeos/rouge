---
id: T1134
title: Files — Let a window rest while it waits for a missing folder
status: done
owner: Files browser agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T866
---

## Goal

In Kit T1086 a Files window showing a missing Home sent another redraw every two seconds. A quiet window can release idle memory after fifteen seconds. Keep looking for the folder and notify the window when its contents or the error actually change.

## Done when

- [x] Reproduce repeated notifications using a generated folder with a listener. Check the initial error, repeated failure, a changed error and recovery.
- [x] Keep retries and completion of pending reads working for all listeners. Preserve the behaviour of successful refreshes and watcher cleanup.
- [x] Read focused results and the shared Kit run on both Linux targets. Check an idle window and recovery before closing.

## Log

- 2026-12-24T00:28Z started: Reviewing FolderCache retries after Kit saw a batch every two seconds on arm64 in run 51472183866.
- 2026-12-24T00:29Z Using the requested joint branch base ad8b82a56. The branch advanced to 7da40353c with no Files changes. Checking live retries, stale readers and all cache consumers.
- 2026-12-24T00:30Z A real listener on a generated, missing Home received ENOENT at 1, 2,004 and 4,006 ms. A file in its place gave ENOTDIR at 6,008 ms. A directory with an item recovered at 8,009 ms.
  - The catch path creates a fresh empty snapshot on each failure. The browser and columns use useSyncExternalStore, while dialogs check snapshot identity. Reuse only the previous failure with the same code and preserve the waiting-reader signal.
- 2026-12-24T00:30Z checked: Reproduce repeated notifications using a generated folder with a listener. Check the initial error, repeated failure, a changed error and recovery.
- 2026-12-24T00:31Z Both new checks failed against ad8b82a56. The retry emitted a second notification and a waiting reader received a different snapshot object.
  - Both pass after reusing the previous snapshot for the same error code. All pending resolution, waiting-reader notification, watch cleanup and retry scheduling still run.
- 2026-12-24T00:32Z On the patched cache, the real timer reported ENOENT once at 1 ms, then ENOTDIR at 6,007 ms and the recovered row at 8,009 ms. Both regression checks, Files typecheck and git diff --check passed.
  - The wider Mac run had 229 passes, 44 skips and an interrupted dialog suite. Its existing 1,000-picture limit case timed out in isolation once and then passed side by side with the unchanged base. Four targeted dialog checks also passed.
  - The two-file patch is ready for coordinator review. Shared Linux results and a running window remain with the coordinators.
- 2026-12-24T00:32Z checked: Keep retries and completion of pending reads working for all listeners. Preserve the behaviour of successful refreshes and watcher cleanup.
- 2026-12-24T00:34Z Reviewed the two-file patch. A serial run of folderCache and dialogRequest passed 69 checks in 7.66 seconds on arm64 macOS with 19 skips. The previously timed-out limit case passed in 177 ms. Identical errors still resolve pending reads and wake a new reader. Waiting for Linux and idle-window coverage.
- 2026-12-24T00:34Z Signed local commit 7c9a15420 against ad8b82a56. Requested a shared Kit run and the missing Home rest check with T1086. No separate workflow.
- 2026-12-24T00:34Z blocked: Waiting for integration in the shared Kit checks, both targets and an idle running window.
- 2026-12-24T00:35Z Kit is trying the signed patch with T1086 in a separate hosted run. Leave a missing folder on screen for 22 seconds, record the idle collection and redraws, then create the folder and verify the file appears.
- 2026-12-24T00:40Z Kit reported the running arm64 result from trial 51474303687 at 482a9729f. The missing folder message stayed still for 22 seconds with one memory collection after 15 seconds. On the next two-second retry the file appeared in one update, followed by 25 seconds with no redraw. Joint Linux checks and landing remain open.
- 2026-12-24T02:50Z Verified that 9afc139f0 in kit/joint-g0 carries the reviewed 7c9a15420 change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 1fc31ffee on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Read focused results and the shared Kit run on both Linux targets. Check an idle window and recovery before closing.
- 2026-12-24T05:06Z done

## Result

An unreadable folder can recover without a redraw on every identical failure. In the running arm64 check the message stayed still for 22 seconds, memory collection ran at 15 seconds and the recovered file appeared on the next retry.
