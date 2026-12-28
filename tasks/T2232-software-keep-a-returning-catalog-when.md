---
id: T2232
title: Software — Keep a returning catalog when an old removal finishes late
status: done
owner: apps-catalog-retire
area: apps
created: 2026-12-27
updated: 2026-12-27T22:37Z
parent: T508
---

## Goal

In T2188 a listing and its completion record were retired together. A source can return while a request to retire its old listings is still waiting. Exercise that ordering with two searches on the same shared writer.

Try the same source address and a changed address under the same name. Use generated catalogs and an unaffected comparison source. Keep the existing access and installed check in T2069 separate.

## Done when

- [x] Trace a removal from a complete inventory through a delayed write and a newer publication. Compare the rows, completion records, XML reads and current actions on return and reopen. Include a partial or failed inventory.
- [x] Reproduce any loss and compare the smallest guard in the private importer. Show which ordering is possible in the current code. Supply a repeatable case and its limits.

## Log

- 2026-12-27T22:30Z started
- 2026-12-27T22:31Z The published application has the search reader, without the private import and retirement functions. T2188 checks the two views and calls the SQLite transaction synchronously. I will hold a callback before that call to model a queue.
  - The shared search view can omit a disputed source. I will compare it with the two original inventory replies before treating absence as confirmed.
- 2026-12-27T22:33Z The first run passed 24 processes. Delaying the old removal erased all 26 target rows and their completion record, leaving one peer hit in both searches. This happened for the identical key, a newer catalog and a different supplier. Fresh actions expired and reopening needed one shared XML read.
  - With no injected delay, two successful original Lists disagreed while both search views omitted the source. The projected absence alone admitted retirement. Checking the original List visits before queuing and before writing prevented both losses.
- 2026-12-27T22:34Z Added simultaneous distinct queries and a source still listed as off. The disputed case now also goes through the exact synchronous removal function. The guard deferred that second run for memory pressure.
- 2026-12-27T22:35Z Normal pressure returned. Focused TypeScript and all 24 write and reopen processes passed with two distinct simultaneous queries and a shared query. An off source hid its 25 hits and kept every row. The unmodified synchronous trial retired the disputed source while one original List showed it.
- 2026-12-27T22:35Z checked: Trace a removal from a complete inventory through a delayed write and a newer publication. Compare the rows, completion records, XML reads and current actions on return and reopen. Include a partial or failed inventory.
- 2026-12-27T22:35Z The private comparison and replay are ready. Recheck each original unfiltered List visit and the corresponding catalog observation immediately before the synchronous write. Skip it when either has expired. An exact old key alone would still match a source that returned unchanged.
  - The delay is injected and the writer belongs to the earlier rehearsal. Installed access remains separate in T2069.
- 2026-12-27T22:35Z checked: Reproduce any loss and compare the smallest guard in the private importer. Show which ordering is possible in the current code. Supply a repeatable case and its limits.
- 2026-12-27T22:36Z I replayed the focused type check and 24 processes and matched the trace byte for byte. When the two original inventories disagreed, both searches hid the disputed source. Checking those searches allowed immediate deletion. Checking the original inventories preserved all 26 rows and the completion record.
  - The example uses two active readers. Recheck the set of readers too if the product allows another window to join before writing.
- 2026-12-27T22:37Z done

## Result

Two searches could hide a catalog still present in one inventory. In the private trial, checking both full current inventories and catalog observations at queue time and write time protected all 26 rows and the completion record. The replay matched across 24 processes. Installed access remains open.
