---
id: T2469
title: Dock: the strip under an item belongs to that item
status: done
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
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

- [x] A press and a right click at the very edge of the screen reach the item above, with the dock always there and with one that hides
- [x] As a hidden dock comes, the item over the resting pointer shows its name once and keeps it; no name comes and goes
- [x] Between two items and beside the first and the last one the strip does what it did before
- [x] Checked on both processors, each line seen to fail

## Log

- 2026-12-28T20:44Z started: Begun on a branch of its own from kit/t2450-away c8b4eb8a42 (kit/t2469-strip), for the 67th.
- 2026-12-28T20:48Z Written at b36a283224 (kit/t2469-strip): an item's own area goes from the dock's top edge down to the screen's, and only that part of the strip takes the pointer. The press still darkens the tile alone. In the dock's check a part of its own, with a window under all of the strip: name, press and secondary press at the very edge; between two items and beside the ends the window hears the press; one name as a hidden dock comes. Three faults go with it. The dock takes no dropped files yet, so that part of the goal has nothing to check until it does.
- 2026-12-28T20:50Z reworded item 1 of 'Done when'; it was: A press, a right click and a file dropped at the very edge of the screen reach the item above, with the dock always there and with one that hides
- 2026-12-28T20:51Z Accepted by the coordinator on green runs, with one comment asked for on where a focus ring would be: 3414fb7034. The run on x86_64 is started (gh-52383027706).
- 2026-12-28T21:04Z Green on arm64: types, the dock's own tests 56, the dock's and the folders' parts 80 passed (gh-52382576589). The strip's five lines are among them. The faults and x86_64 are still running.
- 2026-12-28T21:09Z Green on x86_64 too: 80 passed (gh-52383027706).
  - The faults (gh-52382585967): each was seen by the first of its lines. With two of them, tile and region, the check then stopped at its own next step, which opened a menu at the edge, so the lines for a dock that hides were not judged. That step presses in the tile's middle now; the two run again: gh-52386063216.
- 2026-12-28T21:28Z checked: A press and a right click at the very edge of the screen reach the item above, with the dock always there and with one that hides
- 2026-12-28T21:28Z checked: As a hidden dock comes, the item over the resting pointer shows its name once and keeps it; no name comes and goes
- 2026-12-28T21:28Z checked: Between two items and beside the first and the last one the strip does what it did before
- 2026-12-28T21:28Z checked: Checked on both processors, each line seen to fail
- 2026-12-28T21:28Z All three faults are seen by every line they were to turn red, for the dock that is always there and for the one that hides: tile and region in gh-52386063216, wide in gh-52382585967. With tile and region the name comes and goes again, as in the task's goal.
  - Proved with this: arm64 and x86_64 green (gh-52382576589, gh-52383027706, 80 each).
  - (Both fault jobs end as failed: the first by a step of the check that is repaired since, the second by T2470's line, repaired at 28b611ec30.)
- 2026-12-28T21:47Z On the tree of the 67th build (28b611ec30), read by the coordinator. 80 checks on each processor, its faults seen red.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). The strip under an item in the dock belongs to that item, at the very edge of the screen too.
