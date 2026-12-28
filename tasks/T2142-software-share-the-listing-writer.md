---
id: T2142
title: Software — Share the listing writer between the importer and its tests
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:13Z
parent: T2069
---

## Goal

Prepare the first reusable import step in Software. Replace the copy of the publication transaction in the index test with one implementation beside the existing schema. Use the current schema, resolver, locale and architecture key. Keep performance variants in T2116 separate.

Work in a private draft against generated data. No helper launch, downloads, service, installed app or UI changes.

## Done when

- [x] Run the existing index checks against the shared writer. Exercise a complete replacement, a failure partway through and two independent catalogs. Show what both readers observe.
- [x] Leave a reviewable patch and replay. Identify the exact handoff from a completed import, including who rejects stale work. Do not choose a new storage layout or refresh policy.

## Log

- 2026-12-27T17:08Z started: Review the Software index transaction, move it beside the schema in a private copy, then replay replacement and rollback with generated catalogs.
- 2026-12-27T17:09Z The index test defines the only publication transaction. I will move it beside createStoreIndex, keep catalogKey unchanged and use resolveListings and searchKeys for every build.
  - The caller must confirm a complete, current import before handing it to the writer. A verified empty catalog is a valid replacement.
- 2026-12-27T17:11Z Drafted publishStoreCatalog next to the schema and wired the test fixture to it. A new SQLite trigger aborts the second insert after the deletion and one insert.
  - The check looks at both live readers, the publication count and the saved rows from a second connection.
- 2026-12-27T17:11Z The original index suite passed 19 of 19. The shared writer passed all 20 checks, including the new interrupted import. The focused TypeScript check also passed.
  - Both readers kept Old, Removed and Other on failure. A second SQLite connection found every saved column unchanged. One successful publication showed Updated, Added and Other. An empty replacement left only Other.
- 2026-12-27T17:11Z checked: Run the existing index checks against the shared writer. Exercise a complete replacement, a failure partway through and two independent catalogs. Show what both readers observe.
- 2026-12-27T17:13Z The two-file patch and handoff are ready in build/t2142. Replay with python3 -I -B -S build/t2142/replay.py. Removing the transaction in a disposable copy turned the new check red on the second connection.
  - The importer must reject incomplete output, superseded requests and stale or disputed sources before publication. The writer cannot decide currency from a source alone.
  - Generated data only. The installed importer, cancellation, reader format tracking and Linux checks remain separate.
- 2026-12-27T17:13Z checked: Leave a reviewable patch and replay. Identify the exact handoff from a completed import, including who rejects stale work. Do not choose a new storage layout or refresh policy.
- 2026-12-27T17:13Z I checked that only the schema module and its test change. My replay passed the original 19 cases, all 20 with the draft, and the focused type check. Omitting the transaction made a second connection see an incomplete replacement.
  - A complete empty catalog may clear its key. Missing, canceled or stale input must produce no write. Use the shared writer only after the importer has checked those conditions.
- 2026-12-27T17:13Z done

## Result

The private writer and the test use one transaction to replace the listings for one catalog key. Both active readers and an independent connection retained the prior rows after a failed insert. A successful retry published once.

The current schema is unchanged. Connect the writer with the completed import and verify the signed package in T2069.
