---
id: T1678
title: Files — Retire saved window state after the restore offer expires
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T13:59Z
parent: T1490
---

## Goal

A saved window may still be offered after an empty initial restore. Keep those windows eligible without affecting placement of a newly opened window. Retire obsolete window rows separately once Kit can tell Files which windows it is reopening (T426 and T1509).

Kit’s offer lasts seven days. Start the eight-day grace period when Files first sees an unclaimed row. Clear that date when a window is named or opened. Never age a row just because a session ended.

## Done when

- [ ] Trace a late offer, an empty first reply, a delayed session decision and a restart with the clock moved back. Preserve active or requested windows, including an offer accepted shortly before expiry.
- [ ] Exercise the grace period over restarts with a controlled clock. Explicit close still forgets the row immediately. Reclaim only obsolete window state. Keep unrelated windows, preferences, transfers and documents intact.
