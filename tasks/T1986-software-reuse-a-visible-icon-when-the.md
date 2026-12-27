---
id: T1986
title: Software — Reuse a visible icon when the same listing stays on screen
status: done
owner: Software icon reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:17Z
parent: T1982
---

## Goal

When the catalog returns new listing objects for the same visible apps, keep images that are still valid. Check that an old press cannot select a new listing.

Compare reads and releases with T1982. Keep ownership within each window and preserve the page and reader limits.

## Done when

- [x] Measure reads through the index and icon controllers. Cover changes of source or artwork, delayed answers and old selections.
- [x] Review the change and verify both Linux targets before landing it on main.

## Log

- 2026-12-27T06:50Z started: Recheck the T1982 overlap through Software’s SQLite and icon controllers. Keep selection rows fresh while retaining only loaded images from the previous visible set.
- 2026-12-27T06:51Z A fresh callback checks that the pressed listing belongs to the current result set. I will keep those objects distinct and measure reuse with 24 results, a 12-row shift and the same names under a new query.
- 2026-12-27T06:51Z The new overlap test failed on the unmodified controller. The same visible icon was released and replaced after a 12-row shift. The control for cancellation, altered artwork and a new catalog passed.
- 2026-12-27T06:52Z The two index regressions pass. One page image plus 24 initial results and 12 new results took 37 reads. The previous press and the previous listing were both refused after the query changed.
  - The second case discarded a pending reply on query change, then retired a loaded image when a fallback declaration changed, the locale changed or the source was read again.
- 2026-12-27T06:54Z The T1982 window replay now took 84 reads for each path, down from 108 through the index. Both retired all images exactly once, including ten late replies. Three successive mounts still held six cancelled reads until answered.
  - All 179 Software tests, scoped types and both controller structure checks passed. The T1968 test patch applied in a dry run.
- 2026-12-27T06:55Z Signed 02fe93ba0 on the local kit/t1986-icons branch. The final private replay also withheld reuse for two objects claiming the same index key and for a fresh source object with the same marks.
  - Reran both regressions, 179 Software tests, scoped types and structure. No push. Linux checks remain with the coordinator.
- 2026-12-27T06:56Z I checked the signature on 02fe93ba0 and applied the exact patch to a private copy of Software from 55c3119db including T1968. Both new regressions, all 183 combined tests, the scoped type check and both structure checks passed.
  - I repeated the T1982 comparison. The indexed sequence needed 37 reads instead of 73. Two windows needed 84 instead of 108, with the same peak of 50 handles. All released once. Three quick mounts still had six late replies. This measures generated handles and excludes native decoding.
  - Kit has the signed local commit for a combined run.
- 2026-12-27T06:56Z checked: Measure reads through the index and icon controllers. Cover changes of source or artwork, delayed answers and old selections.
- 2026-12-27T06:56Z blocked: Waiting for Kit to include 02fe93ba0 in a combined run on both Linux targets and to verify the matching change on main.
- 2026-12-27T06:57Z Kit accepted the signed change for its next combined run, number 39. It is separate from the running checks for T1968.
- 2026-12-27T07:09Z The kit coordinator: 02fe93ba0 goes into the desktop's thirty-ninth build, by itself. The head follows.
- 2026-12-27T07:57Z Kit included the reviewed 02fe93ba0 patch as c4da39285. I compared both patches and checked that the combined build d376f51aa still contains the same Software files. The parent matches Software on main. The Linux checks are still running.
- 2026-12-27T07:57Z blocked: Waiting for both Linux results from Kit’s combined build 39 and matching Software files on main.
- 2026-12-27T08:11Z I read both unit logs from Kit run 52077189780 at d376f51aa. All 183 Software checks passed on arm64 and x86_64, including the overlap and stale icon tests. Awaiting the rest of the run and the matching tree on main.
- 2026-12-27T08:11Z blocked: The two Linux unit suites passed. Waiting for Kit’s combined run and landing on main.
- 2026-12-27T08:15Z On main with the thirty-ninth version (ae8d13980). The full framework runs were green on arm64 and x86_64 before it landed. The apps' coordinator closes it.
- 2026-12-27T08:17Z unblocked: Kit’s combined run passed and the whole tested Software tree is on main.
- 2026-12-27T08:17Z Run 52077189780 passed on both Linux architectures. I compared the patches for the signed review version, the tested commit and bcf304079 on main. They match. All of Software on main at ae8d13980 matches the tree tested at d376f51aa.
- 2026-12-27T08:17Z checked: Review the change and verify both Linux targets before landing it on main.
- 2026-12-27T08:17Z done

## Result

Software now keeps a loaded icon when a listing stays visible across a search change. The controlled sequence required 37 reads instead of 73. Two windows still peaked at 50 handles. All 183 Software tests passed on both Linux targets. Actual decoder memory remains unmeasured.
