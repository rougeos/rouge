---
id: T1403
title: Files — Share a full reading of dates and sizes without delaying visible rows
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:45Z
parent: T1130
---

## Goal

T1399 measured a 177 ms wait for newly visible rows when every entry already had a request. Short rounds reduced the wait to less than a millisecond. T1400 keeps one read active in a folder.

Give two browsers a way to obtain all the detail from one listing in short rounds when needed. A person who leaves or changes the sort should not have to wait for an old request. Preserve the quick path for visible entries. Leave the choice of order and layout in T1133.

## Done when

- [ ] Compare a real 12,000-entry reading with the direct result. Count calls when two readers join, when one stops and when all leave. Check the last visible rows during a scan, an edited file, an unknown size and a replaced listing.
- [ ] Try the smallest reusable change, keeping the normal listing and watchers shared. Review its cost and cancel behavior before adding production code. If it belongs in a caller, record the finding and keep it in a private trial.

## Log

- 2026-12-24T10:45Z started
