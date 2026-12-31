---
id: T2265
title: Files — Which copy results survive the end of the desktop session?
status: done
owner: apps-files-closing
area: apps
created: 2026-12-28
updated: 2026-12-28T01:20Z
parent: T856
---

## Goal

Kit now gives a database write in progress time to finish when the session ends (T2231). Determine exactly which Files results this protects. A write already waiting on a lock and a timer that has yet to request a write are two different cases.

Use a private fixture with disposable data. Keep immediate shutdown distinct from Finish. Never restart a copy from saved evidence.

## Done when

- [x] Trace the actual Files and Kit end handlers on main. Compare the claimed copy, a blocked result write and the pending timer at exit.
- [x] Use a focused controlled comparison for the unresolved boundary. Check the result after reopening, or isolate the smallest real-host check needed. Report what remains for the installed test.

## Log

- 2026-12-28T01:10Z started: Tracing the Kit live-query guard and Files session end through an active write, a waiting lock, and a pending answer timer.
- 2026-12-28T01:11Z On 1df86d3c0, startFiles registers a synchronous close handler that ends the queue before closing windows.sqlite. Kit reports writing before BEGIN IMMEDIATE, clears it after commit or rollback, and has no report for the later answer timer.
  - Files uses ordinary LiveDb.open, whose initial settings reset the busy timeout to zero. The 1000 ms writer setting belongs to openState. I will measure the effective Files value and label any longer wait separately.
- 2026-12-28T01:12Z I will compare the two Files revisions on the same Kit version. Generated launches will run the real closing handler without a window. A recording host will observe Kit’s writing calls.
  - Memory pressure remains at the warning level. Preparing the fixture while tests wait.
- 2026-12-28T01:15Z The windowless Files launch confirmed a zero SQLite busy timeout. T2231 reported writing at the result commit and idle after the first busy return, before the 100 ms timer. External end withdrew the timer and reopened with an uncertain claim and the original 4 of 12 bytes.
  - A worker held a real SQLite write lock with test-only longer timeouts. Kit remained in a write at both samples, about 20 and 245 ms. Release saved the answer. A timeout still lost it.
- 2026-12-28T01:15Z checked: Trace the actual Files and Kit end handlers on main. Compare the claimed copy, a blocked result write and the pending timer at exit.
- 2026-12-28T01:16Z Across 20 generated launches and fresh opens there were zero resumed transfers. Main Finish withdrew the busy answer timer. The Files candidate saved that answer under Finish, but still withdrew the timer on an external end.
  - During close, a waiting third copy saved its cancellation with a free writer and reopened unstarted with a busy one. Active claims remained uncertain. The native shutdown signal and installed session ordering still need an image check.
- 2026-12-28T01:16Z checked: Use a focused controlled comparison for the unresolved boundary. Check the result after reopening, or isolate the smallest real-host check needed. Report what remains for the installed test.
- 2026-12-28T01:18Z Reviewed the closing handler, transaction boundary, zero busy timeout and saved results from all 20 fresh opens. The two revisions use the same Kit. The longer lock waits used an explicit test setting.
  - A separate coordinator replay deferred for memory pressure. The installed check still needs a real session exit and inspection after login.
- 2026-12-28T01:18Z done
- 2026-12-28T01:20Z Memory pressure returned to normal. The independent coordinator replay also found zero restarted transfers across 20 fresh opens. The candidate saved the result on Finish and reopened uncertain after external shutdown during the wait.

## Result

The proposed Finish change saved the result after a brief lock. External session end canceled the pending timer in both versions. No transfer restarted on any of 20 fresh opens.
The trial used real Files and SQLite with a recording host. Native shutdown and the destination after login remain for T856.
