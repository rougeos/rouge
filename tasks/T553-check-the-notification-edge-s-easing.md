---
id: T553
title: Check: the notification edge's easing fails on uneven frame times (third time)
status: in-progress
owner: notifications agent
area: kit
created: 2026-12-22
updated: 2026-12-22T19:21Z
---

## Goal

The prototypes' check onblack.edge-eases-into-rest (the notification column's edge easing into rest, judged frame by frame) failed on 2026-12-22 in the x86_64 behaviour-3 job of a branch that does not touch it (the apps side's run 51116698218), after passing on main's full run the same day on both architectures.

It is the third such failure: twice on 2026-12-21 on a loaded remote machine (uneven frame times, one rise in speed between two frames), passing alone each time. A guard was added then (onblack.edge-judgement-itself) so that uneven frames give UNJUDGED; this failure got past it.

A check that fails on the runner's frame pacing blocks other people's landings and teaches everyone to re-run. It must judge the curve, not the pacing.

Related: T546 (checks judge the frames presented).

## Done when

- [x] The failing run's line read (speeds and intervals) and the cause stated: what the frames were, and why the guard did not call it unjudged
- [x] The check judges the edge's position against time (the curve), so that an uneven frame interval alone cannot fail it; a real fault (a stop, a jump, a rise in speed after the peak that is in the motion itself) still fails, each shown by a seeded case
- [x] Proven pinned at 2 and 4 CPUs, ten rounds each, and with the machine loaded beside it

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
- 2026-12-22T17:49Z Proof started on the remote build machine: run 20261222-174803-2f3c (one batched job, no --proof; its first line is this task's script). Ten rounds of the on-black checks pinned to 2 CPUs, ten to 4, three to 4 with four busy loops on the same 4 CPUs, then the prototypes' whole part once. Queued behind two others.
- 2026-12-22T17:50Z The agent's first report, read by the coordinator. The cause: a frame's position is computed when the frame starts and stamped when it is drawn, so a late frame reads slow and the next one fast; the failing step was the frame recorded 38.9 ms after the one before, under the old guard's own rule for uneven pacing.
  - The new verdict uses no speeds: is there a spring without bounce and a start such that each frame's position is the curve's at a moment inside that frame's own window. Uneven pacing only widens the windows. Four seeded faults fail it (a hold of three frames, a jump near the end, a second push, straight to rest); the old verdict called all four unjudged.
  - The coordinator asked for the fitted duration to be bound to the design's spring, with a seeded spring twice as long that must fail, and for proof that printing whole lines changes no verdict. The remote proof is queued.
- 2026-12-22T17:52Z The coordinator's review (17:50Z): a free duration lets a motion twice as slow pass.
  - Now the duration is the design's, read from CROP_MOTION in desktop.tsx (the value the test app moves with); only the start is found. The renderer moves the edge with ω = 2π/seconds exactly, so no room is needed beyond the 2 ms slack; run 51116698218's first nine frames need 0 ms at 0.45 s (a free fit allows 0.448 to 0.521 s on them).
  - Seeded, added: the same motion on a 0.9 s spring fails (needs 389 ms). The others: held 42 ms, jump 101 ms, push 36 ms, straight to rest by its last step (45 pt).
  - The rebuilt run is now its first eight steps as recorded, then the 0.45 s spring drawn on every 28 ms: the rest of its intervals were cut from the line.
  - Branch head e5c1b54f (2c1ba584, merged with main ffadb501, [skip ci]); no run started. First proof job stopped before its rounds; a second, 20261222-175234-34f1, also compares the whole prototypes part and one conformance run with main's helpers and with these.
- 2026-12-22T17:56Z Lines that whole printing lengthens, read in 52 of today's kit runs (all 23 failed runs and 29 passing runs on main):
  - 464 FAIL and UNJUDGED lines (101 FAIL, 363 UNJUDGED); 16 of them, in 12 runs, were cut at a helper's limit (6 FAIL at 300, 4 FAIL and 6 UNJUDGED at 400) and would now print whole. Most: canvas.switch 6, bounce.always.lists 4, tasks.title-bar-window-reported 2.
  - PASS, REPORT and KNOWN lines keep their cut; the CI summary's own 600-character cut of UNJUDGED lines (tests/ci/summary.py) is left as it is.
- 2026-12-22T18:35Z Second proof (20261222-175234-34f1, 35 min) found a fault of mine: 7 of 20 pinned rounds failed, needing 2.3 to 4.3 ms. The 3 loaded rounds passed.
  - Read from their whole lines: the first frame and the frames under 0.1 pt from rest cannot both be inside their windows on the analytic curve; from 1 pt up every failing round needs 0 ms at 0.45 s. Under a point the renderer's arithmetic and settling are not the curve.
  - Fix (80f651b4): the curve is read from 1 pt up; the end is judged in points (at rest; the step into the last point under 2 pt). The seven failing rounds re-judged from their lines: all pass, 0 ms. Seeded cases still fail as before (twice as long 264 ms, held 42, push 34, jump and straight to rest by their step into the last point).
  - Helpers: the whole prototypes part gave 330 PASS with main's and with these. Conformance: 251 PASS + 1 KNOWN with main's, and clean-install FAIL with these (it ran first, cold; a snapshot of the canvas returned no entries). Printing cannot change a verdict, but I rerun both, main's first this time.
  - Third proof started: 20261222-183525-3bbd.
- 2026-12-22T18:35Z The second proof did not count: 7 of 20 pinned rounds failed by 2.3 to 4.3 ms, because the first frame and the frames under a tenth of a point from rest cannot both sit in their windows on the 0.45 s curve. The check now reads the curve from one point up and judges the end in points; the seeded faults still fail. The coordinator accepted that as argued and ruled that the third proof is the last: a failing round then comes back whole, and the question becomes whether a timing judgment belongs in this part.
- 2026-12-22T18:36Z The coordinator (18:35Z): the design (curve from 1 pt up, end in points) is accepted; the third proof is the last. If a pinned round fails: no adjusting, the failing lines whole to the coordinator. The clean-install FAIL must be explained by that run (main's helpers first, then the branch's).
- 2026-12-22T19:20Z Third and last proof, 20261222-183525-3bbd (36 min), on 80f651b4:
  - 10 rounds pinned to 2 CPUs, 10 to 4, 3 at 4 CPUs with four busy loops on the same 4 CPUs: all 23 PASS onblack.edge-eases-into-rest, every one at 0 ms slack; the step into the last point 0.20 to 0.31 pt pinned, 0.56 to 0.64 pt loaded (19 frames moving). onblack.edge-judgement-itself passed in all 23; no other FAIL or UNJUDGED.
  - Helpers, main's first then the branch's: the whole prototypes part 330 PASS both; conformance 251 PASS + 1 KNOWN both. clean-install passed both times.
  - The second proof's clean-install FAIL (branch first) did not come back in either order. Its whole line is lost: my proof script cut it at 300 characters and the third proof overwrote its log. What remains: the canvas snapshot after a fresh npm ci returned no entries (entries null, failed null, snapshot 11.7 s).
  - The job's exit 1 is its own last command (a grep for FAIL lines that found none).
- 2026-12-22T19:20Z checked: The failing run's line read (speeds and intervals) and the cause stated: what the frames were, and why the guard did not call it unjudged
- 2026-12-22T19:20Z checked: The check judges the edge's position against time (the curve), so that an uneven frame interval alone cannot fail it; a real fault (a stop, a jump, a rise in speed after the peak that is in the motion itself) still fails, each shown by a seeded case
- 2026-12-22T19:20Z checked: Proven pinned at 2 and 4 CPUs, ten rounds each, and with the machine loaded beside it
- 2026-12-22T19:20Z The third and last proof passed: 23 of 23 rounds (10 pinned to 2 CPUs, 10 to 4, 3 under load), each with no slack; the check of the judgement itself passed in all. Word given for the workflow run on main merged.
  - One thing left unexplained and not filed: in the second proof, once, after a fresh install the canvas snapshot returned no entries (11.7 s, stderr starting 're-query tree'); the whole line was lost. It becomes a task the first time it comes back.
- 2026-12-22T19:21Z On the coordinator's word: main merged and pushed as 78274ac0 with [x86_64-now]; kit run 51147627679 started.
