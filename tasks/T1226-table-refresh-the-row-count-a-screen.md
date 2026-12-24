---
id: T1226
title: Table — Refresh the row count a screen reader reports after changing folders
status: in-progress
owner: t1213-reader-words
area: kit
created: 2026-12-24
updated: 2026-12-24T05:03Z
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
