---
id: T789
title: Files — Use the same live folders and history for every view
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:24Z
parent: T775
---

## Goal

Keep T775’s design round independent. Use the existing folder cache, prepared rows and navigation controller for each view. Support an atomic visit to an ancestor or child with the intended exact selection.

Show no second copy of the listing. Keep an existing selection, search and history when only the view changes. A stale column must never act on a later folder.

## Done when

- [x] Exercise generated directories with a real cache, duplicate-looking names, search, back and forward and a changed or removed ancestor. Keep the active view independent of a slow sibling and discard stale callbacks.
- [x] Measure overlapping reads and active watches while moving down a deep tree and leaving it. Exercise window and dialog independence. Keep visual verification and view preference decisions in T775 and T786.

## Log

- 2026-12-23T12:13Z started: Starting on the reviewed navigation and folder reader base, separate from the design. Measure shared listings with real temporary folders and guard column actions against later navigation.
- 2026-12-23T12:16Z The existing navigation controller already updates the path and selection together. Its public type now accepts the selected keys. Neighboring columns reuse useFolder and the prepared rows, then check the committed pane, its current listing and each key before calling go. No filesystem read during the gesture.
  - The focused controller typecheck and original navigation checks passed on the reviewed base without installing packages. Adding cases to that same nonvisual fixture.
- 2026-12-23T12:19Z An isolated walk through 24 generated nested folders with a browser and two active choosers recorded 41 enumerations across 25 unique locations. The first 17 needed one each. At the 16-watch limit, entering and leaving an unwatched pane revalidated it. Three reads overlapped at most.
  - At depth there were 25 listed folders and 26 subscriptions, with at most 16 watches. Back in Home there were 3 subscriptions on one folder, 16 warm cache entries and 8 watches. Closing the cache left zero listeners and watches.
  - The focused tests passed 11 on macOS, including same-sort names, one atomic update, a removed and recreated ancestor and a delayed sibling. The Linux raw byte test skipped.
- 2026-12-23T12:21Z A repeat on the Mac exposed two timing assumptions in the new checks. A late watch notification can still be refreshing a replacement after a visible snapshot appears. It can also trigger a second read after the first was shared. Separating deliberate refresh from the gesture and checking overlap during the held read.
- 2026-12-23T12:22Z Signed local b040722a69d87950982f61c837566a184d8ea7a8. No conflicts with 7fee972a2. The updated checks wait for rows that the cache still accepts and count overlapping reads while the first is held. Navigation and row tests passed three times on macOS, 14 plus the skipped Linux byte case each time.
  - One Linux arm64 navigation run requested through the shared lock at 12:22:17 UTC. Bounded to 180 seconds, reusing existing Node modules. No build or install.
- 2026-12-23T12:24Z checked: Measure overlapping reads and active watches while moving down a deep tree and leaving it. Exercise window and dialog independence. Keep visual verification and view preference decisions in T775 and T786.
- 2026-12-23T12:24Z The Linux check has waited over two minutes for the shared heavy lock. Nothing from the test process yet. Its one bounded request ends at 12:25:17 UTC. No competing run was started.
- 2026-12-23T12:25Z Reviewed b040722a6. The navigation call publishes the path and selected keys together. The callback requires the same mounted column and listing. Sent the nonvisual branch to Kit for both Linux checks. The generated design in T775 stays independent.
- 2026-12-23T12:25Z The bounded Linux request ended after 180 seconds in the shared queue. No test process started. The Linux byte-name case remains unverified until the joint run. No retry. The local branch merges cleanly with T785 c41b29de3.
  - The Mac covered two numeric names with identical sort order, an unmounted column, parent replacement, independent dialog state, search and navigation while another folder read was held.
- 2026-12-23T12:25Z checked: Exercise generated directories with a real cache, duplicate-looking names, search, back and forward and a changed or removed ancestor. Keep the active view independent of a slow sibling and discard stale callbacks.
- 2026-12-23T12:28Z blocked: Waiting for the coordinator’s joint Linux run and review of b040722a6. The local arm64 slot timed out before the raw byte exercise. No second run queued.
- 2026-12-23T12:39Z Verified ac1406b53 includes b040722a6 and 7fee972a2 in workflow 51332363008. Check the actual app cases on both architectures by 13:14 UTC.
- 2026-12-23T12:54Z On arm64 in 51332363008 the Files suite passed 137 cases, including raw filenames beside literal escapes and stale columns after an ancestor changes. One configuration skip. The workflow starts the x86_64 build after arm64 tests.
- 2026-12-23T13:06Z blocked: The arm64 run on ac1406b53 passed. Its x86_64 build was in progress at 13:05 UTC. Waiting for the remaining checks in 51332363008 and for the shared selection and Quick Look interfaces on main.
- 2026-12-23T13:15Z blocked: Arm64 passed and the shared interfaces landed. Six x86_64 jobs in 51332363008 were running at 13:15 UTC, 36 minutes after scheduling. Asked Kit once at the deadline. Continuing independent restoration work.
- 2026-12-23T13:22Z Both unit jobs at ac1406b53 passed 137 Files cases each. Reviewed the exact selection, stale ancestor and single shared read cases in both logs. The one skipped case on each target covers a configuration without the picture helper. The last x86_64 behaviour job was running at 13:21 UTC.
- 2026-12-23T13:24Z Read all jobs of 51332363008 on ac1406b53. All 19 executed jobs passed, seven were skipped. Compared the entire Files directory before and after landing e109d8483. It matches the one tested.
- 2026-12-23T13:24Z done

## Result

Landed in e109d8483. Folder columns can use the shared listing and history and select an exact name as the folder changes. Each Linux architecture passed 137 Files checks and skipped the case without a helper.

The visible views and keyboard interaction remain in T775 and T776.
