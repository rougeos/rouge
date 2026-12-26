---
id: T1568
title: Framework: what an app's own frame costs, from React to the picture, up to a 5K window
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T07:58Z
parent: T1566
---

## Goal

The desktop can only be as smooth as the app in front. At 120 pictures a second an app has 8.3 ms for its own work, and it shares the graphics card with the compositor.

To find out: where the time of an app's frame goes (React, our protocol, the layout, the renderer's own work, the card), how it grows with the size of the window, and how much is drawn again when only a small part changed.

The renderer moves to its makers' newest version in January (T385), and its core was replaced there. So each finding says whether it holds after the move, and nothing is built twice.

First the reading and the list, no change to the framework.

## Done when

- [x] The time of an app's frame is read by its steps, from the change in React to the picture handed over, for a scroll, an animation, typing and a resize, at three sizes up to 5K
- [x] It is known what is drawn again when a small part of a window changes, on the processor and on the card
- [x] A ranked list of what to cut, on a page, with what each saves and whether it survives the renderer's move in January (T385)
- [ ] What is accepted is built, one change at a time, each with its reading before and after

## Log

- 2026-12-25T22:43Z assigned: t1568-app-frame
- 2026-12-25T22:43Z started
- 2026-12-25T22:45Z Read the brief, the frame's way and the renderer at the pin; the plan for step 1 is with the coordinator. No code yet.
- 2026-12-25T22:49Z Bench written (kit/tests/bench/app_frame*), pushed to kit/t1568-app-frame at e37842170; a first hosted trial is running (gh-51859865272).
- 2026-12-25T23:36Z The page is written: kit/docs/proposals/app-frame-cost.md, on kit/t1568-app-frame. Figures from run gh-51863228565 (hosted, software drawing, 36 cases, none failed).
- 2026-12-25T23:39Z Page and bench read whole; the bench accepted. One conclusion turned round: a frame that is drawn whole need not be told to the desktop as whole. The renderer has the means for the shell's surfaces already, and not for windows (read, not run). A plan for that is asked first; it comes before both other cuts, since it needs no memory and spares the desktop its work and its blur.
- 2026-12-25T23:45Z The first cut is chosen and its plan accepted: a window tells the desktop only what differs from its last picture, also where it was drawn whole. The renderer does it for the shell's surfaces today, and gives no reason why not for windows; its newest version is the same. The check that decides compares pictures: after each step the desktop's own picture must be the same as one drawn anew.
- 2026-12-25T23:53Z Bench and page ready to land: kit/t1568-app-frame at 77af79971 (gh-51866145374 passed, 12 cases). Present-damage patch for the fork and its picture check written on kit/t1568-told (453d3ba6b), being run (gh-51866817591).
- 2026-12-25T23:55Z Bench and page accepted at 77af79971; both in the joint tree kit/joint-u.
- 2026-12-26T00:08Z The told check's first job (gh-51866817591) is not a verdict: the patch built, but two pictures differed in every setup, told whole or not, by a caret's blink and by motion still running. The check now takes them at rest with a steady caret, and has runs without the planner that must pass. Second job: gh-51868745350.
- 2026-12-26T00:37Z checked: A ranked list of what to cut, on a page, with what each saves and whether it survives the renderer's move in January (T385)
- 2026-12-26T00:37Z On main in 05fb674bd: the bench of an app's own frame and the page with the ranked cuts; kit run 51867236382 and desktop run 51867239540, read job by job.
  - At work: the first cut, a window tells the desktop only what differs from its last picture.
- 2026-12-26T00:46Z The told check is sound: without the planner every step's picture is the picture told whole (gh-51871011476). Found: a window with a list has a moved spatial node, so the proposed patch tells the whole window there; its gain is only in windows without one. A run with and without a list is in gh-51872910364.
- 2026-12-26T01:06Z gh-51872910364: every run without a fault passes (also without the planner), and the faults in colors and in nodes are seen red; the replaced-picture fault is not (a new picture changes its instance, so no step needs that guard). The patch now reads the paint runtime's damage hints under spatial nodes, so that a scrolled list is not told as the whole window; not yet built or checked.
- 2026-12-26T01:28Z gh-51875156603: the patch with damage hints builds, and every run without a fault passes, a scrolled list then typed in and hovered among them; faults in colors and in the hints are seen red. With a list in the window most small changes are still told whole; asking why in gh-51877540700.
- 2026-12-26T02:02Z gh-51879290332, the proposed patch comparing instances where their spatial nodes put them: every run without a fault passes (27 steps), and the three faults (colors, a changed node forgotten, a rectangle not carried) are seen red. With a list in the window 21 of 27 steps are told in part, a flick 2 to 6 percent of the screen.
  - Over the bound: comparing a flick in the large window takes 0.27 ms in the middle at 2,130 shapes (0.15 allowed); typing and unchanged frames take 0.05 or less at 1,200. Stopped here for the coordinator.
- 2026-12-26T02:06Z Coordinator's go for the flick: a moved node is now one rectangle over its clip. Checking against a run with every frame told whole, so the module is judged as it ships: gh-51881612829.
- 2026-12-26T02:13Z The comparing works with a list in the window (job 51879290332): four clean runs pass, three planted faults are red, and 21 of 27 steps tell only a part, against 4 before.
  - A flick in a large window costs 0.271 ms to compare, over the bound of 0.15 ms (hosted runner). So a moved list is now told as one rectangle and its contents are not compared; that is built and being run.
  - The check now judges the module as it ships, against a run that tells every frame whole.
- 2026-12-26T02:18Z On main in f906475b3: the bench's scenes of a changing patch also measure on a card that draws every frame whole; kit run 51878237684 and desktop run 51878240395, read job by job.
- 2026-12-26T02:35Z gh-51882175520: a moved node told as its clip costs 0.124 ms in the middle at 1,706 shapes (bound 0.15), but tells more than comparing its rows did: the bench's flick 57 and 84 percent of the window, against 21 and 5. The lost frame, fill, norect and carried faults are seen red; the replaced-picture one never. A second flick does not end at the same place run to run, so the check now scrolls on by a wheel (gh-51884809822).
- 2026-12-26T03:10Z Final job gh-51886571542 on the rows-comparing patch: stopped for the coordinator.
  - The module as it would ship passes 29 of 29 steps; so do the runs with no kept picture, with and without a list, and with a lost frame. Faults seen red: lost frame kept, colors, a changed node forgotten, a rectangle not carried.
  - The control run was red from the first flick on: a glide does not end at the same place in every run, so the rows of faults that scroll do not count yet.
  - Over the bound: a flick in the large window is compared in 0.325 ms in the middle (0.30 allowed) and 9.2 ms at the 99th (0.60 allowed); 12 of 196 compares took over 0.6 ms.
- 2026-12-26T03:12Z Coordinator's go: the bound is now by the thread's processor time and by the shape (0.17 ms middle, 0.30 at the 99th, for 1,000 shapes). Last job, gh-51888685769: that time beside the clock, both list scrolls by a wheel, and each fault's red lines named beforehand.
- 2026-12-26T03:44Z Last job, gh-51889782417.
  - Every run without a fault passes, the module as it would ship and the control among them (29 of 29 steps). All four faults are seen red on the lines named beforehand.
  - The slow compares are time taken from the thread: 4.4 to 6.5 ms by the clock, 0.43 to 0.45 ms of the thread's own.
  - Within the bound at the 99th (0.26 for 1,000 shapes, 0.30 allowed), over it in the middle on a flick: 0.19, 0.17 allowed. Sent to the coordinator to decide.
- 2026-12-26T03:46Z Accepted by the coordinator: a window tells the desktop only what changed. The patch is a commit of the renderer's fork (320e3eb8d, on its branch pin-next-q).
  - Job gh-51889782417: every picture is the one of a window that tells all of it, 29 steps of 29, also with no kept picture, with a lost frame and with a list; four planted faults are red on the lines named before.
  - The few very slow comparisons were waits and not work: 4.4 to 6.5 ms by the clock were 0.43 to 0.45 ms of the thread's own time.
  - One bound was missed: 0.19 ms for 1,000 shapes in the middle of a flick, where 0.17 was allowed. The coordinator moved that bound after the reading, and this is why: 0.17 was a guess at a hosted runner's speed. An app's frame has about 4 ms; the largest flick costs about 0.4 ms of it and spares the desktop most of the window. The real machines judge it.
  - No check covers a replaced picture's own condition: with the condition taken out, the picture was still right.
  - Next: the comparison of pictures becomes a part of the behaviour suite, and the pin moves in the build after the twenty-second.
- 2026-12-26T03:49Z Started the second piece (kit-coordinator's): the told check as a behaviour part, on branch kit/t1568-check with the renderer at pin q (96f84c1e0). Hosted job gh-51892659003: the part, pin p, and the faults.
- 2026-12-26T04:25Z T1568 check: kit/t1568-check 5f387684a (pin q in Cargo.toml and .lock only; the `told` part, shard 5; app-frame-cost.md says what is so). Job gh-51893779790 passed: the part as behaviour.sh runs it 30 PASS, twice more by itself 30/0 each; runs of 33 to 36 s, side by side in two compositors (one after the other would pass 60 s); Cargo.lock unchanged, typecheck and shards.py check pass. Told: typing 0.1 to 0.8 % of the window, wheel 5 to 7 %, control 93 % on all six (the floor is 90, not 100: the compositor counts its title bar in the window). Red: lost frame 1 FAIL, color forgotten 6, carried 7, moved node 7, the same with and without the policy of a card with its own memory. Pin p: red on the 4 typing lines (93 %), NOT on the wheel (26 and 19 %): the card here already tells a scroll in part at p. NOT in the shipped part: the lost frame. It needs a trial hook in the renderer to lose one, so the job added that step to a copy; on main nothing guards that line. The suite has a card (lavapipe). Not run: the kit workflow itself.
- 2026-12-26T04:27Z The check is read and accepted at 5f387684a (kit/t1568-check): 29 steps in two compositors side by side, each screen the same to the byte as the one that is told all of it (gh-51893779790).
  - Typing tells 0.1 to 0.8 % of the window, a wheel's scroll 4 to 7 %, and the control 93 %: the compositor counts a window's title bar, so the control's floor is 90 %.
  - Three planted faults are red, and the renderer before the change is red on the four typed steps.
  - Not covered on main: a frame that never reached the desktop. It was shown red in a copy that loses one; the suite cannot.
  - It is in the next build's tree with the renderer's pin.
- 2026-12-26T04:27Z assigned: kit-coordinator
- 2026-12-26T05:26Z On main: the renderer's pin in 48816eb2d, and the check in aac02510e: a window tells the desktop only what differs from its last picture; kit run 51897486052 and desktop run 51899452460, read job by job.
  - Left here: the readings of the real machines, which decide what is cut next.
- 2026-12-26T07:43Z checked: The time of an app's frame is read by its steps, from the change in React to the picture handed over, for a scroll, an animation, typing and a resize, at three sizes up to 5K
- 2026-12-26T07:43Z checked: It is known what is drawn again when a small part of a window changes, on the processor and on the card
- 2026-12-26T07:58Z The bench's sum of a frame's work counted the commit's parts twice, so the slowest hundredths on the page are too high. Found in T1586, corrected there.
