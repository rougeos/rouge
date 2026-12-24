---
id: T1380
title: Settings — Exercise the proposed storage report before the reader lands
status: in-progress
owner: Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:05Z
parent: T1378
---

## Goal

Replay the first T803 account report over generated data and compare the existing Settings calculation and the T1129 proposal. Find which values can be shown without guesses. Identify the smallest controller change needed before Kit supplies the reader.

Use the OS review clarifications in section 9. Keep the report for one account separate from the later app and file readings.

## Done when

- [ ] Show whole, partial and unavailable totals, including two unowned folders, equal amounts after a role change, a timed-out reading and service restart. Show that shared space is never counted as guaranteed free.
- [ ] Provide reproducible examples, comparison against current behavior and any remaining questions. No user interface or production change.

## Log

- 2026-12-24T10:04Z started
- 2026-12-24T10:05Z Reading the accepted T803 calculation against Settings and T1129. Both models add known growth to free. In the proposal the shared amount also includes free space another open account keeps. I am testing this boundary separately from the known and missing amounts in Other People.
  - The account rows now have distinct keys even if neither row has a user. The reader must also honor a renewed reading time when a heartbeat leaves every total unchanged.
