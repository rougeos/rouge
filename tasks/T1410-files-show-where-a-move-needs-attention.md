---
id: T1410
title: Files — Show where a move needs attention in the transfer window
status: done
owner: Files transfers design agent
area: apps
created: 2026-12-24
updated: 2026-12-28T02:43Z
parent: T797
---

## Goal

The current transfer design says Moved for every completed move. T1405 reproduced eight cases where the file moved but its destination had changed. The person needs to know that the move finished and where to look, without a suggestion to repeat it.

Try the two uncertain outcomes in a separate design sample beside the existing speed examples. Keep the requested destination and name recognizable in the compact and separate views.

## Done when

- [x] Show a completed move that could not be verified and one whose destination changed. Use the actual transfer field and localized components. Preserve the regular grouped, collapsed and separate examples. No file operations or new business logic.
- [x] Read the off-screen samples with the existing design. Only register the additional entry in T797 after review. Window checks and landing wait for design approval.

## Log

- 2026-12-24T11:00Z started: Tracing the move result in the existing transfer design. The new sample will stay in a separate worktree through Apps review.
- 2026-12-24T11:01Z The queue already distinguishes changed, unverified and confirmed destinations after a completed move. The design shows the same checkmark for all three.
  - I will keep the running movie and archive in the sample and add two finished moves, including one with a new target name.
- 2026-12-24T11:03Z The Files type check passed. The first four entries drew off screen in light and dark with the matching host and local Kit progress bar.
  - The two moves show the original names, separate warning text and the requested paths. The other transfers show 123.5 and 41 MB/s. Checking the compact strip and separate windows next.
- 2026-12-24T11:05Z Files types passed again. I read the new sample beside the existing grouped, collapsed and separate examples. All 11 samples drew at 1× and four at 2× in light and dark.
  - The strip shows “2 moves to check” alongside 164.5 MB/s. Both warnings fit in the compact and separate samples. Neither offers a retry.
  - The three Files sources are in build/t1410/review.patch. The local Kit progress bar stays out of the patch. The entry “Copy and move — check destinations” remains private.
- 2026-12-24T11:05Z checked: Show a completed move that could not be verified and one whose destination changed. Use the actual transfer field and localized components. Preserve the regular grouped, collapsed and separate examples. No file operations or new business logic.
- 2026-12-24T11:05Z blocked: Waiting for Apps review before adding the sample to T797. Native window checks and landing await design approval.
- 2026-12-24T11:08Z Checked the signed three-file change 9277538c4. I read the light and dark renders, including compact, collapsed and separate states. Both warnings retain the intended path. The three existing entries and the new one are in T797.
  - The local progress bar remains separate. These renders do not verify native windows or live transfers.
- 2026-12-24T11:08Z checked: Read the off-screen samples with the existing design. Only register the additional entry in T797 after review. Window checks and landing wait for design approval.
- 2026-12-24T11:08Z blocked: Waiting for the T797 design round before checking native windows or integrating the change.
- 2026-12-28T02:43Z done

## Result

The reviewed sample shows both uncertain move results with their requested destination. T797 retains the design decision and live checks.
