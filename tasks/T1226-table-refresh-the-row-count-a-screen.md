---
id: T1226
title: Table — Refresh the row count a screen reader reports after changing folders
status: in-progress
owner: t1213-reader-words
area: kit
created: 2026-12-24
updated: 2026-12-24T05:49Z
parent: T1224
---

## Goal

Files has three rows in Home and one in Study. Open Study, then select Marker.txt. Orca announces Study and Marker.txt but reports three rows. The public Table already answers one. One Back restores Study selected in Home.

See Apps T1224 and hosted arm64 gh-51510205509 on 02425fd8d. The earlier header correction is present. Check how a reader learns about children changing in an existing table. The reason for the old count is still unknown.

## Done when

- [ ] Reproduce the difference between Orca and public table state, check both shrinking and growing in place, and locate the cause. Distinguish a missing notification from a reader issue.
- [ ] Check the corrected behavior with a real reader using text output only. Keep the correct static row count and first folder activation. Coordinate the Files replay with Apps.

## Log

- 2026-12-24T04:41Z assigned: t1213-reader-words
- 2026-12-24T04:42Z started
- 2026-12-24T04:48Z Reproduced on a small table (gh-51511727132, 02425fd8d): NRows 3, 1, 3, 1, 5 and Orca says 3 rows each time. Orca keeps a table's row count and drops it when a change comes from a table object; our changes come from the boxes between the table and its rows (panels), which are not one. Apps' Files run agrees (gh-51511646459). Looking for the smallest signal that makes it ask again.
- 2026-12-24T05:03Z Role none on the boxes between a table and its rows did not work (gh-51512599863): the signals still came from a panel, Orca still said 3, and table checks and the stored tables tree broke. Reverted. Now: a renderer patch, the table sends attributes-changed when its row count changes (29 lines), with assistive.table.count. Verifying in gh-51514313149.
- 2026-12-24T05:23Z gh-51514313149: the attributes signal works (Orca asks again), but NRows itself stays old after an in-place change (3 to 5, 3 to 1) until the first row is redrawn.
  - A second cause, from the source and not yet proven: the renderer's a11y walk cache re-reads only the direct child of a virtual list. Probing in gh-51517284433. Told kit-coordinator (#9472).
  - My check had a name clash that skipped assistive.rows.table; fixed in 4d84fb9f6.
- 2026-12-24T05:24Z The coordinator's answer: the second repair goes in too if its job proves it, as a patch of its own, with its cost measured for a table of 12,000 rows and a check of the count when rows come and go in the same folder. The next renderer pin waits for it.
- 2026-12-24T05:26Z kit-coordinator said yes to the second repair (#9473), with its cost measured and a check of place.
  - Both patches and the checks are at d2cf24f35. The full job starts once the probe gh-51517284433 is read.
- 2026-12-24T05:49Z Probe gh-51517284433 proved the second cause: with the flag carried into the row, 85 passed 0 failed; without it assistive.table.count fails.
  - Full job gh-51520978507 started at d2cf24f35: each patch left out in turn, the places check, the cost with a reader on, and the Orca hearing.
