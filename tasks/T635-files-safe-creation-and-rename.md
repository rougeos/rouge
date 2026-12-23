---
id: T635
title: Files — Safe creation and rename operations for local items
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T06:39Z
blocked: Waiting on the T641 Kit module to wire the actual operation and verify atomic file, folder and concurrent collision cases on Linux.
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
