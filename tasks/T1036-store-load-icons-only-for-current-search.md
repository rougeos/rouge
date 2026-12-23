---
id: T1036
title: Store — Load icons only for current search results and the open app
status: in-progress
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:50Z
parent: T508
---

## Goal

T1033 measured real local icons. Turn the scheduling and cancellation behavior into a Store controller using the eligible T1028 listings. Make the first usable result available while later reads continue.

Use only the local variants supplied by the current catalog. Keep the reader replaceable until installation and delivery are settled. Keep the visual review, catalog packaging and persistent storage separate.

## Done when

- [ ] Read only visible listings. Limit concurrent result reads to two through cancellation and rapid changes. Reuse unchanged work and release obsolete answers exactly once. Exercise the preferred app page size and a missing variant.
- [ ] Check the first render after changing the query, inventory and selected offer, including a late answer and a return to a previous choice. Exercise the controller against the direct PNG trial and run Store checks on both Linux targets before landing.

## Log

- 2026-12-23T20:50Z started
