---
id: T635
title: Files — Safe creation and rename operations for local items
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T08:10Z
parent: T117
---

## Goal

Add local operations for creating one folder and renaming one item in the current Home directory. Leave other data untouched.

Keep byte identities for existing Linux names. A name collision must never replace a file, even when another program creates the target between checks.

Use generated fixtures only. Keep the visible interaction in its own design round.

## Done when

- [x] Create a folder under the current directory. Reject invalid names, missing parents and link traversal. Preserve existing entries on conflicts.
- [ ] Rename a single item without replacement, including when another writer claims the target. Show a safe failure if this cannot be guaranteed.
- [ ] Verify on Linux that successful changes reach the folder cache promptly and errors preserve the previous view. Report required Kit or OS support.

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
