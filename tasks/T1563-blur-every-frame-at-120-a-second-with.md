---
id: T1563
title: Blur: every frame at 120 a second with something moving behind, without a kept picture
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T05:26Z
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
- 2026-12-26T01:15Z The slow-pass trace is in (eaf5d43dd): card_times slow and calls, blur-trial.py --slow. Checked on a hosted runner (gh-51874914595): 88 passed, 367 unit tests, both faults seen red; the blur comparison takes 98 s.
  - Packs for two architectures building: gh-51876189479, gh-51876195713.
- 2026-12-26T01:18Z Cut 1 (eaf5d43dd) is in the next joint tree, kit/joint-v cba9d219f, whose whole runs are going: 51876350870 (kit) and 51876353856 (desktop).
  - The slow pass that was to be traced next was seen only in readings that are now thrown away (T1566). The trace stays as a tool. Cut 6, fewer calls to the driver, goes first.
- 2026-12-26T01:19Z Slow-pass packs for both architectures built from eaf5d43dd and sent to kit-coordinator (gh-51876189479, gh-51876195713).
  - The night's readings from the test machine are void, by kit-coordinator: not chasing the slow pass further until a new reading shows it.
  - Cut 6 is in at e34235628, being verified and counted (gh-51876626601).
- 2026-12-26T01:38Z Cut 6 verified on a hosted runner (gh-51876996873, head 08df1f2b5): 682 passed, 0 failed; the same pixels kept as asked each time; 367 unit tests; clippy; the fault (sampling not set) seen red.
  - The driver calls are being counted from a trace (gh-51878634818).
- 2026-12-26T01:42Z Cut 6 counted from a trace (gh-51878634818, software driver): 243 calls of the graphics library a blur asked each time, 165 kept.
  - The commit sits on the new base as cf2e65f2a on kit/t1563-calls; its check there is gh-51878684272.
- 2026-12-26T01:50Z Cut 6 ready at cf2e65f2a (kit/t1563-calls): gh-51878684272 682 passed, 0 failed. Sent to kit-coordinator. Next: cut 2.
- 2026-12-26T01:51Z Cut 6 accepted by kit-coordinator. Cut 2 (the doublings stop at level 2) is in behind a switch that is off (ecafbf9b8, kit/t1563-calls); pictures against the approved look coming from gh-51880058688.
- 2026-12-26T02:06Z Cut 2 pictured against the approved look (gh-51880898243): at most 5 of 255 bare (stripes), 1 under the tints; no difference seen on the sheets. Steps a blur 10 to 9 at scale 1. Behind a switch that is off (ecafbf9b8); waiting for kit-coordinator's choice.
- 2026-12-26T02:08Z kit-coordinator looked at the three sheets and took cut 2 as the default: bare stripes at most 5 of 255, other bare 4, middle 0.65; tints stay at 2 and 0.5.
  - Small materials and the faults are running on the squashed commit 639b6402f (kit/t1563-two), gh-51881821402. The switch that asked the driver each time is removed: two switches remain.
- 2026-12-26T02:13Z The next cut, one step fewer on the way up, is accepted after a look at its three sheets (scales 1, 1.5 and 2): no difference to sight from the approved look.
  - Measured (job 51880898243): at most 5 of 255 on bare stripes, 4 on bare noise, 3 or less on the rest; 1 of 255 under both tints. A picture that moves changes per step as before.
  - By count, for a material of 2560x1600: 17.7 to 9.5 million pixels read, 10 steps to 9 at scale 1.
  - Still to show before it is taken: small materials (a strip 24 points high, a box of 60x40), and its faults seen red.
- 2026-12-26T02:18Z The first cut is on main in 0098d4d75: the material's own draw takes the blur's first level, so a blur reads about a third of the pixels it read before, by count, and looks the same; kit run 51878237684 and desktop run 51878240395, read job by job.
  - Accepted for the next build: a third fewer calls to the driver at each blur, with the same picture. At work: one step fewer on the way up.
- 2026-12-26T02:34Z A fault of the first cut, on main since 0098d4d75: where a blurred surface touches a screen edge, as the menu bar does, its outermost one or two pixels take their color from the opposite edge.
  - Cause: the material's own draw now enlarges the blur's picture, and that picture repeats at its border instead of ending there. The way before drew it one to one and never read past the border.
  - Not seen before the landing: the comparison had no surface at a screen edge. The coordinator looked at its pictures and did not ask for one. A strip over the whole width showed it (job 51881821402).
  - The repair goes ahead of everything, with a check at each of the four edges. No image is made from main until it is in.
- 2026-12-26T02:46Z The 145 of the second way (one step fewer on the way up) was the same fault at the edge. With the border set right its small cases are at most 5 of 255 from the approved look, bare, from 24 to 96 points high. It is taken once the small cases and the edges hold under both tints as well, and goes in after the repair.
- 2026-12-26T03:04Z Cut 1 put the other side's pixels at a material touching a screen edge (a texture left with the default wrap): repaired on kit/t1563-edge, f15a46860, with a check at all four edges; the fault is red. Short jobs on both types running.
- 2026-12-26T03:19Z The repair is on main in 2e0a0bfbe: a material at a screen's edge has its own edge's colors again.
  - The check has materials at all four edges now, at scales 1, 1.5 and 2. With the repair no color is more than 3 of 255 from the approved blur. Without it all 27 lines are red, at 78 to 84.
  - Desktop run 51887318798 on both types: green but for the check's first form. That one also held the inside of a small strip against the blur of the whole screen, where the approved blur differs as well. The line was taken out, and the check run again on both types (gh-51888404449, gh-51888409598).
  - Next: fewer calls to the driver for each blur, on top of it.
- 2026-12-26T03:20Z Cut 6 on the landed edge repair: kit/t1563-calls-2 5131fa6d3, checks green, same pixels, calls 243 to 165. Sent to the coordinator. Cut 2 next.
- 2026-12-26T03:46Z Cut 2 on cut 6: kit/t1563-two-3 60e887577, checks green on arm64 (739 of 739), faults red. Pixels read for 2560x1600: 17.7 to 9.5 million. Sent to the coordinator.
- 2026-12-26T03:56Z The third cut is accepted at 60e887577 (kit/t1563-two-3): the blur stops one step earlier on the way up. It goes into the build after the twenty-second.
  - A material over a 2560x1600 screen reads 9.5 million pixels for a blur, where the second cut reads 17.7 and the approved way 50.5 (by count).
  - Every look holds on both types (gh-51889740628, gh-51892527599): under a window's tint no color is more than 2 of 255 from the approved blur, in small surfaces and at all four screen edges too. Bare, over the finest stripes, 5.
  - The coordinator looked at the pictures this time where they matter: a strip, a box, two corners, the top and bottom edges, noise and text under both tints. Old and new cannot be told apart; the differences show only when they are made 40 times larger.
  - Three planted faults are red.
  - Next: the check takes three minutes and is to be shortened.
- 2026-12-26T04:07Z The blur's check takes 54 s on arm64, from 212: kit/t1563-check-time-2 79ef9fcb5, same lines, faults red. Sent to the coordinator. The blur now waits for readings from real machines.
- 2026-12-26T04:08Z assigned: kit-coordinator
- 2026-12-26T04:08Z The comparison of the new blur with the old takes 54 seconds instead of 212 (79ef9fcb5, gh-51893541684): it waits for the blur that each change makes, and reads only the part of the picture it compares. The same 126 lines, and the three planted faults are as red as before. It goes with the third cut. What is left here is the readings of the real machines.
- 2026-12-26T04:14Z The second cut is on main in e5daecf6f: each blur makes 165 calls to the driver where it made 243, and draws the very same pixels; kit run 51890867453 and desktop run 51890870472, read job by job.
  - The third cut, one step fewer on the way up, is accepted and in the next build's tree.
- 2026-12-26T04:53Z The third cut's look check was red once in the desktop workflow, on arm64 only (51897489287): over the finest stripes at scale 1.5 one color value of 1.76 million is 6 of 255 from the approved blur, where 5 was allowed.
  - The bounds came from jobs whose software painter gives the same picture on both processor types. The workflow has another version of it, coarser on arm64. The approved blur itself is up to 10 from x86_64's there, 4.6 in the middle.
  - The pictures of both were looked at: the same to sight, the difference is even noise.
  - The bound for bare stripes is now 6, and 0.7 in the middle (0.85 on small materials). All 178 lines that planted faults had turned red stay red with it. The desktop's checks run again on the changed check.
- 2026-12-26T05:26Z The third cut is on main in 3ffbb855c, and the shorter check in 477924ced; kit run 51897486052 and desktop run 51899452460, read job by job.
  - By count a material over a 2560x1600 screen now reads 9.5 million pixels for a blur, where the approved way read 50.5.
  - The look check's bound for the finest stripes was widened by one step for the workflow's arm64 painter (5b92600d6); the reason stands beside it.
  - Left here: the readings of the real machines.
