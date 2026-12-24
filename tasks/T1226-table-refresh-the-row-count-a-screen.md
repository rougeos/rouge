---
id: T1226
title: Table — Refresh the row count a screen reader reports after changing folders
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T04:37Z
parent: T1224
---

## Goal

Files has three rows in Home and one in Study. Open Study, then select Marker.txt. Orca announces Study and Marker.txt but reports three rows. The public Table already answers one. One Back restores Study selected in Home.

See Apps T1224 and hosted arm64 gh-51510205509 on 02425fd8d. The earlier header correction is present. Check how a reader learns about children changing in an existing table. The reason for the old count is still unknown.

## Done when

- [ ] Reproduce the difference between Orca and public table state, check both shrinking and growing in place, and locate the cause. Distinguish a missing notification from a reader issue.
- [ ] Check the corrected behavior with a real reader using text output only. Keep the correct static row count and first folder activation. Coordinate the Files replay with Apps.
