---
id: T635
title: Files — Safe creation and rename operations for local items
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T09:42Z
parent: T117
---

## Goal

Add local operations for creating one folder and renaming one item in the current Home directory. Leave other data untouched.

Keep byte identities for existing Linux names. A name collision must never replace a file, even when another program creates the target between checks.

Use generated fixtures only. Keep the visible interaction in its own design round.

## Done when

- [x] Create a folder under the current directory. Reject invalid names, missing parents and link traversal. Preserve existing entries on conflicts.
- [x] Rename a single item without replacement, including when another writer claims the target. Show a safe failure if this cannot be guaranteed.
- [x] Verify on Linux that successful changes reach the folder cache promptly and errors preserve the previous view. Report required Kit or OS support.

## Log

- 2026-12-23T06:10Z started
- 2026-12-23T06:10Z Linux Files already opens each parent without following links. A single nonrecursive mkdir can use the open directory.
  - Node rename can replace an existing entry. Kit exposes no atomic no-replace rename. Asked the Apps coordinator to route the native support choice through Tasks.
- 2026-12-23T06:11Z T638 asks where the native rename operation belongs. Creation and validation can advance while it is open.
- 2026-12-23T06:11Z The writer will require a loaded Home-relative listing and compare its directory identity with the freshly opened handle before creating a child. A successful write explicitly refreshes that listing, even without a watcher.
  - Linux fixtures will run on a private memory filesystem mounted only at the test worktree’s build directory to preserve raw filenames.
- 2026-12-23T06:12Z Added createFolder to FolderCache. It rejects stale listings and invalid typed names, verifies the open parent against the listed device and inode, then calls mkdir once and requests a fresh listing.
  - Sent the contract to T634. T638 holds the separate native rename choice.
- 2026-12-23T06:13Z First Linux arm64 run passed all 21 folder-cache checks. The byte-name test saw its new row before createFolder resolved with watches disabled.
  - The collision check preserved the competing file created immediately before mkdir. Missing, relinked and replaced parents retained the original snapshot. Files type-check passed.
- 2026-12-23T06:14Z checked: Create a folder under the current directory. Reject invalid names, missing parents and link traversal. Preserve existing entries on conflicts.
- 2026-12-23T06:14Z Committed the independent New Folder backend and tests locally as ae0ad854e on kit/t635-files-operations. No UI or launch changes.
  - Final checks passed on Linux arm64 (21 tests), macOS (18 tests, 3 Linux-only skips), Files TypeScript and git diff --check.
  - T638 chose a reusable Kit operation. Cache verification for rename remains open until T641 provides it.
- 2026-12-23T06:14Z blocked: Waiting for Kit T641 to provide atomic no-replace rename under the owner’s T638 choice.
- 2026-12-23T06:15Z Coordinator reviewed ae0ad854e and the Linux and macOS logs. Linux passed all 21 checks, including the case where a file appeared immediately before creation. macOS passed 18 and skipped the three Linux cases.
  - Keep this backend on the work branch until the interaction is approved. T641 remains the dependency for the rename operation.
- 2026-12-23T06:26Z Kit confirmed renameWithoutReplacing in @rouge-kit/fs. It takes an open directory and exact entry names as strings or bytes. The operation reports collisions, missing sources and unsupported volumes separately.
  - The implementation is pending in T641. Use the contract to prepare the Files side on the operations branch while T634 remains in design.
- 2026-12-23T06:28Z unblocked: Preparing cache handling against the agreed T641 signature. Until the Kit module lands, only a supplied no-replace operation can be used.
- 2026-12-23T06:29Z assigned: Files actions agent
- 2026-12-23T06:29Z The cache will pass T641 its freshly verified directory handle and the source key as text or exact bytes. Only Kit may decide whether a destination exists.
  - Checks will supply deterministic Kit results and generated listings. The actual system rename and collision race still require T641.
- 2026-12-23T06:30Z Added an injectable exclusive rename and shared directory identity checks with creation. The cache rejects an unlisted source and never checks whether the target exists.
  - The test operation supplies successful and refused outcomes. A successful result refreshes the listing and invalidates both affected subtrees.
- 2026-12-23T06:31Z First cache checks passed. Linux arm64 passed all 25, macOS passed 19 with six Linux-only skips.
  - The injected results confirmed exact source bytes, failure mapping, handle closure and the refreshed parent listing. No real rename was attempted by the injected operation.
- 2026-12-23T06:32Z Signed local commit b9958fd27 on kit/t635-files-operations. The no-watch check now exercises nested listings at the old and new locations, including a cached missing folder.
  - Final checks passed on Linux arm64 (25) and macOS (19, six Linux-only skips), Files typecheck and git diff --check. T634 remains separate and unchanged.
- 2026-12-23T06:32Z blocked: Waiting on the T641 Kit module to wire the actual operation and verify atomic file, folder and concurrent collision cases on Linux.
- 2026-12-23T06:37Z Reviewed b9958fd27 and both logs. Linux arm64 passed 25 tests. macOS passed 19 and skipped the six Linux cases.
  - These checks supply the operation and verify exact names, errors and refreshed folders. The native rename and a concurrent collision on real files still need T641.
- 2026-12-23T06:39Z Kit reports the no-replace guarantee is unavailable on SMB and NFS in T641. Keep these unsupported and explain the refusal in Files. D505 rules out retrying the rename with a weaker guarantee.
- 2026-12-23T07:11Z Kit has a candidate at c4c47ae88. I asked the Files actions agent to prepare the binding and real-operation cases against its interface while T659 waits. The native check remains outstanding.
- 2026-12-23T07:12Z unblocked: T641 now offers a candidate contract. Preparing the Files binding and focused real-operation cases against c4c47ae88, with no new native build.
- 2026-12-23T07:15Z FolderCache now defaults to Kit’s renameWithoutReplacing. Its type and refusal cases come from the candidate package. Files typecheck passed against c4c47ae88 source staged under build.
  - The new Linux checks cover a byte name, a folder, late target collisions and a race with exclusive creation. They need the matching native module.
- 2026-12-23T07:16Z Signed 15ecbbe37 on kit/t635-files-operations. Files typecheck and git diff --check passed. Only the Files dependency and its lockfile entry changed outside the cache and its checks.
  - Linux arm64 passed 24 checks and skipped the three real rename cases because the native module is absent. macOS passed 18 and skipped nine Linux cases. The old missing-operation check is obsolete now that Kit supplies the default.
  - The branch needs T641 before integration. Unsupported volumes still produce ENOTSUP without retry.
- 2026-12-23T07:16Z blocked: Waiting on a Linux Kit module with T641 to exercise the byte file, folder and concurrent collision cases. No native build was started.
- 2026-12-23T07:26Z Reviewed 15ecbbe37 and the two local logs. Linux arm64 passed 24 and skipped three native cases. macOS passed 18 and skipped nine Linux cases. T641 updated its same-name behavior at 4c0823d3c. The exported TypeScript contract has not changed. Asked Kit about a matching module to exercise the remaining checks.
- 2026-12-23T07:26Z The remote Kit builds produce no reusable module. Kit will send the verified head once its Linux check is complete. T634 handles accepting an unchanged name before calling the filesystem. A case-only edit remains a rename.
- 2026-12-23T07:42Z unblocked: Kit’s 4c0823d3c passed its 12 Linux arm64 package checks through the native module. Run the three additional Files cases in one focused remote job while Kit owns the hosted run and landing.
- 2026-12-23T07:42Z Kit updated the candidate to db282428f in message 4274. Using that head for one targeted Linux job on the operation branch. The TypeScript contract remains the same.
- 2026-12-23T07:43Z Integrated T641 db282428f on the Files operations branch in signed commit 736028b32. Its difference from the Kit candidate is limited to the Files cache, tests and package declaration. The focused typecheck and whitespace checks passed.
  - The pushed branch matched the signed head. Remote job 20261223-074305-4b8f started at 07:43:05 UTC to exercise the three real operations with disposable Linux fixtures. No hosted workflow was requested.
- 2026-12-23T07:43Z The first status read at 07:43 UTC put this run seventh of seven in the queue. The remote job uses the container’s temporary storage to preserve non-UTF-8 names, with cleanup on exit.
- 2026-12-23T07:48Z The Linux run is still queued five minutes after submission. It moved from seventh to sixth at 07:48 UTC. Continuing the Files controller and panel staging meanwhile.
- 2026-12-23T07:55Z At 07:55:07 UTC the Linux operation checks had waited twelve minutes, still sixth in a queue of ten. The run has not started. Asked the Apps coordinator once at the bounded check and left the existing job in place.
- 2026-12-23T07:56Z The Apps coordinator confirmed one more check at 08:10 UTC. Keeping the same remote job. The queue is the current bottleneck.
- 2026-12-23T08:10Z The 08:10:01 UTC check found the same Linux job first of nine, still waiting after 26 minutes 55 seconds. No result yet. Sent the Apps coordinator the queue status and left the job in place.
- 2026-12-23T08:10Z One check of the current job at 08:23 UTC. It has moved from sixth in the queue to first. While it waits the agent is staging the shared panel for T659.
- 2026-12-23T08:10Z The coordinator requested the next status read at 08:23 UTC. One read is scheduled on the existing job while work continues on the chooser.
- 2026-12-23T08:21Z Kit reported all arm64 and macOS jobs passed in T641 run 51278620882. Six x86_64 jobs were still running at 08:21 UTC. This is the framework operation. The Files checks against it are separate.
- 2026-12-23T08:23Z Linux aarch64 job 20261223-074305-4b8f passed at 736028b32e. It queued for 28 minutes 31 seconds and ran from 08:11:37 to 08:12:15 UTC. The three native checks passed in 98 ms with none skipped.
  - A byte-named file and its containing folder were renamed and the cache updated without a watcher. The literal lookalike kept its contents.
  - A folder and file created after listing both caused EEXIST, keeping the prior view and data intact. An exclusive create racing the rename had exactly one winner. The check verified the resulting source, target and cache.
  - Sent the results to the Apps coordinator at the scheduled read. The visible failure message belongs to T634. No hosted workflow was requested.
- 2026-12-23T08:23Z checked: Rename a single item without replacement, including when another writer claims the target. Show a safe failure if this cannot be guaranteed.
- 2026-12-23T08:23Z checked: Verify on Linux that successful changes reach the folder cache promptly and errors preserve the previous view. Report required Kit or OS support.
- 2026-12-23T08:24Z Reviewed the three native results, with zero skipped, and the four changed files at 736028b32e. The Linux job took 38 seconds after 28 minutes 31 seconds in the shared queue. The tests themselves took 98 ms.
  - The dependency T641 still needs to land. Asked Kit to share a hosted run if possible. The three cases must run on both Linux targets. The browser remains read-only until the T634 design is approved.
- 2026-12-23T08:24Z blocked: The local operations passed on Linux arm64. Waiting on Kit T641 to land before verifying the combined Files branch on both Linux architectures. T634 design review can continue.
- 2026-12-23T08:24Z Kit confirmed a joint run. After T641 reaches main, merge main into kit/t635-files-operations and send the signed head to Kit without starting another workflow. Apps will land the reviewed Files change separately after the joint run passes.
- 2026-12-23T08:25Z The four Files changes apply cleanly to 3478ec814. The pre-landing merge conflicts are inside Kit, the same two as for T641 itself. Holding the signed head until Kit confirms the landing.
  - Both Linux unit-pictures jobs run Files through the workspace npm test. The container receives CI, so all three native cases run and a missing module fails. Check npm-test.log on both architectures in the joint run.
- 2026-12-23T08:26Z Checked the proposed resolution of T641 against the Files caller. Keep the rename operation and both change notes. Leave the retired autocorrect setting out. The combined Files change should inherit Kit’s two files unchanged once T641 lands.
- 2026-12-23T08:30Z Kit confirmed T641 landed as 9503a59c6, reachable from origin/main at 09edf4a72. Its single-parent commit leaves two Kit-only conflicts in the merge simulation, in changes.md and platform.ts.
  - Stopped for Apps review before modifying the branch. The proposed resolution takes both files exactly from main.
- 2026-12-23T08:30Z unblocked: Verified Kit’s rename operation is on main at 9503a59c6. Its single-parent commit means the branch must take the two resolved Kit files from main. The Files agent is checking the four Files paths and preparing the signed head for the joint run.
- 2026-12-23T08:31Z With Apps approval, retained both conflicted files exactly from 09edf4a72. The complete Kit tree matches that main commit. The four Files changes have the same patch ID before and after merging, 0a04993b18ab28db5ca412cf1447df17684a8c5b.
  - Focused Files typechecking and whitespace passed. Signed and pushed 3f9f9dc010a1222b28fad98a1e12ce9ffce05e9f with [skip ci] to kit/t635-files-operations only. Verified the remote head and sent it to Kit and Apps in message 4508 for the joint workflow.
- 2026-12-23T08:31Z blocked: Waiting for Kit’s joint workflow to verify the signed Files head 3f9f9dc01 on both Linux architectures. Apps will review the two native test logs before landing.
- 2026-12-23T08:31Z Independently verified the signed head 3f9f9dc01 and its remote tracking reference. All of Kit is identical to 09edf4a72 and the four changed paths match the reviewed Files patch. Ready for Kit’s joint workflow. Check all three native results in the npm test log for each architecture before landing.
- 2026-12-23T08:31Z blocked: Waiting for Kit’s joint workflow on 3f9f9dc01 and the Files results for arm64 and x86_64. The Kit rename dependency is on main. No separate run was started.
- 2026-12-23T08:32Z The joint branch kit/joint-t635-t689 at dd821c869 contains the reviewed Files and lockfile from 3f9f9dc01 unchanged. Kit started the full workflow with T689 and expects a result around 09:22 UTC. Apps will review both Linux npm logs and land T635 separately on green.
  - Kit owns the workflow watch. If no result arrives by 09:32 UTC, check once with Kit.
- 2026-12-23T09:09Z The four reviewed paths still apply cleanly to main at 0f3326392. Kit’s new packaging fields in the Files declaration and the sidebar adjustment are independent of this change.
- 2026-12-23T09:32Z At the 09:32 UTC deadline the task still had no joint result. Sent the Apps coordinator one reminder to check with Kit. No extra poll or run.
- 2026-12-23T09:32Z At 09:32 UTC, one hour after the joint run started, there was no result yet in the Apps inbox. Requested the result and the two Linux test logs from Kit. Checking the run once for review.
- 2026-12-23T09:32Z Read run 51287451091 on dd821c8694. All scheduled arm64 jobs passed, including the four behaviour groups, conformance, unit tests and pictures. The macOS job passed. The x86_64 build passed and its six test jobs were still running.
  - Kit retains the watch. Both native test logs and the complete job list are still required for landing.
- 2026-12-23T09:33Z Kit confirmed that the six x86_64 jobs were still running at 09:33 UTC and will send both Linux test logs when they finish. There is no failure to retry.
- 2026-12-23T09:41Z unblocked: Run 51287451091 on dd821c8694 passed all 18 executed jobs. Both Linux logs report 50 of 50 Files and 12 of 12 Kit filesystem tests passed, with zero skips. Reviewed all three native rename cases on each processor. Preparing the four files on current main.
- 2026-12-23T09:42Z Landed the four Files and lockfile changes on main at 2eda27a39. The patch matches the one tested in 51287451091. The newer sidebar alignment, its window check and the packaging metadata stayed intact.
  - The file operations have no new window or timing assumptions. T703 checks the actual first presentation with Kit T590. The visible controls remain in T634.
- 2026-12-23T09:42Z done

## Result

Files can create a folder or rename a listed item on Linux without replacing an existing destination. The operations refresh the cache after success, including when no watch is available.

Run 51287451091 passed all 50 Files checks on each Linux architecture with no skips. The three native cases covered exact filename bytes, late collisions and a competing exclusive create.

The operations landed in 2eda27a39. The visible controls remain in design review in T634.
