---
id: T1567
title: Compositor: what a frame costs without any blur, and what of it need not be drawn
status: in-progress
owner: t1567-base-frame
area: kit
created: 2026-12-25
updated: 2026-12-25T23:43Z
parent: T1566
---

## Goal

A frame without any blur already takes a large part of the time there is at 120 pictures a second, by the one figure we have. That figure holds our work on the processor, the card's work and any wait together, so nobody knows which part it is.

Six scenes to look at: the desktop at rest with something small moving; a window dragged; a list scrolled in a large window; a video in a window; a window or a video over the whole screen; and all of it at the size of a 5K screen.

To find out for each: what is drawn, how much of it lies under something opaque, how large the changed area is, and whether the card could show the app's picture itself with nothing drawn by us.

First the reading and the list, no change to what is drawn.

## Done when

- [ ] For each of six scenes the pixels a frame writes and reads are counted, by what draws them, and how many of them nobody sees
- [ ] The processor's part of a frame is read by its steps, on both real machines
- [ ] For each scene it is known whether the card shows an app's picture directly, and if not, the reason the library gives
- [ ] A ranked list of what to cut on a page, with what each saves, accepted by the coordinator
- [ ] What is accepted is built, one change at a time, each with its reading before and after and pictures that do not differ

## Log

- 2026-12-25T22:43Z assigned: t1567-base-frame
- 2026-12-25T22:43Z started
- 2026-12-25T22:43Z Branch kit/t1567-base-frame from origin/main b7b9d52fb. Reading the compositor's render path and earlier readings.
- 2026-12-25T22:44Z Read the render path, the output's set-up and the library's DrmCompositor at our pin. Plan sent to kit-coordinator; no code yet, waiting for the answer.
- 2026-12-25T22:50Z Built frame_cost (control command), test/frame-cost.py and a check step; pushed ae9297060 on kit/t1567-base-frame. Hosted job gh-51859987919 runs: build, the step with five faults, the six scenes.
- 2026-12-25T23:08Z Page desktop/compositor/docs/proposals/frame-cost.md written (counts, causes, ranked cuts). Head c1f3eeb98.
  - The check step: 12 pass, 0 fail, and all five faults seen red (hosted job gh-51860773472).
  - Whole desktop run of the branch started; to be read job by job.
- 2026-12-25T23:28Z Whole desktop run 51862020284 (c1f3eeb98): six compositor parts green, part 1 red on both architectures.
  - The cause was mine: the new step used the scratch folder of scale_cost. Fixed.
  - Added two scenes with our material, a shorter report, and merged main (T985 part 1); head aff108ace, being built in hosted job gh-51864324678.
  - By the coordinator's word no whole run of my own after the merge: it takes the head into one joint tree.
- 2026-12-25T23:35Z Hosted job gh-51864324678 on the merged head: clippy clean, unit test passed, steps scale_cost and frame_cost 12 pass 0 fail, 18 scenes headless and 8 against a running (headless) compositor.
  - Page updated with the material scenes. Handed to the coordinator for its joint tree.
- 2026-12-25T23:37Z Step 1 read whole and accepted, with five small corrections (two doc comments, a map that grew, three lines of text). The counts, on hosted runners, of test windows: opaque windows cost up to 1.15 times the pixels that changed, a dragged window with our material 1.5 times at 2560x1600 and 1.3 at 5K. Next: a plan for showing an app that covers the screen from its own picture. The commands for the real machines go out from the joint tree, with T1563's and T1568's.
- 2026-12-25T23:43Z The coordinator's five fixes made: head 4e2165494, hosted job gh-51865315766 green (step 12 pass, 0 fail).
  - Step 2 plan sent to the coordinator; no code until it answers.
- 2026-12-25T23:43Z Step 1's head 4e2165494 accepted; it is in the joint tree. Plan for step 2 accepted: an app that covers the screen is told what the screen itself takes, and its picture is then shown as it is; whatever lies over it is composed as today, the lock's cover above all. A trial on a virtual card comes first, two jobs at the most. Nothing new is told to apps before both outside readers have read it.
- 2026-12-25T23:43Z Step 2 (an app over the whole screen shown from its own picture) started on branch kit/t1567-scanout: reading first, then at most two trial jobs on a virtual card.
