---
id: T2269
title: Files — Match an uncertain eject to a copy when Files missed the closing event
status: queued
owner: apps-disk-history
area: apps
created: 2026-12-28
updated: 2026-12-28T01:24Z
parent: T2031
---

## Goal

T2237 could identify a copy affected by an uncertain eject only after seeing the destination volume start to close. Files may have been closed at that moment.

Read the OS disk record and producer on the T2034 candidate at 29d347749. Compare two copies to same-named disks, a reader that stayed attached across openings and a copy to the same relative path. Use only generated data.

Determine whether Files can attribute an unconfirmed write after relaunch if the only observations are the destination at dispatch and the final disk record. Leave any storage choice and all design decisions open.

## Done when

- [ ] Show which fields survive the missed event, including any history bound. Compare a changed attachment and a new opening on the same attachment. Distinguish exact attribution, possible impact and no evidence.
- [ ] Give a repeatable example of the limit or the correct match. Report the smallest missing fact, if any, and where it would be available. Never repeat a copy or claim a drive is safe.
