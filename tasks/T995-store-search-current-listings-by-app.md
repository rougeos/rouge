---
id: T995
title: Store — Search current listings by app, publisher, category and purpose
status: queued
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:31Z
parent: T508
---

## Goal

Use the real T987 matcher in the Store. Provide the nonvisual in-memory search needed by the existing T508 design for thousands of apps. Work only on listings whose source still belongs to this inventory.

Follow the current design’s search and ordering rules where defined. Handle missing publisher or category honestly. Leave disk storage, remote artwork, reader packaging and visible controls to their own tasks.

## Done when

- [ ] Cover partial text, localized names, missing fields, publisher, category and purpose. Keep ID and source distinct and preserve exact branch lookup. Check replaced, disabled, stale and conflicting listings.
- [ ] Measure first preparation and query time against thousands of listings. Keep work out of the render path and explain any new behavior before review.
- [ ] Review and integrate the nonvisual tests. Check both Linux targets and verify the change landed on main.
