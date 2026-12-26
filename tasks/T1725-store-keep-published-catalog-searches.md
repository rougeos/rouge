---
id: T1725
title: Store — Keep published catalog searches current across a background replacement
status: queued
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T16:59Z
parent: T892
---

## Goal

T1697 compared generated entries in SQLite. T1723 produced actual catalog rows, including duplicate branches, translations and shared icons. Check whether a Store reader using the current Kit can publish those rows in batches while people search the previous index.

Use the saved records from the offline trial. Keep the index independent of the reader choice in T1003. Limit this to private data checks.

## Done when

- [ ] Compare the live and reopened index with the Store’s existing branch selection, exact build, icon and search results in both languages. Include a change of language and a search while an old import ends late.
- [ ] Verify that two readers see only complete results. Follow a background commit immediately with an unrelated local write. Cover interruption and a source that becomes unavailable. Distinguish simulated source changes from the installed service.
- [ ] Measure the time to the first 24 rows, time to a visible replacement, peak memory and disk space. Identify which costs come from the Store and which stay outside this check.
