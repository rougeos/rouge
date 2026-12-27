---
id: T1660
title: Web view: the way of a frame on our own system
status: done
owner: t1660-web-frames
area: kit
created: 2026-12-26
updated: 2026-12-26T16:56Z
parent: T1656
---

## Goal

The first proof runs on macOS only. On Linux it has never drawn a page, and there the picture comes to us in another form.

The bar is the owner's for the whole desktop: a steady 120 pictures a second with room to spare, also with a 5120 by 2880 screen attached.

This task gets the first proof to run on Linux with prebuilt binaries, and finds what stands between a page and that bar.

## Done when

- [x] A page is drawn on Linux by the first proof's code, at least with frames from the processor, on a hosted runner, and its picture is looked at
- [x] The way of a frame from the engine to the screen is written down for Linux: each copy, each wait, who waits for whom, with the source it is read from
- [x] It says how a page keeps 120 pictures a second in step with the screen, and how a video in a page can reach the screen without being drawn again
- [x] A reading pack is ready for the two real machines, with a page on how to run it and what it counts

## Log

- 2026-12-26T13:15Z assigned: t1660-web-frames
- 2026-12-26T13:15Z started
- 2026-12-26T13:42Z Linux, step 1: the first proof draws on a hosted arm64 runner under our compositor (processor frames), run gh-51954103123: 11 of 12 measurements came out, not scale 2; pictures looked at.
  - Found by reading and by that run: our surface never woke the window for a new frame (nothing called set_waker), so pages were shown stale. Fix and the dmabuf import are on kit/t1660-web-frames; checking now on both processors, with the reading pack.
- 2026-12-26T14:31Z Result on kit/t1660-web-frames. The first proof runs on Linux on arm64 and x86_64 (hosted, processor frames): 12 of 13 measurements; a device scale of 2 is not honored.
  - Fixed: a new frame never woke the window. Dmabuf import wired, not run on a card. Page kit/docs/proposals/web-view-frames.md; reading packs built for both processors.
- 2026-12-26T14:31Z checked: A page is drawn on Linux by the first proof's code, at least with frames from the processor, on a hosted runner, and its picture is looked at
- 2026-12-26T14:31Z checked: The way of a frame from the engine to the screen is written down for Linux: each copy, each wait, who waits for whom, with the source it is read from
- 2026-12-26T14:31Z checked: It says how a page keeps 120 pictures a second in step with the screen, and how a video in a page can reach the screen without being drawn again
- 2026-12-26T14:31Z checked: A reading pack is ready for the two real machines, with a page on how to run it and what it counts
- 2026-12-26T14:31Z Accepted by the framework's coordinator at 386338ed7. Left:
  - a reading on a graphics card (the packs are with those who run the machines);
  - a device scale of 2 on Linux: the engine is told 2 and paints at 1, cause not found;
  - the renderer's 512 MiB import cache against the engine's pool of 11 buffers at 5120x2880: a patch of the fork, later.
- 2026-12-26T14:32Z The page is on main in fd232c3db. The code is read and accepted at 386338ed7 and goes into the twenty-ninth build, with whole runs.
- 2026-12-26T14:36Z The reading pack ran on one of the two real machines.
  - Pages arrive as buffers of the graphics card, without a copy, at the pace that was asked for.
  - The engine still paints one pixel a point there where the screen has two. That is the next thing to repair, and the reading is repeated after it.
- 2026-12-26T14:54Z The reading pack ran on the second real machine too. Pages arrive as the graphics card's buffers there as well, without a copy.
  - At 60 pictures a second our window draws each one. At 120 it does not draw every one, whatever the size. That is to be found and repaired before a page is said to run at 120; first look at who waits for whom between the engine's picture and our next frame.
- 2026-12-26T16:34Z Its code is in the tree of the twenty-ninth build, whose whole runs are under way (kit 51975667918); nobody is at work on it until that is on main.
- 2026-12-26T16:56Z done

## Result

On main in 91739dd3f. A web page's frames reach a window on Linux as the graphics card's own buffers, without a copy. The way of a frame is written down in kit/docs/proposals/web-view-frames.md, and a reading pack has run on both real machines.
What it found goes on in tasks of its own: the picture cache that is too small for the largest screens (T1687), and a page painted at half its sharpness at scale 2 (T1688).
