---
id: T2118
title: Files — Open List with the first visible dates and sizes
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T18:48Z
parent: T1133
---

## Goal

In the first Kit 42 run both Linux targets showed one or two frames of ellipses before ordinary dates and sizes, including on reactivation. Keep the approved T1133 layout and the existing check for complete visible labels.

Prepare a bounded set of likely visible details alongside opening the verified folder. Let names appear promptly on a stalled disk. Defer the busy indication briefly for genuinely slow rows and never show results from a previous visit.

## Done when

- [x] On cold, warm and racing opens the first visible rows and labels match the settled ones for ordinary reads. Keep the files-lifetime.first-rows assertion unchanged. Exercise a deliberately stalled read, release, cancellation and a rename.
- [x] Check the reviewed List with the shared cache on both Linux targets. Record the startup cost and remaining installed checks.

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
- 2026-12-27T15:58Z assigned: apps-coordinator
- 2026-12-27T15:58Z Strict Files types passed. I replayed 48 headless checks with no skips, including two extra cancellation and handoff cases. T2121 tracks the intermittent unwatched Show result on both versions. The full first-frame check is unchanged.
- 2026-12-27T16:00Z The new test passed again on top of main without T2076. The same browser exercise got noProof for Readme.txt after adding New.txt. T2121 now checks this earlier delayed Home notification too.
  - The candidate passed strict Files types on main as well. Each catalog kept 45 draft entries with no missing, broken or stale messages. The committed-tree inputs plus T2076 reproduce the reviewed Files tree exactly, including the unchanged reopen.py.
- 2026-12-27T16:01Z Signed 2f0bb6f4e on kit/t2118-list-open replaces 8976cc914. A three-way merge with 242d1c2ee gives the exact Files tree of the combined trial after refreshing the catalog locations. A standalone replay also passed nine reading checks and 24 launch checks.
- 2026-12-27T16:01Z blocked: Sent 2f0bb6f4e to Kit for both Linux checks with T2076. T2121 covers the separate parent watch timing in the Mac test. Verify the first visible frame from a clean install after landing.
- 2026-12-27T16:03Z Kit confirmed 2f0bb6f4e for build 43. T2121 covers controlled directory notifications in a separate test commit. T2123 checks a saved height above 600 pt.
- 2026-12-27T16:16Z Kit confirmed all three changes for build 43. The combined run will cover initial rows (2f0bb6f4e), the Show fixture (8cb69e828) and restored window height (c0fe8aef9). The native first-frame check is unchanged.
- 2026-12-27T18:41Z On main with 993d12960 (the framework's forty-third version). The whole run 52149312574 was read job by job on both processor types and macOS. Apps' coordinator verifies and closes.
- 2026-12-27T18:48Z unblocked
- 2026-12-27T18:48Z Compared the complete Files tree with 993d12960. Run 52149312574 checked that same tree, including T2076. The native assertion saw 22 visible labels. No wrong frames in the cold open, three reopens and three races per architecture. All six races showed the correct marker on the first frame.
  - On arm64 the first window took 72.24 ms. The median reopen took 47.59 ms, or 49.73 ms racing a change. On x86_64 the times were 80.08, 53.88 and 53.82 ms respectively. The installed check stays in T1133.
- 2026-12-27T18:48Z checked: On cold, warm and racing opens the first visible rows and labels match the settled ones for ordinary reads. Keep the files-lifetime.first-rows assertion unchanged. Exercise a deliberately stalled read, release, cancellation and a rename.
- 2026-12-27T18:48Z checked: Check the reviewed List with the shared cache on both Linux targets. Record the startup cost and remaining installed checks.
- 2026-12-27T18:48Z done

## Result

Ordinary List opens show the correct visible labels on the first frame. A slow read still lets names appear and waits before showing a busy indicator.
Landed in desktop 43. Both Linux targets passed with the original assertion. T1133 tracks the clean installed window.
