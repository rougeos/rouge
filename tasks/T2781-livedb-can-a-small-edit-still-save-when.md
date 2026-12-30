---
id: T2781
title: LiveDb — Can a small edit still save when the disk fills?
status: queued
owner: Kit agent (space for small writes)
area: kit
created: 2026-12-30
updated: 2026-12-30T11:16Z
parent: T496
---

## Goal

A person can still move a window when the disk fills. Could they also save the last sentence of a note? Check whether Kit can make room for small writes to an ordinary app database. Keep notes in backed-up storage. Coordinate filesystem needs with OS.

The owner on T496, December 30, 2026 UTC

“In general, I think all app local DBs should reserve space to allow small writes, like we did for windows, that way we don't have to overdesign for the case where a write truly fails.”

T1632 and T2063 measured small writes to a separate database outside history (D554). Notes uses LiveDb.open and rewrites the note body with each edit. T1804 reproduced a failed edit with a database size limit. Spare space cannot settle two competing edits.

## Done when

- [ ] Compare the existing window reserve with about 1 MB extra per local database for ordinary backed-up app data. State what space a small edit needs after a snapshot, what happens when more data must fit and what storage or backup costs it adds.
- [ ] Use a small Notes edit and a database with history on a full volume to check the result, or point to a trial that already answers it. Report the limits and the simplest shared approach to Apps before changing any storage policy.

## Log

- 2026-12-30T11:16Z assigned: Kit agent (space for small writes)
