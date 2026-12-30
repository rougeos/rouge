---
id: T2666
title: Helpers: a bus that ends while a helper is being set up ends the helper
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T23:43Z
parent: T2659
---

## Goal

Two more helpers, status icons and the player, and the units one during its very first subscription, try again for ever where the session's bus ends in the moment before they are set up. Found by reading in T2659. Harm is small: a process that stays until the session's end.

## Done when

- [ ] Each of the three ends when its bus ends in that moment, and still waits for a bus that is not there yet
- [ ] A check for each holds the helper still, as units.py does, and was seen red
