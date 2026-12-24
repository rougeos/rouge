---
id: T1507
title: Compositor: a window that moves behind a translucent one costs a blur a frame, and that blur is dear on one of the two real machines
status: in-progress
owner: t1507-one-blur
area: kit
created: 2026-12-24
updated: 2026-12-24T21:32Z
---

## Goal

A window that draws all the time behind a translucent one (a video, a page that moves) keeps the screen's full rate.

Today the blur behind the translucent window is made again for each of its frames, which is right. But one blur is handed to the graphics card in about ten pieces, one for each step of the filter, and each piece is a trip through the kernel. On one of the two real machines that more than doubles what a frame costs on the processor. An app that answers every frame then reaches the screen at every second refresh.

A new picture is also made for each blur, and the one before it thrown away.

This was first taken for a start of the desktop that is slow by itself (T1390's reading). It is not: two apps open together at the start, and in about a third of the starts the translucent one ended in front.

## Done when

- [ ] One blur reaches the graphics card in one piece, or it is said why not; the number is counted, with a check that fails without the change
- [ ] The pictures are the same as before, to the pixel, and no picture is made anew for a blur of the same size
- [ ] Read again on that machine with the translucent window in front: the time on the processor, and the rate that the app behind it reaches

## Log

- 2026-12-24T21:26Z reworded the title; it was: Compositor: on one of the two real machines some starts draw slower than others
- 2026-12-24T21:26Z reworded the goal; it was:
  - Every start of the desktop draws as fast as the best one does.
  - On one of the two real machines, a start of the compositor falls into one of two states and stays in it until the next start. In the slow one each pass takes more than twice as long, on the processor. An app that answers every frame then reaches the screen at every second refresh only.
  - It is not one of our changes. The same version was slow in one start and fast in the next, and seven versions were compared one after another: about half of the starts were slow, old and new alike. The other machine has not shown it.
  - It was found while a change that makes passes begin later was tried there (T1390).
- 2026-12-24T21:26Z reworded item 1 of 'Done when'; it was: Known what differs between a slow and a fast start, by a measurement that names it
- 2026-12-24T21:26Z reworded item 2 of 'Done when'; it was: Every start is a fast one: twelve in a row on that machine
- 2026-12-24T21:26Z reworded item 3 of 'Done when'; it was: A check, or a line in the log, that would show it if it came back
- 2026-12-24T21:26Z Found by comparing what the compositor said of itself in 12 starts (4 slow, 8 fast).
  - In every slow one the translucent window was in front and about one blur was made for each frame; in every fast one the opaque window was in front and one blur was made in all.
  - Read in the code: each step of the filter ends a frame of its own in the library, which makes a fence and flushes every time.
- 2026-12-24T21:27Z started
- 2026-12-24T21:27Z assigned: t1507-one-blur
- 2026-12-24T21:32Z Built at 19cdc79b5 on kit/t1507-one-blur: the filter's steps are our own GL calls in one go, the picture is written again at the same size, stats say pieces. Three hosted jobs started: checks, same pictures and cost, faults.
