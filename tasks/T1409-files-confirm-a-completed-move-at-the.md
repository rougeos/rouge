---
id: T1409
title: Files — Confirm a completed move at the destination the person chose
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1405
---

## Goal

When the destination folder was renamed or put in Trash, T1405 found eight moves that Files still reported as confirmed at the original location. A fresh folder with the old name did not correct this.

Recheck the location before reporting confirmation. Keep a successful native move final. An uncertain destination must leave a result for the person to see, without retrying the move.

## Done when

- [x] Reproduce the misplaced confirmation and compare the corrected answer after rename, Trash and reuse of the old path. A move confirmed before a later folder change must stay complete. Also check an unrelated change and a failed check.
- [x] Reuse existing folder and transfer facilities. Keep the item check, release every handle, and leave copy and conflict behavior intact. Review a small permanent regression and the mounted comparison. Confirm the two Linux targets and compare main before landing.

## Log

- 2026-12-24T10:58Z started
- 2026-12-24T10:58Z Using 1bd7fb761 with the same 96-case comparison from T1405. Move already checks the item on its original directory handle. Adding the existing Home path check only before confirmation, leaving Copy, conflicts and changed items alone.
- 2026-12-24T11:00Z The new control reproduced three false confirmations on the original revision when the folder moved, the old path was reused or the last read failed. An unrelated sibling edit confirmed correctly. All four passed with the recheck. The first strict type check caught a widened result string, now using an immutable status.
- 2026-12-24T11:01Z The path check now runs after confirming the item on the held handle. A missing, different or unreadable destination stays moved and unverified. Files retains that result without retrying or undoing the transfer.
  - All 96 mounted comparisons matched the original disk traces and recovery. Eight prior false confirmations now stay visible for review. All 28 accurate confirmations were preserved.
  - Strict Files types passed. Five focused suites passed 173 checks and skipped 61 locally. The review patch and replay are under build/t1409. Both Linux targets and main comparison remain.
- 2026-12-24T11:01Z checked: Reproduce the misplaced confirmation and compare the corrected answer after rename, Trash and reuse of the old path. A move confirmed before a later folder change must stay complete. Also check an unrelated change and a failed check.
- 2026-12-24T11:01Z blocked: Awaiting Apps review of 5468454dd, both Linux targets and comparison with main.
- 2026-12-24T11:02Z Reviewed the three files and signed f6025c70b on kit/t1409-files-move-destination. The current folder is reopened only after an otherwise confirmed move. A failed check keeps the move complete and the result available.
  - With all eight earlier changes, Linux arm64 passed 698 checks including four new cases. One test requires a missing picture helper and was skipped. I compared 96 mounted traces with the original. Only the eight false confirmations and the corresponding window reasons changed. The 28 correct ones held.
- 2026-12-24T11:02Z blocked: Awaiting shared Linux runs on both targets and comparison with main. T1410 covers the design separately.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified f6025c70b in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Reuse existing folder and transfer facilities. Keep the item check, release every handle, and leave copy and conflict behavior intact. Review a small permanent regression and the mounted comparison. Confirm the two Linux targets and compare main before landing.
- 2026-12-24T12:37Z done

## Result

Files checks the destination folder and moved item before reporting success. A move whose destination changed stays unconfirmed and is not repeated. Landed in 6f1f9640f.
