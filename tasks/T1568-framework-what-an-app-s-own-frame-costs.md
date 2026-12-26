---
id: T1568
title: Framework: what an app's own frame costs, from React to the picture, up to a 5K window
status: in-progress
owner: t1568-app-frame
area: kit
created: 2026-12-25
updated: 2026-12-26T02:18Z
parent: T1566
---

## Goal

The desktop can only be as smooth as the app in front. At 120 pictures a second an app has 8.3 ms for its own work, and it shares the graphics card with the compositor.

To find out: where the time of an app's frame goes (React, our protocol, the layout, the renderer's own work, the card), how it grows with the size of the window, and how much is drawn again when only a small part changed.

The renderer moves to its makers' newest version in January (T385), and its core was replaced there. So each finding says whether it holds after the move, and nothing is built twice.

First the reading and the list, no change to the framework.

## Done when

- [ ] The time of an app's frame is read by its steps, from the change in React to the picture handed over, for a scroll, an animation, typing and a resize, at three sizes up to 5K
- [ ] It is known what is drawn again when a small part of a window changes, on the processor and on the card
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
