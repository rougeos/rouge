---
id: T814
title: Files — Keep transfers running when their windows change
status: in-progress
owner: Files transfer progress agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:37Z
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
- 2026-12-23T13:30Z unblocked: Checking the actual Kit T800 JavaScript wrapper at 13f79362c against the real Files queue and meter at 8864b5b30 in a generated trial with a controlled native host. Native I/O and the earlier hosted queue checks remain separate.
- 2026-12-23T13:31Z The queue can call the producer before enqueue returns the operation ID. A later attempt only carries paths, entry key and target key. T800 compares the source opened for that attempt. Its public CopyOptions has no expected source identity. Preparing separate controls for a replacement during the wait and one at handoff.
- 2026-12-23T13:32Z First 10 isolated cases passed. Keys alone allowed a replaced source, in-place edit, switched source folder and switched destination folder to reach the controlled host. Capturing generated facts before queue entry and rechecking both opened parents blocked those four changes. A replacement after that check still reached the controlled host.
  - Kept the real T814 queue and T798 meter at 8864b5b30. Used the current Files name helper at 13f79362c because the older queue base predates isNameKey. Next testing conflicts, cancellation and late progress against the public wrapper.
- 2026-12-23T13:32Z Kit accepted an expected source item. T800 will compare it with the opened copy source and return otherItem on mismatch. The move operation has a separate comparison and rename. Kit plans a follow-up to distinguish a refusal from a move requiring recovery.
  - Keep the expected item from the original action across queueing and Keep Both. Native support and recovery fields still await Kit.
- 2026-12-23T13:33Z 21 generated cases passed. While Keep Both waited the original was replaced. Carrying its original evidence refused the new file, whereas keys alone reached it. At handoff a controlled recipient checked its opened descriptor against the original test token and returned otherItem. This token was supplied outside the wrapper to model #6139 only.
  - The real wrapper reported copying at 100 ms, idle at two seconds in the meter and finalizing before success. Simulated cancellation held the slot until the result, including a late success. Conflicts with and without sizes, shared zero-byte outcomes, stale progress, six malformed keys and raw byte delivery to the host passed. The controlled move returned otherVolume and did not fall back.
- 2026-12-23T13:34Z 25 controlled checks passed on the local arm64 Mac in build/t814-copy. Retrying after a conflict with a replaced source and choosing Keep Both after a destination parent switch both stopped before another Kit call. A simulated deadline suppressed later ticks while allowing the result to settle. All trial directory pins closed.
  - Bind the selected source and both parent identities privately before scheduling. At each attempt validate newly pinned parents and the source again, retaining the same binding through retries. Keep Both changes only the target name and attempt. The final copy must compare the opened source against that original identity. The queue has no field for it or typed otherItem yet.
  - The real wrapper at 13f79362c has no item option. The recipient simulation used a separate generated token. No native copy or move, actual UI selection, byte-name volume, service connection or workflow was exercised.
- 2026-12-23T13:34Z blocked: Waiting for the T800 opened-source check, Files binding and native Linux verification. The existing hosted run covers only the earlier controlled queue.
- 2026-12-23T13:35Z unblocked: Starting the independent private binding for queued selections, parent identities and retry attempts on 8864b5b30. Keeping the queue independent of native calls. Kit T800 and T726 handoffs remain separate.
- 2026-12-23T13:37Z Signed local merge 476e5881a on kit/t814-files-binding combines main cc5ea6a69 with 8864b5b30. The queue, meter and both tests match the reviewed source byte for byte. Main supplies the current Files key validation. Missing identity evidence stops the identity-bound operation without deciding a fallback for other volumes.
