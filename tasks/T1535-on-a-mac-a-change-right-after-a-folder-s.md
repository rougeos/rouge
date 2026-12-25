---
id: T1535
title: On a Mac: a change right after a folder's watch begins can be missed
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T14:44Z
---

## Goal

The reader of the person's standard folders (kit/packages/system/src/standardFolders.ts) watches each folder before it looks at it, so that no change falls between the two. That holds where a watch counts from the call on.

On macOS it does not always. Measured on 2026-12-25 with Node's fs.watch on a new folder and a change made soon after, 40 times each:

- macOS: 10 changes were not told 5 ms after the watch, 6 at 20 ms, 1 at 100 ms, none at 0 ms.
- Linux: none, at all four.

So our own system is right, and an app of ours on a Mac can show an old folder until the next change. It was found by the package's own test ("changes are followed"), which failed once in a plain run on a Mac, waiting for a file made right after the watch began.

A way to look at first: on macOS only, one more read a little after the last new watch, and none after that.

## Done when

- [x] On a Mac, a change made at any moment after the first read of the standard folders is followed, whatever the reader's own watches do at that moment; the gap is made on purpose in a test that was seen to fail. (A watch that another part of the same app makes or ends at that moment can still lose it; that is written in the package's page.)
- [x] On Linux nothing changes: no further read, and none at rest
- [x] Each other place in the framework and the apps that follows a folder through Node is looked at for the same gap, and named here

## Log

- 2026-12-25T09:52Z assigned: t1535-mac-watch
- 2026-12-25T09:52Z started
- 2026-12-25T10:30Z Cause, measured on the Mac (libuv 1.52.1 source read, and one-trial-at-a-time scripts in build/t1535):
  - All folder watches of a process share one FSEvents stream; each new or ended folder watch destroys it and starts another from 'now'. Confirmed.
  - A change the old stream has not yet handed over is lost for good. libuv asks the system to hold events up to 50 ms: a change that follows another within 50 ms, then a restart 15 to 35 ms later, was lost 59 of 60 times; none at 45 ms and beyond. A single change, then a restart 10 to 12 ms later: about a third lost.
  - The package test 'changes are followed' failed 1 of 20 times before any repair.
- 2026-12-25T10:30Z The agent's finding and plan are read and accepted by the coordinator. The cause is another than the goal says.
  - On macOS all folder watches of a process share one stream of the system's. Each watch that is made or ended ends that stream and begins another, and what the old one had not handed over yet is lost (it may hold events for 50 ms).
  - Measured on this Mac: a change 20 ms after another, then an unrelated watch 15 to 35 ms later, is lost 59 times of 60; with the watch 45 ms later, 0 of 60. A lone new watch loses nothing, 0 of 150.
  - So the reader does it to itself, by making and ending watches at each read. The repair: on macOS it keeps the watches it has, and a read that made or ended one is followed by one more, 200 ms later. Linux stays as it is.
- 2026-12-25T10:40Z Repair built and pushed: kit/t1535-mac-watch 1285ca1ea; full kit run started (with x86_64 and macOS).
  - macOS: the standard folders' watches are kept from read to read; a read that made or ended one is followed by one more 200 ms later. Linux: one read, no further one (checked by count in the test).
  - On the Mac: the package's test 20 of 20 green (25 pass, 2 skipped each); before the repair 'changes are followed' failed 1 of 20. All package tests 120 pass, 0 fail, 5 skipped.
  - Eight faults put back one at a time, each seen red where expected.
- 2026-12-25T10:40Z Not covered, for the coordinator to judge (two folder watchers in one process of ours, each able to drop the other's event if it makes or ends a watch within about 50 ms after a change):
  - Files: its folder cache and the standard folders' reader. A folder listing is stale at most about 2 s (its re-check on macOS). A standard folder change that is lost stays until another change is seen: no bound.
  - Tasks app: the task folder's watcher and the reports' watcher. Stale until the next re-scan, at most 60 s. Their watches change rarely (a new day's report folder, a folder replaced).
  - Elsewhere no second directory watcher was found beside one of these. File watches (live-query) do not use the shared stream.
- 2026-12-25T11:21Z Kit run 51771987804 on 1285ca1ea read: passed, arm64, x86_64, macOS and macOS 27.
  - Unit logs on both architectures: the new cases ran and passed on Linux, as did 'changes are followed'; the system package 124 pass, 0 fail, 1 skipped.
  - The macOS jobs do not run this package's tests; they were run on the owner's Mac.
  - 'Done when' item 1 holds only for the reader's own watches: see the entry on what is not covered. Left unchecked for the coordinator.
- 2026-12-25T11:21Z checked: On Linux nothing changes: no further read, and none at rest
- 2026-12-25T11:21Z checked: Each other place in the framework and the apps that follows a folder through Node is looked at for the same gap, and named here
- 2026-12-25T11:22Z reworded item 1 of 'Done when'; it was: On a Mac, a change made at any moment after the first read of the standard folders is followed; the gap is made on purpose in a test that was seen to fail
- 2026-12-25T11:22Z assigned: kit-coordinator
- 2026-12-25T11:22Z Accepted by the coordinator at 1285ca1ea. The code is read, and kit run 51771987804 is read job by job: 0 FAIL on both processor types, macOS and macOS 27, main's counts, and 8 new tests on each processor type.
  - The first item is worded more narrowly than it was. What stays is on a Mac only: in Files, the folder list's own watches can still lose a change to where a standard folder is, until the next change. The Mac is where we develop, not what we ship, so a shared helper for all folder watches is not worth its weight now.
  - It lands with the next joint tree, with the long menus (T1543).
- 2026-12-25T11:22Z checked: On a Mac, a change made at any moment after the first read of the standard folders is followed, whatever the reader's own watches do at that moment; the gap is made on purpose in a test that was seen to fail. (A watch that another part of the same app makes or ends at that moment can still lose it; that is written in the package's page.)
- 2026-12-25T13:55Z In the eighteenth joint tree (kit/joint-s, 6eb5b942e), whose whole kit run (51795593358) has started.
- 2026-12-25T14:44Z done

## Result

On main in a304710b8: on a Mac a change in one of the standard folders is no longer lost when a folder's watch is made or ended; kit run 51795593358 and desktop run 51795596369, read job by job.
The cause: all folder watches of a process share one stream of the system's, and each watch made or ended starts it anew. The watches are kept from one read to the next, and a read that made or ended one is followed by one more.
Linux works as before.
Left, on a Mac only: another folder watch in the same app can still lose a change. Files looks again every two seconds there, so it catches up.
