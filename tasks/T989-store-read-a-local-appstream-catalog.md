---
id: T989
title: Store — Read a local AppStream catalog without blocking browsing
status: queued
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:18Z
parent: T508
---

## Goal

Connect T987 to parsed entries from a local source. Check a streaming reader in isolation before adding a dependency to the Store or asking Kit for shared support.

T807 supplies the folder. The signed Store still needs its read-only grant from T516. Keep access limited to generated or previously published public samples in the workspace. Caching across starts and external screenshots belong to T892 and T893.

## Done when

- [ ] Compare the reader options already available in the tree with the offline runtime and packaging model. Try a bounded read outside the UI thread. Explain how cancellation, input limits, missing data, locale fallback and catalog replacement work.
- [ ] Connect the parsed records to T987. Measure time to first usable results and memory. Count matched and skipped entries by reason for both architecture labels. Distinguish generated evidence from any real published sample.
- [ ] Review the smallest production path with Apps and route any framework or delivery requirement. No new runtime dependency or persistent index in the trial.
