---
id: T2106
title: Software — Stop a streaming catalog import before it replaces search results
status: queued
owner: apps-catalog-restart
area: apps
created: 2026-12-27
updated: 2026-12-27T15:12Z
parent: T2069
---

## Goal

Connect the T2070 native reader to a private trial of the app’s catalog importer. Search must keep using the last complete listings if the import stops after its first batch.

Use generated catalogs with the same source and a new revision, plus an unrelated source. Measure the importer with the real stream. The signed install and system service remain in T2069.

## Done when

- [ ] Stop a running read from the importer. Check helper exit, no partial publication or delayed replacement, and a subsequent complete refresh with a working search.
- [ ] Report the listing count, peak memory and stage times on generated input. Identify the actual parser, storage and search code exercised and the remaining installed checks. Provide a replay.
