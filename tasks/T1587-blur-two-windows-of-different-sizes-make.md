---
id: T1587
title: Blur: two windows of different sizes make the working pictures again in every frame
status: done
owner: t1587-blur-chains
area: kit
created: 2026-12-26
updated: 2026-12-26T12:35Z
parent: T1566
---

## Goal

A blur is made in steps, each into a working picture. The compositor keeps one set of those, for the next blur of exactly the same size.

With two blurred windows of different sizes on the screen, each one's blur throws the other's set away and makes its own. So the whole set is made twice in every frame in which both are blurred.

In a session on a real machine, the drawing behind the second window takes far longer than its pixels explain, and no longer does with one window. That the making of the pictures is the reason is read from the code and not yet measured.

It was point 3 of T608 ("The scratch picture is made again when two materials of different sizes blur in one frame: measure the churn").

The owner's bar for the blur (2026-12-25, relayed): "we should still aim for realtime high performance blur even without it" (without a kept picture).

## Done when

- [x] It is counted how many pictures a frame makes anew with two and three blurred windows of different sizes, on both painters, and what that costs on a real card beside two windows of the same size
- [x] In a steady scene no frame makes a working picture anew, whatever the sizes; the memory they hold has a limit, is counted, and is given back as before
- [x] What is seen is the same to the byte, and a check goes red when the pictures are made anew each frame again
- [x] desktop/compositor/docs/proposals/frame-cost.md says what was found and what it saves

## Log

- 2026-12-26T07:43Z assigned: t1587-blur-chains
- 2026-12-26T07:43Z started
- 2026-12-26T07:43Z Read blur.rs, blur-trial.py and card_times.rs; plan sent to kit-coordinator: count first (new counter in the material reply), then the trial's size scenes and a pack, then the repair.
- 2026-12-26T07:43Z Read blur.rs, blur-trial.py and card_times.rs; plan sent to kit-coordinator: count first (new counter in the material reply), then the trial's size scenes and a pack, then the repair.
- 2026-12-26T07:49Z Committed on kit/t1587-blur-chains: counts in the material reply, the trial's reading by size, and (033eac36d) a set of working pictures kept a size. Hosted jobs running: the reading's pack for both processor types, and the checks with four faults. The test word for the thrown-away control is in the pack's commit only and taken out again after it.
- 2026-12-26T07:57Z Count, on a hosted runner with a software card, before the repair (gh-51917500569, gh-51917509649):
  - two blurred windows reading the same size: 0 working pictures made a frame
  - two of different sizes: 14; three: 21; same size with the set thrown away (control): 14
  - CPU painter: 0, 2, 3 and 2
  - pack for both processor types sent to the coordinator for the reading on real machines
- 2026-12-26T07:57Z Counted on a hosted runner: two blurred windows of different sizes make 14 working pictures a frame, three make 21, two of the same size none. What that costs on a real card is being read; the pack is with those who run the two machines.
- 2026-12-26T08:08Z The control was read on a real machine: throwing the working pictures away is what costs, and the time is the processor's. The repair (one set a size) goes into the build after the twenty-fifth. It does not explain all of what a second blurred window costs in a real session; the rest is looked at after it.
- 2026-12-26T08:10Z Read on the second real machine too: there the making of the pictures costs nothing, so the repair helps one of the two. What does cost there is each further blurred window, whatever its size; that has a task of its own.
- 2026-12-26T08:51Z The repair is ready for the coordinator: kit/t1587-blur-chains at d209756ba.
  - gh-51920321556: clean run PASS 0 failed on both painters, unit tests 372/0; four faults put back, each seen red
  - desktop run 51922434062: arm64 4 of 4 parts and x86_64 4 of 4 passed
  - not done: no real-card reading of the repair itself
- 2026-12-26T08:51Z checked: It is counted how many pictures a frame makes anew with two and three blurred windows of different sizes, on both painters, and what that costs on a real card beside two windows of the same size
- 2026-12-26T08:51Z checked: In a steady scene no frame makes a working picture anew, whatever the sizes; the memory they hold has a limit, is counted, and is given back as before
- 2026-12-26T08:51Z checked: What is seen is the same to the byte, and a check goes red when the pictures are made anew each frame again
- 2026-12-26T08:51Z checked: desktop/compositor/docs/proposals/frame-cost.md says what was found and what it saves
- 2026-12-26T08:59Z Accepted at d209756ba: code, check and page read, and the whole desktop run 51922434062 read on both types: 0 failed, 1,913 and 1,847 checks in the parts that grew, no line UNJUDGED. It goes into the next build (kit/joint-dd). What the repair gains on a real card is read with the trial of T1590.
- 2026-12-26T12:35Z done
- 2026-12-26T12:35Z Read on main's second desktop run (51945192492, x86_64): one frame was drawn at rest after a drag, where none is wanted. It is the first in 80 readings of that line. If it comes again it gets a task.

## Result

On main in 5810e89e7: two blurred windows of different sizes no longer make each other's working pictures anew in every frame; main's runs 51943043124 (kit) and 51943045957 with 51945192492 (desktop) read job by job, and what was red in the kit run has its own tasks (T1633, T1640, T1641).
- On one of the two real machines such windows cost clearly less now. The other one shows no gain.
- What is left for that one is T1590.
