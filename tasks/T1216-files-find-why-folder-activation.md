---
id: T1216
title: Files — Find why folder activation sometimes stalls in Open or Save
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:13Z
parent: T1179
---

## Goal

T1214 found that a separate Open or Save test sometimes cannot enter Work or its child Notes on macOS. The unmodified tree also failed in isolation. Distinguish an action dropped by the product from a test that acts on a listing before the row is available.

Use the shared Files sources with the explicit launch answer. Keep the shared build running. Preserve the check of the selection, Back and the final Save destination.

## Done when

- [ ] Capture the order of listing and user action with generated folders and the actual handlers. Reproduce before applying a correction. Distinguish any limitations of the Mac test from Linux.
- [ ] Fix the cause, check the failed order and repeat. Keep the current timeout, live watchers and all destination checks in ordinary use. Do not touch the visual design.
- [ ] Coordinator reviews the patch and verifies the applicable Linux checks before landing.

## Log

- 2026-12-24T04:09Z started
- 2026-12-24T04:10Z The Mac test timed out on both unchanged sources and the T1214 worktree. All 528 applicable Files checks passed on the combined Linux arm64 tree, including this one. Start at abc486a07.
- 2026-12-24T04:10Z Tracing the ordering of the real fixture writes, cache watch, selection and navigation handlers at abc486a07. T1179 found delayed setup notifications in other dialog tests. I will check the same explanation here before changing the test.
- 2026-12-24T04:11Z Two of four unforced macOS cases stalled at abc486a07. Work already listed Notes at 1.91 ms. Late setup events for Notes and the parents arrived at 12.39–12.45 ms. The chooser acted at 12.49 ms. The controller refused a stale listing at 12.76 ms and got the same rows back by 13.58 ms. Another run refused Work in the same order.
  - The controller correctly declines to navigate from unverified rows. This stable-folder fixture issues only one activation and assumes its listing will stay current. Testing the T1179 approach for that one fixture.
- 2026-12-24T04:12Z Injecting the setup notification as each action committed stalled both original orders. The patch registers the normal watcher with a quiet callback in the one unchanged tree and restores it at teardown. No product or timeout changes.
  - Both forced orders passed twice each after the patch. The uninstrumented Mac navigation suite passed 28 with three Linux skips. Sent the patch for Linux review.
- 2026-12-24T04:13Z The coordinator reproduced both forced timeouts on the original and passed the six forced visits on the first patch. All 528 applicable checks passed on arm64 Linux. The Mac navigation suite independently failed the second case of a held visit during a Save edit. Holding the patch for that case.
