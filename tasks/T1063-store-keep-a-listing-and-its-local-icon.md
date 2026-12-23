---
id: T1063
title: Store — Keep a listing and its local icon together through catalog replacement
status: in-progress
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:35Z
parent: T508
---

## Goal

T1036 handles an inventory change once the Store learns about it. T807 replaces the whole catalog folder. Check whether the old listing can receive a different picture when that folder changes before the Store gets a new inventory.

Use generated catalogs and local icons in isolation. Keep packaging, design and any permanent cache separate.

## Done when

- [ ] Replace a generated directory between reading its catalog and opening an icon, during decoding and before publication. Keep a second source active. Exercise missing data and a replacement at the same path and timestamp.
- [ ] Compare current behavior with a bounded way to keep each read consistent. Measure the added work for one page. Check cancellation, handles and image releases. Identify what the real service or packaging must supply.

## Log

- 2026-12-23T21:35Z started
