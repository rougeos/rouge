---
id: T1648
title: Files — Check whether edits reach the detail pane on a busy Mac
status: done
owner: Files review agent
area: apps
created: 2026-12-26
updated: 2026-12-26T13:59Z
parent: T1625
---

## Goal

Kit saw two timeouts in five runs of the entry details test on a busy Mac. A quiet run passed. Identify which event the test misses and whether a person can be left looking at an old size or date.

## Done when

- [x] Separate invalidation, reread and modification time in the failure report. Measure the event order and test an edit while the previous read is still pending.
- [x] Demonstrate the cause or record the remaining uncertainty. Preserve coverage of the stale read and the departed reader without extending a timeout on speculation.

## Log

- 2026-12-26T12:51Z started: Comparing watcher delivery, invalidation and the final reading on generated private files. The Files tree on current origin/main matches the reported revision.
- 2026-12-26T12:54Z The reported stack is at the invalidation wait on line 621. The old read is still held there, so a newer value cannot clear that signal between polls. Real runs have delivered all edits so far. Controlled timing separated an early invalidation discarded by the test from a silent watch that left the old size visible through two unchanged directory checks.
- 2026-12-26T12:58Z A real Mac watcher reproduced a stale size. An unrelated edit caused a refresh while the first read was held. A second edit between watcher close and reattachment changed a file from 3 to 6 bytes. Two directory checks over 4.3 seconds left the reader at 3. The original direct repeats passed, so this does not establish which signal was lost in the reported run.
- 2026-12-26T13:01Z A queued edit during a sibling refresh now has a deterministic regression. It failed on the original implementation because the old watch had closed. Reusing a watch for the same full directory stamp preserved the notification. With a real Mac watcher, the held 3-byte read was discarded and the reader received 6 bytes. An ambiguous event forces a fresh watch.
- 2026-12-26T13:02Z Files strict types and six focused Mac test files passed. There were 159 passes and 38 skips, including Linux-only cases. Five more instrumented standalone runs passed. The test keeps early invalidation visible and now names invalidation, size reread and modification time separately. It still rejects a stale size and any callback to the departed reader, with the same wait budget.
- 2026-12-26T13:02Z checked: Separate invalidation, reread and modification time in the failure report. Measure the event order and test an edit while the previous read is still pending.
- 2026-12-26T13:02Z checked: Demonstrate the cause or record the remaining uncertainty. Preserve coverage of the stale read and the departed reader without extending a timeout on speculation.
- 2026-12-26T13:03Z Signed local candidate 1e56a9efd on kit/t1648-detail-watch. A controlled early notification reproduced the original timeout at line 621 on the baseline and passed with this change. A separate queued edit regression failed only before the fix. Natural Mac delivery varied. The original failure lacks an event trace, so its exact cause remains unknown. Linux verification and landing remain with the coordinator.
- 2026-12-26T13:05Z Reviewed the controlled early signal and the genuine watcher gap. The Mac readings changed from 3 bytes alone to a cleared reading followed by 6 bytes. The test still rejects a stale 3 and checks the departed reader and modification time. Combined with T1637 and T1338 at ab7de7994 for x86_64 trial 51951814328.
- 2026-12-26T13:16Z Hosted x86_64 run 51951814328 passed on ab7de7994, including the queued edit during a sibling refresh and 65 Files window checks.
  - Full Kit run 51952901489 started on the same commit for arm64 and x86_64. Check by 13:55 UTC.
- 2026-12-26T13:59Z Kit run 51952901489 passed on arm64 and x86_64. Confirmed both the new pending-read case and the existing change notification test in the Files suites. The reviewed code is in c2ec25a2f on main.
- 2026-12-26T13:59Z done

## Result

A refresh in the same folder retains its watch and notices edits made during an outstanding read. Both Linux suites and the repeated Mac checks passed. The exact sequence in the earlier Mac timeouts remains unknown.
