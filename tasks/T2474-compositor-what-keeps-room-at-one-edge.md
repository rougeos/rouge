---
id: T2474
title: Compositor: what keeps room at one edge has its place whoever starts first
status: done
owner: t2411-drag-stop
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
parent: T780
---

## Goal

Seen on the test PC on 2026-12-28 with image 1.20261228.8253.

In one session the dock lay below the development strip, in the next one above it. Where it lies below, the strip covers the label over a dock icon but for its last rows of pixels.

The compositor stacks what keeps room at an edge in the order in which the surfaces came. Only our own images have the strip, but any second piece at that edge would do the same.

The place comes from the order in the piece files instead: the desktop's own program (20) lies nearest to the windows, and what has a higher order lies nearer to the screen's edge.

## Done when

- [x] Two pieces of the shell that keep room at one edge lie in the order of their piece files, whichever starts first and also after one of them has ended and started again; seen red without the repair
- [x] The dock's label over an icon is seen whole with the development strip there
- [x] Windows that are already open keep their place while the order settles at the start

## Log

- 2026-12-28T21:01Z started
- 2026-12-28T21:05Z Written, not yet built: the order of the pieces' files decides who lies nearer to the windows, before each layout of the edges (`src/kept_room.rs`, branch `kit/t2474-edge-order`).
  - It holds for a piece that comes late, one that starts again, a surface made anew, and one that moves to another screen.
  - A dock that hides has its place in that order too, so it always goes over the strip and never under it.
  - The room held for a piece that is away was read for the same assumption: windows stay, since only the sum counts. The dock itself lies at the edge while the strip's program is away, and goes back.
  - A hosted build runs the new check step on both renderers, with four faults (gh-52385378646).
- 2026-12-28T21:19Z Built and seen on a hosted machine (gh-52385378646, arm64), on both renderers, three times green; each of the four faults red.
  - Without the repair: the strip lies above the dock and covers the upper 20 rows of its surface, where the label is. That is what the test PC showed.
  - With it: the dock is whole and the strip under it, for the dock first, for each program started again, each surface made anew, and a strip that comes from a screen that has gone.
  - The windows' area changes once when the strip comes, and not at all while either program starts again. No window moved.
  - The surfaces are stand-ins of the check, of the real ones' kind: a dock taller than the room it keeps. The real dock with the real strip is still to be looked at.
  - The whole desktop check is started on both processors.
- 2026-12-28T21:25Z Seen with the real dock and the real development strip, in pictures of a hosted machine (gh-52387914632), the strip coming 3 s after the dock.
  - Without the repair: the strip lies over the dock's label, and only the label's last rows show, as on the test PC.
  - With it: the strip lies at the screen's edge, the dock over it, and the label "Apps" is seen whole.
  - The windows' area shrinks once for each of the three, and is no other afterwards.
  - The whole desktop check still runs (52387623986).
- 2026-12-28T21:25Z checked: The dock's label over an icon is seen whole with the development strip there
- 2026-12-28T21:25Z checked: Windows that are already open keep their place while the order settles at the start
- 2026-12-28T21:36Z The first whole desktop run (52387623986): 23 of 24 jobs green, among them all 16 parts on both processors and the virtual card.
  - The portal job was red for a file of the tree this branch was cut from, which was taken for a license file. The joint tree has renamed it since.
  - That tree is merged in (2f5deb1738), and the whole check runs again (52390594603).
- 2026-12-28T21:47Z On the tree of the 67th build (2f5deb1738), on a green whole desktop run (52390594603).
- 2026-12-28T21:53Z checked: Two pieces of the shell that keep room at one edge lie in the order of their piece files, whichever starts first and also after one of them has ended and started again; seen red without the repair
- 2026-12-28T21:53Z Ready to land: `kit/t2474-edge-order` at 2f5deb1738, accepted by the coordinator for the 67th.
  - The second whole desktop run is green on both processors (52390594603, 24 of 24 jobs, read by its lines).
  - All three items hold. A start on the test PC has not been looked at with it yet.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). What keeps room at one edge lies in the order of the pieces' files, whichever starts first.
