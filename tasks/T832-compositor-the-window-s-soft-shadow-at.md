---
id: T832
title: Compositor: the window's soft shadow at the design's full strength
status: done
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-26T12:35Z
preview: page The shadow under a window
---

## Goal

The soft shadow our compositor draws under a window is weaker than the one the owner settled in the canvas (T155).

The shadow's picture is cast by a small box and stretched to the window's size, so it loses strength. By a model, the selected window had about half of the design's strength under its lower edge; T622's corner fix brings it to about 70%.

The real desktop should show what the canvas shows, light and dark, at every scale.

## Choice

The shadow under the selected window is about half as strong on the real desktop as in the design. Should it get its full strength?

Open Preview shows both, side by side: today on the left, full strength on the right.

Just under a light window the design's shadow is 33% black, and the desktop draws 21% today. Under a dark window it is 57% and 37%.

This comes from a fault in how we draw it, not from a choice. Repaired, the selected window stands out more and the shadow is even around the corners. The other windows do not change.

1. Full strength, as designed
2. Keep today's lighter look, and change the design to match it

Lean: 1

## Answer

- 2026-12-26T09:33Z option 1: Full strength, as designed

## Done when

- [x] Measured on pictures: the strength beside and under a window, ours against the design's values, for the selected and the other windows, light and dark
- [x] The two agree within a stated bound, and a check holds it
- [x] The cost of a frame is measured before and after

## Log

- 2026-12-23T15:01Z A model of where the strength goes, before any code (numbers computed, not yet measured on pictures)
  - only the window with focus loses strength: its shadow is blurred so widely that the small box that casts our picture is not wide enough for it. Under the lower edge we draw 68% of the design's, beside the window 57%, over the top edge 75%; the other windows' shadow is within 3%
  - the repair is small: ask the painter for a larger picture, with 60 points of the window inside each corner instead of 23. The largest difference from the design is then under 2 of 255, in light and dark
  - the picture grows from 329 to 477 pixels a side at scale 2 (0.41 to 0.87 MiB), inside today's bound of 512; above scale 2.1 it would not fit whole, and takes what fits
  - to do after T812: the change, the measurement on pictures, a check, and a frame's cost before and after
- 2026-12-23T15:08Z started
- 2026-12-23T15:09Z The change is written on top of T812, not yet compiled or run: the active window's picture holds 60 points of the window inside each corner, in the same bound of 512 pixels.
  - A window under 120 points high or wide keeps the smaller picture: two larger corners would be cut where they meet, and the shadow would show a step there.
  - A check in the framework's painter part reads the shadow beside, under and over a window and compares it with the design's numbers, light and dark. A unit test holds the picture's size at every scale.
  - Next: T812's runs first, then one run of each workflow on this.
- 2026-12-23T15:16Z The coordinator: this changes what the owner sees at every window, so it is measured, before and after pictures are made, and it goes to the owner as a question with the pictures. It does not land before their answer.
- 2026-12-23T15:20Z A job that measures it is ready for the build machine: two compositors, before and after, with the desktop's own painter; the selected window's shadow read beside, under and over it at scales 1, 1.75 and 2, light and dark, against the design's numbers; what a whole frame costs; and the pictures for the owner.
  - It starts when my one place there is free.
- 2026-12-23T15:33Z Moved onto the joint branch of the three compositor pieces (kit/corners-and-dark), which it waits behind. Its measuring job compares with that branch's head.
- 2026-12-23T15:44Z Its measuring job runs on a hosted runner (51372477186), with the framework as the joint branch's run built it: the check on the old and the new compositor, the strengths beside, under and over a window, and the pictures.
  - What a frame costs before and after is compared on the build machine instead: figures from hosted runners are not compared with each other.
- 2026-12-23T15:56Z Compiled and measured on pictures, both renderers, at scale 1, 1.75 and 2 (the selected window; share of black 2 points out from the edge, at scale 2)
  - light: beside 10% before, 19% after, 19% in the design; under 21%, 33%, 33%; over 4%, 7%, 7%
  - dark: beside 17%, 33%, 33%; under 37%, 57%, 57%; over 8%, 11%, 12%
  - every reading over a light window is within 1% of the design with the change, out to 30 points
  - the new check fails without the change and passes with it
  - seen in the pictures: the shadow ends in a faint straight line 59 points below the window, where its picture ends. It is there today; full strength takes it from 1 to 2 levels of 255 in light, 3 to 4 in dark over white. Asked the coordinator whether to give the picture more room here
  - left: the windows not selected, measured the same way, and a frame's cost before and after
- 2026-12-23T16:00Z The coordinator's answer: in this task, 67 points of room, so that the shadow ends in nothing and not in a line; then the pictures again for the owner
  - written and committed on the branch, not yet compiled: the compositor asks the selected window's picture 8 points larger on each side; the painter uses them for the end of the blur, and gives the other windows' shadow the same (24 to 32 points)
  - the check now covers the windows not selected as well, and that less than 2 levels of 255 are left where the picture ends
  - the frame costs are measured on a hosted runner, before and after in turn, five times each, in one job (the coordinator's word)
- 2026-12-23T16:21Z With room for the blur's end: measured again on pictures, both renderers, at 1, 1.75 and 2 (hosted, one job)
  - the selected window is as before within 1% of the design, and its shadow now fades out: over white 4, 3, 2, 1, 0 levels from 59 to 67 points under the window, where it went from 3 to 0 in one step
  - the windows not selected were already right in strength (within half a percent) and now fade out too
  - a whole frame at scale 2, before and after in turn, five times each: 39.5 and 39.8 ms on the software OpenGL renderer, 8.65 and 8.63 ms on the other. So under 1% more, or nothing
  - the check fails with the two faults put back. One line of it was wrong itself: it read a point off the screen for the dark window not selected; repaired, and running again
  - on today's main as 4c55feaa3; nothing lands before the owner has answered
- 2026-12-23T16:21Z checked: Measured on pictures: the strength beside and under a window, ours against the design's values, for the selected and the other windows, light and dark
- 2026-12-23T16:21Z checked: The cost of a frame is measured before and after
- 2026-12-23T16:22Z preview: page The shadow under a window
- 2026-12-23T16:23Z asked: The shadow under the selected window is about half as strong on the real desktop as in the design. Should it get its full strength? Open Preview shows both, side by side: today on the left, full strength on the right. Just under a light window the design's shadow is 33% black, and the desktop draws 21% today. Under a dark window it is 57% and 37%. This comes from a fault in how we draw it, not from a choice. Repaired, the selected window stands out more and the shadow is even around the corners. The other windows do not change. (1: Full strength, as designed; 2: Keep today's lighter look, and change the design to match it)
- 2026-12-23T16:27Z checked: The two agree within a stated bound, and a check holds it
- 2026-12-23T16:27Z The repaired check is right (hosted, on 4c55feaa3): all 53 lines of the painter's part pass; with the two faults put back, a small box and no room for the blur's end, 6 of the shadow's lines fail
  - it holds the shadow to 2 levels of 255 of the design beside, under and over the window, selected and not, light and dark, at scale 1 and 2, and to less than 2 levels left where it ends
  - left: the desktop run on that head, and the owner's answer
- 2026-12-23T16:34Z The desktop run on 4c55feaa3 is green on both renderers (51380331610): 3,700 pass, none failed, none unjudged, 228 unit tests.
  - Not run yet on this head: the full kit run; of it only the painter's part, which passes.
  - Waiting for the owner's answer.
- 2026-12-26T09:33Z answered: option 1 (Full strength, as designed)
- 2026-12-26T09:34Z The owner chose, 2026-12-26: "Full strength, as designed" (option 1). It is what the branch has: kit/t832-shadow-strength, 4c55feaa3. Nothing changes in it.
  - For the coordinator to land. The branch stands on main of 2026-12-23, so it wants a fresh merge first, and the full kit run it has not had.
- 2026-12-26T09:35Z assigned: kit-coordinator
- 2026-12-26T12:35Z done

## Result

On main in c7e44f637: a window's soft shadow is drawn at the design's full strength, as the owner chose; main's runs 51943043124 (kit) and 51943045957 with 51945192492 (desktop) read job by job, and what was red in the kit run has its own tasks (T1633, T1640, T1641).
- Main's older check of the shadow's seam expected the weaker one; it was corrected and shown to catch a seam still (a88a7d53e).
