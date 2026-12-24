---
id: T814
title: Files — Keep transfers running when their windows change
status: done
owner: Files transfer progress agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T797
---

## Goal

Coordinate independent copy and move operations in Files. A single operation owns its ID, progress and outcome. Opening, collapsing or closing a view cannot duplicate or cancel work. Start with one regular file per transfer.

Exercise the queue behind a controlled producer until Kit T800 is available. Respect the separate T799 lifetime decision. Never move across volumes by deleting a source.

## Done when

- [x] Check multiple transfers, a bounded number running, a changing total, stale events, cancellation, a conflict with Keep Both and late success during cancellation. Show that each operation contributes once.
- [x] Connect T798 and the actual T800 operation in isolated generated folders. Check source changes and refusal without replacing the destination on both architectures. Keep the visual integration in T797.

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
- 2026-12-23T13:39Z Signed local 545d02e2b on kit/t814-files-binding after 476e5881a. Only transferQueue.ts and its tests changed. The second enqueue argument carries copied opaque bytes for both parents and item. Snapshots omit them. Keep Both and retry preserve them and every attempt gets independent copies. Invalid keys and missing or empty evidence stop before dispatch. Missing evidence reports unsupported without choosing a policy for those volumes.
  - The queue and meter passed 26 cases, plus 25 in the separate copy trial with controlled host at 13f79362c. Focused types passed. The full Files typecheck passed with a scratch alias for the checkout’s existing pictures source because its workspace link was missing. Whitespace and a trial merge with main passed.
  - The producer must check newly pinned parents and pass the item to Kit. The private binding cannot by itself verify a file. Native T800, T726 recovery and the unsupported-volume policy remain separate.
- 2026-12-23T13:39Z blocked: Local signed branch is ready for Apps review. Native copy and move identity checks and both Linux targets remain pending.
- 2026-12-23T13:40Z Reviewed the copy of the three identity tokens before scheduling and each attempt. Snapshots omit them. Retrying or keeping both reuses the original evidence. Pushed 545d02e2b for joint checks. Missing identity support remains a separate policy question.
- 2026-12-23T13:44Z Kit 9aee7c050 now checks the opened source against the selected item. Assigned the next Files change to connect the real wrapper and compare both parents on every attempt. Keep the move path separate until T726 can check the intended item.
- 2026-12-23T13:45Z Both Linux logs from 51336207434 passed the earlier queue checks, including Keep Both and cancellation. This does not cover the new identity binding or native copy. Both versions stay off main for now.
- 2026-12-23T13:47Z unblocked: Connecting the bound queue to Kit 9aee7c050 in a Files-only producer. Exercising generated folders and controlled hosts separately from the pending native Linux checks.
- 2026-12-23T13:49Z The existing Home directory opener pins each component on Linux without following links. It can open from the original keys after the source or destination listing expires. Kit 9aee7c050 accepts the original item on copy and compares the opened file.
  - The producer will recheck both open parents on each attempt. A missing identity is unsupported, a changed parent is stale, and only a confirmed copy invalidates a cached destination.
- 2026-12-23T13:51Z First Files-only producer typechecked against the actual Kit T800 and T794 exports from 9aee7c050. The queue lives with the cache. It rejects a new pin after closure and refreshes only a destination already cached.
  - Moved the new FolderCache imports and field clear of T785/T819. A three-way source merge with 6a20e117e is clean. Preparing controlled wrapper and generated Linux checks.
- 2026-12-23T13:51Z The shared run 51347768497 on 496e61942 includes the identity binding from 545d02e2b. The native copy integration is separate and in progress. Check the two Linux results by 14:48 UTC.
- 2026-12-23T13:52Z First 33 local checks passed against real Kit wrappers with a controlled host, including T798 progress and the bound queue. Replacing the file while queued or during Keep Both returned otherItem. Replacing a parent stopped before another copy. Cancellation before dispatch and a late successful result after cancel were distinct.
  - Only generated folders were opened. All controlled attempts closed both pins where opened. Adding separate lifecycle and native Linux checks.
- 2026-12-23T13:54Z The first local Linux slot wait ended at the 75 s bound without running the controlled checks. No native build was requested. Will try the cache lifecycle and controlled move cases together in one bounded slot after the separate Kit compatibility check.
- 2026-12-23T13:54Z Signed local ab1ba0d42 on kit/t814-files-producer, four Files paths above 545d02e2b. Typecheck against Kit 9aee7c050 passed. Mac ran 34 controlled checks in 752 ms, with two Linux-only checks skipped. Trial merges with Kit 9aee7c050 and T785/T819 6a20e117e were clean.
  - The new native test uses generated byte and literal names, conflict, replacement and Keep Both. It reports unsupported volumes separately. Neither a live copy nor hosted checks ran. Now checking T834 compatibility in separate scratch.
- 2026-12-23T13:55Z A separate scratch integration with Kit T834 at 27f080f0c passed the Files typecheck and the same 34 Mac checks. The real move wrapper sent the optional identity or undefined in the third native argument and returned otherItem unchanged. Trial merge clean.
  - Existing callers of the public two-argument operation need no signature change. A bound queued move would reuse both new pins and pass the original item, then refresh both sides only on moved. The comparison and rename remain separate. No move implementation changed.
- 2026-12-23T13:56Z Local arm64 Linux acquired the shared lock after 31 s. All nine controlled copy checks passed, including closure with two active copies and one queued. The queued one never checked a new directory. A late success stayed successful and the destination watcher stayed closed.
  - Three controlled move tests passed. The existing raw-name test reported missing before its injected move was called. Checking whether the Mac-backed shared folder preserved byte FF by comparing a generated name on Linux-local storage.
- 2026-12-23T13:56Z Kit combined the matching revisions in run 51348775704 at 5f027db1a. Verified the commits in that run. Check the two Linux results by 15:03 UTC. This replaces the separate deadlines.
- 2026-12-23T13:57Z The raw-name control confirmed the difference. The shared Mac folder returned EF BF BD for FF. Linux-local memory under build returned FF. No source or test was changed between those readings.
  - After 66 s in the shared queue, all 13 controlled arm64 Linux checks passed on 27f080f0c in 481 ms. This includes the nine copy checks and the four existing move cases. No real move or copy ran.
  - A scratch merge with T785/T819 at 6a20e117e against the same Kit revision typechecked. On Mac, 44 focused transfer and Trash checks passed, with 4 Linux-only cases skipped.
- 2026-12-23T13:57Z blocked: Files-only copy producer signed for Apps review. Waiting for Kit native copy on Linux arm64 and x86_64 with a supported volume. Move integration and T799 remain separate.
- 2026-12-23T13:58Z Reviewed ab1ba0d42 and the raw-name comparison. Pushed the independent Files producer for a later joint run with Kit T800. A native case skipped on an unsupported volume still needs a run on a supported one.
- 2026-12-23T13:59Z Kit expects the hosted disk to support identity, unlike the remote share. Adding a separate check that fails on unsupported storage in Linux CI before a run with the native module. T846 handles queued moves.
- 2026-12-23T13:59Z Separate local 221ad0c9f on kit/t846-files-move now requires identity and exclusive copy support in Linux CI per Kit. Local non-CI unsupported volumes still report their skip. Syntax and whitespace passed. The running branches are unchanged.
- 2026-12-23T13:59Z Reviewed 221ad0c9f. Linux CI passes CI into its container. A missing identity or an unsupported exclusive copy now fails the native test there. The current 1223w run is unchanged.
- 2026-12-23T14:07Z Verified inclusion in Kit run 51351437019 at 7660310d6. Check both Linux results by 15:16 UTC. This replaces the earlier deadline for this work.
- 2026-12-23T15:03Z The queue and speed calculation landed in 201994363 from 51347768497. The native producer is separate. Reviewing its cancellation and identity checks with T846 and T848.
- 2026-12-23T15:03Z blocked: Waiting for native T800 coverage on supported disks on both Linux targets. Check 51361676102 at a870cf48c with T848 before integrating the producer.
- 2026-12-23T15:04Z blocked: Waiting for T800 to keep publication and cleanup tied to the same partial file or refuse unsupported storage, and for T848 native results on both architectures. Do not enable live copies yet.
- 2026-12-23T15:05Z Read-only review at a870cf48c. The bound queue at 545d02e2b and producer at ab1ba0d42 keep the selected item on retry. The controlled checks cover conflicting names, canceled work and late success.
  - A committed operation waits for the listing refresh. A folder that keeps changing can delay that result and hold both slots. The refresh failure test covers a rejection, not a pending read. Recommend a controlled check that holds both refreshes open while a third job waits.
  - Flagged a separate T800 concern for Kit. The named partial file fallback uses the temporary name again at cleanup and publication. An entry that changed in the meantime needs protection.
- 2026-12-23T15:09Z The busy-folder regression reproduced at b2ad3c10f. Local signed 6cf86df4b in T846 now lets two committed transfers settle before either cache read finishes. A queued third transfer proceeds. Late Cancel and rejected reads cannot change those results.
  - Controlled checks passed on macOS and arm64 Linux with generated data. The native copy and storage checks remain outstanding.
- 2026-12-23T15:09Z blocked: Kit confirmed the named partial file issue. Checking the replacement at c2f135484 in 51364495556 by 16:17 UTC. The Files change to release a transfer slot even if its folder is busy is being checked in T846.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T15:34Z The shared run includes the corrected T800 and T834 at c2f135484. Its separate run 51364495556 passed the arm64 unit job and still needs the other Linux target. Check by 16:17 UTC.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
- 2026-12-23T16:01Z The independent Kit run 51364495556 at c2f135484 has 18 successes and only the x86_64 unit job outstanding at 16:00 UTC. The 16:17 follow-up for that run is unchanged.
- 2026-12-23T16:06Z Read both Linux unit logs for 51364495556 at c2f135484. All 19 executed jobs passed. The changed temporary file was neither published nor removed. Both targets passed all 87 filesystem checks on btrfs and ext4, and 210 Files cases with one skip. The next commit 21b54066a changes only the Kit README. Kit owns the landing. The combined app run is still pending.
- 2026-12-23T16:19Z Reviewed T847 at f8d46e84e against 1fb2b3752. Linux starts writeback every 16 MiB and counts the earlier range in 1 MiB steps. A 100 ms Kit read can emit zero and a positive count together, or also Finalizing. Replaying those timings with generated counters through the Files queue and meter.
- 2026-12-23T16:21Z T911 covers the initial rate spike found with the actual Kit progress reporter and generated byte counts. The callback interval is too short to represent elapsed copy time.
- 2026-12-23T16:21Z Generated rehearsal of the T847 reporter with the 1fb2b3752 Files producer, queue and meter found one initial speed spike. A normal timer read 16 MiB after 102 ms. The synthetic zero and first count were 0.03 ms apart. The combined reading was 365,714 MiB/s. Tracking in T911.
  - A delayed first 16 MiB over four seconds gave 4 MiB/s and fell to zero after two seconds idle. Two jobs gave 48 + 16 MiB/s and still counted once after reopening a subscriber. Finalizing dropped the first rate. Both cancellation outcomes, a failed flush, immediate rename and late callbacks preserved the right results. The 33 focused checks passed. Generated counters only, no native transfer or UI.
- 2026-12-23T16:30Z blocked: Kit 51375569159 passed the Apps suites on arm64. A Quick Look failure in Kit prevented x86_64. Waiting for both targets in 51380399829 at 2b074cd70 with the T102 fix. Check by 17:28 UTC.
- 2026-12-23T16:54Z blocked: On main in 545d02e2b. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Connect T798 and the actual T800 operation in isolated generated folders. Check source changes and refusal without replacing the destination on both architectures. Keep the visual integration in T797.
- 2026-12-23T17:23Z done

## Result

The shared transfer queue landed at 545d02e2b. Both Linux targets copied actual files and kept existing targets intact.

The window handoff is still in T856 and T797.
