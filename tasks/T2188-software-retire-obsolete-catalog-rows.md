---
id: T2188
title: Software — Retire obsolete catalog rows and their completion record together
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:20Z
parent: T2069
---

## Goal

T2030 found that replacing one catalog could leave obsolete rows in the search database. T2167 avoids opening XML for complete catalogs, including empty ones. Bring the two trials together. Check that removing an obsolete result cannot leave a completion record that hides a needed read when its source returns.

Use generated input and the private importer only. Preserve unrelated sources, languages and architectures. Keep the eviction policy and shipped database format open.

## Done when

- [x] Measure retained listing and completion counts across repeated changes, a removed and restored source and a verified empty catalog. Two windows should share each needed read. Searching alone starts none.
- [x] Reopen after a failed replacement or removal. A complete earlier result and its matching record must survive together. Show the failure if a marker is left behind and provide a small replay.

## Log

- 2026-12-27T20:14Z started
- 2026-12-27T20:14Z I will compare listing and completion counts through replacement, removal and return, including an empty catalog. I will keep retirement explicit in the private trial and preserve independent languages, architectures and sources.
- 2026-12-27T20:15Z The two trials use the same six-part listing key. I will retire the matching source name, architecture and language in the same publication transaction, with a separate explicit removal after the inventory owner withdraws a source.
  - The negative control will delete the listings alone and ask the unchanged importer to reopen that exact catalog.
- 2026-12-27T20:17Z The private writer now deletes the obsolete keys in both tables, including keys with no listing rows. The previous importer is unchanged.
  - The replay injects an abort at the completion insert and another at the completion delete. A second connection records all rows and their row IDs for comparison after reopening.
- 2026-12-27T20:17Z The first replay held 32 listings and four completion records through eight changes. Removing the source left six and three. A complete empty catalog left six and four. Both returned inputs cost one shared XML read each, including the empty one. Searches started none.
  - Both injected failures preserved the complete prior rows and records on restart. Omitting only the marker delete hid 25 search results on the old key after either removal or replacement.
- 2026-12-27T20:17Z checked: Measure retained listing and completion counts across repeated changes, a removed and restored source and a verified empty catalog. Two windows should share each needed read. Searching alone starts none.
- 2026-12-27T20:18Z The final replay also returned to the first generation after the empty catalog. Both windows shared one fresh read and recovered all 25 selected builds. A focused type check and integrity checks passed across six sequential processes and two isolated negative controls.
  - This is a private experiment with generated inputs and one shared owner. Cleanup timing, storage format, performance at scale and crash recovery remain open.
- 2026-12-27T20:18Z checked: Reopen after a failed replacement or removal. A complete earlier result and its matching record must survive together. Show the failure if a marker is left behind and provide a small replay.
- 2026-12-27T20:20Z I ran the private comparison again. The counts matched through all eight replacements. Removing an empty catalog also retired its record. A failed replacement or removal preserved both tables on reopen.
  - Removing only the listings hid 25 results when the same input returned. Two windows shared one read on a real miss. Searches started none.
- 2026-12-27T20:20Z done

## Result

The trial retired obsolete listings and their completion records in one transaction. Eight replacements held at 32 listings and four records. Removal left six and three. A verified empty catalog left six and four.
Both injected failures preserved the earlier generation. The private writer scans stored keys and assumes one owner. Installed checks remain in T2069.
