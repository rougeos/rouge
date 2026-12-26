---
id: T1563
title: Blur: every frame at 120 a second with something moving behind, without a kept picture
status: in-progress
owner: t1563-live-blur
area: kit
created: 2026-12-25
updated: 2026-12-26T01:00Z
parent: T530
---

## Goal

The owner, 2026-12-25, to the Mac coordinator, who passed it on: "I'm now thinking that cached blur won't work when there's video or animation on the background layer. iOS is able to do realtime blurred surfaces at 120hz on iPhone, there's 0 excuses for us not being able to do it as well. Caching can be a cherry on top to lower power consumption, but we should still aim for realtime high performance blur even without it. That's the bar."

Where it stands. A blurred picture is kept until something behind it changes (T530), and one larger picture serves a whole drag (T1512). With a video or an animation behind, neither helps: the blur is made again in every frame, for the whole window.

What is not known is what such a frame costs the card. The figure we have runs from the start of a frame to the card's word that it is done. Our own work on the processor is in it, and so is any wait behind what the apps draw. The card's clock at that moment is not known either. So the first step is to measure, before anything is made faster.

The order:

1. Measure: the time of each step on the card, and a trial with something moving behind a large translucent window in every frame.
2. A design from those figures, on a page, with what each change saves. To look at first: drawing what is behind at a smaller size from the start, blurring only the part that changed, and fewer passes.
3. Build it, one change at a time, each with its reading before and after.

The Mac coordinator reads the other half on the laptop: which clock the card runs at while the desktop draws, and what the driver adds.

Beside it: T608 has the worst case and the scratch picture's size; T1123 keeps the blur in a window that moves or fades.

## Done when

- [ ] What a frame costs is read apart: our own work on the processor, the card's work step by step (what is behind, the blur, the rest), and the wait for the card, at a known clock of the card
- [x] A trial that anybody can run again: something moving behind a large translucent window in every frame, with no blurred picture kept from one frame to the next
- [ ] In that trial, on both real machines, the whole frame fits 120 pictures a second with room left for the apps' own drawing; the room is written down before the work and agreed with the Mac coordinator
- [ ] The look is as approved (D226): the pictures compared with today's blur within a bound the check states, and nothing shimmers in a moving picture behind
- [ ] The kept picture stays, as a saving of power only: with it off, no frame is late
- [ ] A check in the desktop's run holds the number of steps and of pixels a blur costs, so that it cannot grow unseen

## Log

- 2026-12-25T22:34Z started
- 2026-12-25T22:35Z started
- 2026-12-25T22:35Z assigned: t1563-live-blur
- 2026-12-25T22:36Z Read the blur's drawing code and the earlier readings; plan for step 1 (measuring) sent to kit-coordinator, no code yet. Branch kit/t1563-blur-times from main.
- 2026-12-25T22:47Z Step 1 written and pushed on kit/t1563-blur-times (66e33d0ec): card_times and set_material reblur, test/blur-trial.py, a headless step and a unit count. First hosted job (gh-51859636143) builds it, runs it and puts five faults back.
- 2026-12-25T23:11Z Hosted job gh-51861253595 clean: card_times step 17 passed 0 failed twice, 366 unit tests, clippy. Faults seen red: reblur ignored, filter steps unmeasured, one-query mode measuring the steps too; from gh-51859636143: on by default, doublings unmeasured, measuring asks a frame, one level more.
  - The software painter's timers hold within one batch only, so the check holds the blur's own steps against what the blur adds to a frame.
  - Trial now checked against a running compositor too. Started: job gh-51862379346 and the whole desktop run on both processor types at a507f39bd.
- 2026-12-25T23:42Z Desktop run 51863874836 read whole: 6,607 checks a type, none failed. Code read whole. One fault found by reading, before any real machine was read: the single query round a whole pass is closed by the first step that ends, so with a blur it times the backdrop alone. Being repaired, with a check that sees it. Then main is merged and the head goes into the joint tree.
- 2026-12-25T23:51Z Fault found by the coordinator and repaired: the first step's end closed the one query round the whole pass. Now a step ends only its own; job gh-51865941098 clean (156 checks, 366 unit tests, clippy), the fault put back red.
  - Head 0436c755a sent to kit-coordinator with the commands for a real machine and step 2's plan. Real machines not read yet.
- 2026-12-25T23:55Z Step 1 accepted at 0436c755a: one query round the whole pass now holds the whole pass, with a check that is red when a step closes it. It is in the joint tree kit/joint-u. Step 2, the design, is read next.
- 2026-12-25T23:55Z Step 1 accepted and in kit/joint-u. Coordinator asks for step 2's first changes on kit/t1563-blur-cut: the material samples level 1 itself, then the backdrop at half size, then the driver calls per blur; old and new chosen by set_material in one build, within a stated bound of difference.
- 2026-12-25T23:59Z Step 2, first change written on kit/t1563-blur-cut (61c066f1b): the material's draw enlarges level 1 itself, so no picture of the box and one pass fewer; counted for 2560x1600 at 1, the filter reads 17.7 million pixels for 50.5. The old way stays behind set_material last_step. Job gh-51867661757 builds it and holds the new pictures against the old.
- 2026-12-26T00:15Z The blur comparison of gh-51868075744 compared nothing: its front window came out opaque black (the probe draws a colour with alpha 00 to 02 as opaque).
  - Fixed at db77dcb37: the window paints nothing, each picture must have had a blur made, the old way's picture must differ from black and from the content and move with it.
  - Re-run with two faults (saturation left out, half a pixel of shift): gh-51869422765.
- 2026-12-26T00:27Z The comparison now sees a blur, and was seen red with two faults (gh-51869422765).
  - Cut 1 is over the bound: 3 of 255 at most (bound 2) on stripes and noise at every scale, and more change a frame on moving stripes at scale 1 and 1.5.
  - Head db77dcb37. Nothing tuned; waiting for kit-coordinator's choice.
- 2026-12-26T00:31Z Cut 1 (the material's own draw reads the half-size picture): old and new compared in pictures that hold a real blur, both deliberate faults seen red.
  - The largest difference is 3 of 255 on saturated stripes and on noise, 0.5 in the middle; thin contour lines, no areas and no shift. Both sheets looked at by the coordinator: no difference to the eye. Accepted with 3 and 0.6 as the bound for the blur alone, 2 and 0.5 under the real tints, which are still to be run.
- 2026-12-26T00:32Z kit-coordinator accepted 3 of 255 on the bare blur as the check's bound (0.6 in the middle), 2 and 0.5 under the two window tints; both sheets looked at, no difference seen.
  - The tint run with both faults: gh-51871253244.
- 2026-12-26T00:37Z checked: A trial that anybody can run again: something moving behind a large translucent window in every frame, with no blurred picture kept from one frame to the next
- 2026-12-26T00:37Z On main in 970847e58: what a frame costs the card, step by step, with every blur made again if asked, and a trial that anybody can run (`desktop/compositor/test/blur-trial.py`); kit run 51867236382 and desktop run 51867239540, read job by job.
  - At work: the first cut, the material's own draw taking the blur's first level.
- 2026-12-26T00:42Z The first cut's comparison is accepted on the bare blur, within 3 of 255; the run under both window tints is gh-51871253244.
- 2026-12-26T01:00Z Cut 1 done at f81b4d0ae (gh-51871253244): under the light and dark tints at scales 1, 1.5 and 2 at most 1 of 255 between old and new; bare at most 3; both faults seen red; 149 passed, 367 unit tests, clippy.
  - Next: cut 6 (what the blur asks of the driver at each call), then cut 2 (the doublings stop at level 2).
