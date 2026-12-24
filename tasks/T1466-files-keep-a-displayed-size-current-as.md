---
id: T1466
title: Files — Keep a displayed size current as two readers come and go
status: in-progress
owner: Files details agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:18Z
parent: T1133
---

## Goal

T1403 identified stale values in a trial full sort. Check the existing visible row subscription separately. Trace a watched edit and a new subscription to the same visible row while a prior stat is pending.

## Done when

- [ ] Use generated real entries and deterministic delayed replies. Check removal and return of the last subscriber while a read is in flight, edits to a single displayed name and directory replacement. A late answer cannot republish the previous value over the new one.
- [ ] Distinguish the existing promises from the experimental full sort and unobserved edits through other links. Report the smallest reproduction of any gap before changing production code. No preview changes.

## Log

- 2026-12-24T13:18Z started
