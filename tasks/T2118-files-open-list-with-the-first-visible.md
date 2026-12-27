---
id: T2118
title: Files — Open List with the first visible dates and sizes
status: in-progress
owner: apps-list-first
area: apps
created: 2026-12-27
updated: 2026-12-27T15:57Z
parent: T1133
---

## Goal

In the first Kit 42 run both Linux targets showed one or two frames of ellipses before ordinary dates and sizes, including on reactivation. Keep the approved T1133 layout and the existing check for complete visible labels.

Prepare a bounded set of likely visible details alongside opening the verified folder. Let names appear promptly on a stalled disk. Defer the busy indication briefly for genuinely slow rows and never show results from a previous visit.

## Done when

- [ ] On cold, warm and racing opens the first visible rows and labels match the settled ones for ordinary reads. Keep the files-lifetime.first-rows assertion unchanged. Exercise a deliberately stalled read, release, cancellation and a rename.
- [ ] Check the reviewed List with the shared cache on both Linux targets. Record the startup cost and remaining installed checks.

## Log

- 2026-12-27T15:48Z started: Inspecting both Linux failures and the combined List reader. Keeping the existing complete-label check intact.
- 2026-12-27T15:50Z The table currently starts its detail reads after the first range event. A folder can keep the same snapshot across visits, so a saved map on that snapshot could show old dates or sizes. I am trying one batch of observations owned by the opening visit, with the table taking over when it mounts.
- 2026-12-27T15:51Z A private index with the T2076 cache and the compatible T1133 patch applied to 3980b0b5d exactly reproduced the Files tree of e55da100c, including the newer installed apps tests. The fix can be checked against this combined base.
- 2026-12-27T15:52Z The prototype reads up to 24 rows in List order and gives the read 16 ms before showing names. A held row shows an ellipsis after 100 ms. Both width checks passed. A navigation case failed on the first pass and passed on repeat. I am checking it against the original sources.
- 2026-12-27T15:53Z A headless run captured all four columns from Kit before reporting the visible range. The first 20 labels stayed unchanged on cold open, same-name size edit and immediate rename. A held read showed the names, then busy cells, then the new size. Closing and replacing the listing during another hold kept late values out.
- 2026-12-27T15:55Z Matched runs of 1,000 generated names, twice in each order, kept the first 20 labels stable in 22 of 22 opens with the change and 0 of 22 before it. Median time until the open call returned grew from 0.62 to 2.31 ms warm and from 2.11 to 4.51 ms racing a rename. A stalled read returned in 17.66 ms.
  - These are Mac JavaScript observations. There was no native window. The existing frame assertion is unchanged. Both Linux frame traces and a clean installed launch are still needed.
- 2026-12-27T15:56Z The patch applies to e55da100c. All 46 targeted checks passed, plus two private cancellation and handoff checks. The navigation case passed five repeats on both the original and the candidate. The original had a separate intermittent failure in its unwatched Show check.
  - Each version ran twice in the timing comparison, once before and once after the other version. The opening batch read 24 rows and the 20-row viewport needed no second read. Ready for review. Both native frame checks remain open.
- 2026-12-27T15:57Z My first replay passed the new held reading test. The unwatched Show case returned before its held read on this run, also observed in the unchanged code. Investigating separately before treating this as a stable pass.
