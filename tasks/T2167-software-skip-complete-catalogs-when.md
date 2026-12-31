---
id: T2167
title: Software — Skip complete catalogs when reopening the app
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:03Z
parent: T2069
---

## Goal

Apply D557 to the T2148 importer. A successful catalog can have zero listings. On reopening Software, distinguish that case from a missing file or a read that stopped early.

Try it in a private copy with generated catalogs. Keep the storage choice open. T2069 covers installed access and timing.

## Done when

- [x] Two readers share one import on a change. Reopening a complete catalog, including an empty one, starts no XML read. A search starts none either. Check each part of the key separately.
- [x] Reopen after cancellation, a partial reply or a failed publication. No false completion can hide a needed retry. Keep the other sources intact. Supply a small replay and the measured read counts.

## Log

- 2026-12-27T18:57Z started
- 2026-12-27T18:57Z T2148 checks ownership and shares active imports, but it knows nothing about a completed read once the process ends. The six-part listing key omits the reader format.
  - I will try a completion record written with the listings in one transaction. That lets a verified empty stream count as complete without treating missing or interrupted input as empty.
- 2026-12-27T18:59Z The private change writes one format per six-part listing key, including on an empty replacement. A changed format replaces the old completion record with its rows. The draft uses the T2153 test setup and leaves the search key and resolver unchanged.
- 2026-12-27T19:00Z All 22 private index tests and the focused type check passed. In the native trial, deliberately reporting an unrelated supplier caused the existing Store hook to request a refresh from the generated service.
  - I will count that expected request separately from XML access. The importer rejected the disputed source.
- 2026-12-27T19:00Z The initial replay used four separate processes on one generated SQLite file. The final process opened zero XML files. Changing just the name, supplier mark, catalog mark, default branch, architecture, locale or reader format led to one shared read per case. Search and a new refresh timestamp led to none.
  - Cancellation after 128 records, truncated output after 3,430 records and two injected write failures left the previous rows and completion state intact. I will use a real absent test file and add an atomicity control.
- 2026-12-27T19:01Z Each window now submits its own List source object to the shared owner. Read counts by process were 6 to prepare, 5 during the fault cases and an unmarked legacy read, 12 for recovery and key changes, then 0 on the last reopen. Both verified empty results and all searches took zero extra reads.
  - The absent file returned ENOENT without launching the helper. Each of five incomplete publications retried once next process, including the two failed writes. A second SQLite connection verified unrelated rows and completion records.
- 2026-12-27T19:01Z checked: Two readers share one import on a change. Reopening a complete catalog, including an empty one, starts no XML read. A search starts none either. Check each part of the key separately.
- 2026-12-27T19:02Z Both patch routes applied in scratch. The combined patch passed all 22 index tests with no skips and a focused type check. The new regression detected all four broken variants, including committing completion separately from the listings.
  - The replay and counts are ready for Apps review. The completion table is a private trial. Installed access, real worker exit, memory and timings remain in T2069.
- 2026-12-27T19:02Z checked: Reopen after cancellation, a partial reply or a failed publication. No false completion can hide a needed retry. Keep the other sources intact. Supply a small replay and the measured read counts.
- 2026-12-27T19:03Z I repeated all 22 tests, the type check and the four deliberate failures. A reader started 6, 5, 12 and 0 times over four processes. Two searches always agreed.
  - The final reopen did not open XML even for the completed empty source. The failed marker write and failed listing write left matching earlier data. This was generated input on the Mac.
- 2026-12-27T19:03Z done

## Result

In the trial, reopening complete catalogs skipped every XML read. Both windows shared one read when any of seven inputs changed. Five interrupted or failed publications each retried once on reopen.

The completion table is experimental. T2069 keeps the signed Linux package and cost checks.
