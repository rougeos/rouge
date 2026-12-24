---
id: T1355
title: Files — Check what arrived in Trash before offering Undo
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1339
---

## Goal

In T1353 the selected item moved to Work while a Trash move was in progress. A replacement arrived in Trash with a record for the original. Files offered Undo for the wrong item.

A completed move must stay final. Check the item that arrived before reporting success for the selection. Do not undo, retry, overwrite or delete anything automatically.

## Done when

- [x] Check the actual item under the exact name Kit returns. Offer Undo only for a confirmed match. Keep a missing, different or unreadable destination distinct from an unchanged refusal. Keep the browser listing fresh and close handles on every path.
- [x] Exercise the overlap from T1353, different and missing items, failed reads, raw byte names, occupied names and an ordinary Undo. Run affected checks and review the integration on Linux arm64 and x86_64 before closing.

## Log

- 2026-12-24T09:19Z started
- 2026-12-24T09:20Z Only useTrashSelection consumes the cache move in app code. Keeping trashed for a confirmed selection, with trashChanged or trashUnverified and the returned key for other committed outcomes. Both will retire any earlier Undo. Adding a before-and-after check against T1353 and the existing Home Trash cases.
- 2026-12-24T09:21Z Replayed the comparison gap and six new regression checks on 00bc55df4 before changing production code. Five unconfirmed moves still offered Undo, and the exact byte name was never checked. Existing Home cases passed with two Linux-only skips.
- 2026-12-24T09:22Z The candidate now refreshes Home and checks the exact returned name on a new Trash files handle. The T1353 mismatch returned trashChanged with the key, without reading a record or offering Undo.
  - A failed arrival check also kept the key and cleared any earlier Undo.
  - All 19 overlap cases passed.\nOn macOS 119 applicable checks passed, with 61 platform skips.
  - Files types and controller structure passed. Old code reproduced all six new failures. Linux arm64 and x86_64 verification stays open.
- 2026-12-24T09:22Z checked: Check the actual item under the exact name Kit returns. Offer Undo only for a confirmed match. Keep a missing, different or unreadable destination distinct from an unchanged refusal. Keep the browser listing fresh and close handles on every path.
- 2026-12-24T09:23Z blocked: Awaiting Apps review of patch 6ba775418 and the joint Linux checks on arm64 and x86_64.
- 2026-12-24T09:24Z Reviewed all three files and replayed the patch on the Files tree in be8139882. Linux arm64 passed 34 Trash checks and 188 folder, window and transfer checks with no skips. Types and structure passed.
  - The disposable Btrfs test used the current private mount. All five entries, including raw bytes, returned correctly after reopening. An occupied destination kept its bytes, and Undo restored the numbered entry.
  - Replacing the numbered entry just after the native move produced trashChanged. Both files survived. This deliberately controls the timing after the move.
- 2026-12-24T09:25Z Signed the reviewed patch as 0b5f31d9c after the checks. Kit can take it on the next shared build after T1348.
- 2026-12-24T09:25Z blocked: Awaiting the next Kit build after be8139882 and comparison on main. Local Linux arm64 checks passed. Hosted checks on both Linux targets remain.
- 2026-12-24T11:32Z Matched the reviewed changes to 455c41821 in T1373. The Apps code was unchanged through 1bd7fb761. Both targets passed 808 app tests and the same 65 Files window checks in run 51562471688.
- 2026-12-24T11:32Z checked: Exercise the overlap from T1353, different and missing items, failed reads, raw byte names, occupied names and an ordinary Undo. Run affected checks and review the integration on Linux arm64 and x86_64 before closing.
- 2026-12-24T11:32Z blocked: Both Linux checks passed. Waiting for the Kit landing in T1373 and comparison with main.
- 2026-12-24T12:20Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 455c41821 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z done

## Result

Files checks the item that reached Trash before offering Undo. A changed destination cannot create an Undo for a different item. Landed in 6f1f9640f.
