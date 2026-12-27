---
id: T1216
title: Files — Find why folder activation sometimes stalls in Open or Save
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T1179
---

## Goal

T1214 found that a separate Open or Save test sometimes cannot enter Work or its child Notes on macOS. The unmodified tree also failed in isolation. Distinguish an action dropped by the product from a test that acts on a listing before the row is available.

Use the shared Files sources with the explicit launch answer. Keep the shared build running. Preserve the check of the selection, Back and the final Save destination.

## Done when

- [x] Capture the order of listing and user action with generated folders and the actual handlers. Reproduce before applying a correction. Distinguish any limitations of the Mac test from Linux.
- [x] Fix the cause, check the failed order and repeat. Keep the current timeout, live watchers and all destination checks in ordinary use. Do not touch the visual design.
- [x] Coordinator reviews the patch and verifies the applicable Linux checks before landing.

## Log

- 2026-12-24T04:09Z started
- 2026-12-24T04:10Z The Mac test timed out on both unchanged sources and the T1214 worktree. All 528 applicable Files checks passed on the combined Linux arm64 tree, including this one. Start at abc486a07.
- 2026-12-24T04:10Z Tracing the ordering of the real fixture writes, cache watch, selection and navigation handlers at abc486a07. T1179 found delayed setup notifications in other dialog tests. I will check the same explanation here before changing the test.
- 2026-12-24T04:11Z Two of four unforced macOS cases stalled at abc486a07. Work already listed Notes at 1.91 ms. Late setup events for Notes and the parents arrived at 12.39–12.45 ms. The chooser acted at 12.49 ms. The controller refused a stale listing at 12.76 ms and got the same rows back by 13.58 ms. Another run refused Work in the same order.
  - The controller correctly declines to navigate from unverified rows. This stable-folder fixture issues only one activation and assumes its listing will stay current. Testing the T1179 approach for that one fixture.
- 2026-12-24T04:12Z Injecting the setup notification as each action committed stalled both original orders. The patch registers the normal watcher with a quiet callback in the one unchanged tree and restores it at teardown. No product or timeout changes.
  - Both forced orders passed twice each after the patch. The uninstrumented Mac navigation suite passed 28 with three Linux skips. Sent the patch for Linux review.
- 2026-12-24T04:13Z The coordinator reproduced both forced timeouts on the original and passed the six forced visits on the first patch. All 528 applicable checks passed on arm64 Linux. The Mac navigation suite independently failed the second case of a held visit during a Save edit. Holding the patch for that case.
- 2026-12-24T04:13Z The fourth repeat exposed a second test waiting for a held Work read before a Save edit or cancellation. The same injected event refused the source before that read. Both static tests now share the isolated callback. The watch still registers and closes normally.
  - All six injected cases passed. Three final uninstrumented Mac navigation runs each passed 28 checks and skipped three Linux checks in 1.20–2.28 s. Two controls immediately after the static fixtures observed new folders through restored live watchers. The replay is in build/t1216/README.md.
- 2026-12-24T04:13Z checked: Capture the order of listing and user action with generated folders and the actual handlers. Reproduce before applying a correction. Distinguish any limitations of the Mac test from Linux.
- 2026-12-24T04:13Z checked: Fix the cause, check the failed order and repeat. Keep the current timeout, live watchers and all destination checks in ordinary use. Do not touch the visual design.
- 2026-12-24T04:13Z blocked: Awaiting Apps review and Linux verification of the two isolated fixtures.
- 2026-12-24T04:16Z unblocked
- 2026-12-24T04:16Z Coordinator reproduced both timeouts. With the change, nine forced orders passed on the Mac. A live folder mutation after each fixture reached its watcher. The full navigation run passed 28 checks and skipped three Linux cases.
  - Linux arm64 passed 528 Files checks. Only the case for an absent helper skipped because it was installed. Signed 1c040cbc1 after T1214 on kit/t1216-enter. Kit has the change for its next tree.
- 2026-12-24T04:16Z blocked: Awaiting the next shared Kit run on both Linux architectures and landing. Workflow 51506102329 predates this patch.
- 2026-12-24T04:19Z Kit accepted 1c040cbc1 immediately after T1214 in the next shared tree.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z checked: Coordinator reviews the patch and verifies the applicable Linux checks before landing.
- 2026-12-24T08:14Z done

## Result

Files keeps folder activation working while a listing is busy. The existing timeout is unchanged.
