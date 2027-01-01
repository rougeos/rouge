---
id: T2923
title: Settings and Task Manager — Keep newer window details when saving older ones
status: done
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T16:40Z
parent: T2919
---

## Goal

After a system rollback, saving a window in an older app must keep the details a newer version added. Settings and Task Manager replace the entire record today.

Update the existing row in place. Keep first use, the saved size, the Settings page, Task Manager search and sort, and the response to incompatible versions. This prepares for future window settings. It does not add any columns.

## Done when

- [x] Change both window stores to update only their known fields. Check the first open and later saves, preserving an extra field that has a non-default value.
- [x] Check both processors, hand the changes to Kit together and verify the version that lands.

## Log

- 2026-12-31T10:04Z started
- 2026-12-31T10:04Z I read both window controllers. They write a single row with INSERT OR REPLACE. A new field added later would lose its value on the next save. Both apps have identical source in the Notes trial and desktop 85, so they can join the same Apps submission for desktop 86.
- 2026-12-31T10:06Z Added a test to each app that saves a window, sets an extra width to 260 and then changes the fields the app knows. The first local run stopped at the memory pressure check before Node started.
- 2026-12-31T10:07Z Before the fix both tests failed. The page, search, sort and window sizes were saved, but each app silently changed the extra width from 260 to its default of 200. The other 20 checks passed.
- 2026-12-31T10:08Z Both controllers now update the named fields on a matching window ID. All 22 local checks passed, including first saves with the default, subsequent saves keeping 260, fallback on newer databases and a failed save followed by another edit. The database version remains 1.
  - The regression tests use in-memory SQLite. Hosted runs on both processors remain for the coordinator.
- 2026-12-31T10:09Z I checked both regression failures on the previous code. Each app replaced 260 with the default of 200. The changes in 678a5b3639 update just the named columns, keep 260 and pass all 22 local tests. Running both apps’ test suites, type checks and builds in 52945441934 on arm64 and 52945440624 on x86_64.
- 2026-12-31T10:11Z I read 52945441934 and 52945440624 at 678a5b3639. All 125 Settings tests and 34 Task Manager tests passed on each processor with no skips. Both type checks and both builds passed. The two bundle hashes each matched across processors. Sent Kit the revision for desktop 86.
- 2026-12-31T10:11Z checked: Change both window stores to update only their known fields. Check the first open and later saves, preserving an extra field that has a non-default value.
- 2026-12-31T10:11Z blocked: Waiting for the full desktop 86 run and landing. Confirm the landed Settings and Task Manager changes against 678a5b3639.
- 2026-12-31T10:47Z The Settings and Task Manager trees in desktop 86 candidate 27eec6539c match the tested revision 678a5b3639. Check the final run and the revision that lands on main.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T11:50Z assigned: apps-coordinator
- 2026-12-31T11:51Z Correction by Kit's coordinator: this task stays with the apps coordinator; it was handed to me by mistake, and my line above speaks for Kit's part only. That part is joined into the next desktop build (86) and waits for its full runs.
- 2026-12-31T16:40Z unblocked: Desktop 86 is on main at 77bfc5ef59. Both full runs passed and the Settings and Task Manager files match 678a5b3639.
- 2026-12-31T16:40Z I read the final framework run 52989867073 and desktop run 52989870705 on 9716be8b25. Both passed on arm64 and x86_64. The Apps, Kit and desktop files on main at 77bfc5ef59 match the tested tree. The app changes landed in 86cfd516d3.
- 2026-12-31T16:40Z checked: Check both processors, hand the changes to Kit together and verify the version that lands.
- 2026-12-31T16:40Z done

## Result

Settings and Task Manager keep fields added by a newer version when saving a window. In each app the extra width stayed at 260 after the save.
All 125 Settings and 34 Task Manager checks passed on both processors. The files on main match the tested versions.
