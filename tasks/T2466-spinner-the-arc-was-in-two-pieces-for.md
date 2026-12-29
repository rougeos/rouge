---
id: T2466
title: Spinner: the arc was in two pieces for one picture
status: done
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
---

## Goal

The spinner that turns again after it showed a share is one arc all the way. In the checks of `main` with the 65th build of the desktop, one picture had it in two pieces, on x86_64 (run 52373541008, `spinner.back`).

The arc's start went from 280 to 91 to 15 degrees in steps of 0.13 s, where it should turn evenly or come to rest at the top.

Every earlier run that was looked at is green, on both processors. So it is rare, and it is not known whether a person can see it: two rings over each other for one frame, or a picture taken between two of them.

## Done when

- [x] The picture with two pieces has been seen again and is explained, or a stated number of tries did not bring it back
- [x] A fault of the ring is repaired and a check shows it; a fault of the check is repaired without a wider limit

## Log

- 2026-12-28T20:30Z started: Reading first: the component, how a picture is taken, and how the check reads it.
- 2026-12-28T20:34Z Read first, nothing run yet. A candidate: the check reads a whole arc as two, and nobody sees two.
  - What draws the arc: one element (spinner.tsx, `Arc`), and in the renderer one line with one trim and one rotation (arc.rs). The still arc and the turning one are the same element, whose track is changed; no frame can have both, or a second one beside it. The faint ring under it is another element, and too weak to count.
  - What a picture is: `snapshot` has the renderer draw one frame into a file. It joins no two frames.
  - What the red run says: the arc began at 280 degrees, 0.13 s later at "91", 0.13 s later at 15. An even turn goes from 280 to 329 to 17. So only the middle reading is wrong, and there an arc of 124 degrees ends at 93.
  - Why "91" can be read there: the check takes the whole pixel under each degree. At 90 degrees that is the pixel next to those of 89 and 91, one further out. Where the arc's round end just touches these, 90 can be under the limit with 89 and 91 over it: a hole of one degree, and a second piece "from 91".
  - A drawn model of a whole arc, with no renderer, gives this: read at 3,600 angles it is in two pieces at 2 to 8 of them, by how the edges are softened, and near 329 degrees the second piece starts at 91.
  - To be shown with the real renderer, on x86_64: 9,000 pictures of the turning arc, each read as the check does, between the pixels, and as groups of touching pixels; then `back()` alone 120 times, 60 of them on a machine slowed by twice as many busy loops as it has processors (two jobs).
- 2026-12-28T21:06Z Seen again with the renderer (gh-52380127822, x86_64): of 6,000 pictures of the turning arc the check reads 3 in two pieces, all three the same: a hole of one degree just before 181, where the arc begins.
  - In all 6,000 the arc is one group of touching pixels, 64 to 70 of them. So no picture had two arcs, or none, or one broken.
  - Read between the pixels, the same 6,000 are one piece each, and the arc's length varies by 3 degrees and not by 10.
  - `back()` alone, 60 rounds: none red. The place of the red run, 91 degrees, has not come yet; a turn slowed to 240 s goes through every angle next.
  - The repair, a486707a3 on kit/t2466-spinner: `read` takes each degree's ink between the four pixels around its point. No limit is changed. Its trial, with two arcs, a hole of two points and a turn three times as fast put in, runs on x86_64.
- 2026-12-28T21:09Z The red run's own picture has come again (gh-52380144814, x86_64, slowed by 8 busy loops on 4 processors): an arc from 327 degrees is read as starting at 91 and at 327.
  - The ink at 90 degrees is 299 there, where more than 300 counts; at 89 it is 674 and at 91 it is 306. The arc is one group of touching pixels, and read between the pixels it is one piece from 327.
  - In all: 9,000 pictures, 5 of them misread, each at the arc's end near 90 or its beginning near 180 degrees, and none with an arc in more than one group.
  - `back()` alone 113 rounds, none red: 60, and 53 of the 60 meant for the slowed machine, which ran out of its time.
- 2026-12-28T21:31Z The repaired reading on x86_64 (gh-52385566685, a486707a3):
  - A whole turn slowed to 240 s, 9,000 pictures, the arc's start seen at each of the 360 degrees. The check's own `read` has one piece in all 9,000, a sweep of 125 to 128. The reading before has two pieces in 3 of the same pictures: twice [91, 327], as in the red run, and once [176, 181].
  - The part, 13 lines: green 10 of 10, and once more after the faults were taken out.
  - Faults, one run each: two arcs, `spinner.back` red with pieces [1, 2] and five other lines; a hole of two points in the ring, `spinner.back` red with pieces [1, 2] and five others; a turn three times as fast, `spinner.back` and `spinner.midway` red with jumps.
  - The same job runs on arm64 (gh-52386030020).
- 2026-12-28T21:32Z The same on arm64 (gh-52386030020, a486707a3): 9,000 pictures at every angle, one piece in all; the reading before has two in 3 of them, at the same two places.
  - The part green 10 of 10, and once more after the faults. The same three faults red on the same lines.
  - Final head: a486707a3 on kit/t2466-spinner, one commit on 396172a9c, spinner.py alone. It merges with kit/joint-66 at dbd8ac108 without a conflict. No run of the whole suite was made.
- 2026-12-28T21:32Z checked: The picture with two pieces has been seen again and is explained, or a stated number of tries did not bring it back
- 2026-12-28T21:32Z checked: A fault of the ring is repaired and a check shows it; a fault of the check is repaired without a wider limit
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). The ring was right; its check read the arc wrongly at some angles, and reads it right at every one now.
