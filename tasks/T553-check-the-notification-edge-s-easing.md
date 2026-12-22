---
id: T553
title: Check: the notification edge's easing fails on uneven frame times (third time)
status: in-progress
owner: notifications agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:47Z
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
- 2026-12-22T17:47Z Cause read from run 51116698218's whole line (gh log):
  - Every speed is there; the intervals were cut after the seventh: 35.3, 25.7, 25.6, 37.0, 32.7, 31.0, 38.9 ms.
  - The 1050 pt/s step is the one drawn in 38.9 ms. A frame's edge is computed when the frame starts, but it is recorded (drawn's 'at') after it is drawn, so a slow frame reads slow and the next one fast.
  - Mapped onto a 0.45 s spring, every frame's position falls between the previous frame's record and its own, with no slack: the motion was right, the reading of speeds was not.
  - The guard missed it because 38.9/31.0 is 1.25, under its 1.5 rule for uneven, while the rise (27%) was over its 25% limit.
- 2026-12-22T17:47Z New verdict, branch kit/t553-edge-curve (43309fb4, merged with main as 76e878ae):
  - Is there a spring with no bounce (any duration) and a start such that each frame's position is the curve's at a moment within its own window (the previous record, its own)? Two numbers, solved exactly; the disagreement in ms is convex in the duration. Slack 2 ms. Plus: ends at rest, last step under a point.
  - Seeded, simulated with every third frame 25 ms slow: a spring passes (0 ms slack); run 51116698218 rebuilt passes (0 ms); held three frames fails (36 ms); a 40 pt jump near the end fails (36 ms); a second push of 20% fails (13.5 ms); straight to rest fails (last step 45 pt). The old verdict called all four faults unjudged on those frames and failed the rebuilt run.
  - In 2400 simulated springs at 60 and 30 Hz with frames up to 25 ms slow, none failed.
  - Mistake: the merge commit's message had no [skip ci], so its push started kit run 51127203528; cancelled within a minute.
