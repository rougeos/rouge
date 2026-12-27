---
id: T1999
title: Files — Measure open folders during rapid navigation on Linux
status: done
owner: Files detail reader reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:48Z
parent: T1895
---

## Goal

Check the T1895 limit before List starts asking for details. Compare the current cache and the proposed limit on a Linux runner using generated folders and two readers.

Keep the trial separate from the pending List design. Identify what must finish before a fresh reader can make progress.

## Done when

- [x] Compare both versions under stalled reads, count open folders through cancellation and shutdown, and check progress after an out-of-order release.
- [x] Review the Linux evidence and record the remaining limits for List.

## Log

- 2026-12-27T07:41Z started: Reviewing the prior cap and setting up a generated Linux comparison using current Files. Counting retained directory descriptors, including after out-of-order release and shutdown.
- 2026-12-27T07:43Z The T1895 cache and test patch applies cleanly to d99b044b4. The current reader pins a directory and reads a child through that descriptor on Linux. The trial will hold real child metadata replies, suppress filesystem watches and count only descriptors under the generated tree.
- 2026-12-27T07:45Z The Linux test samples after 8, 16, 32 and 40 departures, while three listings have enumerated, after the current row is requested, on close and after all replies drain. It repeats with a close before any release. The control will use the parent source with the same test and only the expected limit changed.
- 2026-12-27T07:45Z Signed 92d5a28db on kit/t1999-detail-limit. The narrow Node run on the Mac passed T1895’s original check and skipped the two Linux-only cases as intended. Whitespace check passed.
- 2026-12-27T07:45Z Hosted ARM64 Linux trial 52076951690 started on 92d5a28db. Both controls use Node with addons disabled. Each uses the same test with the expected limit set to three or unbounded.
- 2026-12-27T07:47Z ARM64 Linux trial 52076951690 passed all five cases on Node 26.15.0. The original held 8, 16, 32 and 40 directory descriptors at those departure counts. The proposal held three each time. Three independent listings raised the counts to 43 and six and all three returned their entries.
  - The current row raised the original to 41. The proposal stayed at three until the second old read finished and released its pin. The survivor and a new reader each received only the revised seven-byte size while the oldest reply was still held.
  - Closing before any replies returned left 41 and three descriptors. The proposal never started the queued row. Closing after the edit left 39 and two. All four cases drained to zero without late deliveries.
  - This measures held points in a generated tree, with watches disabled. Other opens can overlap. The limit applies to batches in one cache. If all three stall, fresh details wait. No List UI or device latency was tested.
- 2026-12-27T07:47Z checked: Compare both versions under stalled reads, count open folders through cancellation and shutdown, and check progress after an out-of-order release.
- 2026-12-27T07:48Z I verified the signed branch 92d5a28db and both source hashes against run 52076951690. The five checks passed without skips. Three concurrent listings could finish while detail reads waited. Both versions drained to zero after the stalled replies returned.
  - The live browser does not yet use this reader. Keep the change on the trial branch until the List work can check actual scrolling and delays.
- 2026-12-27T07:48Z checked: Review the Linux evidence and record the remaining limits for List.
- 2026-12-27T07:48Z done

## Result

On Linux arm64 the proposed cap kept three directories open after 40 departures. The original held 40. The next row could progress as soon as the second old read finished. All three slots can stall. T1133 still needs to check visible rows.
