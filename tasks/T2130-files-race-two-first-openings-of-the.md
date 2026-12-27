---
id: T2130
title: Files — Race two first openings of the reserved window store
status: in-progress
owner: apps-reserve-open
area: apps
created: 2026-12-27
updated: 2026-12-27T16:30Z
parent: T1207
---

## Goal

OS T2062 has landed. Kit T2063 changed the first open when another client reaches the store at the same time. Check the Files caller through schema creation and its first saved folder.

Use only generated temporary data and the existing test harness. Leave the fallback question, migration policy and visible design open. Do not fill a real disk.

## Done when

- [ ] Try two first openers and a later retry. Check the window schema, successful saves, lock delays and whether transfer data changed.
- [ ] Compare Kit’s current candidate with the Files caller. State what ran, what was simulated and what must still run on an image.

## Log

- 2026-12-27T16:30Z started
