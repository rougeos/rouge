---
id: T1400
title: Files — Bound detail reads while scrolling past a slow folder
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1391
---

## Goal

The T1399 trial held twelve file replies while the person scrolled through twelve disjoint groups. Each group kept a separate folder handle. All closed when the replies arrived, but the amount of work still running depended on the number of scrolls.

Keep outstanding work bounded while switching rows in one folder. A new group should get its details after an earlier group leaves. A closed window needs no more reads.

## Done when

- [x] Repeat the held-response trial through rapid scroll, return, a changed listing, no remaining readers and a second window. Check the maximum number of active reads and handles, delivery of the current result and no publication after departure.
- [x] Review the change against T1391. Verify that first names wait for no extra reads, run both Linux targets and compare with main.

## Log

- 2026-12-24T10:41Z started
- 2026-12-24T10:42Z Added a generated case that replaces all visible readers while the first lookup remains held. The old code opened 24 handles cumulatively by the time it should still have opened only one.
  - The in-flight flag now stays with the cached folder, and a retired batch skips reopening its parent for validation when it has no recipient. The current group starts after the earlier pin closes.
- 2026-12-24T10:43Z Reviewed the flag on the folder, final check with no readers and held response control. Signed 4884316f4 after 1616839f8. The combined Linux arm64 run passed strict types and 694 checks. One platform skip. All eight new checks passed in three further repeats.
- 2026-12-24T10:44Z The same held-response trial now peaked at one active lookup and two directory handles during the final recheck, down from twelve held reads and a peak of 24 handles. Rapid scrolling, returning, same-name replacement and the remaining second reader all delivered only current results.
  - Closing while a second group waited left one open, one stat, no deliveries and no revived folder. The new regression failed on the original and passes with the candidate. Files types and 35 Mac cache checks passed, 16 platform skips.
  - Nine alternating pairs on 12,000 names against main a0b90b077 had medians 21.89 ms before and 22.06 ms with the candidate, identical names and no child lookups. The two Linux targets and coordinator review remain separate.
- 2026-12-24T10:44Z checked: Repeat the held-response trial through rapid scroll, return, a changed listing, no remaining readers and a second window. Check the maximum number of active reads and handles, delivery of the current result and no publication after departure.
- 2026-12-24T10:46Z blocked: Waiting for the shared Kit run with T1391 on both Linux architectures, then comparison with main.
- 2026-12-24T10:48Z I repeated the scrolling and closing trials. One delayed read and one directory handle remained, down from twelve of each in T1399. The last group received its 24 results with no late callbacks. The extra handle for the final check closed.
  - The updated reader kept the advantage of short rounds during a full scan. The visible tail row took a median 0.63 ms in five trials against 149.6 ms with the entire listing requested upfront.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 4884316f4 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Review the change against T1391. Verify that first names wait for no extra reads, run both Linux targets and compare with main.
- 2026-12-24T12:37Z done

## Result

Files limits simultaneous detail reads across windows. The initial names do not wait for a size or date lookup. Landed in 6f1f9640f.
