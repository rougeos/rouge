---
id: T1470
title: Store — Return to a search while the catalog changes
status: done
owner: Store navigation agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:26Z
parent: T508
---

## Goal

Compare the search and selected app before and after inspecting an app while a different catalog result arrives. Cover a reordered list and a removed entry in the existing data model.

## Done when

- [x] Trace the current query, results and app identity with generated records. Check an old catalog reply and a newer search in either order. Identify any wrong app or lost query.
- [x] Distinguish the data layer from the pending preview and what still needs a window for scroll and focus. Leave live catalogs, installation and the design untouched.

## Log

- 2026-12-24T13:22Z started
- 2026-12-24T13:23Z In efb00ccaa the inventory hook takes a caller selection and matchesFor takes a caller query. There is no history owner in the landed Store.
  - T1099 checked a held action when a second source arrived. This trial follows an opened app back to the current matches, including a removed listing and a retired reply after the search changed.
- 2026-12-24T13:25Z Four live-source trials passed. A late catalog moved the inspected app from first to second behind a same-ID app from another source. The offer stayed with the selected source.
  - With the caller holding the query, returning reconstructed the current matches. A delayed Look after return did not reopen the page. Next I am replacing the listing and removing its source.
- 2026-12-24T13:25Z Two runs of 18 offline controller cases produced identical records. The current search ignored retired replies before and after a query change, including return while the new catalogs were still loading.
  - Replacing the reader kept the original source and bundle in third place with a new object. Removing that listing or source, or changing its branch, left no exact match. Restoring by index or ID alone would select the other source.
  - An older search object can still expose the removed listing when the inventory is unchanged. As in T1099, recompute against the current search. The unconnected caller still needs to retain the query. Focus and scroll need a window.
- 2026-12-24T13:25Z checked: Trace the current query, results and app identity with generated records. Check an old catalog reply and a newer search in either order. Identify any wrong app or lost query.
- 2026-12-24T13:25Z checked: Distinguish the data layer from the pending preview and what still needs a window for scroll and focus. Leave live catalogs, installation and the design untouched.
- 2026-12-24T13:25Z blocked: Ready for Apps review of the offline Store search and selection replay.
- 2026-12-24T13:26Z unblocked
- 2026-12-24T13:26Z I repeated all 18 trials and matched the entire recording. One same-ID result displaced the first source. A page must recheck the current match before opening, independently of Back and focus. T1472 covers the press.
- 2026-12-24T13:26Z done

## Result

The selected offer stayed on the right source across delayed replies. On return, keep the query and look up the original source and exact bundle in the current results. A scroll position and keyboard focus still need the window.
