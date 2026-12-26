---
id: T1660
title: Web view: the way of a frame on our own system
status: in-progress
owner: t1660-web-frames
area: kit
created: 2026-12-26
updated: 2026-12-26T13:42Z
parent: T1656
---

## Goal

The first proof runs on macOS only. On Linux it has never drawn a page, and there the picture comes to us in another form.

The bar is the owner's for the whole desktop: a steady 120 pictures a second with room to spare, also with a 5120 by 2880 screen attached.

This task gets the first proof to run on Linux with prebuilt binaries, and finds what stands between a page and that bar.

## Done when

- [ ] A page is drawn on Linux by the first proof's code, at least with frames from the processor, on a hosted runner, and its picture is looked at
- [ ] The way of a frame from the engine to the screen is written down for Linux: each copy, each wait, who waits for whom, with the source it is read from
- [ ] It says how a page keeps 120 pictures a second in step with the screen, and how a video in a page can reach the screen without being drawn again
- [ ] A reading pack is ready for the two real machines, with a page on how to run it and what it counts

## Log

- 2026-12-26T13:15Z assigned: t1660-web-frames
- 2026-12-26T13:15Z started
- 2026-12-26T13:42Z Linux, step 1: the first proof draws on a hosted arm64 runner under our compositor (processor frames), run gh-51954103123: 11 of 12 measurements came out, not scale 2; pictures looked at.
  - Found by reading and by that run: our surface never woke the window for a new frame (nothing called set_waker), so pages were shown stale. Fix and the dmabuf import are on kit/t1660-web-frames; checking now on both processors, with the reading pack.
