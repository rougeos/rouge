---
id: T045
title: Lists: proper animation of added, removed and moved items
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T01:34Z
blocked: after T044, and when the owner asks for list animation
---

## Goal

Later, once lists are frame-perfect without animation (T044) and the owner asks for it. The owner's bar (2026-12-16): "properly fade in/out the new/old items, and properly move the items, even when scroll moves at the same time." Opt-in per list. Not started; a design note first.

## Done when

- [ ] A design note: what fades, what moves, what happens when the list scrolls or changes again mid-animation, and how each is checked on drawn frames.
- [ ] Built as an opt-in, with a compare entry; the owner has seen it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T01:34Z assigned: kit coordinator
- 2026-12-17T01:34Z blocked: after T044, and when the owner asks for list animation
- 2026-12-17T01:34Z the owner, same day: "we should respect react keys to know when to keep or not. If the parent list is a different key/gets remounted, there should be no animations at all." So: an item is the same item only by its React key (kept and moved), a new key is a new item (fades in), a key that is gone fades out; a list that is mounted, remounted or given a different key shows its items at once with no animation
