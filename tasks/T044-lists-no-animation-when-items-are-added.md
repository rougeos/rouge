---
id: T044
title: Lists: no animation when items are added, removed or moved
status: queued
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T01:34Z
---

## Goal

The owner (2026-12-16): "the list animations (new items/removed items/moved items) are buggy. Either we do no animations at all for now, or we need to properly fade in/out the new/old items, and properly move the items, even when scroll moves at the same time." For now: none. Every list (children of a view, List, Table, Sidebar, the template list) shows an added, removed or moved item at its final place in the first frame that shows the change, with nothing fading or sliding, also while the list is scrolling. The proper animation is T045, later.

## Done when

- [ ] A check on drawn frames: add, remove and move, in each kind of list, at rest and during a glide; every row at its final place in the first frame of the change, nothing between.
- [ ] Whatever still moves is fixed at its cause (the removed-row slide is fixed in the renderer by 5ebad690c, landing with the sidebar batch).
- [ ] No app, prototype or component asks for list motion; the canvas's Motion entry that shows it is retired until T045.
- [ ] Checked by the coordinator, looked at on the owner's Mac, and on main.

## Log

- 2026-12-17T01:34Z the owner added: identity follows React keys, and a list that is remounted or has a different key never animates (recorded for T045; here it means the check also covers a remounted list and a list whose key changes)
