---
id: T785
title: Files — Restore only selections that still identify the same item
status: in-progress
owner: Files restoration agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:32Z
blocked: Waiting on Kit T794 to bind the actual query and verify both Linux targets. Apps is reviewing the signed local Files change.
parent: T737
---

## Goal

T739 settled the highlight. Reopen a saved window with the same folder, order and work. Confirm the parent and selected items at that location before restoring each highlight. A filename, kind or reusable inode alone is insufficient.

Keep unavailable folders recoverable. An old database without proof must open safely. Do not select a replacement or override newer input while checking.

## Done when

- [ ] Cover edits in place, replacements, changed parent, missing or unavailable entries, mixed selections and exact byte names. Never open or change an item to restore a highlight.
- [ ] Upgrade an older database without losing other windows or unrelated work. Measure 1, 100 and 12,000 selections against T740 and exercise restart and late results. Verify on both Linux architectures.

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
