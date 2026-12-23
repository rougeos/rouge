---
id: T814
title: Files — Keep transfers running when their windows change
status: in-progress
owner: Files transfer progress agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:19Z
blocked: Arm64 passed. At the 13:19 UTC deadline the x86_64 build in 51336207434 was running after the ARM jobs. Asked Kit once for all three tasks. The real copy operation is separate in T800.
parent: T797
---

## Goal

Coordinate independent copy and move operations in Files. A single operation owns its ID, progress and outcome. Opening, collapsing or closing a view cannot duplicate or cancel work. Start with one regular file per transfer.

Exercise the queue behind a controlled producer until Kit T800 is available. Respect the separate T799 lifetime decision. Never move across volumes by deleting a source.

## Done when

- [x] Check multiple transfers, a bounded number running, a changing total, stale events, cancellation, a conflict with Keep Both and late success during cancellation. Show that each operation contributes once.
- [ ] Connect T798 and the actual T800 operation in isolated generated folders. Check source changes and refusal without replacing the destination on both architectures. Keep the visual integration in T797.

## Log

- 2026-12-23T12:36Z started: Building the Files queue over T798 with a controlled producer and no filesystem or window work.
- 2026-12-23T12:37Z Agreed Kit design read. A cancel request leaves the operation running until the result, including a possible success.
  - The queue will try two concurrent operations. A conflict releases its slot. Each explicit retry gets a fresh attempt and keeps the same operation ID.
- 2026-12-23T12:38Z Kit confirmed the proposed progress and result types. A shared copy writes zero bytes. Conflicts can have both sizes or neither.
  - Only a successful copy contributes written bytes once settled. An unpublished attempt will clear its count, and a stale action from an old view cannot affect its retry.
- 2026-12-23T12:39Z The queue now separates views from producers and integrates T798. It keeps one row per operation, replaces the attempt on retry, and keeps two producers at most.
  - Starting the controlled checks, including cancellation from an older display of the same live attempt.
- 2026-12-23T12:40Z Files typecheck passed with the controlled producer signature and T798 meter.
- 2026-12-23T12:41Z All seven controlled queue checks pass. Closing all readers left two producers running and one waiting. A third began only after a result.
  - A cancel from an earlier progress tick still worked. A late success after abort was kept. A stale conflict choice and a stale retry could not affect a fresh attempt.
  - Checked changing totals, idle rates, Keep Both, Skip, source changes, noSpace, shared copies, rejected calls and a refused cross-volume move.
- 2026-12-23T12:41Z checked: Check multiple transfers, a bounded number running, a changing total, stale events, cancellation, a conflict with Keep Both and late success during cancellation. Show that each operation contributes once.
- 2026-12-23T12:41Z A larger controlled check found a stack overflow. With 3,000 requests, a producer that threw before returning a promise left one operation unsettled.
  - I will make the scheduler drain these failures in one loop and keep this case as a regression check.
- 2026-12-23T12:42Z The scheduler now starts work in one loop even when a producer fails immediately. All 3,000 requests settled in the regression check.
  - All eight controlled checks passed.
- 2026-12-23T12:43Z Reproduced the coordinator’s listener failure with a throwing subscriber. The queue now isolates each view, and its peer saw copying, finalizing and the committed result.
  - Confirmed that Keep Both preserves both the original source and the requested target name through a retry.
  - All ten controlled tests and the Files typecheck passed.
- 2026-12-23T12:44Z Signed local commit 8864b5b30 on kit/t814-files-queue follows T798 at 869ea83a5. The worktree and whitespace check are clean.
  - Only the nonvisual Files queue and controlled tests changed. No real file operations, deletion, persistence, quit policy, window work, installs, push or CI.
- 2026-12-23T12:44Z blocked: Controlled checks passed. Waiting for the Kit T800 operation to connect generated folders and verify both architectures.
- 2026-12-23T12:44Z Reviewed 8864b5b30, including listener isolation and cancellation after progress on the same attempt. Offered the nonvisual branch to Kit alongside T798 and T813. The real filesystem call remains with T800.
- 2026-12-23T12:52Z Confirmed this change is in Kit workflow 51336207434 at 4e8b98695. Both Linux architectures requested. Check results by 13:19 UTC if still outstanding.
- 2026-12-23T13:17Z On ARM64 in 51336207434, closing all views left two transfers running and one queued. Keep Both, cancellation, a late result and a throwing view all passed. The controlled worker still needs the real T800 operation.
- 2026-12-23T13:19Z blocked: Arm64 passed. At the 13:19 UTC deadline the x86_64 build in 51336207434 was running after the ARM jobs. Asked Kit once for all three tasks. The real copy operation is separate in T800.
