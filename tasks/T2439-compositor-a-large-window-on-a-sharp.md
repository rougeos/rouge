---
id: T2439
title: Compositor: a large window on a sharp screen is minimized with motion too
status: done
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-28T22:49Z
parent: T2390
---

## Goal

On a screen at scale 2 a large window disappears into the dock at once, with no motion. A smaller window fades and shrinks as it should.

The picture that is moved may hold 4 million pixels at the most, and a window of 1200 by 800 points at scale 2 has 4.9 million.

A bound on the memory is right. A picture at half the size would keep within it, and nobody sees the difference while it shrinks.

Found on 2026-12-28 while T1941's way into the dock was measured.

## Done when

- [x] On a screen at scale 2 a large window goes into the dock and comes back with the same motion as a small one, seen in a check that is red without the repair
- [x] The memory that its picture takes stays within a bound, said in the README

## Log

- 2026-12-28T18:10Z started
- 2026-12-28T18:57Z On the software painter a window of more than 4 million pixels is kept as a picture at half its size: a quarter of the pixels, made a band at a time, one such at a time.
  - Branch kit/t2439-large-windows, with a check of its own, large_window. Its first two runs (gh-52354709906, gh-52358026690) stopped on faults of the check itself; the third is gh-52362229739.
  - A pass on aarch64, 4.27 million pixels: 13.2 ms with the picture at half its size, 18.3 with a whole one. 7.6 million pixels: about 24 ms and 32 ms.
- 2026-12-28T19:51Z Done and proven on kit/t2439-large-windows 2919b6a4a8, which has the dock that hides and the joint tree of the 65th in it.
  - A window of more than 4 million pixels goes into the dock and comes back with the motion of a small one, on the software painter too. Its picture is at half its size while it moves, so a little soft; at rest it is sharp.
  - The pictures of all windows that move hold 4 million pixels (16 MB) at the most, as the README says. A large one holds a quarter of its pixels.
  - gh-52370615392: large_window 25, window_enter 52, window_exit 91, row_windows 45, dock_windows 59, materials 162, none failed; clippy clean.
  - Faults put back, each red by its own line: no picture at half the size, a second large window, one flat color, a seam between two bands, a picture that stands still, coarse blocks when enlarged, an app under a menu that is told of too few frames (gh-52362229739, gh-52364530081, gh-52366883744, gh-52370615392).
  - Not checked: a real graphics card.
- 2026-12-28T19:51Z The faults of the entry before, in the right words. Nine, each seen red:
  - a large window has no picture and goes at once; its picture is kept whole, past the bound; a second large window moves beside the first
  - the picture does not fade; it does not change its size on the way back; one of its bands is a line off; it is enlarged in coarse blocks
  - an app under a menu is told of a frame a second only
  - the painter's filter is left changed (seen by a unit test, the others by the check)
- 2026-12-28T19:51Z checked: On a screen at scale 2 a large window goes into the dock and comes back with the same motion as a small one, seen in a check that is red without the repair
- 2026-12-28T19:51Z checked: The memory that its picture takes stays within a bound, said in the README
- 2026-12-28T19:52Z Read and accepted for the 66th build: while it moves, a very large window is a picture at half its size, on a computer that draws in software alone. Its check on the other processor is to come.
- 2026-12-28T20:25Z On x86_64, at 2919b6a4a8: passed (gh-52376556022). Clippy clean, large_window 25, window_enter 52, window_exit 91, row_windows 45, dock_windows 59, materials 162, none failed; the control without a fault is green and the fault is caught. Both processors are green now.
- 2026-12-28T22:05Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:48Z unblocked
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

A large window on a sharp screen moves to the dock smoothly, also on a computer that draws without a graphics card. There it is a little soft while it moves.
