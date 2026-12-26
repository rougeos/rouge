---
id: T1568
title: Framework: what an app's own frame costs, from React to the picture, up to a 5K window
status: in-progress
owner: t1568-app-frame
area: kit
created: 2026-12-25
updated: 2026-12-25T23:45Z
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
- [ ] A ranked list of what to cut, on a page, with what each saves and whether it survives the renderer's move in January (T385)
- [ ] What is accepted is built, one change at a time, each with its reading before and after

## Log

- 2026-12-25T22:43Z assigned: t1568-app-frame
- 2026-12-25T22:43Z started
- 2026-12-25T22:45Z Read the brief, the frame's way and the renderer at the pin; the plan for step 1 is with the coordinator. No code yet.
- 2026-12-25T22:49Z Bench written (kit/tests/bench/app_frame*), pushed to kit/t1568-app-frame at e37842170; a first hosted trial is running (gh-51859865272).
- 2026-12-25T23:36Z The page is written: kit/docs/proposals/app-frame-cost.md, on kit/t1568-app-frame. Figures from run gh-51863228565 (hosted, software drawing, 36 cases, none failed).
- 2026-12-25T23:39Z Page and bench read whole; the bench accepted. One conclusion turned round: a frame that is drawn whole need not be told to the desktop as whole. The renderer has the means for the shell's surfaces already, and not for windows (read, not run). A plan for that is asked first; it comes before both other cuts, since it needs no memory and spares the desktop its work and its blur.
- 2026-12-25T23:45Z The first cut is chosen and its plan accepted: a window tells the desktop only what differs from its last picture, also where it was drawn whole. The renderer does it for the shell's surfaces today, and gives no reason why not for windows; its newest version is the same. The check that decides compares pictures: after each step the desktop's own picture must be the same as one drawn anew.
