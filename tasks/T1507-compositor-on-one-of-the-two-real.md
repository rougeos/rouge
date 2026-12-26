---
id: T1507
title: Compositor: a window that moves behind a translucent one costs a blur a frame, and that blur is dear on one of the two real machines
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T23:09Z
---

## Goal

A window that draws all the time behind a translucent one (a video, a page that moves) keeps the screen's full rate.

Today the blur behind the translucent window is made again for each of its frames, which is right. But one blur is handed to the graphics card in about ten pieces, one for each step of the filter, and each piece is a trip through the kernel. On one of the two real machines that more than doubles what a frame costs on the processor. An app that answers every frame then reaches the screen at every second refresh.

A new picture is also made for each blur, and the one before it thrown away.

This was first taken for a start of the desktop that is slow by itself (T1390's reading). It is not: two apps open together at the start, and in about a third of the starts the translucent one ended in front.

## Done when

- [x] One blur reaches the graphics card in one piece, or it is said why not; the number is counted, with a check that fails without the change
- [x] The pictures are the same as before, to the pixel, and no picture is made anew for a blur of the same size
- [x] Read again on that machine with the translucent window in front: the time on the processor, and the rate that the app behind it reaches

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
- 2026-12-24T21:50Z Head fa51da3c2. The added output-damage check caught its fault on both painters; pictures equal at blur 30, a few hundred bytes off at blur 8 and 1.5x on bff328670, now being compared again. Desktop run 51673175080 started.
- 2026-12-24T22:07Z Read by the coordinator and taken into the fourteenth build (kit/t1507-one-blur at fa51da3c2).
  - The full desktop run 51673175080 passed on both processor types: 6,006 checks each, none failed and none left unjudged.
  - The comparison job gh-51673171277: all 18 pictures (blur 30 and 8, at 1x, 1.5x and 2x) are the same to the byte.
  - Counted from outside over 40 blurs: two fences a frame where there were twelve, about half as many graphics calls, and no picture made anew where there was one each time.
  - In software drawing the time is the same as before, within 3 %. What it gives on a real card is read next, on the machine where it was seen.
- 2026-12-24T22:07Z checked: One blur reaches the graphics card in one piece, or it is said why not; the number is counted, with a check that fails without the change
- 2026-12-24T22:07Z checked: The pictures are the same as before, to the pixel, and no picture is made anew for a blur of the same size
- 2026-12-24T22:14Z Pack for reading it on a real machine is ready (build/t1507/blur-aarch64.tar in the main checkout): old and new in turn, the translucent window put in front each start and checked. Tried in a hosted job with no screen (8 of 8 starts counted); its restart of the session's compositor is not tried.
- 2026-12-24T22:16Z assigned: kit-coordinator
- 2026-12-24T22:16Z The pack for the real machine is read by the coordinator and is with the Mac coordinator. It puts the translucent window in front by itself, and throws away a start where that is not so.
- 2026-12-24T22:26Z A first reading on one of the two real machines could not be used for the comparison: the image's session starts two apps of its own, one of them had the keyboard, and the measuring windows opened behind it. The script now stops those apps first; it is to be read once more.
- 2026-12-24T22:30Z Read again on that machine, with the translucent window in front in all eight starts, four with the change and four without: a frame costs the processor about a fifth less, and the app behind it reaches the screen's full rate both ways.
- 2026-12-24T22:30Z checked: Read again on that machine with the translucent window in front: the time on the processor, and the rate that the app behind it reaches
- 2026-12-24T23:01Z The owner wants to be told when this and T1512 are live on the laptop (2026-12-24, through the Mac coordinator).
- 2026-12-24T23:09Z done

## Result

On main in 8eaaae6f9: one blur reaches the graphics card in one piece, two submissions a frame where there were twelve, and its picture is the same to the byte; kit run 51680779048 on arm64 and macOS, and desktop run 51676250249 on both processor types (6,070 checks each), read job by job.
Read on that machine with the translucent window in front: a frame costs the processor about a fifth less. A large window over something that moves is still dear there, which is noted for the review of performance (T1394).
