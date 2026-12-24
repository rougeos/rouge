---
id: T785
title: Files — Restore only selections that still identify the same item
status: done
owner: Files restoration agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:07Z
parent: T737
---

## Goal

T739 settled the highlight. Reopen a saved window with the same folder, order and work. Confirm the parent and selected items at that location before restoring each highlight. A filename, kind or reusable inode alone is insufficient.

Keep unavailable folders recoverable. An old database without proof must open safely. Do not select a replacement or override newer input while checking.

## Done when

- [x] Cover edits in place, replacements, changed parent, missing or unavailable entries, mixed selections and exact byte names. Never open or change an item to restore a highlight.
- [x] Upgrade an older database without losing other windows or unrelated work. Measure 1, 100 and 12,000 selections against T740 and exercise restart and late results. Verify on both Linux architectures.

## Log

- 2026-12-23T12:09Z started: Checking what can prove the identity of a saved parent and selected names, including an older database with no identity, before staging an upgrade.
- 2026-12-23T12:10Z D517 needs more than T740’s device and inode comparison. The current Kit file facts require opening a regular file. That would exclude folders and break the restoration rule. Requested a no-follow identity query for a pinned parent and individual names, returning no identity where uncertain.
  - Proposed one nullable proof column alongside the existing selected names, invalidating it on a location or selection change. Waiting for review before committing to an identity or schema. Preparing separate checks with generated records.
- 2026-12-23T12:12Z Coordinator approved one nullable column. The proof will carry a version, the exact parent path and the ordered original keys, with missing item evidence represented separately. A selection or folder change invalidates proof in the same transaction. A pending capture belongs to its original visit and is retired on close or a later selection.
- 2026-12-23T12:14Z T794 takes over T792 for Kit. Its proposed batched operation returns opaque bytes. The first independent draft adds schema version 2 in one transaction, leaves raw saved names available to the store and hides unproven names from a restored view. Adding interrupted-upgrade and late-result cases with injected observations.
- 2026-12-23T12:15Z Kit T794 proposes one no-follow batch on a pinned directory, returning opaque bytes for the directory and each selected key. Confirmed that the app can compare the bytes. Missing or unsupported entries will be omitted from a restored highlight. No need to inspect unselected files.
- 2026-12-23T12:16Z First controlled window cases pass on macOS, 18 passed and one Linux byte-name check skipped. Confirmed v1 rollback and upgrade, missing evidence, mixed opaque identities, changed parent, byte keys, A to B to A and close. The 24736d866 base alone lacks the T102 QuickLookItem type. Reusing the existing isolated candidate dependencies for typechecking.
  - Kit proposed identifyEntries with a directory result and one answer per name, without cancellation in the first version. A late result must be dropped by Files.
- 2026-12-23T12:17Z First Mac measurement with a generated 40-byte identity for every key, seven alternating pairs after warm-up. Real SQLite save including proof took median 0.23, 0.40 and 23.14 ms for 1, 100 and 12,000 selections. Reopening the view and confirming an existing proof took 0.11, 0.15 and 8.05 ms. At 12,000, the proof was 912,115 bytes.
  - These measure database and JavaScript work with precomputed identities. They exclude T740’s filesystem queries, database opening and drawing. Adding guards for a concurrent schema upgrade and checking the accepted listing before and after observation.
- 2026-12-23T12:17Z Confirmed the T102-isolated typecheck. A v1 connection open during an upgrade can still update the selection by column name. Protecting the proof against a change away and back with a per-capture marker and an invalidation trigger. A legacy positional insert will fail after migration because it supplies four values. New inserts name the columns.
- 2026-12-23T12:18Z Legacy concurrent writer check passed. An older connection kept a completed proof on a sort-only write and invalidated it for A → B → A. A delayed capture during that sequence could no longer attach. A separate jump to schema 3 prevented selection, sort, key creation, deletion and proof writes by the v2 connection.
  - Nineteen Mac window checks passed, with the Linux filesystem byte case skipped. The next step guards the accepted folder listing during the pending metadata query.
- 2026-12-23T12:21Z Accepted listing checks passed for a replacement before an event, a replacement during the batch, a changed parent, cancellation and cache close. The borrowed parent closed in each case. With exact-key filtering, the provider received only listed names. Of 59 focused Mac checks, 55 passed and the four Linux cases were skipped.
- 2026-12-23T12:23Z Added a fresh Node process reading persisted proof and a real startup controller with a held identity query. The first view had no highlight. Only the matching item returned after the query. Mac checks passed 56 with four Linux cases skipped.
  - The final guarded measurement used seven alternating pairs with 40-byte generated identities. Save medians were 0.718, 0.520 and 14.367 ms for 1, 100 and 12,000. Restore medians were 0.210, 0.236 and 10.284 ms. At 12,000 the first view took 5.091 ms and the proof occupied 912,115 bytes.
  - These Mac SQLite and JS times exclude actual identity resolution. T740 measured Linux filesystem work separately at 128.33 ms to save and 126.80 ms to restore 12,000. The two sets cannot be directly compared or added.
- 2026-12-23T12:24Z Fixed a late highlight when the user starts a search with no current selection. The browser cancels only its pending restoration. Dialogs have no restore callback. The held batch returned after typing and the browser stayed unselected. With no search, the confirmed item returned.
  - The focused Mac rerun passed 57 checks with four Linux byte-name cases skipped. The isolated typecheck passed with the candidate Kit dependencies. The Linux filesystem fixture now supplies generated identities for its byte-named parents.
- 2026-12-23T12:24Z Local signed c41b29de3 on kit/t785-restore is ready for review. The simulated merge with T789 b040722a6 is clean. No push or workflow.
  - This is the independent Files side. Real no-follow identity queries await T794, then exact byte names and both Linux targets still need verification. Until that operation is provided, Files can reopen a folder and sort order without highlighting an unproven entry.
- 2026-12-23T12:24Z blocked: Waiting on Kit T794 for the real identity query. The independent Files change is with Apps for review. Linux verification follows the binding.
- 2026-12-23T12:25Z Review follow-up. Measuring synchronous foreground work for repeated single-key choices on the same 12,000 and 100,000 entry snapshots. Will check whether the existing prepared index can be used without sorting.
- 2026-12-23T12:25Z started: Timing the per-selection lookup for the review follow-up.
- 2026-12-23T12:26Z On one prepared 100,000-row snapshot, 101 single-key changes after six warm-ups took a median 11.84 ms before the first await. The 95th percentile was 32.46 ms. At 12,000 the median was 0.76 ms. The timing uses the actual observation method and a controlled directory boundary with no filesystem wait. Reusing the same weak snapshot index for exact lookup avoids this full scan.
- 2026-12-23T12:29Z Reusing one weakly held exact-name map per successful snapshot removed the repeated scan. The visible rows keep the requested comparator and direction. A filtered view builds its own index. Instrumented checks found no reads of listing.entries on repeated prepared lookups and no label comparisons while indexing an unsorted folder.
  - Before moving lookup behind the parent directory check, the same warmed selection trial fell to about 0.001 ms at both sizes. After moving it, a complete synthetic success with two directory checks and generated identity data took median 0.003 ms on repeated choices. The first lookup on prepared rows took 0.024 and 0.026 ms.
  - With fresh names and no prepared index the one-time build remains material. Two runs gave 6.14 and 8.16 ms at 12,000 and 47.11 and 263.80 ms at 100,000. These are Mac timings under variable load. No filesystem or native Kit timing is included.
  - Typecheck passed and 62 focused checks passed with four Linux byte-name cases skipped.
- 2026-12-23T12:29Z Signed local follow-up 426348a13 on kit/t785-restore. Simulated merge with T789 remains clean. No push. Kit confirmed the T794 result shape. Binding waits for the tested operation.
- 2026-12-23T12:29Z blocked: Waiting on Kit T794 to bind the actual query and verify both Linux targets. Apps is reviewing the signed local Files change.
- 2026-12-23T12:32Z Reviewed 426348a13. The weak index is shared across directions and never populated from filtered results. The repeated full scan is gone. Cold construction remains a separate measured expense. Waiting for the actual Kit identity query.
- 2026-12-23T12:46Z started: Preparing the Files binding against the public T794 TypeScript operation in 673eb8df6. Checking the T709 and T789 source together using controlled identity answers only.
- 2026-12-23T12:47Z unblocked
- 2026-12-23T12:48Z Built the isolated source view from Files T709, T789 b040722a6 and the reviewed T785 changes. Using the T102 packages from 7dd7e526d and T794 filesystem package and platform interface from 673eb8df6. Confirmed the identifyEntries source hash matches that commit. The Linux entry point stays untouched.
  - The batch is now typed with Kit’s operation. Missing, invalid, unsupported and failed entries consume exactly their own position. A failed or unavailable parent or a response count mismatch suppresses every highlight.
- 2026-12-23T12:49Z Typecheck passed in the isolated combined checkout. Mac focused checks passed 67 with four Linux byte-name cases skipped. Two more controlled-host checks passed using the actual Kit identifyEntries adapter on generated responses.
  - An ill-formed byte and its literal spelling stayed distinct in one batch. Real SQLite close and reopen kept three of eight matching entries when another identity changed in its final byte, and when the other answers included missing, failed, invalid and another mount. A changed, denied or unsupported parent restored none. Reopening with all original identities restored all eight. Native Kit code was not run.
- 2026-12-23T12:50Z Signed Files-only commit 42e5f34cb on kit/t785-restore. The final focused rerun passed 67 with four Linux-only skips. The T789 merge simulation was clean. Comparing to main b89f6ac3d shows overlapping imports and edit-following code in folderCache.ts and windowState.ts. A successful edit needs to use the same selection update and supersession guards when integrating.
  - No push or actual merge. main.tsx remains untouched. Linux binding and verification wait for Kit to confirm native availability.
- 2026-12-23T12:50Z blocked: Waiting for Kit to confirm native T794 on Linux. The signed Files-only adapter and controlled checks are with Apps for review.
- 2026-12-23T12:52Z unblocked
- 2026-12-23T12:52Z Rehearsing the current main conflicts in an isolated checkout at 372613047 with T709 e4e4e9a0d, T789 b040722a6, T785 42e5f34cb and Kit’s T794 interface. Focused edit tests will check whether a delayed or superseded edit can change proof.
- 2026-12-23T12:53Z T709 including e4e4e9a0d and T789 applied cleanly at 372613047. Resolved folderCache imports and windowState edits in the rehearsal checkout. A successful edit now calls the guarded update path. An explicit change supersedes any pending edit, a pure sort does not, and close both clears the edit and aborts the observation.
- 2026-12-23T12:54Z First merged window checks reproduced two assumptions that a saved name alone could highlight a row. Updated those checks to distinguish durable raw keys from proven highlights. The successful rename now checks proof on both windows. The stale edit check covers an overlapping new choice, a late capture and ESTALE.
  - The focused Mac run passed 90 checks with 21 Linux or native cases skipped. The v1 upgrade, rollback, legacy selection change away and back, later schema, and separate-process restart all passed. Typecheck passed after overlaying matching T102 commands, components and React with the T794 filesystem interface.
- 2026-12-23T12:56Z A controlled host exercise of generated edits uncovered a no-watcher timing gap. A newly mounted view can trigger another read after prepareForOpen, temporarily making the same snapshot stale while the proof check starts. A correctly saved highlight remained hidden on restart. Trying a bounded wait for the existing refresh and rechecking the exact original snapshot and stamp.
- 2026-12-23T12:58Z The no-watcher trial now waits at most once for an existing stale read. It still requires the exact original snapshot and stamp, and it never asks the cache to list again. Replacement, cancellation and close all suppressed the lookup.
  - Held the second directory enumeration during real startup with a controlled host. With no user choice the saved item returned. With a new selection mid-refresh only the new name was queried and persisted. Both cases performed exactly two reads, the first listing and the mount read.
- 2026-12-23T13:00Z The final detached rehearsal passed 96 Mac checks with 21 Linux or native cases skipped, plus three controlled-host checks. These exercised generated edits, ESTALE, a late creation, a failed SQLite selection write and restart. The isolated TypeScript check passed.
  - A standalone 12,000-key save varied from 29 to 284 ms. Alternating the signed source and integrated source over seven pairs gave integrated save and restore medians of 0.259 and 0.130 ms for 1, 0.391 and 0.185 ms for 100, and 12.035 and 8.295 ms for 12,000. The signed 12,000-key comparison was 11.722 and 7.882 ms. Precomputed identities exclude the real query.
  - The five-file review diff is build/worktrees/apps-t785-follow/build/proof/resolution.patch. The combined and two-step patches replayed exactly to tree f60023074 in a disposable index. No change to main, main.tsx, the signed branches or existing design rounds.
- 2026-12-23T13:00Z blocked: The rehearsal is with Apps for review. Native Kit T794 and both Linux targets remain pending.
- 2026-12-23T13:06Z unblocked
- 2026-12-23T13:06Z Rehearsing T785 on the joint Files source with T819 38bf3cdf3 and T784/T794 9cc84d171. First comparing all Files paths to ac1406b53 before adding Trash or restoration.
- 2026-12-23T13:06Z Verified before applying either Trash or restoration. T709 and T730 including e4e4e9a0d, T789 b040722a6 and only the two T767 paths produce apps/files tree 3f707d2b605316118024379168e20245e3f96dba, identical to ac1406b53. No Files differences.
- 2026-12-23T13:07Z Added T819 after the exact tree comparison. Selection observation now borrows the same pinFolder and currentStamp helpers as Trash. Typecheck passed. Verified the filesystem and platform sources match 9cc84d171, and the selection and Quick Look code matches ac1406b53.
- 2026-12-23T13:08Z The combined controlled run passed 145 checks. The 24 Linux or native cases remain unverified. A separate generated lifecycle shared one listing across the real selection store, Trash controller, thumbnail queue and Quick Look.
  - Removing the original cleared the Quick Look item. A reused Trash record was refused before Put Back, and an occupied original name was preserved. Reopening the window showed no highlight for the replacement. Putting the original back restored its highlight. All 15 temporary parent handles closed. The foreground and background handles closed once each and the late image was released once.
- 2026-12-23T13:11Z Extended the generated case to replace the payload at the same Trash name. The old Undo record was refused. Restoring from a fresh record put the new file at the original name without inheriting its highlight. All 21 temporary parent handles closed. Each open file closed once and the late picture was released once.
  - Three further controlled-host checks passed, including stale edits, restarts and disposal. The 13-path t785-only.patch in build/worktrees/apps-t785-follow/build/after-trash/ replayed exactly after T819 on ac1406b53, from Files tree a9bd5ff11 to 2fc23e493. The README and logs there record the inputs and replay steps. No signed head, launcher, main.tsx or preview changed.
- 2026-12-23T13:11Z blocked: The integrated patch is with Apps for review. Native T794 and verification on both Linux targets remain pending.
- 2026-12-23T13:16Z unblocked: Preparing the local signed Files branch from the reviewed rehearsal. Hosted checks still need the matching Kit code.
- 2026-12-23T13:16Z Main 8533c2671 includes T767 and still needed the three T789 files from b040722a6. Staging them produced the reviewed Files tree 3f707d2b6. Applying the Files changes through T819 38bf3cdf3 produced a9bd5ff11 and then T785 produced 2fc23e493321eed934527fce9768c08bfb973442. The whitespace check passed. No changes outside apps/files or to main.tsx.
- 2026-12-23T13:17Z Local kit/t785-files-integration on main 8533c2671 has three signed commits. T789 cc656cfd3, T819 77cea5676 and T785 dc5e50477 each reproduce the reviewed Files tree. The final tree is 2fc23e493321eed934527fce9768c08bfb973442.
  - Verified all three SSH signatures against the configured public key. The worktree is clean. The T102 and T763 sources match the rehearsal. Kit T784 and T794 remain separate. No native work, CI or push.
- 2026-12-23T13:17Z blocked: Waiting for compatible Kit T784 and T794 native Linux support and the two hosted architecture checks.
- 2026-12-23T13:18Z Replayed the three Files trees and verified the final tree matches 2fc23e493 in a clean trial merge with Kit 6105c48f8. Pushed dc5e50477 and offered it to Kit for the joint check. The earlier ext4 result does not establish that Btrfs works.
- 2026-12-23T13:20Z The T737 replay found that changing only the sort while identity confirmation is pending suppresses a matching selection until the next launch. A later explicit selection works. Requested a regression check and narrow correction before landing.
- 2026-12-23T13:21Z unblocked: Reproducing the T737 sort change while a saved selection awaits confirmation. Keeping the underlying Kit and hosted checks pending.
- 2026-12-23T13:22Z Reproduced on dc5e50477 with generated identities. After sorting ascending during a delayed check, the confirmed .draft row stayed unselected. The window snapshot changed when only its sort changed, so the restore guard rejected it. See build/worktrees/apps-t785-follow/build/pending-sort/before.log.
- 2026-12-23T13:23Z The guard now compares the folder and exact ordered names while retaining proof equality and cancellation. Sorting during confirmation and again afterward kept .draft selected and rejected a replaced neighboring file.
  - The new regression went from failing to passing. T737’s five SQLite replay checks passed, along with nine generated cases for old-writer A to B to A, changed proof, close, quit, cancellation, changed folder, changed parent, changed item and two sorts.
  - TypeScript and the whitespace check passed. The combined suite passed 146 checks and skipped 24 Linux or native cases. The tested Files diff matches the branch. Logs are in build/worktrees/apps-t785-follow/build/pending-sort/.
- 2026-12-23T13:23Z Signed local 6a20e117e on kit/t785-files-integration above dc5e50477. The complete Files tree 593afba9904ed5341579ddfb89be9b830a31a8b3 matches the tested source. Only windowState.ts and its test changed. No push, launcher or preview change.
- 2026-12-23T13:23Z blocked: Waiting for matching native Kit T784 and T794 and both hosted Linux architecture checks.
- 2026-12-23T13:24Z Reviewed 6a20e117e. The failed replay had the saved folder and correct sort with an empty selection. After the change all five replays and the nine additional guard checks passed. Verified the tested Files tree in clean trial merges with Kit 6105c48f8 and main. Pushed the branch to Kit for joint testing.
- 2026-12-23T13:56Z Kit combined the matching revisions in run 51348775704 at 5f027db1a. Verified the commits in that run. Check the two Linux results by 15:03 UTC. This replaces the separate deadlines.
- 2026-12-23T13:57Z Kit verified that the btrfs fix at 6105c48f8 keeps an identity after remount on ARM64. Use the matching native module for the Files trial. A prior module can give a false unavailable reading. FAT and exFAT have no usable identity.
- 2026-12-23T14:07Z Verified inclusion in Kit run 51351437019 at 7660310d6. Check both Linux results by 15:16 UTC. This replaces the earlier deadline for this work.
- 2026-12-23T15:07Z Verified the Files sources in ebdbe88b8 and reviewed both Linux logs of 51351437019 at 7660310d6. Each passed 229 Files checks with one unrelated icon case skipped. The only failing job had a separate T625 failure in Kit on x86_64. That code stays out.
  - Both targets passed the v1 upgrade, identity, raw name, delayed observation and pending sort cases. Kit T784 and T794 landed in eee2747e3.
- 2026-12-23T15:07Z checked: Cover edits in place, replacements, changed parent, missing or unavailable entries, mixed selections and exact byte names. Never open or change an item to restore a highlight.
- 2026-12-23T15:07Z checked: Upgrade an older database without losing other windows or unrelated work. Measure 1, 100 and 12,000 selections against T740 and exercise restart and late results. Verify on both Linux architectures.
- 2026-12-23T15:07Z unblocked: The matching native Kit and Files changes are on main.
- 2026-12-23T15:07Z done

## Result

Landed in ebdbe88b8. Files restores confirmed items in the original folder and keeps the sorting choice. Missing proof leaves the highlight clear. T737 covers relaunch with a supplied key.
