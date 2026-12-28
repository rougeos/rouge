---
id: T2466
title: Spinner: the arc was in two pieces for one picture
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-28T20:34Z
---

## Goal

The spinner that turns again after it showed a share is one arc all the way. In the checks of `main` with the 65th build of the desktop, one picture had it in two pieces, on x86_64 (run 52373541008, `spinner.back`).

The arc's start went from 280 to 91 to 15 degrees in steps of 0.13 s, where it should turn evenly or come to rest at the top.

Every earlier run that was looked at is green, on both processors. So it is rare, and it is not known whether a person can see it: two rings over each other for one frame, or a picture taken between two of them.

## Done when

- [ ] The picture with two pieces has been seen again and is explained, or a stated number of tries did not bring it back
- [ ] A fault of the ring is repaired and a check shows it; a fault of the check is repaired without a wider limit

## Log

- 2026-12-28T20:30Z started: Reading first: the component, how a picture is taken, and how the check reads it.
- 2026-12-28T20:34Z Read first, nothing run yet. A candidate: the check reads a whole arc as two, and nobody sees two.
  - What draws the arc: one element (spinner.tsx, `Arc`), and in the renderer one line with one trim and one rotation (arc.rs). The still arc and the turning one are the same element, whose track is changed; no frame can have both, or a second one beside it. The faint ring under it is another element, and too weak to count.
  - What a picture is: `snapshot` has the renderer draw one frame into a file. It joins no two frames.
  - What the red run says: the arc began at 280 degrees, 0.13 s later at "91", 0.13 s later at 15. An even turn goes from 280 to 329 to 17. So only the middle reading is wrong, and there an arc of 124 degrees ends at 93.
  - Why "91" can be read there: the check takes the whole pixel under each degree. At 90 degrees that is the pixel next to those of 89 and 91, one further out. Where the arc's round end just touches these, 90 can be under the limit with 89 and 91 over it: a hole of one degree, and a second piece "from 91".
  - A drawn model of a whole arc, with no renderer, gives this: read at 3,600 angles it is in two pieces at 2 to 8 of them, by how the edges are softened, and near 329 degrees the second piece starts at 91.
  - To be shown with the real renderer, on x86_64: 9,000 pictures of the turning arc, each read as the check does, between the pixels, and as groups of touching pixels; then `back()` alone 120 times, 60 of them on a machine slowed by twice as many busy loops as it has processors (two jobs).
