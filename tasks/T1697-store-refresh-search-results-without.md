---
id: T1697
title: Store — Refresh search results without replacing a good catalog on failure
status: done
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:16Z
parent: T508
---

## Goal

D538 keeps searchable listings across starts. A first import trial held every listing in memory. Feed a local SQLite index in small batches while leaving the previous complete catalog searchable. Start with the generated rows from T1003. Keep the input independent of which reader supplies them.

Reuse the Store’s selection of exact builds. Only a current enabled source can publish. An app shown in an offline result still needs a current offer to install.

## Done when

- [x] Compare full source and branch matches with the existing Store reader. On reopening, show the last complete listings before another import. A failed refresh and a successful empty catalog must have different effects.
- [x] Keep a second reader live during replacement. Cancel midstream, switch source revisions, disable and remove a source, and verify that no late reply or half-written catalog appears. Keep other sources intact.
- [x] Measure memory, publication time and search availability with generated listings. Report what remains for Kit, actual source access and both installed targets.

## Log

- 2026-12-26T14:57Z started: Tracing exact build selection and live query visibility in a private SQLite prototype. Using only the saved generated rows from T1003.
- 2026-12-26T14:59Z T1003’s saved matcher matches the current Store source byte for byte. It resolves branches and conflicting copies per app and checks icon ownership across a whole source. Selecting per input batch would lose those guarantees.
  - Trying private staging, followed by one transaction that checks the source revision again. A second Kit connection will read during the import and observe committed changes through its normal watch.
- 2026-12-26T15:00Z Reproduced a Kit live query that misses an external commit. One connection changed the listing. Before the next file watch check the reader committed an unrelated edit. Its live entry stayed at Édition 1 for 4.3 seconds although a fresh query returned Édition 2. The next external commit restored agreement.
  - Sent a minimal two-connection replay to the coordinator. Continuing with ordinary background publication and a separate live reader.
- 2026-12-26T15:02Z The first worker run switched from four builds to all 3,428 on the second LiveDb connection. The separate missed notification after a local write is now Kit T1699. The ordinary trial uses watchExternal unchanged.
  - The first scratch layout used 23 MB for the larger input while preparing it. Checking the cost of keeping long payloads out of the ordering index before collecting fresh-process measurements.
- 2026-12-26T15:03Z Compared 24 generated cases against prepareListings, including both 3,428-row exports. Exact fields and chosen branches agreed. Twelve text queries across 22 cases returned the same rows in the same order as prepareSearch, including repeated and conflicting entries split at single-row boundaries.
  - The app source and active offer are never saved with a listing. A missing offer, stale inventory or equivalent replacement source failed the existing page lookup. No installation action ran.
- 2026-12-26T15:04Z Across 17 generated replacement cases the second LiveDb reader retained a complete result at 20 held points, including after deletion, after 1,714 inserts and before commit. Cancellation, failed and truncated reads left the previous catalog intact. A successful empty catalog survived reopen as empty.
  - Swapping revisions, disabling or removing the source and reusing its name rejected old replies. Other source content stayed byte-for-byte equal. Revision tokens are simulated. Checking the remaining writer-lock boundary and fresh-process timing separately.
- 2026-12-26T15:04Z checked: Compare full source and branch matches with the existing Store reader. On reopening, show the last complete listings before another import. A failed refresh and a successful empty catalog must have different effects.
- 2026-12-26T15:06Z A disable during publication hit SQLite’s writer lock. Without a separate cancellation signal the obsolete import could still commit all 3,428 rows before the disable. A signal before the final commit decision rolled back the import and let the disable proceed.
  - The first staging name could overlap for two attempts with the same revision. Checking isolated scratch files, duplicate replies and cancellation after the final decision.
- 2026-12-26T15:07Z Each worker now gets a unique staging directory. Two attempts with the same token yielded one successful commit. A simultaneous writer got busy and a later repeated reply was rejected. No staging directories remained.
  - After the worker reserved its final commit, cancellation returned false. The complete replacement could be read before a later disable committed. Source changes need immediate visibility guards and ordered publication. Keeping the no-late-reply item open.
- 2026-12-26T15:07Z The final replay ran 12 fresh processes. With batches of 64, reopening and reading 24 matches took medians of 2.95 and 3.11 ms. The two exports peaked at 112.3 and 120.9 MiB for the process including the worker. Retaining whole arrays took 128.8 and 134.2 MiB.
  - Publication took 31.7 and 42.4 ms. All 541 searches returned complete rows, including 91 started during publication. The separate live callbacks arrived about 149 and 99 ms after publication.
  - Kit T1699, ordering with the real service, T516, packaging, target measurements and installed builds on both architectures remain. See build/t1697 for the generated replay and limits.
- 2026-12-26T15:07Z checked: Measure memory, publication time and search availability with generated listings. Report what remains for Kit, actual source access and both installed targets.
- 2026-12-26T15:09Z The independent prototype and replay are ready for review. Run build/t1697/replay to produce fresh evidence under latest. The comparison leaves provider and schema choices open. Kit T1699 and coordination of service changes with the final commit still need review.
- 2026-12-26T15:11Z Replayed the batch trial including competing imports and the change after the last cancel point. The 24 matcher, 17 lifecycle, three contention and two duplicate cases passed. No sampled search saw a partial listing. The overlap with an unrelated local write reproduced T1699 again. Kit has accepted that work.
- 2026-12-26T15:11Z Comparing one source controller with the unguarded writer. It will track when a change is pending, rejected or accepted. On acceptance the affected source must disappear from both subscribers before the local transaction is available. Checking a fresh connection in that interval and after re-enable.
- 2026-12-26T15:14Z The comparison tags each database reading with the source revision at dispatch. It checks counts and pages independently for two subscribers before merging sources. A hidden source can otherwise consume all 24 slots and hide the unaffected source too.
  - Testing fresh connections against an independent generated service answer while the local database is locked and again after reconciliation.
- 2026-12-26T15:14Z With one simulated source authority, both subscribers hid a source as soon as a disable, removal or replacement was accepted. Pending or rejected changes kept the last complete result. All six cases passed, covering both sides of the worker’s final commit decision. Across 80 callbacks, 148 explicit reads and 30 connection reopens no obsolete or partial page appeared.
  - After that decision, unguarded SQL could still show 3,428 obsolete rows and hide the other source from the first page. Re-enabling could bring them back. Checking the accepted identity revision before merging pages kept the other source available until a matching reading arrived.
  - The trial needs a durable service revision, initial snapshot and ordered changes. Without a trusted answer it withheld results. It does not fix Kit T1699. Replay and limits are under build/t1697/guard.
- 2026-12-26T15:14Z checked: Keep a second reader live during replacement. Cancel midstream, switch source revisions, disable and remove a source, and verify that no late reply or half-written catalog appears. Keep other sources intact.
- 2026-12-26T15:15Z I ran the worker and guarded source changes with Kit f5f574499 in an isolated copy. All six cases passed, including 30 reopens. The earlier stale listing in T1699 published immediately. No stale or partial page appeared with the simulated authority. A real source revision and ordered service updates remain to be proven.
- 2026-12-26T15:16Z done

## Result

The generated import kept complete search results available. The source-change trial hid superseded results across two subscribers and 30 reopens using a simulated source service. The real service and both installed targets remain to check.
