---
id: T1587
title: Blur: two windows of different sizes make the working pictures again in every frame
status: in-progress
owner: t1587-blur-chains
area: kit
created: 2026-12-26
updated: 2026-12-26T08:10Z
parent: T1566
---

## Goal

A blur is made in steps, each into a working picture. The compositor keeps one set of those, for the next blur of exactly the same size.

With two blurred windows of different sizes on the screen, each one's blur throws the other's set away and makes its own. So the whole set is made twice in every frame in which both are blurred.

In a session on a real machine, the drawing behind the second window takes far longer than its pixels explain, and no longer does with one window. That the making of the pictures is the reason is read from the code and not yet measured.

It was point 3 of T608 ("The scratch picture is made again when two materials of different sizes blur in one frame: measure the churn").

The owner's bar for the blur (2026-12-25, relayed): "we should still aim for realtime high performance blur even without it" (without a kept picture).

## Done when

- [ ] It is counted how many pictures a frame makes anew with two and three blurred windows of different sizes, on both painters, and what that costs on a real card beside two windows of the same size
- [ ] In a steady scene no frame makes a working picture anew, whatever the sizes; the memory they hold has a limit, is counted, and is given back as before
- [ ] What is seen is the same to the byte, and a check goes red when the pictures are made anew each frame again
- [ ] desktop/compositor/docs/proposals/frame-cost.md says what was found and what it saves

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
