---
id: T045
title: Lists: proper animation of added, removed and moved items
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-29T23:51Z
blocked: Not begun: animation of a list's added, removed and moved rows is built when the owner asks for it.
---

## Goal

Later, once lists are frame-perfect without animation (T044) and the owner asks for it.

The owner's bar (2026-12-16): "properly fade in/out the new/old items, and properly move the items, even when scroll moves at the same time." Opt-in per list. Not started; a design note first.

## Done when

- [ ] A design note: what fades, what moves, what happens when the list scrolls or changes again mid-animation, and how each is checked on drawn frames.
- [ ] Built as an opt-in, with a compare entry; the owner has seen it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T01:34Z assigned: kit coordinator
- 2026-12-17T01:34Z blocked: after T044, and when the owner asks for list animation
- 2026-12-17T01:34Z the owner, same day: "we should respect react keys to know when to keep or not. If the parent list is a different key/gets remounted, there should be no animations at all."
  - So: an item is the same item only by its React key (kept and moved), a new key is a new item (fades in), a key that is gone fades out;
  - a list that is mounted, remounted or given a different key shows its items at once with no animation
- 2026-12-17T05:12Z Identity, measured in T044 (packages/components/test/lists.py): an element's renderer key is its test id when it has one, else its node (which follows the React key);
  - list rows are keyed by node or record key.
  - So a list whose own React key changes but keeps its test id under the same parent is the same element to the renderer: it kept its scroll position and its momentum (plain, virtual, template and sidebar lists glided on to about 900 pt after the new key).
  - A remounted parent, and List and Table on a new key (their scroll view sits inside elements without a test id), start fresh.
  - Rows never fade or move in these cases; the identity is what T045 has to decide (for example a renderer key that includes the node, not only the test id).
- 2026-12-29T23:51Z blocked: Not begun: animation of a list's added, removed and moved rows is built when the owner asks for it.
