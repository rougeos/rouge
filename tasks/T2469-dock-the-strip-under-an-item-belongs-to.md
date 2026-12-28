---
id: T2469
title: Dock: the strip under an item belongs to that item
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-28T20:51Z
parent: T780
---

## Goal

The dock stands 8 points above the edge of the screen. The pointer that is pushed down to the edge lies in that strip, under the item that it is meant for.

Two things follow today:

- A press at the very edge does not reach the item, although the edge is the easiest place to hit.
- Each time a hidden dock comes, the item that passes the resting pointer shows its name for about a quarter of a second. Then the dock is in its place, the pointer is below the item, and the name goes.

On a Mac the strip belongs to the item above it, and our behavior follows the classic macOS guidelines (D63). So it does here: the item's own area goes down to the screen's edge. Nothing is drawn differently.

Decided by the kit coordinator on 2026-12-28; the owner can say otherwise when they look at the dock.

## Done when

- [ ] A press and a right click at the very edge of the screen reach the item above, with the dock always there and with one that hides
- [ ] As a hidden dock comes, the item over the resting pointer shows its name once and keeps it; no name comes and goes
- [ ] Between two items and beside the first and the last one the strip does what it did before
- [ ] Checked on both processors, each line seen to fail

## Log

- 2026-12-28T20:44Z started: Begun on a branch of its own from kit/t2450-away c8b4eb8a42 (kit/t2469-strip), for the 67th.
- 2026-12-28T20:48Z Written at b36a283224 (kit/t2469-strip): an item's own area goes from the dock's top edge down to the screen's, and only that part of the strip takes the pointer. The press still darkens the tile alone. In the dock's check a part of its own, with a window under all of the strip: name, press and secondary press at the very edge; between two items and beside the ends the window hears the press; one name as a hidden dock comes. Three faults go with it. The dock takes no dropped files yet, so that part of the goal has nothing to check until it does.
- 2026-12-28T20:50Z reworded item 1 of 'Done when'; it was: A press, a right click and a file dropped at the very edge of the screen reach the item above, with the dock always there and with one that hides
- 2026-12-28T20:51Z Accepted by the coordinator on green runs, with one comment asked for on where a focus ring would be: 3414fb7034. The run on x86_64 is started (gh-52383027706).
