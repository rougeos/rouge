---
id: T1411
title: Files — Keep a completed copy visible if its destination folder moved
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T797
---

## Goal

T1295 showed a copy completing under a different folder name. T1405 and T1409 covered a move whose target went to Trash. A regular Copy can wait much longer than a move. Check that the person can tell where the result needs attention.

Keep the original in place. A published copy remains complete with the same number of bytes. Check the original destination folder again, using the same evidence as T1409 where it applies. This does not verify the contents or name of a new file.

## Done when

- [x] Compare an ordinary copy with the destination moving or being replaced, a failed final read, a shared copy, a late Stop and Keep Both. Keep other transfers and speeds independent. Verify that no retry can overwrite a competing item or publish a second copy.
- [x] If the current result can hide a changed destination, prepare a focused nonvisual fix and a regression case. Preserve the current copy totals and no-op cases. Check the combined Linux results and compare main before landing.

## Log

- 2026-12-24T11:01Z started
- 2026-12-24T11:02Z Kit returns a written byte count and sharing flag after publishing the copy. It does not return an identity for that new file. Checking the destination folder only, using the T1409 path check, with unchanged successful replies for ordinary placements.
- 2026-12-24T11:03Z The original result left no reason to retain a transfer window after the folder moved, a replacement occupied the path or the final read failed. The three new controls now keep the completed result visible, including late Stop and a zero-byte shared answer.
- 2026-12-24T11:04Z Compared 48 mounted Copy cases before and after. The 24 relocated placements now stay visible, all 24 ordinary results were unchanged. Late Stop, Keep Both and a stale conflict action never caused an extra write. A second copy kept its own measured speed.
  - All 96 Move, Trash and Undo traces from T1409 were identical. A competing replacement of just the published file in the same folder remained undetectable, as expected from the Kit contract.
- 2026-12-24T11:05Z checked: Compare an ordinary copy with the destination moving or being replaced, a failed final read, a shared copy, a late Stop and Keep Both. Keep other transfers and speeds independent. Verify that no retry can overwrite a competing item or publish a second copy.
- 2026-12-24T11:05Z Strict Files types passed. Five suites passed 169 checks with 61 skipped on the Mac. Two additional controls passed for independent progress and a file replacement within the same folder.
  - The three-file review patch 7883acecc and replay are in build/t1411. Generated local files and controlled Kit replies only. Linux verification and comparison with main remain.
- 2026-12-24T11:05Z blocked: Awaiting Apps review of 7883acecc, checks on both Linux targets and comparison with main.
- 2026-12-24T11:07Z Reviewed the three files and signed 942ab1ebc after f6025c70b. On Linux arm64 the combined suite passed 701 tests and skipped one case without a decoder.
  - Only the 24 copies with relocated destination folders changed their result and kept an alert visible. All 48 had the same calls and disk contents. All 96 move and Undo records stayed identical.
  - The extra check can confirm only the destination folder. Kit does not give Files the identity of a newly copied file.
- 2026-12-24T11:07Z blocked: Waiting for the shared run on both Linux targets and comparison with main.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 942ab1ebc in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: If the current result can hide a changed destination, prepare a focused nonvisual fix and a regression case. Preserve the current copy totals and no-op cases. Check the combined Linux results and compare main before landing.
- 2026-12-24T12:37Z done

## Result

Files checks where a completed copy arrived. A changed destination keeps an uncertain result without counting the bytes twice or deleting the source. Landed in 6f1f9640f.
