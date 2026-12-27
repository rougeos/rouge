---
id: T1814
title: Compositor's check: the frames at rest after a drag are counted too early
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T00:45Z
parent: T1587
---

## Goal

On main's run of the thirty-third build one line was red, on x86_64 alone: one frame was drawn in the second after a drag, where none is wanted (material_move, pixman, scale 1). The same line was red once on the 26th at 12:11Z.

The desktop does what it should. Since T1587 the blur keeps a working picture for each size it reads, and gives back all but the last half a second after the last blur. It does so in a frame that finds nothing to draw.

The check begins to count after a quarter of a second without a drawn frame. On a fast machine that is before the half second is over, and the frame falls into the count.

The reading of the memory in the same check had the same fault and was repaired earlier today. This is its other half.

## Done when

- [x] The count at rest after a drag begins once the drag's working pictures have gone; six repeats are green
- [x] Begun at once instead, the count holds the one frame, so the cause is shown

## Log

- 2026-12-26T22:41Z reworded item 2 of 'Done when'; it was: Begun at once instead, the count holds the one frame each time, so the cause is shown
- 2026-12-26T22:41Z Proof on x86_64, gh-52018449012, at 2b883fdca:
  - The mended check: six of six clean on the processor's painter, two of two on OpenGL ES.
  - With the count begun at once as the hand lets go: red at scale 1 and at 1.5 in both runs, with exactly the one frame. At scale 2 it was clean both times. The larger picture that is read just before probably takes longer than the half second; that was not measured.
- 2026-12-26T22:41Z checked: The count at rest after a drag begins once the drag's working pictures have gone; six repeats are green
- 2026-12-26T22:41Z checked: Begun at once instead, the count holds the one frame, so the cause is shown
- 2026-12-27T00:45Z done

## Result

On main in c2607f420. The count at rest begins once the working pictures of the drag have gone; the frame it used to count was that pass.
