---
id: T2012
title: Files — Measure how visible rows share bounded detail reads while scrolling
status: queued
owner: Files cache reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:47Z
parent: T1999
---

## Goal

Use the T1999 trial and generated folders to see how long a visible detail waits when another window scrolls past rows with slow metadata. Count occupied reads and stale deliveries. Avoid new windows or changes to the List preview.

## Done when

- [ ] Compare one moving reader and a second steady reader with three occupied slots. Release one slot while scrolling continues and measure completed work before the visible detail arrives. Check that closing both releases the resources.
- [ ] Review the replay and identify the next step for T1133, including what happens if every slot stays blocked.
