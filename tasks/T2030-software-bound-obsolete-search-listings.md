---
id: T2030
title: Software — Bound obsolete search listings across catalog replacements
status: done
owner: apps-catalog-storage
area: apps
created: 2026-12-27
updated: 2026-12-27T11:37Z
parent: T892
---

## Goal

D538 keeps the searchable catalog on disk. Changing a catalog mark changes its key. Search already skips obsolete keys. Check what a publisher using the current schema retains across many successful replacements, a failed replacement and a restart.

Use a small generated database with two independent sources in a private trial. Distinguish the existing test writer and the T1725 experiment from a production importer. Leave T508 and the product unchanged.

## Done when

- [x] Measure rows, catalog keys and SQLite pages after repeated changes and a reopen. Compare the current test writer with one transaction that replaces obsolete entries for the same source and preserves unrelated sources and languages. Record the limits of that comparison.
- [x] A failed or late replacement cannot displace the current catalog. Exercise two readers, a source with a similar name, a saved page and a late press. Preserve T1727 and T1964 source checks. Report a replay and any remaining decisions before connecting an importer.

## Log

- 2026-12-27T11:30Z started: Comparing retained generated listings after repeated catalog changes and a reopen. This is an offline database trial.
- 2026-12-27T11:31Z At 2e9ed22ad the test writer deletes the exact six-part catalog key. Changing a mark creates a different key. T1725 instead checked a token and replaced one source, language and architecture in a separate trial table. Neither is a production importer.
- 2026-12-27T11:34Z After 32 changes to one catalog mark the fixture kept 864 rows under 36 keys. Its 4 KiB SQLite pages grew from 9 to 119. A private transaction kept 32 rows under 4 keys and used 10 pages throughout.
  - A new process found the same counts on disk. Both mounted readers found 26 current listings across two pages, with 24 and 2 results respectively.
  - The initial memory check deferred one start. The next check passed under the Apps lock.
- 2026-12-27T11:34Z A tighter check exposed a problem in my first private trial. Rolling back a refused insert also undid the claim on that generation. An immediate duplicate could then run before the next request.
  - I will keep the generation claim in the outer transaction and put row replacement in a savepoint so that an aborted insert leaves the claim consumed.
- 2026-12-27T11:35Z The revised savepoint restored every prior row and retired the failed request. No live query reran. An immediate duplicate, a superseded request for the same key and a pre-restart generation were all refused.
  - A new request exposed one complete update to each reader. The other source, language and architecture retained their chosen and alternate builds.
  - Missing or contradictory supplier evidence, a missing source mark and a disabled source left only the other source visible. Replacing S2 with S25 at the same catalog mark blocked the saved S2 page. Its late press sent zero Install calls.
- 2026-12-27T11:36Z Seven sequential headless processes passed twice, with identical observations apart from lock wait. Replay from the checkout root with python3 -B build/t2030/replay. The private notes are in build/t2030/README.md.
  - The trial assumes an authoritative request order and a successful metadata commit. Startup invalidation, outer commit failure, eviction of inactive slots and the cost of finding old keys need separate work before an importer.
  - Only generated rows and recorded service replies were used. T508 and the product are unchanged.
- 2026-12-27T11:37Z I reviewed the six key fields, the scope of deletion and the savepoint. I repeated all seven stages. The closed test database used 487,424 bytes and the trial used 40,960, including generation records. Both held their counts on reopening.
  - I confirmed single updates of 24 and 2 visible rows, the preserved controls, refusal of the aborted request on replay and zero Install calls.
- 2026-12-27T11:37Z checked: Measure rows, catalog keys and SQLite pages after repeated changes and a reopen. Compare the current test writer with one transaction that replaces obsolete entries for the same source and preserves unrelated sources and languages. Record the limits of that comparison.
- 2026-12-27T11:37Z checked: A failed or late replacement cannot displace the current catalog. Exercise two readers, a source with a similar name, a saved page and a late press. Preserve T1727 and T1964 source checks. Report a replay and any remaining decisions before connecting an importer.
- 2026-12-27T11:37Z done

## Result

After 32 changes the test writer held 864 rows under 36 keys. The private trial kept 32 rows under 4 keys by replacing one source, language and architecture at a time. The savepoint restored earlier listings after a failed insert. A saved page could not install from a replacement source.

This used generated data. Request ordering, restart recovery, failure of the outer transaction, cleanup of inactive sources and the cost on large catalogs remain open for the importer.
