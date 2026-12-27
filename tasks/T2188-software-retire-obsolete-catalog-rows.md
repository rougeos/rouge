---
id: T2188
title: Software — Retire obsolete catalog rows and their completion record together
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:14Z
parent: T2069
---

## Goal

T2030 found that replacing one catalog could leave obsolete rows in the search database. T2167 avoids opening XML for complete catalogs, including empty ones. Bring the two trials together. Check that removing an obsolete result cannot leave a completion record that hides a needed read when its source returns.

Use generated input and the private importer only. Preserve unrelated sources, languages and architectures. Keep the eviction policy and shipped database format open.

## Done when

- [ ] Measure retained listing and completion counts across repeated changes, a removed and restored source and a verified empty catalog. Two windows should share each needed read. Searching alone starts none.
- [ ] Reopen after a failed replacement or removal. A complete earlier result and its matching record must survive together. Show the failure if a marker is left behind and provide a small replay.

## Log

- 2026-12-27T20:14Z started
- 2026-12-27T20:14Z I will compare listing and completion counts through replacement, removal and return, including an empty catalog. I will keep retirement explicit in the private trial and preserve independent languages, architectures and sources.
