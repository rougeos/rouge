---
id: T1567
title: Compositor: what a frame costs without any blur, and what of it need not be drawn
status: in-progress
owner: t1567-base-frame
area: kit
created: 2026-12-25
updated: 2026-12-25T22:43Z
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
