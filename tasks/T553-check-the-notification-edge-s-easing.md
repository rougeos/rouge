---
id: T553
title: Check: the notification edge's easing fails on uneven frame times (third time)
status: in-progress
owner: notifications agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:36Z
---

## Goal

The prototypes' check onblack.edge-eases-into-rest (the notification column's edge easing into rest, judged frame by frame) failed on 2026-12-22 in the x86_64 behaviour-3 job of a branch that does not touch it (the apps side's run 51116698218), after passing on main's full run the same day on both architectures.

It is the third such failure: twice on 2026-12-21 on a loaded remote machine (uneven frame times, one rise in speed between two frames), passing alone each time. A guard was added then (onblack.edge-judgement-itself) so that uneven frames give UNJUDGED; this failure got past it.

A check that fails on the runner's frame pacing blocks other people's landings and teaches everyone to re-run. It must judge the curve, not the pacing.

Related: T546 (checks judge the frames presented).

## Done when

- [ ] The failing run's line read (speeds and intervals) and the cause stated: what the frames were, and why the guard did not call it unjudged
- [ ] The check judges the edge's position against time (the curve), so that an uneven frame interval alone cannot fail it; a real fault (a stop, a jump, a rise in speed after the peak that is in the motion itself) still fails, each shown by a seeded case
- [ ] Proven pinned at 2 and 4 CPUs, ten rounds each, and with the machine loaded beside it

## Log

- 2026-12-22T17:36Z The failing line, from the apps side's run 51116698218 (x86_64, behaviour-3): 33 frames moving; speeds 64, 76, 1189, 1201, 2050, 1694, 1050, 1330, 763, 571, 426 and falling to 1 pt/s; the one rise after the peak is 1050 to 1330 (27%), at a frame interval of 38.9 ms after intervals of 31 to 37; the last steps are 0.02 to 0.06 pt.
  - So the edge's position is right at each frame and the speed is computed from a frame's time that is off by a few milliseconds: the pacing, not the motion.
  - Also found: the shared check helper cuts a failing line's data at 300 characters, so the intervals after the seventh cannot be read from the job.
- 2026-12-22T17:36Z assigned: notifications agent
- 2026-12-22T17:36Z started
